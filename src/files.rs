use super::*;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::Instant,
};

const PREFIX: &str = "[邻语附件/1]";
const LIMIT: u64 = 1024 * 1024 * 1024;
const IO_BUF: usize = 512 * 1024;

#[derive(Clone, Deserialize, Serialize)]
pub struct Card {
    pub token: Uuid,
    pub name: String,
    pub size: u64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub thumb: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub caption: String,
}

impl Card {
    pub fn parse(s: &str) -> Option<Self> {
        let c: Self = serde_json::from_str(s.strip_prefix(PREFIX)?).ok()?;
        if safe_name(&c.name) && c.size <= LIMIT {
            Some(c)
        } else {
            None
        }
    }
    pub fn label(&self) -> String {
        format_size(self.size)
    }
    pub fn is_image(&self) -> bool {
        is_image_name(&self.name)
    }
    pub fn is_video(&self) -> bool {
        is_video_name(&self.name)
    }
}

pub fn is_image_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower.ends_with(".png")
        || lower.ends_with(".jpg")
        || lower.ends_with(".jpeg")
        || lower.ends_with(".bmp")
        || lower.ends_with(".webp")
        || lower.ends_with(".gif")
}

pub fn is_video_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower.ends_with(".mp4")
        || lower.ends_with(".mkv")
        || lower.ends_with(".mov")
        || lower.ends_with(".avi")
        || lower.ends_with(".webm")
        || lower.ends_with(".wmv")
        || lower.ends_with(".flv")
        || lower.ends_with(".m4v")
}

pub fn format_size(size: u64) -> String {
    if size < 1024 {
        format!("{size} B")
    } else if size < 1048576 {
        format!("{:.1} KB", size as f64 / 1024.)
    } else if size < 1073741824 {
        format!("{:.1} MB", size as f64 / 1048576.)
    } else {
        format!("{:.2} GB", size as f64 / 1073741824.)
    }
}

fn safe_name(s: &str) -> bool {
    let base = s.split('.').next().unwrap_or("").trim_end().to_uppercase();
    !s.is_empty()
        && s.len() < 241
        && !s.ends_with(['.', ' '])
        && !s
            .chars()
            .any(|c| c.is_control() || "<>:\"/\\|?*".contains(c))
        && !matches!(
            base.as_str(),
            "NUL" | "CON" | "PRN" | "AUX" | "CONIN$" | "CONOUT$"
        )
        && !["COM", "LPT"].iter().any(|prefix| {
            base.strip_prefix(prefix).is_some_and(|rest| {
                matches!(
                    rest,
                    "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                )
            })
        })
}

#[derive(Clone, PartialEq, Eq)]
pub enum TransferState {
    Active,
    Done,
    Cancelled,
    Failed(String),
}

#[derive(Clone)]
pub struct TransferRecord {
    pub token: Uuid,
    pub name: String,
    pub size: u64,
    pub outgoing: bool,
    pub state: TransferState,
    pub local_path: Option<PathBuf>,
}

type Shares = Arc<Mutex<HashMap<Uuid, (Uuid, PathBuf, u64, std::time::SystemTime)>>>;
type ProgressMap = Arc<Mutex<HashMap<Uuid, (u64, Instant)>>>;

pub struct Files {
    shares: Shares,
    secret: Arc<Mutex<String>>,
    progress: ProgressMap,
    cancels: HashMap<Uuid, Arc<AtomicBool>>,
    downloaded: HashMap<Uuid, PathBuf>,
    offered: HashMap<Uuid, PathBuf>,
    index_path: Option<PathBuf>,
    records: Vec<TransferRecord>,
    started: bool,
    pub busy: std::collections::HashSet<Uuid>,
    tx: mpsc::Sender<(Uuid, std::result::Result<PathBuf, String>)>,
    rx: mpsc::Receiver<(Uuid, std::result::Result<PathBuf, String>)>,
}

impl Default for Files {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            shares: Default::default(),
            secret: Default::default(),
            progress: Default::default(),
            cancels: Default::default(),
            downloaded: Default::default(),
            offered: Default::default(),
            index_path: None,
            records: Vec::new(),
            started: false,
            busy: Default::default(),
            tx,
            rx,
        }
    }
}

impl Files {
    pub fn set_secret(&self, secret: &str) {
        *self.secret.lock().unwrap() = secret.to_string();
    }

    pub fn load_index(&mut self, root: &Path) {
        let p = root.join("files.json");
        self.index_path = Some(p.clone());
        if let Ok(raw) = fs::read_to_string(&p)
            && let Ok(map) = serde_json::from_str::<HashMap<Uuid, PathBuf>>(&raw)
        {
            for (token, path) in map {
                if path.exists() {
                    self.offered.entry(token).or_insert(path);
                }
            }
        }
    }

    fn save_index(&self) {
        let Some(ref p) = self.index_path else {
            return;
        };
        let mut merged: HashMap<Uuid, PathBuf> = self
            .offered
            .iter()
            .chain(self.downloaded.iter())
            .filter(|(_, path)| path.exists())
            .map(|(&k, v)| (k, v.clone()))
            .collect();
        // Keep existing entries written by another window/process if present
        if let Ok(raw) = fs::read_to_string(p)
            && let Ok(prev) = serde_json::from_str::<HashMap<Uuid, PathBuf>>(&raw)
        {
            for (k, v) in prev {
                if v.exists() {
                    merged.entry(k).or_insert(v);
                }
            }
        }
        if let Ok(json) = serde_json::to_string(&merged) {
            let _ = fs::write(p, json);
        }
    }

    fn ensure_server(&mut self) -> Result<()> {
        if !self.started {
            let l = TcpListener::bind((Ipv4Addr::UNSPECIFIED, PORT))?;
            let map = self.shares.clone();
            let secret = self.secret.clone();
            thread::spawn(move || {
                for stream in l.incoming().flatten() {
                    let map = map.clone();
                    let secret = secret.clone();
                    thread::spawn(move || {
                        let _ = serve(stream, &map, &secret);
                    });
                }
            });
            self.started = true;
        }
        Ok(())
    }

    pub fn share_avatar(&mut self, path: &Path) -> Result<Uuid> {
        let meta = File::open(path)?.metadata()?;
        if !meta.is_file() || meta.len() != 96 * 96 * 4 {
            return Err("无效头像文件".into());
        }
        self.ensure_server()?;
        let token = Uuid::new_v4();
        let mut shares = self.shares.lock().unwrap();
        shares.retain(|_, (room, ..)| *room != Uuid::nil());
        shares.insert(token, (Uuid::nil(), path.into(), meta.len(), meta.modified()?));
        Ok(token)
    }

    pub fn offer_with_caption(&mut self, room: Uuid, path: &Path, caption: &str) -> Result<String> {
        self.offer_with_thumb_and_caption(room, path, "", caption)
    }

    pub fn offer_with_thumb_and_caption(
        &mut self,
        room: Uuid,
        path: &Path,
        thumb: &str,
        caption: &str,
    ) -> Result<String> {
        let name = path
            .file_name()
            .and_then(|v| v.to_str())
            .ok_or("无效文件名")?
            .to_owned();
        let meta = File::open(path)?.metadata()?;
        if !safe_name(&name) || !meta.is_file() || meta.len() > LIMIT {
            return Err("请选择不超过 1 GB 且文件名有效的文件".into());
        }
        self.ensure_server()?;
        let card = Card {
            token: Uuid::new_v4(),
            name: name.clone(),
            size: meta.len(),
            thumb: if thumb.len() <= 2600 {
                thumb.to_string()
            } else {
                String::new()
            },
            caption: caption.to_string(),
        };
        let out = format!("{PREFIX}{}", serde_json::to_string(&card)?);
        self.shares.lock().unwrap().insert(
            card.token,
            (room, path.into(), meta.len(), meta.modified()?),
        );
        self.offered.insert(card.token, path.into());
        self.save_index();
        self.records.insert(
            0,
            TransferRecord {
                token: card.token,
                name,
                size: meta.len(),
                outgoing: true,
                state: TransferState::Done,
                local_path: Some(path.into()),
            },
        );
        self.records.truncate(80);
        Ok(out)
    }

    #[cfg(test)]
    pub fn register_local_for_test(&mut self, path: &Path) -> Result<String> {
        let name = path
            .file_name()
            .and_then(|v| v.to_str())
            .ok_or("无效文件名")?
            .to_owned();
        let meta = File::open(path)?.metadata()?;
        let card = Card {
            token: Uuid::new_v4(),
            name,
            size: meta.len(),
            thumb: String::new(),
            caption: String::new(),
        };
        let out = format!("{PREFIX}{}", serde_json::to_string(&card)?);
        self.offered.insert(card.token, path.into());
        Ok(out)
    }

    pub fn revoke(&mut self, scope: Option<Uuid>) {
        self.shares
            .lock()
            .unwrap()
            .retain(|_, (room, ..)| *room == Uuid::nil() || scope.is_some_and(|id| *room != id));
    }

    pub fn receive(&mut self, card: Card, addr: SocketAddr, dir: PathBuf) {
        self.receive_inner(card, addr, dir, None);
    }

    pub fn receive_as(&mut self, card: Card, addr: SocketAddr, target_file: PathBuf) {
        let dir = target_file
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        self.receive_inner(card, addr, dir, Some(target_file));
    }

    fn receive_inner(
        &mut self,
        card: Card,
        addr: SocketAddr,
        dir: PathBuf,
        exact_dest: Option<PathBuf>,
    ) {
        if !self.busy.insert(card.token) {
            return;
        }
        let tx = self.tx.clone();
        let progress = self.progress.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let cancel_bg = cancel.clone();
        let secret = self.secret.lock().unwrap().clone();
        self.cancels.insert(card.token, cancel);
        let started = Instant::now();
        progress.lock().unwrap().insert(card.token, (0, started));
        self.records.retain(|r| r.token != card.token);
        self.records.insert(
            0,
            TransferRecord {
                token: card.token,
                name: card.name.clone(),
                size: card.size,
                outgoing: false,
                state: TransferState::Active,
                local_path: None,
            },
        );
        self.records.truncate(80);
        thread::spawn(move || {
            let res = download_count(
                &card,
                addr,
                &dir,
                exact_dest.as_deref(),
                &secret,
                &cancel_bg,
                |bytes| {
                    progress.lock().unwrap().insert(card.token, (bytes, started));
                },
            );
            let _ = tx.send((card.token, res.map_err(|e| e.to_string())));
        });
    }

    pub fn cancel(&mut self, token: Uuid) {
        if let Some(flag) = self.cancels.get(&token) {
            flag.store(true, Ordering::Relaxed);
        }
    }

    pub fn busy(&self, c: &Card) -> bool {
        self.busy.contains(&c.token)
    }

    pub fn local_path(&self, token: Uuid) -> Option<&PathBuf> {
        self.downloaded.get(&token).or_else(|| self.offered.get(&token))
    }

    pub fn resolve_local_path(&self, card: &Card, downloads: &Path, root: &Path) -> Option<PathBuf> {
        if let Some(p) = self.local_path(card.token)
            && p.exists()
        {
            return Some(p.clone());
        }
        for dir in [
            downloads.to_path_buf(),
            root.join("clips"),
            std::env::temp_dir().join("linyu-clips"),
        ] {
            let candidate = dir.join(&card.name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        None
    }

    pub fn clear_downloaded(&mut self) {
        self.downloaded.clear();
        self.records.retain(|r| r.outgoing || r.state == TransferState::Active);
    }

    pub fn transfers(&self) -> &[TransferRecord] {
        &self.records
    }

    /// Returns `(received_bytes, bytes_per_second)` for an active download.
    pub fn stats(&self, token: Uuid) -> (u64, u64) {
        let map = self.progress.lock().unwrap();
        let Some(&(bytes, started)) = map.get(&token) else {
            return (0, 0);
        };
        let elapsed = started.elapsed().as_secs_f64().max(0.05);
        (bytes, (bytes as f64 / elapsed) as u64)
    }

    pub fn status(&mut self) -> Option<(Uuid, String)> {
        let (token, res) = self.take_tagged()?;
        let msg = match res {
            Ok(p) => {
                self.downloaded.insert(token, p.clone());
                self.save_index();
                if let Some(rec) = self.records.iter_mut().find(|r| r.token == token) {
                    rec.state = TransferState::Done;
                    rec.local_path = Some(p.clone());
                }
                format!("已保存：{}", p.display())
            }
            Err(e) => {
                if let Some(rec) = self.records.iter_mut().find(|r| r.token == token) {
                    rec.state = if e == "已取消传输" {
                        TransferState::Cancelled
                    } else {
                        TransferState::Failed(e.clone())
                    };
                }
                if e == "已取消传输" {
                    "已取消文件接收".into()
                } else {
                    format!("接收失败：{e}")
                }
            }
        };
        Some((token, msg))
    }

    pub fn take_tagged(&mut self) -> Option<(Uuid, std::result::Result<PathBuf, String>)> {
        let (t, s) = self.rx.try_recv().ok()?;
        self.progress.lock().unwrap().remove(&t);
        self.cancels.remove(&t);
        self.busy.remove(&t);
        Some((t, s))
    }
}

pub fn clear_downloads_dir(dir: &Path) -> Result<usize> {
    if !dir.is_dir() {
        return Ok(0);
    }
    let mut removed = 0usize;
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let meta = entry.metadata()?;
        if meta.is_file() {
            fs::remove_file(&path)?;
            removed += 1;
        } else if meta.is_dir() {
            fs::remove_dir_all(&path)?;
            removed += 1;
        }
    }
    Ok(removed)
}

/// Packs a directory into an uncompressed (Store) standard ZIP file for fast LAN transfer.
pub fn pack_folder(dir: &Path) -> Result<PathBuf> {
    let base_name = dir
        .file_name()
        .and_then(|v| v.to_str())
        .filter(|s| safe_name(s))
        .unwrap_or("文件夹");
    let cache = std::env::temp_dir().join("linyu-packs");
    fs::create_dir_all(&cache)?;
    let out_path = cache.join(format!("{base_name}.zip"));

    let mut entries: Vec<(String, PathBuf)> = Vec::new();
    let mut stack = vec![(dir.to_path_buf(), String::new())];
    let mut total_size: u64 = 0;
    while let Some((cur, rel)) = stack.pop() {
        for item in fs::read_dir(&cur)? {
            let item = item?;
            let meta = item.metadata()?;
            let name = item.file_name().to_string_lossy().to_string();
            let sub = if rel.is_empty() {
                name
            } else {
                format!("{rel}/{name}")
            };
            if meta.is_dir() {
                stack.push((item.path(), sub));
            } else if meta.is_file() {
                total_size = total_size.saturating_add(meta.len());
                if total_size > LIMIT - 65536 {
                    return Err("文件夹总大小超过 1 GB 限制".into());
                }
                entries.push((sub, item.path()));
            }
        }
    }
    if entries.is_empty() {
        return Err("所选文件夹为空".into());
    }

    let mut w = io::BufWriter::with_capacity(IO_BUF, File::create(&out_path)?);
    let mut central: Vec<u8> = Vec::new();
    let mut offset: u32 = 0;
    let mut buf = vec![0u8; IO_BUF];

    for (name, path) in &entries {
        let name_bytes = name.as_bytes();
        let meta = fs::metadata(path)?;
        let size = meta.len() as u32;
        let crc = file_crc32(path, &mut buf)?;

        // Local file header (30 bytes + name)
        w.write_all(&0x04034b50u32.to_le_bytes())?;
        w.write_all(&20u16.to_le_bytes())?; // version
        w.write_all(&0x0800u16.to_le_bytes())?; // UTF-8 flag
        w.write_all(&0u16.to_le_bytes())?; // method: Store
        w.write_all(&0u16.to_le_bytes())?; // mod time
        w.write_all(&0u16.to_le_bytes())?; // mod date
        w.write_all(&crc.to_le_bytes())?;
        w.write_all(&size.to_le_bytes())?;
        w.write_all(&size.to_le_bytes())?;
        w.write_all(&(name_bytes.len() as u16).to_le_bytes())?;
        w.write_all(&0u16.to_le_bytes())?;
        w.write_all(name_bytes)?;

        let mut f = File::open(path)?;
        loop {
            let n = f.read(&mut buf)?;
            if n == 0 {
                break;
            }
            w.write_all(&buf[..n])?;
        }

        // Central directory header
        central.extend_from_slice(&0x02014b50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&0x0800u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u32.to_le_bytes());
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name_bytes);

        offset = offset
            .checked_add(30 + name_bytes.len() as u32 + size)
            .ok_or("打包文件过大")?;
    }

    let cd_size = central.len() as u32;
    w.write_all(&central)?;

    // End of central directory
    let count = entries.len() as u16;
    w.write_all(&0x06054b50u32.to_le_bytes())?;
    w.write_all(&0u16.to_le_bytes())?;
    w.write_all(&0u16.to_le_bytes())?;
    w.write_all(&count.to_le_bytes())?;
    w.write_all(&count.to_le_bytes())?;
    w.write_all(&cd_size.to_le_bytes())?;
    w.write_all(&offset.to_le_bytes())?;
    w.write_all(&0u16.to_le_bytes())?;
    w.flush()?;
    Ok(out_path)
}

fn crc32_table() -> &'static [u32; 256] {
    static TABLE: std::sync::OnceLock<[u32; 256]> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = [0u32; 256];
        for (i, slot) in table.iter_mut().enumerate() {
            let mut c = i as u32;
            for _ in 0..8 {
                c = if (c & 1) != 0 {
                    0xedb8_8320 ^ (c >> 1)
                } else {
                    c >> 1
                };
            }
            *slot = c;
        }
        table
    })
}

fn file_crc32(path: &Path, buf: &mut [u8]) -> Result<u32> {
    let table = crc32_table();
    let mut f = File::open(path)?;
    let mut crc: u32 = 0xffff_ffff;
    loop {
        let n = f.read(buf)?;
        if n == 0 {
            break;
        }
        for &b in &buf[..n] {
            crc = table[((crc ^ b as u32) & 0xff) as usize] ^ (crc >> 8);
        }
    }
    Ok(!crc)
}

pub fn fetch_avatar(addr: SocketAddr, token: Uuid, secret: &str) -> Result<Vec<u8>> {
    let mut s = TcpStream::connect_timeout(&addr, Duration::from_secs(3))?;
    s.set_read_timeout(Some(Duration::from_secs(5)))?;
    s.write_all(token.as_bytes())?;
    let mut len = [0u8; 8];
    s.read_exact(&mut len)?;
    let size = u64::from_be_bytes(len);
    if size != 96 * 96 * 4 {
        return Err("头像数据大小异常".into());
    }
    let mut buf = vec![0u8; size as usize];
    s.read_exact(&mut buf)?;
    if !secret.is_empty() {
        net::manage::xor_stream(secret, token.as_bytes(), 0, &mut buf);
    }
    Ok(buf)
}

fn serve(mut s: TcpStream, shares: &Shares, secret: &Arc<Mutex<String>>) -> Result<()> {
    let _ = s.set_nodelay(true);
    s.set_read_timeout(Some(Duration::from_secs(4)))?;
    s.set_write_timeout(Some(Duration::from_secs(15)))?;
    let mut key = [0; 16];
    s.read_exact(&mut key)?;
    let token = Uuid::from_bytes(key);
    let (_, path, size, stamp) = shares
        .lock()
        .unwrap()
        .get(&token)
        .cloned()
        .ok_or("附件已失效")?;
    let mut f = File::open(path)?;
    let m = f.metadata()?;
    if m.len() != size || m.modified()? != stamp {
        return Err("文件已变化".into());
    }
    s.write_all(&size.to_be_bytes())?;
    let key_str = secret.lock().unwrap().clone();
    let mut buf = vec![0u8; IO_BUF];
    let mut sent = 0u64;
    while sent < size {
        let chunk = (size - sent).min(buf.len() as u64) as usize;
        let n = f.read(&mut buf[..chunk])?;
        if n == 0 {
            break;
        }
        if !key_str.is_empty() {
            net::manage::xor_stream(&key_str, token.as_bytes(), sent, &mut buf[..n]);
        }
        s.write_all(&buf[..n])?;
        sent += n as u64;
    }
    Ok(())
}

#[cfg(test)]
fn download(c: &Card, addr: SocketAddr, dir: &Path) -> Result<PathBuf> {
    let cancel = AtomicBool::new(false);
    download_count(c, addr, dir, None, "", &cancel, |_| {})
}

fn download_count(
    c: &Card,
    addr: SocketAddr,
    dir: &Path,
    exact_dest: Option<&Path>,
    secret: &str,
    cancel: &AtomicBool,
    mut progress: impl FnMut(u64),
) -> Result<PathBuf> {
    if !safe_name(&c.name) || c.size > LIMIT {
        return Err("无效附件".into());
    }
    let mut s = TcpStream::connect_timeout(&addr, Duration::from_secs(5))?;
    let _ = s.set_nodelay(true);
    s.set_read_timeout(Some(Duration::from_secs(15)))?;
    s.write_all(c.token.as_bytes())?;
    let mut len = [0u8; 8];
    s.read_exact(&mut len)
        .map_err(|_| "附件已失效，请对方重新发送")?;
    if u64::from_be_bytes(len) != c.size {
        return Err("附件大小不符".into());
    }
    fs::create_dir_all(dir)?;
    let tmp = tempfile::NamedTempFile::new_in(dir)?;
    let mut writer = io::BufWriter::with_capacity(IO_BUF, tmp);
    let mut got = 0u64;
    let mut buf = vec![0u8; IO_BUF];
    let mut last_report = Instant::now();
    while got < c.size {
        if cancel.load(Ordering::Relaxed) {
            return Err("已取消传输".into());
        }
        let size = (c.size - got).min(buf.len() as u64) as usize;
        let n = s.read(&mut buf[..size])?;
        if n == 0 {
            return Err("传输中断".into());
        }
        if !secret.is_empty() {
            net::manage::xor_stream(secret, c.token.as_bytes(), got, &mut buf[..n]);
        }
        writer.write_all(&buf[..n])?;
        got += n as u64;
        if got == c.size || last_report.elapsed() >= Duration::from_millis(64) {
            progress(got);
            last_report = Instant::now();
        }
    }
    let mut tmp = writer.into_inner().map_err(|e| e.into_error())?;
    if let Some(target) = exact_dest {
        tmp.persist(target)?;
        return Ok(target.to_path_buf());
    }
    let mut dest = dir.join(&c.name);
    let orig = dest.clone();
    for i in 1.. {
        match tmp.persist_noclobber(&dest) {
            Ok(_) => return Ok(dest),
            Err(e) if e.error.kind() == io::ErrorKind::AlreadyExists => {
                tmp = e.file;
                let stem = orig.file_stem().unwrap().to_string_lossy();
                let ext = orig
                    .extension()
                    .map(|v| format!(".{}", v.to_string_lossy()))
                    .unwrap_or_default();
                dest = dir.join(format!("{stem} ({i}){ext}"));
            }
            Err(e) => return Err(e.into()),
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_transfer_collision_and_revocation() -> Result<()> {
        let d = tempfile::tempdir()?;
        let out = tempfile::tempdir()?;
        let p = d.path().join("项目清单.txt");
        fs::write(&p, b"test attachment")?;
        let meta = p.metadata()?;
        let g = Uuid::new_v4();
        let f = Card {
            thumb: String::new(),
            caption: String::new(),
            token: Uuid::new_v4(),
            name: "项目清单.txt".into(),
            size: meta.len(),
        };
        let mut files = Files::default();
        files
            .shares
            .lock()
            .unwrap()
            .insert(f.token, (g, p, f.size, meta.modified()?));
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let addr = listener.local_addr()?;
        let shares = files.shares.clone();
        let secret = files.secret.clone();
        let t = thread::spawn(move || {
            for _ in 0..3 {
                let (s, _) = listener.accept().unwrap();
                let _ = serve(s, &shares, &secret);
            }
        });
        let a = download(&f, addr, out.path())?;
        let b = download(&f, addr, out.path())?;
        assert_ne!(a, b);
        assert_eq!(fs::read(b)?, b"test attachment");
        files.revoke(Some(g));
        assert!(download(&f, addr, out.path()).is_err());
        assert_eq!(fs::read_dir(out.path())?.count(), 2);
        assert!(!safe_name("../x"));
        assert!(!safe_name("NUL.txt"));
        assert!(safe_name("company.pdf"));
        t.join().unwrap();
        Ok(())
    }

    #[test]
    fn folder_pack_creates_valid_zip() -> Result<()> {
        let src = tempfile::tempdir()?;
        fs::write(src.path().join("readme.txt"), b"hello linyu")?;
        let sub = src.path().join("sub");
        fs::create_dir_all(&sub)?;
        fs::write(sub.join("data.bin"), b"1234567890")?;
        let zip = pack_folder(src.path())?;
        let bytes = fs::read(&zip)?;
        assert_eq!(&bytes[0..4], b"PK\x03\x04");
        assert!(bytes.windows(10).any(|w| w == b"readme.txt"));
        assert!(bytes.windows(12).any(|w| w == b"sub/data.bin"));
        let _ = fs::remove_file(zip);
        Ok(())
    }

    #[test]
    fn encrypted_chunked_transfer_integrity() -> Result<()> {
        let d = tempfile::tempdir()?;
        let out = tempfile::tempdir()?;
        let p = d.path().join("payload.bin");
        let payload: Vec<u8> = (0..(2 * 1024 * 1024)).map(|i| (i * 31 + 7) as u8).collect();
        fs::write(&p, &payload)?;
        let meta = p.metadata()?;
        let f = Card {
            thumb: String::new(),
            caption: String::new(),
            token: Uuid::new_v4(),
            name: "payload.bin".into(),
            size: meta.len(),
        };
        let files = Files::default();
        files.set_secret("lan-secret-2026");
        files
            .shares
            .lock()
            .unwrap()
            .insert(f.token, (Uuid::new_v4(), p, f.size, meta.modified()?));
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let addr = listener.local_addr()?;
        let shares = files.shares.clone();
        let secret = files.secret.clone();
        let t = thread::spawn(move || {
            let (s, _) = listener.accept().unwrap();
            serve(s, &shares, &secret).unwrap();
        });
        let cancel = AtomicBool::new(false);
        let saved = download_count(&f, addr, out.path(), None, "lan-secret-2026", &cancel, |_| {})?;
        t.join().unwrap();
        assert_eq!(fs::read(saved)?, payload);
        Ok(())
    }
}
