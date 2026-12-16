use super::*;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatSearchHit {
    pub chat_id: Uuid,
    pub room: bool,
    pub count: usize,
    pub latest_text: String,
    pub latest_time: String,
    pub latest_pos: usize,
    pub latest_sort: i64,
}

pub fn format_message_preview(secret: &str, raw: &str) -> String {
    if let Some(f) = crate::files::Card::parse(raw) {
        let cap = open_text(secret, &f.caption);
        let tag = if f.is_image() {
            "[图片]"
        } else if f.is_video() {
            "[视频]"
        } else {
            "[文件]"
        };
        if !cap.trim().is_empty() {
            format!("{tag} {}", cap.trim())
        } else if f.is_image() || f.is_video() {
            tag.to_string()
        } else {
            format!("{tag} {}", f.name)
        }
    } else {
        open_text(secret, raw)
    }
}

fn match_message(secret: &str, raw: &str, needle: &str) -> Option<String> {
    if let Some(f) = crate::files::Card::parse(raw) {
        let cap = if f.caption.starts_with(SEAL_PREFIX) {
            try_open_text(secret, &f.caption).unwrap_or_default()
        } else {
            f.caption.clone()
        };
        let preview = format_message_preview(secret, raw);
        if f.name.to_lowercase().contains(needle)
            || cap.to_lowercase().contains(needle)
            || preview.to_lowercase().contains(needle)
        {
            return Some(preview);
        }
        return None;
    }
    let plain = if raw.starts_with(SEAL_PREFIX) {
        try_open_text(secret, raw)?
    } else {
        raw.to_string()
    };
    if plain.to_lowercase().contains(needle) {
        Some(plain)
    } else {
        None
    }
}

impl Node {
    pub fn latest_incoming(&self, id: Uuid) -> Result<(String, String)> {
        let room = self.rooms.contains_key(&id);
        let sql = if room {
            "SELECT id,body FROM room_msgs WHERE room=?1 AND author!=?2 ORDER BY rowid DESC LIMIT 1"
        } else {
            "SELECT id,text FROM msgs WHERE peer=?1 AND mine=0 AND ?2 IS NOT NULL ORDER BY rowid DESC LIMIT 1"
        };
        use rusqlite::OptionalExtension;
        Ok(self
            .db
            .query_row(sql, params![id.to_string(), self.id.to_string()], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .optional()?
            .unwrap_or_default())
    }
    pub fn search_history(
        &self,
        id: Uuid,
        term: &str,
        offset: usize,
    ) -> Result<Vec<(String, String, usize)>> {
        let (table, col, chat) = if self.rooms.contains_key(&id) {
            ("room_msgs", "body", "room")
        } else {
            ("msgs", "text", "peer")
        };
        let sql = format!(
            "SELECT txt,stamp,pos FROM (SELECT {col} AS txt,strftime('%Y-%m-%d %H:%M',stamp,'localtime') AS stamp,row_number() OVER(ORDER BY rowid DESC)-1 AS pos FROM {table} WHERE {chat}=?) WHERE instr(lower(txt),lower(?))>0 ORDER BY pos LIMIT 51 OFFSET ?"
        );
        let mut q = self.db.prepare(&sql)?;
        Ok(q.query_map(params![id.to_string(), term, offset], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?)
    }
    pub fn search_chat_messages(
        &self,
        id: Uuid,
        term: &str,
        secret: &str,
        limit: usize,
    ) -> Result<Vec<(String, String, usize)>> {
        let needle = term.trim().to_lowercase();
        if needle.is_empty() || limit == 0 {
            return Ok(Vec::new());
        }
        let (table, col, chat) = if self.rooms.contains_key(&id) {
            ("room_msgs", "body", "room")
        } else {
            ("msgs", "text", "peer")
        };
        let sql = format!(
            "SELECT txt,stamp,pos FROM (SELECT {col} AS txt,strftime('%Y-%m-%d %H:%M',stamp,'localtime') AS stamp,row_number() OVER(ORDER BY rowid DESC)-1 AS pos FROM {table} WHERE {chat}=?1) WHERE instr(lower(txt),lower(?2))>0 OR txt LIKE '[邻语附件/1]%' OR (?3=1 AND txt LIKE '[邻语密文/1]%') ORDER BY pos"
        );
        let check_sealed = i32::from(!secret.is_empty());
        let mut q = self.db.prepare(&sql)?;
        let mut rows = q.query(params![id.to_string(), &needle, check_sealed])?;
        let mut out = Vec::new();
        while let Some(r) = rows.next()? {
            let txt: String = r.get(0)?;
            if let Some(shown) = match_message(secret, &txt, &needle) {
                out.push((shown, r.get(1)?, r.get(2)?));
                if out.len() >= limit {
                    break;
                }
            }
        }
        Ok(out)
    }
    pub fn search_all_messages(&self, term: &str, secret: &str) -> Result<Vec<ChatSearchHit>> {
        let needle = term.trim().to_lowercase();
        if needle.is_empty() {
            return Ok(Vec::new());
        }
        let check_sealed = i32::from(!secret.is_empty());
        let mut by_chat: HashMap<Uuid, ChatSearchHit> = HashMap::new();
        for (room, table, col, chat_col) in [
            (false, "msgs", "text", "peer"),
            (true, "room_msgs", "body", "room"),
        ] {
            let sql = format!(
                "SELECT chat,txt,tm,pos,sort FROM (SELECT {chat_col} AS chat,{col} AS txt,strftime('%m-%d %H:%M',stamp,'localtime') AS tm,row_number() OVER(PARTITION BY {chat_col} ORDER BY rowid DESC)-1 AS pos,CAST(strftime('%s',stamp) AS INTEGER) AS sort,rowid FROM {table}) WHERE instr(lower(txt),lower(?1))>0 OR txt LIKE '[邻语附件/1]%' OR (?2=1 AND txt LIKE '[邻语密文/1]%') ORDER BY chat,pos"
            );
            let mut q = self.db.prepare(&sql)?;
            let mut rows = q.query(params![&needle, check_sealed])?;
            while let Some(r) = rows.next()? {
                let chat_str: String = r.get(0)?;
                let Ok(chat_id) = chat_str.parse::<Uuid>() else {
                    continue;
                };
                if room && !self.rooms.contains_key(&chat_id) {
                    continue;
                }
                if !room && !self.peers.contains_key(&chat_id) {
                    continue;
                }
                let raw: String = r.get(1)?;
                let Some(shown) = match_message(secret, &raw, &needle) else {
                    continue;
                };
                let tm: String = r.get(2)?;
                let pos: usize = r.get(3)?;
                let sort: i64 = r.get(4)?;
                by_chat
                    .entry(chat_id)
                    .and_modify(|h| {
                        h.count += 1;
                    })
                    .or_insert_with(|| ChatSearchHit {
                        chat_id,
                        room,
                        count: 1,
                        latest_text: shown,
                        latest_time: tm,
                        latest_pos: pos,
                        latest_sort: sort,
                    });
            }
        }
        let mut hits: Vec<ChatSearchHit> = by_chat.into_values().collect();
        hits.sort_by(|a, b| {
            b.latest_sort
                .cmp(&a.latest_sort)
                .then_with(|| b.count.cmp(&a.count))
        });
        Ok(hits)
    }
    pub fn snapshot(&self, path: &Path) -> Result<()> {
        self.db
            .execute("VACUUM INTO ?", [path.to_str().ok_or("目录编码不受支持")?])?;
        Ok(())
    }
    pub fn switch_db(&mut self, db: Connection) {
        self.db = db;
    }
    pub fn probe_ip(&mut self, input: &str) -> Result<SocketAddr> {
        let s = input.trim();
        if s.is_empty() {
            return Err("请输入对方 IP 地址（如 172.16.1.20）".into());
        }
        let addr: SocketAddr = if let Ok(sa) = s.parse::<SocketAddr>() {
            sa
        } else if let Ok(ip) = s.parse::<std::net::IpAddr>() {
            SocketAddr::new(ip, PORT)
        } else {
            return Err("IP 地址格式无效（如 172.16.1.20 或 172.16.1.20:42781）".into());
        };
        if !Self::is_routable_peer(addr) {
            return Err("请输入有效的目标 IP 地址和端口".into());
        }
        self.gossip_probed.remove(&addr);
        self.probe(addr)?;
        Ok(addr)
    }
    pub fn refresh(&mut self) -> Result<()> {
        self.last = Some(Instant::now());
        let mut targets = std::collections::HashSet::from([Ipv4Addr::BROADCAST]);
        if let Ok(ifs) = if_addrs::get_if_addrs() {
            for i in ifs {
                if let if_addrs::IfAddr::V4(a) = i.addr {
                    if !a.ip.is_loopback() {
                        if let Some(b) = a.broadcast {
                            targets.insert(b);
                        }
                    }
                }
            }
        }
        let mut success = false;
        let mut error = None;
        for b in targets {
            match self.probe((b, PORT).into()) {
                Ok(()) => success = true,
                Err(e) => error = Some(e),
            }
        }
        for p in self.peers.values() {
            let _ = self.probe(p.addr);
        }
        if !success {
            if let Some(e) = error {
                return Err(e);
            }
        }
        Ok(())
    }
    pub fn mark_unread(&mut self, id: Uuid) -> Result<()> {
        if self.rooms.contains_key(&id) {
            self.db.execute(
                "UPDATE rooms SET unread=CASE WHEN unread>0 THEN unread ELSE 1 END WHERE id=?",
                [id.to_string()],
            )?;
        } else if let Some(p) = self.peers.get_mut(&id) {
            if p.unread == 0 {
                p.unread = 1;
            }
            self.db.execute(
                "UPDATE peers SET unread=CASE WHEN unread>0 THEN unread ELSE 1 END WHERE id=?",
                [id.to_string()],
            )?;
        }
        Ok(())
    }
    pub fn delete_message(&mut self, chat: Uuid, msg_id: Uuid) -> Result<()> {
        let c = chat.to_string();
        let m = msg_id.to_string();
        let tx = self.db.transaction()?;
        if self.rooms.contains_key(&chat) {
            tx.execute(
                "INSERT OR IGNORE INTO cleared SELECT room,id,author FROM room_msgs WHERE room=?1 AND id=?2",
                params![c, m],
            )?;
            tx.execute("DELETE FROM room_msgs WHERE room=?1 AND id=?2", params![c, m])?;
            tx.execute("DELETE FROM room_out WHERE room=?1 AND id=?2", params![c, m])?;
        } else {
            tx.execute(
                "INSERT OR IGNORE INTO cleared SELECT peer,id,peer FROM msgs WHERE peer=?1 AND id=?2 AND mine=0",
                params![c, m],
            )?;
            tx.execute("DELETE FROM msgs WHERE peer=?1 AND id=?2", params![c, m])?;
        }
        tx.commit()?;
        self.pending.remove(&msg_id);
        Ok(())
    }
    pub fn clear(&mut self, scope: Option<Uuid>) -> Result<()> {
        let id = scope.map(|v| v.to_string());
        let tx = self.db.transaction()?;
        tx.execute("INSERT OR IGNORE INTO cleared SELECT peer,id,peer FROM msgs WHERE mine=0 AND (?1 IS NULL OR peer=?1)",[&id])?;
        tx.execute("INSERT OR IGNORE INTO cleared SELECT room,id,author FROM room_msgs WHERE ?1 IS NULL OR room=?1",[&id])?;
        for sql in [
            "DELETE FROM msgs WHERE ?1 IS NULL OR peer=?1",
            "DELETE FROM room_msgs WHERE ?1 IS NULL OR room=?1",
            "DELETE FROM room_out WHERE body IS NOT NULL AND (?1 IS NULL OR room=?1)",
            "UPDATE rooms SET unread=0 WHERE ?1 IS NULL OR id=?1",
            "UPDATE peers SET unread=0 WHERE ?1 IS NULL OR id=?1",
        ] {
            tx.execute(sql, [&id])?;
        }
        tx.commit()?;
        self.pending
            .retain(|_, (peer, ..)| scope.is_some_and(|v| *peer != v));
        for (id, p) in &mut self.peers {
            if scope.is_none_or(|v| v == *id) {
                p.unread = 0;
            }
        }
        Ok(())
    }
    pub(super) fn init_clear(db: &Connection) -> Result<()> {
        db.execute_batch("CREATE TABLE IF NOT EXISTS cleared(chat TEXT,id TEXT,author TEXT,PRIMARY KEY(chat,id,author));CREATE TRIGGER IF NOT EXISTS skip_cleared_dm BEFORE INSERT ON msgs WHEN NEW.mine=0 AND EXISTS(SELECT 1 FROM cleared WHERE chat=NEW.peer AND id=NEW.id AND author=NEW.peer) BEGIN SELECT RAISE(IGNORE);END;CREATE TRIGGER IF NOT EXISTS skip_cleared_group BEFORE INSERT ON room_msgs WHEN EXISTS(SELECT 1 FROM cleared WHERE chat=NEW.room AND id=NEW.id AND author=NEW.author) BEGIN SELECT RAISE(IGNORE);END;")?;
        Ok(())
    }
}

const SEAL_PREFIX: &str = "[邻语密文/1]";

fn keystream_state(secret: &str, nonce: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in secret.as_bytes().iter().chain(b":linyu:").chain(nonce) {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

pub fn xor_stream(secret: &str, nonce: &[u8], offset: u64, data: &mut [u8]) {
    if secret.is_empty() {
        return;
    }
    const GAMMA: u64 = 0x9e3779b97f4a7c15;
    let mut state = keystream_state(secret, nonce).wrapping_add(offset.wrapping_mul(GAMMA));
    for b in data.iter_mut() {
        let mut z = state;
        state = state.wrapping_add(GAMMA);
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        *b ^= (z ^ (z >> 31)) as u8;
    }
}

fn tag64(secret: &str, nonce: &[u8], plain: &[u8]) -> u64 {
    let mut h = keystream_state(secret, nonce);
    for &b in plain {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h ^ (plain.len() as u64).wrapping_mul(0x9e3779b97f4a7c15)
}

pub fn seal_text(secret: &str, plain: &str) -> String {
    if secret.is_empty() || plain.starts_with("[邻语附件/1]") {
        return plain.to_string();
    }
    let nonce = Uuid::new_v4();
    let tag = tag64(secret, nonce.as_bytes(), plain.as_bytes());
    let mut buf = Vec::with_capacity(16 + 8 + plain.len());
    buf.extend_from_slice(nonce.as_bytes());
    buf.extend_from_slice(&tag.to_be_bytes());
    let mut body = plain.as_bytes().to_vec();
    xor_stream(secret, nonce.as_bytes(), 0, &mut body);
    buf.extend_from_slice(&body);
    let mut out = String::with_capacity(SEAL_PREFIX.len() + buf.len() * 2);
    out.push_str(SEAL_PREFIX);
    for b in buf {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn try_open_text(secret: &str, text: &str) -> Option<String> {
    let hex = text.strip_prefix(SEAL_PREFIX)?;
    if secret.is_empty() || hex.len() < 48 || hex.len() % 2 != 0 {
        return None;
    }
    let mut raw = Vec::with_capacity(hex.len() / 2);
    for i in (0..hex.len()).step_by(2) {
        raw.push(u8::from_str_radix(&hex[i..i + 2], 16).ok()?);
    }
    let nonce = &raw[..16];
    let want = u64::from_be_bytes(raw[16..24].try_into().unwrap());
    let mut body = raw[24..].to_vec();
    xor_stream(secret, nonce, 0, &mut body);
    if tag64(secret, nonce, &body) != want {
        return None;
    }
    String::from_utf8(body).ok()
}

pub fn open_text(secret: &str, text: &str) -> String {
    let Some(hex) = text.strip_prefix(SEAL_PREFIX) else {
        return text.to_string();
    };
    if secret.is_empty() {
        return "🔒 加密消息（请在设置中输入共享加密口令）".into();
    }
    if hex.len() < 48 || hex.len() % 2 != 0 {
        return "🔒 加密消息格式异常".into();
    }
    let mut raw = Vec::with_capacity(hex.len() / 2);
    for i in (0..hex.len()).step_by(2) {
        let Ok(v) = u8::from_str_radix(&hex[i..i + 2], 16) else {
            return "🔒 加密消息格式异常".into();
        };
        raw.push(v);
    }
    let nonce = &raw[..16];
    let want = u64::from_be_bytes(raw[16..24].try_into().unwrap());
    let mut body = raw[24..].to_vec();
    xor_stream(secret, nonce, 0, &mut body);
    if tag64(secret, nonce, &body) != want {
        return "🔒 加密消息（口令不匹配）".into();
    }
    String::from_utf8(body).unwrap_or_else(|_| "🔒 加密消息解码失败".into())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clear_scope_and_ignore_duplicates() -> Result<()> {
        let (mut a, mut b, mut c) = super::super::tests::trio()?;
        let room = a.create_room("测试群", &[b.id, c.id])?;
        a.send(room, "群聊保留")?;
        a.send(b.id, "待清空")?;
        a.tick(false)?;
        b.tick(false)?;
        c.tick(false)?;
        a.tick(false)?;
        let m = a.history(b.id, 0)?.remove(0);
        b.clear(Some(a.id))?;
        a.retry(b.id, m.id, m.text)?;
        a.tick(false)?;
        b.tick(false)?;
        assert!(b.history(a.id, 0)?.is_empty());
        assert_eq!(b.unread(a.id)?, 0);
        assert_eq!(b.history(room, 0)?.len(), 1);
        b.clear(None)?;
        assert!(b.history(room, 0)?.is_empty());
        assert!(b.rooms.contains_key(&room));
        assert!(b.peers.contains_key(&a.id));
        Ok(())
    }

    #[test]
    fn search_all_messages_groups_by_chat_and_handles_secret() -> Result<()> {
        let (mut a, mut b, c) = super::super::tests::trio()?;
        let room = a.create_room("项目群", &[b.id, c.id])?;
        a.send(b.id, "第一条报销单")?;
        for i in 0..11 {
            a.send(b.id, &format!("普通消息 {i}"))?;
        }
        a.send(room, "群里报销单 A")?;
        a.send(room, "群里报销单 B")?;
        let sealed = seal_text("口令123", "加密报销单");
        a.send(b.id, &sealed)?;

        // 无口令：仅匹配明文（b 有 1 条且 pos=12；room 有 2 条）
        let hits = a.search_all_messages("报销单", "")?;
        assert_eq!(hits.len(), 2);
        let dm = hits.iter().find(|h| h.chat_id == b.id).unwrap();
        assert!(!dm.room);
        assert_eq!(dm.count, 1);
        assert_eq!(dm.latest_text, "第一条报销单");
        assert_eq!(dm.latest_pos, 12);
        let grp = hits.iter().find(|h| h.chat_id == room).unwrap();
        assert!(grp.room);
        assert_eq!(grp.count, 2);
        assert_eq!(grp.latest_text, "群里报销单 B");
        assert_eq!(grp.latest_pos, 0);

        // 带正确口令：密文也被命中（b 变为 2 条，最新一条 pos=0）
        let hits_secret = a.search_all_messages("报销单", "口令123")?;
        let dm_secret = hits_secret.iter().find(|h| h.chat_id == b.id).unwrap();
        assert_eq!(dm_secret.count, 2);
        assert_eq!(dm_secret.latest_text, "加密报销单");
        assert_eq!(dm_secret.latest_pos, 0);

        // 无口令搜 "加密" 不应误匹配密文占位提示
        assert!(a.search_all_messages("加密", "")?.is_empty());

        let _ = b.tick(false);
        Ok(())
    }
}
