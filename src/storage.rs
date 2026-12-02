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
}
impl Paths {
    pub fn defaults(root: &Path) -> Self {
        Self {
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
    pub fn load(root: &Path) -> Result<Self> {
        match fs::read(root.join("storage.json")) {
            Ok(b) => {
                let s: Self = serde_json::from_slice(&b)?;
                if !s.chats.join("chat.sqlite3").is_file() {
                    return Err(format!(
                        "聊天数据库不可用：{}。请重新连接存储盘。",
                        s.chats.display()
                    )
                    .into());
                }
                Ok(s)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::defaults(root)),
            Err(e) => Err(e.into()),
        }
    }
    pub fn save(&self, root: &Path) -> Result<()> {
        let mut t = tempfile::NamedTempFile::new_in(root)?;
        t.write_all(&serde_json::to_vec_pretty(self)?)?;
        t.as_file().sync_all()?;
        t.persist(root.join("storage.json"))?;
        Ok(())
    }
    pub fn change(&mut self, root: &Path, node: &mut Node, dir: &Path, chat: bool) -> Result<()> {
        let dir = dir.canonicalize()?;
        let mut next = self.clone();
        if !chat {
            tempfile::tempfile_in(&dir)?;
            next.downloads = dir;
            next.save(root)?;
            *self = next;
            return Ok(());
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
        next.chats = dir;
        if let Err(e) = next.save(root) {
            drop(db);
            fs::remove_file(&dst)?;
            return Err(e);
        }
        let old = self.chats.join("chat.sqlite3");
        node.switch_db(db);
        *self = next;
        fs::remove_file(old).map_err(|e| format!("新目录已启用，旧数据库未删除：{e}"))?;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn move_and_reopen() -> Result<()> {
        let home = tempfile::tempdir()?;
        let dst = tempfile::tempdir()?;
        let dl = tempfile::tempdir()?;
        let mut s = Paths::defaults(home.path());
        let mut n = Node::open(&s.chats.join("chat.sqlite3"), "127.0.0.1:0".parse()?)?;
        n.rename("移动测试")?;
        let before = n.id;
        s.change(home.path(), &mut n, dl.path(), false)?;
        fs::write(dst.path().join("chat.sqlite3"), b"existing")?;
        assert!(s.change(home.path(), &mut n, dst.path(), true).is_err());
        assert_eq!(fs::read(dst.path().join("chat.sqlite3"))?, b"existing");
        fs::remove_file(dst.path().join("chat.sqlite3"))?;
        s.change(home.path(), &mut n, dst.path(), true)?;
        assert!(!home.path().join("chat.sqlite3").exists());
        drop(n);
        let s = Paths::load(home.path())?;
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
