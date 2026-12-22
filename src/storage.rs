use super::*;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
fn default_true() -> bool {
    true
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Paths {
    #[serde(skip)]
    file: PathBuf,
    #[serde(skip)]
    loaded: Option<Vec<u8>>,
    #[serde(skip)]
    registered: bool,
    pub chats: PathBuf,
    pub downloads: PathBuf,
    #[serde(default)]
    pub dark: bool,
    #[serde(default = "default_true")]
    pub sound: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_sound: Option<PathBuf>,
    #[serde(default = "default_true")]
    pub autostart: bool,
    #[serde(default)]
    pub pinned: std::collections::BTreeSet<Uuid>,
    #[serde(default)]
    pub muted: std::collections::BTreeSet<Uuid>,
    #[serde(default)]
    pub hidden: std::collections::BTreeSet<Uuid>,
    #[serde(default)]
    pub secret: String,
    #[serde(default)]
    pub has_avatar: bool,
    #[serde(flatten)]
    extra: serde_json::Map<String, serde_json::Value>,
}
impl Paths {
    pub fn defaults(root: &Path) -> Self {
        Self {
            file: root.join("storage.json"),
            loaded: None,
            registered: false,
            extra: Default::default(),
            chats: root.into(),
            downloads: root.join("接收文件"),
            dark: false,
            sound: true,
            custom_sound: None,
            autostart: true,
            pinned: Default::default(),
            muted: Default::default(),
            hidden: Default::default(),
            secret: String::new(),
            has_avatar: false,
        }
    }
    pub fn shared() -> Result<Self> {
        if let Some(path) = platform::config_path()? {
            let mut prefs = Self::load(&path)?;
            prefs.registered = true;
            return Ok(prefs);
        }
        let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("找不到本地应用目录")?)
            .join("Linyu");
        fs::create_dir_all(&dir)?;
        Self::load_from_dir(&dir)
    }

    pub fn load_from_dir(dir: &Path) -> Result<Self> {
        let path = dir.join("storage.json");
        if path.try_exists()? {
            Self::load(&path)
        } else {
            Ok(Self::defaults(dir))
        }
    }

    pub fn root(&self) -> &Path {
        self.file.parent().expect("配置文件必须有父目录")
    }

    pub fn load(path: &Path) -> Result<Self> {
        let bytes = fs::read(path).map_err(|e| format!("无法读取共享配置 {}：{e}", path.display()))?;
        let mut prefs: Self = serde_json::from_slice(&bytes)?;
        if !prefs.chats.join("chat.sqlite3").is_file() {
            return Err(format!("聊天数据库不可用：{}。请重新连接存储盘。", prefs.chats.display()).into());
        }
        prefs.file = path.to_owned();
        prefs.loaded = Some(bytes);
        Ok(prefs)
    }

    // 仅主窗口在数据库成功打开后初始化，已有配置和已有启动项均不重写。
    pub fn register(&mut self) -> Result<bool> {
        let first_run = self.loaded.is_none();
        if !self.registered {
            if first_run {
                self.save()?;
            }
            platform::register_config(&self.file)?;
            self.registered = cfg!(windows);
        }
        Ok(first_run)
    }

    pub fn save(&mut self) -> Result<()> {
        self.update(|_| Ok(()))
    }

    pub fn update<T>(&mut self, apply: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        self.update_if(platform::confirm_overwrite, apply)
    }

    #[cfg(test)]
    fn save_if(&mut self, confirm: impl FnOnce(&str) -> bool) -> Result<()> {
        self.update_if(confirm, |_| Ok(()))
    }

    fn update_if<T>(
        &mut self,
        confirm: impl FnOnce(&str) -> bool,
        apply: impl FnOnce(&mut Self) -> Result<T>,
    ) -> Result<T> {
        let read_current = || match fs::read(&self.file) {
            Ok(b) => Ok(Some(b)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        };
        let current = read_current()?;
        if current != self.loaded {
            let prompt = format!(
                "共享配置已被其他副本修改或替换。\n{}\n\n继续将用当前窗口的配置覆盖它。\n是否覆盖？",
                self.file.display()
            );
            if !confirm(&prompt) {
                return Err("已取消覆盖，请重启邻语读取最新配置".into());
            }
        }
        // 等待确认期间不持锁，取得写锁后再次核对，防止覆盖后续修改。
        let lock = fs::File::options().write(true).create(true).truncate(false)
            .open(self.file.with_extension("json.lock"))?;
        lock.try_lock().map_err(|e| format!("共享配置暂不可写：{e}"))?;
        if self.registered && platform::config_path()?.as_ref() != Some(&self.file) {
            return Err("共享配置路径已更改，请重新启动邻语".into());
        }
        if read_current()? != current {
            return Err("共享配置再次发生变化，未覆盖，请重试".into());
        }
        let mut next = self.clone();
        let result = apply(&mut next)?;
        let bytes = serde_json::to_vec_pretty(&next)?;
        let mut t = tempfile::NamedTempFile::new_in(self.root())?;
        t.write_all(&bytes)?;
        t.as_file().sync_all()?;
        if read_current()? != current {
            return Err("共享配置再次发生变化，未覆盖，请重试".into());
        }
        if current.is_some() {
            t.persist(&self.file)?;
        } else {
            t.persist_noclobber(&self.file)?;
        }
        next.loaded = Some(bytes);
        *self = next;
        Ok(result)
    }

    pub fn undo_changes(&mut self) {
        if let Some(bytes) = &self.loaded
            && let Ok(mut original) = serde_json::from_slice::<Self>(bytes)
        {
            original.file = self.file.clone();
            original.loaded = self.loaded.take();
            original.registered = self.registered;
            *self = original;
        }
    }

    pub fn change(&mut self, node: &mut Node, dir: &Path, chat: bool) -> Result<()> {
        let dir = dir.canonicalize()?;
        if !chat {
            tempfile::tempfile_in(&dir)?;
            return self.update(|next| {
                next.downloads = dir;
                Ok(())
            });
        }
        if self.chats.canonicalize()? == dir {
            return Ok(());
        }
        let dst = dir.join("chat.sqlite3");
        if dst.exists() {
            return Err("目标目录已有聊天数据库，请选择空目录".into());
        }
        let tmp = tempfile::NamedTempFile::new_in(&dir)?.into_temp_path();
        node.snapshot(&tmp)?;
        tmp.persist_noclobber(&dst)?;
        let db = rusqlite::Connection::open(&dst)?;
        let old = self.chats.join("chat.sqlite3");
        if let Err(e) = self.update(|next| {
            next.chats = dir;
            Ok(())
        }) {
            drop(db);
            fs::remove_file(&dst)?;
            return Err(e);
        }
        node.switch_db(db);
        fs::remove_file(old).map_err(|e| format!("新目录已启用，旧数据库未删除：{e}"))?;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_config_defaults_only_when_missing() -> Result<()> {
        let home = tempfile::tempdir()?;
        let file = home.path().join("storage.json");
        let paths = Paths::load_from_dir(home.path())?;
        assert_eq!(paths.chats, home.path());
        assert!(!file.exists());
        fs::write(&file, b"invalid")?;
        assert!(Paths::load_from_dir(home.path()).is_err());
        assert_eq!(fs::read(&file)?, b"invalid");
        Ok(())
    }

    #[test]
    fn shared_file_requires_consent_only_after_external_changes() -> Result<()> {
        let home = tempfile::tempdir()?;
        let file = home.path().join("shared.json");
        fs::write(home.path().join("chat.sqlite3"), [])?;
        let mut first = Paths::defaults(home.path());
        first.file = file.clone();
        first.extra.insert("extension".into(), serde_json::json!(123));
        first.save_if(|_| panic!("首次创建不应询问"))?;
        let mut second = Paths::load(&file)?;
        first.dark = true;
        first.save_if(|_| panic!("普通修改不应询问"))?;
        let saved = fs::read(&file)?;
        second.sound = false;
        assert!(second.save_if(|msg| {
            assert!(msg.contains("覆盖"));
            false
        }).is_err());
        assert_eq!(fs::read(&file)?, saved);
        second.undo_changes();
        assert!(second.sound);
        second.sound = false;
        second.save_if(|_| true)?;
        let reloaded = Paths::load(&file)?;
        assert!(!reloaded.sound && !reloaded.dark);
        assert_eq!(reloaded.extra["extension"], 123);
        assert!(!home.path().join("storage.json").exists());
        Ok(())
    }

    #[test]
    fn changed_during_confirmation_is_not_overwritten() -> Result<()> {
        let home = tempfile::tempdir()?;
        let mut p = Paths::defaults(home.path());
        let file = p.file.clone();
        fs::write(&file, b"existing")?;
        assert!(p.update_if(|_| false, |_| -> Result<()> {
            panic!("取消覆盖不能执行其他设置写入")
        }).is_err());
        assert!(p.save_if(|_| {
            fs::write(&file, b"newer").unwrap();
            true
        }).is_err());
        assert_eq!(fs::read(&file)?, b"newer");
        assert!(Paths::load(&file).is_err());
        assert!(Paths::load(&home.path().join("missing.json")).is_err());
        Ok(())
    }

    #[test]
    fn cancelled_migration_keeps_old_database_and_config() -> Result<()> {
        let home = tempfile::tempdir()?;
        let dst = tempfile::tempdir()?;
        let mut p = Paths::defaults(home.path());
        let mut node = Node::open(&p.chats.join("chat.sqlite3"), "127.0.0.1:0".parse()?)?;
        p.save()?;
        fs::write(&p.file, b"changed")?;
        assert!(p.change(&mut node, dst.path(), true).is_err());
        assert_eq!(fs::read(&p.file)?, b"changed");
        assert!(home.path().join("chat.sqlite3").exists());
        assert!(!dst.path().join("chat.sqlite3").exists());
        Ok(())
    }

    #[test]
    fn move_and_reopen() -> Result<()> {
        let home = tempfile::tempdir()?;
        let dst = tempfile::tempdir()?;
        let dl = tempfile::tempdir()?;
        let mut s = Paths::defaults(home.path());
        let mut n = Node::open(&s.chats.join("chat.sqlite3"), "127.0.0.1:0".parse()?)?;
        n.rename("移动测试")?;
        let before = n.id;
        s.change(&mut n, dl.path(), false)?;
        fs::write(dst.path().join("chat.sqlite3"), b"existing")?;
        assert!(s.change(&mut n, dst.path(), true).is_err());
        assert_eq!(fs::read(dst.path().join("chat.sqlite3"))?, b"existing");
        fs::remove_file(dst.path().join("chat.sqlite3"))?;
        s.change(&mut n, dst.path(), true)?;
        assert!(!home.path().join("chat.sqlite3").exists());
        drop(n);
        let s = Paths::load_from_dir(home.path())?;
        assert_eq!(s.downloads, dl.path().canonicalize()?);
        let n = Node::open(&s.chats.join("chat.sqlite3"), "127.0.0.1:0".parse()?)?;
        assert_eq!(before, n.id);
        assert_eq!(n.name, "移动测试");
        Ok(())
    }
    #[test]
    fn autostart_defaults_to_true() -> Result<()> {
        let home = tempfile::tempdir()?;
        let s = Paths::defaults(home.path());
        assert!(s.autostart);
        let legacy = serde_json::json!({
            "chats": home.path(),
            "downloads": home.path().join("接收文件"),
        });
        let parsed: Paths = serde_json::from_value(legacy)?;
        assert!(parsed.autostart);
        Ok(())
    }
}
