#[path = "net/archive.rs"]
mod archive;
#[path = "net/groups.rs"]
mod groups;
#[path = "net/manage.rs"]
pub mod manage;
use groups::Room;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    io,
    net::{Ipv4Addr, SocketAddr, UdpSocket},
    path::Path,
    time::{Duration, Instant},
};
use uuid::Uuid;
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub const PORT: u16 = 42781;
#[derive(Serialize, Deserialize)]
struct Wire {
    proto: String,
    from: Uuid,
    name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    avatar: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    peers: Vec<SocketAddr>,
    body: Body,
}
#[derive(Serialize, Deserialize)]
enum Body {
    Group {
        to: Uuid,
        room: Room,
        id: Uuid,
        text: Option<String>,
    },
    GroupAck {
        to: Uuid,
        room: Uuid,
        id: Uuid,
    },
    Hello,
    Here,
    Text {
        to: Uuid,
        id: Uuid,
        text: String,
    },
    Ack {
        to: Uuid,
        id: Uuid,
    },
}
#[derive(Clone)]
pub struct Peer {
    pub name: String,
    pub addr: SocketAddr,
    pub seen: Option<Instant>,
    pub unread: i64,
    pub avatar: Option<Uuid>,
}
impl Peer {
    pub fn online(&self) -> bool {
        self.seen
            .is_some_and(|s| s.elapsed() < Duration::from_secs(18))
    }
}
pub struct Msg {
    pub sender: Uuid,
    pub author: Option<String>,
    pub id: Uuid,
    pub text: String,
    pub mine: bool,
    pub status: i64,
    pub stamp: String,
}
pub struct Node {
    pub rooms: HashMap<Uuid, Room>,
    db: Connection,
    sock: UdpSocket,
    pub id: Uuid,
    pub name: String,
    pub avatar: Option<Uuid>,
    pub peers: HashMap<Uuid, Peer>,
    last: Option<Instant>,
    pending: HashMap<Uuid, (Uuid, String, u8, Instant)>,
    gossip_probed: HashMap<SocketAddr, Instant>,
    // 仅记录本次运行中新入库的消息，避免已读操作或重传影响提醒。
    incoming_chats: Vec<Uuid>,
}
impl Node {
    #[cfg(test)]
    pub(crate) fn local_address(&self) -> Result<SocketAddr> {
        Ok(self.sock.local_addr()?)
    }
    pub fn open(path: &Path, addr: SocketAddr) -> Result<Self> {
        let sock = UdpSocket::bind(addr).map_err(|e| {
            io::Error::other(format!("无法监听 {addr}（请检查是否已打开邻语）：{e}"))
        })?;
        sock.set_nonblocking(true)?;
        sock.set_broadcast(true)?;
        let db = Connection::open(path)?;
        let _ = db.execute_batch("PRAGMA journal_mode=WAL; PRAGMA busy_timeout=3000;");
        db.execute_batch("CREATE TABLE IF NOT EXISTS me(id TEXT PRIMARY KEY,name TEXT);CREATE TABLE IF NOT EXISTS peers(id TEXT PRIMARY KEY,name TEXT,addr TEXT,unread INTEGER DEFAULT 0);CREATE TABLE IF NOT EXISTS msgs(peer TEXT,id TEXT,mine INTEGER,text TEXT,status INTEGER,stamp TEXT DEFAULT CURRENT_TIMESTAMP,PRIMARY KEY(peer,id,mine));UPDATE msgs SET status=-1 WHERE mine=1 AND status=0;")?;
        db.execute(
            "INSERT INTO me SELECT ?1,?2 WHERE NOT EXISTS(SELECT 1 FROM me)",
            params![
                Uuid::new_v4().to_string(),
                std::env::var("COMPUTERNAME").unwrap_or("我的电脑".into())
            ],
        )?;
        let (id, name): (String, String) =
            db.query_row("SELECT id,name FROM me", [], |r| Ok((r.get(0)?, r.get(1)?)))?;
        let mut peers = HashMap::new();
        {
            let mut q = db.prepare("SELECT id,name,addr,unread FROM peers")?;
            let mut rows = q.query([])?;
            while let Some(r) = rows.next()? {
                peers.insert(
                    r.get::<_, String>(0)?.parse()?,
                    Peer {
                        name: r.get(1)?,
                        addr: r.get::<_, String>(2)?.parse()?,
                        unread: r.get(3)?,
                        seen: None,
                        avatar: None,
                    },
                );
            }
        }
        let rooms = Self::init_rooms(&db)?;
        Self::init_clear(&db)?;
        Ok(Self {
            rooms,
            db,
            sock,
            id: id.parse()?,
            name,
            avatar: None,
            peers,
            last: None,
            pending: HashMap::new(),
            gossip_probed: HashMap::new(),
            incoming_chats: Vec::new(),
        })
    }
    pub fn rename(&mut self, s: &str) -> Result<()> {
        let s = s.trim();
        if s.is_empty() || s.chars().count() > 32 {
            return Err("昵称限 1–32 个字".into());
        }
        self.db.execute("UPDATE me SET name=?1", [s])?;
        self.name = s.into();
        self.last = None;
        Ok(())
    }
    pub(super) fn is_routable_peer(addr: SocketAddr) -> bool {
        if addr.port() == 0 || addr.ip().is_unspecified() || addr.ip().is_multicast() {
            return false;
        }
        match addr.ip() {
            std::net::IpAddr::V4(v4) => !v4.is_broadcast(),
            std::net::IpAddr::V6(_) => true,
        }
    }
    fn online_peer_addrs(&self, exclude: SocketAddr) -> Vec<SocketAddr> {
        self.peers
            .values()
            .filter(|p| p.online() && p.addr != exclude && Self::is_routable_peer(p.addr))
            .map(|p| p.addr)
            .take(32)
            .collect()
    }
    fn packet(&self, addr: SocketAddr, body: Body) -> Result<()> {
        let peers = if matches!(body, Body::Hello | Body::Here) {
            self.online_peer_addrs(addr)
        } else {
            Vec::new()
        };
        let bytes = serde_json::to_vec(&Wire {
            proto: "linyu/1".into(),
            from: self.id,
            name: self.name.clone(),
            avatar: self.avatar,
            peers,
            body,
        })?;
        self.sock.send_to(&bytes, addr)?;
        Ok(())
    }
    pub fn probe(&self, addr: SocketAddr) -> Result<()> {
        self.packet(addr, Body::Hello)
    }
    pub fn send(&mut self, to: Uuid, text: &str) -> Result<()> {
        if text.trim().is_empty() || text.len() > 4096 {
            return Err("消息不能为空，且不能超过 4096 字节".into());
        }
        if self.rooms.contains_key(&to) {
            return self.group_send(to, text);
        }
        let id = Uuid::new_v4();
        self.db.execute(
            "INSERT INTO msgs(peer,id,mine,text,status) VALUES(?1,?2,1,?3,0)",
            params![to.to_string(), id.to_string(), text],
        )?;
        self.pending
            .insert(id, (to, text.into(), 0, Instant::now()));
        Ok(())
    }
    pub fn retry(&mut self, to: Uuid, id: Uuid, text: String) -> Result<()> {
        self.db.execute(
            "UPDATE msgs SET status=0 WHERE peer=? AND id=? AND mine=1",
            params![to.to_string(), id.to_string()],
        )?;
        self.pending.insert(id, (to, text, 0, Instant::now()));
        Ok(())
    }
    pub fn read(&mut self, id: Uuid) -> Result<()> {
        if self.rooms.contains_key(&id) {
            self.db.execute(
                "UPDATE rooms SET unread=0 WHERE id=? AND unread!=0",
                [id.to_string()],
            )?;
            return Ok(());
        }
        if self.peers[&id].unread != 0 {
            self.db
                .execute("UPDATE peers SET unread=0 WHERE id=?", [id.to_string()])?;
            self.peers.get_mut(&id).unwrap().unread = 0;
        }
        Ok(())
    }
    pub fn history(&self, id: Uuid, offset: usize) -> Result<Vec<Msg>> {
        if self.rooms.contains_key(&id) {
            return self.room_history(id, offset);
        }
        let mut q=self.db.prepare("SELECT id,text,mine,status,strftime('%m-%d %H:%M',stamp,'localtime') FROM msgs WHERE peer=? ORDER BY rowid DESC LIMIT 11 OFFSET ?")?;
        let mut rows = q.query(params![id.to_string(), offset])?;
        let mut out = vec![];
        while let Some(r) = rows.next()? {
            out.push(Msg {
                sender: id,
                author: None,
                id: r.get::<_, String>(0)?.parse()?,
                text: r.get(1)?,
                mine: r.get(2)?,
                status: r.get(3)?,
                stamp: r.get(4)?,
            });
        }
        Ok(out)
    }
    fn receive(&mut self, b: &[u8], addr: SocketAddr) -> Result<()> {
        let Ok(w) = serde_json::from_slice::<Wire>(b) else {
            return Ok(());
        };
        if w.proto != "linyu/1"
            || w.from == self.id
            || w.name.trim().is_empty()
            || w.name.chars().count() > 32
        {
            return Ok(());
        }
        match &w.body {
            Body::Text { to, text, .. }
                if *to != self.id || text.trim().is_empty() || text.len() > 4096 =>
            {
                return Ok(());
            }
            Body::Ack { to, .. } if *to != self.id => return Ok(()),
            _ => {}
        }
        let pid = w.from.to_string();
        if self
            .peers
            .get(&w.from)
            .is_none_or(|p| p.name != w.name || p.addr != addr)
        {
            self.db.execute("INSERT INTO peers(id,name,addr) VALUES(?,?,?) ON CONFLICT(id) DO UPDATE SET name=excluded.name,addr=excluded.addr",params![pid,w.name,addr.to_string()])?;
        }
        let p = self.peers.entry(w.from).or_insert_with(|| Peer {
            name: String::new(),
            addr,
            seen: None,
            unread: 0,
            avatar: None,
        });
        p.name = w.name;
        p.addr = addr;
        p.seen = Some(Instant::now());
        p.avatar = w.avatar;
        if !w.peers.is_empty() {
            let allow_loopback = self.sock.local_addr().is_ok_and(|a| a.ip().is_loopback());
            let self_addr = self.sock.local_addr().ok();
            let now = Instant::now();
            if self.gossip_probed.len() > 256 {
                self.gossip_probed
                    .retain(|_, t| t.elapsed() < Duration::from_secs(30));
            }
            let mut probed = 0usize;
            for cand in w.peers {
                if probed >= 16 {
                    break;
                }
                if !Self::is_routable_peer(cand)
                    || (!allow_loopback && cand.ip().is_loopback())
                    || cand == addr
                    || self_addr == Some(cand)
                {
                    continue;
                }
                if self.peers.values().any(|p| p.online() && p.addr == cand) {
                    continue;
                }
                if self
                    .gossip_probed
                    .get(&cand)
                    .is_some_and(|t| t.elapsed() < Duration::from_secs(30))
                {
                    continue;
                }
                self.gossip_probed.insert(cand, now);
                let _ = self.probe(cand);
                probed += 1;
            }
        }
        match w.body {
            Body::Group { to, room, id, text } => {
                self.receive_room(addr, w.from, to, room, id, text)?
            }
            Body::GroupAck { to, room, id } => {
                if to == self.id {
                    self.db.execute(
                        "DELETE FROM room_control WHERE room=? AND id=? AND recipient=?",
                        params![room.to_string(), id.to_string(), pid],
                    )?;
                    self.db.execute(
                        "DELETE FROM room_out WHERE room=? AND id=? AND recipient=?",
                        params![room.to_string(), id.to_string(), pid],
                    )?;
                }
            }
            Body::Hello => self.packet(addr, Body::Here)?,
            Body::Here => {}
            Body::Text { id, text, .. } => {
                let tx = self.db.transaction()?;
                let n = tx.execute(
                    "INSERT OR IGNORE INTO msgs(peer,id,mine,text,status) VALUES(?,?,0,?,1)",
                    params![pid, id.to_string(), text],
                )?;
                if n > 0 {
                    tx.execute("UPDATE peers SET unread=unread+1 WHERE id=?", [pid])?;
                }
                tx.commit()?;
                if n > 0 {
                    self.incoming_chats.push(w.from);
                }
                if let Some(p) = self.peers.get_mut(&w.from) {
                    p.unread += n as i64;
                }
                self.packet(addr, Body::Ack { to: w.from, id })?;
            }
            Body::Ack { id, .. } => {
                self.db.execute(
                    "UPDATE msgs SET status=1 WHERE peer=? AND id=? AND mine=1",
                    params![pid, id.to_string()],
                )?;
                if self.pending.get(&id).is_some_and(|v| v.0 == w.from) {
                    self.pending.remove(&id);
                }
            }
        }
        Ok(())
    }
    pub fn drain_incoming_chats(&mut self) -> impl Iterator<Item = Uuid> + '_ {
        self.incoming_chats.drain(..)
    }
    pub fn tick(&mut self, broadcast: bool) -> Result<()> {
        let mut buf = [0u8; 32768];
        for _ in 0..64 {
            match self.sock.recv_from(&mut buf) {
                Ok((n, a)) => self.receive(&buf[..n], a)?,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) if e.raw_os_error() == Some(10054) => continue,
                Err(e) => return Err(e.into()),
            }
        }
        self.pump_rooms()?;
        let now = Instant::now();
        for id in self.pending.keys().copied().collect::<Vec<_>>() {
            let (to, text, n, due) = self.pending[&id].clone();
            if due > now {
                continue;
            }
            if n >= 3 {
                self.db.execute(
                    "UPDATE msgs SET status=-1 WHERE peer=? AND id=? AND mine=1",
                    params![to.to_string(), id.to_string()],
                )?;
                self.pending.remove(&id);
            } else {
                self.pending
                    .insert(id, (to, text.clone(), n + 1, now + Duration::from_secs(2)));
                self.packet(self.peers[&to].addr, Body::Text { to, id, text })?;
            }
        }
        if broadcast
            && self
                .last
                .is_none_or(|v| v.elapsed() >= Duration::from_secs(6))
        {
            self.refresh()?;
        }
        Ok(())
    }
}
#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    fn local(path: &Path) -> Node {
        Node::open(path, "127.0.0.1:0".parse().unwrap()).unwrap()
    }
    #[test]
    fn receipt_duplicate_retry_and_restart() -> Result<()> {
        let file = std::env::temp_dir().join(format!("linyu-{}.sqlite3", Uuid::new_v4()));
        let mut a = local(Path::new(":memory:"));
        let mut b = local(&file);
        a.probe(b.sock.local_addr()?)?;
        b.tick(false)?;
        a.tick(false)?;
        assert!(a.peers[&b.id].online());
        a.send(b.id, "下午一起看设计稿？")?;
        a.tick(false)?;
        b.tick(false)?;
        a.tick(false)?;
        let m = a.history(b.id, 0)?.remove(0);
        assert_eq!(m.status, 1);
        a.retry(b.id, m.id, m.text)?;
        a.tick(false)?;
        b.tick(false)?;
        a.tick(false)?;
        assert_eq!(b.peers[&a.id].unread, 1);
        assert!(b.drain_incoming_chats().eq([a.id]));
        assert!(a.drain_incoming_chats().next().is_none());
        b.send(a.id, "好，三点见。")?;
        b.tick(false)?;
        a.tick(false)?;
        b.tick(false)?;
        let bid = b.id;
        drop(b);
        let b = local(&file);
        assert_eq!(b.id, bid);
        assert!(b.incoming_chats.is_empty());
        assert_eq!(b.history(a.id, 0)?.len(), 2);
        assert_eq!(b.history(a.id, 0)?[0].status, 1);
        drop(b);
        std::fs::remove_file(file)?;
        Ok(())
    }
    #[test]
    fn missing_receipt_is_not_delivery() -> Result<()> {
        let mut a = local(Path::new(":memory:"));
        let mut b = local(Path::new(":memory:"));
        a.probe(b.sock.local_addr()?)?;
        b.tick(false)?;
        a.tick(false)?;
        a.send(b.id, "测试")?;
        for _ in 0..4 {
            for v in a.pending.values_mut() {
                v.3 = Instant::now();
            }
            a.tick(false)?;
        }
        assert_eq!(a.history(b.id, 0)?[0].status, -1);
        Ok(())
    }
    pub(crate) fn pair() -> Result<(Node, Node)> {
        let mut a = local(Path::new(":memory:"));
        let mut b = local(Path::new(":memory:"));
        a.rename("小林")?;
        b.rename("陈可")?;
        a.probe(b.sock.local_addr()?)?;
        b.tick(false)?;
        a.tick(false)?;
        Ok((a, b))
    }
    pub(crate) fn trio() -> Result<(Node, Node, Node)> {
        let (mut a, mut b) = pair()?;
        let mut c = local(Path::new(":memory:"));
        c.rename("林夏")?;
        c.probe(a.sock.local_addr()?)?;
        c.probe(b.sock.local_addr()?)?;
        a.tick(false)?;
        b.tick(false)?;
        c.tick(false)?;
        Ok((a, b, c))
    }
    #[test]
    fn group_changes_survive_stale_descriptors_and_reinvite() -> Result<()> {
        let (mut a, mut b, mut c) = trio()?;
        let mut d = local(Path::new(":memory:"));
        for peer in [&mut a, &mut b, &mut c] {
            d.probe(peer.sock.local_addr()?)?;
            peer.tick(false)?;
            d.tick(false)?;
        }
        let g = a.create_room("原名", &[b.id, c.id])?;
        a.tick(false)?;
        b.tick(false)?;
        c.tick(false)?;
        let old = a.rooms[&g].clone();
        a.edit_room(g, Some("新群名"), &[d.id], false)?;
        a.tick(false)?;
        d.tick(false)?;
        b.tick(false)?;
        c.tick(false)?;
        assert_eq!(d.rooms[&g].title, "新群名");
        assert_eq!(b.rooms[&g].members.len(), 4);
        b.send(g, "离开前的消息")?;
        b.tick(false)?;
        c.tick(false)?;
        b.edit_room(g, None, &[], true)?;
        b.tick(false)?;
        a.tick(false)?;
        c.tick(false)?;
        d.tick(false)?;
        assert!(!a.rooms[&g].members.contains_key(&b.id));
        assert_eq!(c.history(g, 0)?[0].text, "离开前的消息");
        a.packet(
            b.sock.local_addr()?,
            Body::Group {
                to: b.id,
                room: old,
                id: Uuid::new_v4(),
                text: None,
            },
        )?;
        b.tick(false)?;
        assert!(!b.rooms.contains_key(&g));
        a.edit_room(g, None, &[b.id], false)?;
        a.tick(false)?;
        b.tick(false)?;
        assert!(b.rooms[&g].members.contains_key(&b.id));
        Ok(())
    }
    #[test]
    fn search_and_restore_archive() -> Result<()> {
        let (mut a, mut b) = pair()?;
        for i in 0..15 {
            a.send(b.id, &format!("收据 {i}"))?;
        }
        assert_eq!(a.search_history(b.id, "收据 0", 0)?[0].2, 14);
        let f = tempfile::NamedTempFile::new()?;
        a.export_history(f.path())?;
        a.clear(Some(b.id))?;
        assert_eq!(a.import_history(f.path())?, 15);
        assert_eq!(a.import_history(f.path())?, 0);
        assert_eq!(a.search_history(b.id, "收据", 0)?.len(), 15);
        assert_eq!(b.import_history(f.path())?, 15);
        assert_eq!(a.id, b.id);
        Ok(())
    }
    #[test]
    fn group_independent_fanout_and_receipts() -> Result<()> {
        let (mut a, mut b, mut c) = trio()?;
        let g = a.create_room("设计小组", &[b.id, c.id])?;
        a.tick(false)?;
        b.tick(false)?;
        c.tick(false)?;
        a.tick(false)?;
        assert_eq!(c.rooms[&g].members.len(), 3);
        b.send(g, "不经群主转发")?;
        b.tick(false)?;
        c.tick(false)?;
        b.tick(false)?;
        assert_eq!(c.history(g, 0)?[0].text, "不经群主转发");
        assert_eq!(b.history(g, 0)?[0].status, 0);
        b.db.execute("UPDATE room_out SET due=0", [])?;
        b.tick(false)?;
        c.tick(false)?;
        a.tick(false)?;
        b.tick(false)?;
        assert_eq!(b.history(g, 0)?[0].status, 1);
        assert_eq!(c.history(g, 0)?.len(), 1);
        assert_eq!(c.unread(g)?, 1);
        c.read(g)?;
        assert_eq!(c.unread(g)?, 0);
        assert!(c.drain_incoming_chats().eq([g]));
        assert!(c.history(b.id, 0)?.is_empty());
        Ok(())
    }
    #[test]
    fn gossip_discovers_new_peer_across_subnets() -> Result<()> {
        // A and B already know each other; C joins B's subnet and only discovers B.
        let (mut a, mut b) = pair()?;
        let mut c = local(Path::new(":memory:"));
        c.rename("新设备")?;
        c.probe(b.sock.local_addr()?)?;
        b.tick(false)?; // B sees C and replies Here with A's address
        c.tick(false)?; // C sees B's Here and auto-probes A
        a.tick(false)?; // A sees C's Hello and replies Here
        c.tick(false)?; // C sees A's Here
        assert!(a.peers.get(&c.id).is_some_and(Peer::online));
        assert!(c.peers.get(&a.id).is_some_and(Peer::online));
        a.send(c.id, "跨网段自动发现成功")?;
        a.tick(false)?;
        c.tick(false)?;
        a.tick(false)?;
        assert_eq!(c.history(a.id, 0)?[0].text, "跨网段自动发现成功");
        Ok(())
    }
    #[test]
    fn manual_probe_ip_validation_and_handshake() -> Result<()> {
        let mut a = local(Path::new(":memory:"));
        let mut b = local(Path::new(":memory:"));
        assert!(a.probe_ip("").is_err());
        assert!(a.probe_ip("not-an-ip").is_err());
        assert!(a.probe_ip("0.0.0.0").is_err());
        assert!(a.probe_ip("255.255.255.255").is_err());
        assert!(a.probe_ip("127.0.0.1:0").is_err());
        let target = b.sock.local_addr()?;
        assert_eq!(a.probe_ip(&target.to_string())?, target);
        b.tick(false)?;
        a.tick(false)?;
        assert!(a.peers.get(&b.id).is_some_and(Peer::online));
        Ok(())
    }
}
