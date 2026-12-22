use super::*;
use std::collections::BTreeMap;
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Room {
    pub id: Uuid,
    pub title: String,
    #[serde(default)]
    pub title_rev: (u64, Uuid),
    #[serde(default)]
    pub joined: BTreeMap<Uuid, u64>,
    #[serde(default)]
    pub left: BTreeMap<Uuid, u64>,
    pub members: BTreeMap<Uuid, String>,
}
const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS rooms(id TEXT PRIMARY KEY,descriptor TEXT NOT NULL, unread INTEGER NOT NULL DEFAULT 0);CREATE TABLE IF NOT EXISTS room_msgs(room TEXT,id TEXT,author TEXT,body TEXT,stamp TEXT DEFAULT CURRENT_TIMESTAMP, PRIMARY KEY(room,id,author));CREATE TABLE IF NOT EXISTS room_out(room TEXT,id TEXT,recipient TEXT,body TEXT,attempts INTEGER DEFAULT 0,due INTEGER DEFAULT 0,PRIMARY KEY(room,id,recipient));";
impl Node {
    pub(super) fn init_rooms(db: &Connection) -> Result<HashMap<Uuid, Room>> {
        db.execute_batch(SCHEMA)?;
        db.execute_batch("CREATE TABLE IF NOT EXISTS room_control(room TEXT,id TEXT,recipient TEXT,descriptor TEXT,due INTEGER DEFAULT 0, PRIMARY KEY(room,id,recipient));CREATE TABLE IF NOT EXISTS room_left(room TEXT PRIMARY KEY,rev INTEGER NOT NULL);")?;
        let mut q = db.prepare("SELECT descriptor FROM rooms")?;
        let mut map = HashMap::new();
        for s in q.query_map([], |r| r.get::<_, String>(0))? {
            let g: Room = serde_json::from_str(&s?)?;
            map.insert(g.id, g);
        }
        Ok(map)
    }
    pub fn create_room(&mut self, title: &str, ids: &[Uuid]) -> Result<Uuid> {
        let mut members = BTreeMap::from([(self.id, self.name.clone())]);
        for id in ids {
            let p = self.peers.get(id).ok_or("找不到该联系人")?;
            members.insert(*id, p.name.clone());
        }
        if !(3..=24).contains(&members.len()) {
            return Err("请选择 2–23 位联系人".into());
        }
        let title = if title.trim().is_empty() {
            members
                .values()
                .take(3)
                .cloned()
                .collect::<Vec<_>>()
                .join("、")
                .chars()
                .take(40)
                .collect()
        } else {
            title.trim().to_owned()
        };
        if title.chars().count() > 40 {
            return Err("群名最多 40 个字".into());
        }
        let g = Room {
            id: Uuid::new_v4(),
            title,
            members,
            title_rev: Default::default(),
            joined: Default::default(),
            left: Default::default(),
        };
        let tx = self.db.transaction()?;
        tx.execute(
            "INSERT INTO rooms(id,descriptor) VALUES(?,?)",
            params![g.id.to_string(), serde_json::to_string(&g)?],
        )?;
        Self::enqueue_room(&tx, &g, self.id, g.id, None)?;
        tx.commit()?;
        let id = g.id;
        self.rooms.insert(id, g);
        Ok(id)
    }
    pub fn edit_room(
        &mut self,
        rid: Uuid,
        title: Option<&str>,
        add: &[Uuid],
        leave: bool,
    ) -> Result<()> {
        let mut g = self.rooms.get(&rid).ok_or("群聊不存在")?.clone();
        if let Some(t) = title {
            let t = t.trim();
            if t.is_empty() || t.chars().count() > 40 {
                return Err("群名限 1–40 个字".into());
            }
            g.title = t.into();
            g.title_rev = (g.title_rev.0.checked_add(1).ok_or("版本无效")?, self.id);
        }
        for &i in add {
            if !g.members.contains_key(&i) {
                let p = self.peers.get(&i).ok_or("找不到联系人")?;
                g.members.insert(i, p.name.clone());
                g.joined.insert(i, g.left.get(&i).copied().unwrap_or(0) + 1);
            }
        }
        if g.members.len() > 24 {
            return Err("群聊最多 24 人".into());
        }
        if leave {
            g.members.remove(&self.id);
            g.left
                .insert(self.id, g.joined.get(&self.id).copied().unwrap_or(0) + 1);
        }
        let key = rid.to_string();
        let desc = serde_json::to_string(&g)?;
        let mid = Uuid::new_v4().to_string();
        let tx = self.db.transaction()?;
        for peer in g.members.keys().filter(|i| **i != self.id) {
            tx.execute(
                "INSERT INTO room_control(room,id,recipient,descriptor) VALUES(?,?,?,?)",
                params![key, mid, peer.to_string(), desc],
            )?;
        }
        if leave {
            tx.execute(
                "INSERT OR REPLACE INTO room_left VALUES(?,?)",
                params![key, g.left[&self.id]],
            )?;
            for sql in [
                "DELETE FROM rooms WHERE id=?",
                "DELETE FROM room_out WHERE room=?",
                "DELETE FROM room_msgs WHERE room=?",
            ] {
                tx.execute(sql, [&key])?;
            }
        } else {
            tx.execute(
                "UPDATE rooms SET descriptor=? WHERE id=?",
                params![desc, key],
            )?;
        }
        tx.commit()?;
        if leave {
            self.rooms.remove(&rid);
        } else {
            self.rooms.insert(rid, g);
        }
        Ok(())
    }
    fn enqueue_room(
        db: &Connection,
        g: &Room,
        me: Uuid,
        id: Uuid,
        text: Option<&str>,
    ) -> Result<()> {
        for &to in g.members.keys().filter(|x| **x != me) {
            db.execute(
                "INSERT INTO room_out(room,id,recipient,body) VALUES(?,?,?,?)",
                params![g.id.to_string(), id.to_string(), to.to_string(), text],
            )?;
        }
        Ok(())
    }
    pub(super) fn group_send(&mut self, room: Uuid, text: &str) -> Result<()> {
        let id = Uuid::new_v4();
        let tx = self.db.transaction()?;
        tx.execute(
            "INSERT INTO room_msgs(room,id,author,body)VALUES(?,?,?,?)",
            params![room.to_string(), id.to_string(), self.id.to_string(), text],
        )?;
        Self::enqueue_room(&tx, &self.rooms[&room], self.id, id, Some(text))?;
        tx.commit()?;
        Ok(())
    }
    pub(super) fn receive_room(
        &mut self,
        addr: SocketAddr,
        from: Uuid,
        to: Uuid,
        mut g: Room,
        id: Uuid,
        text: Option<String>,
    ) -> Result<()> {
        if to != self.id
            || (!g.members.contains_key(&from) && !(text.is_none() && g.left.contains_key(&from)))
            || !g.members.contains_key(&to)
            || g.members.len() > 24
            || g.joined
                .values()
                .chain(g.left.values())
                .any(|&v| v >= i64::MAX as u64)
            || g.title_rev.0 >= i64::MAX as u64
            || g.title.trim().is_empty()
            || g.title.chars().count() > 40
            || g.members
                .values()
                .any(|s| s.is_empty() || s.chars().count() > 32)
            || text
                .as_ref()
                .is_some_and(|s| s.trim().is_empty() || s.len() > 4096)
            || self.peers.contains_key(&g.id)
            || g.id == self.id
        {
            return Ok(());
        }
        let gid = g.id.to_string();
        let removed: u64 = self.db.query_row(
            "SELECT coalesce((SELECT rev FROM room_left WHERE room=?),0)",
            [&gid],
            |r| r.get(0),
        )?;
        if removed > 0 && g.joined.get(&to).copied().unwrap_or(0) <= removed {
            return self.packet(
                addr,
                Body::GroupAck {
                    to: from,
                    room: g.id,
                    id,
                },
            );
        }
        if let Some(old) = self.rooms.get(&g.id) {
            if !old.members.contains_key(&from)
                && old.left.contains_key(&from)
                && old.left.get(&from) >= g.joined.get(&from)
                && text.is_some()
            {
                return self.packet(
                    addr,
                    Body::GroupAck {
                        to: from,
                        room: g.id,
                        id,
                    },
                );
            }
            if old.title_rev >= g.title_rev {
                g.title_rev = old.title_rev;
                g.title = old.title.clone();
            }
            for (&i, &r) in &old.left {
                let v = g.left.entry(i).or_default();
                *v = (*v).max(r);
            }
            for (&i, n) in &old.members {
                if old.joined.get(&i) >= g.joined.get(&i) || !g.members.contains_key(&i) {
                    g.members.insert(i, n.clone());
                }
            }
            for (&i, &r) in &old.joined {
                let v = g.joined.entry(i).or_default();
                *v = (*v).max(r);
            }
            g.members.retain(|i, _| {
                g.left
                    .get(i)
                    .is_none_or(|v| g.joined.get(i).copied().unwrap_or(0) > *v)
            });
        }
        let tx = self.db.transaction()?;
        tx.execute(
            "INSERT INTO rooms(id,descriptor) VALUES(?,?) ON CONFLICT(id) DO UPDATE SET descriptor=excluded.descriptor",
            params![gid, serde_json::to_string(&g)?],
        )?;
        for i in g.left.keys().filter(|i| !g.members.contains_key(i)) {
            for table in ["room_out", "room_control"] {
                tx.execute(
                    &format!("DELETE FROM {table} WHERE room=? AND recipient=?"),
                    params![gid, i.to_string()],
                )?;
            }
        }
        let mut received = false;
        if let Some(t) = text {
            if tx.execute(
                "INSERT OR IGNORE INTO room_msgs(room,id,author,body)VALUES(?,?,?,?)",
                params![gid, id.to_string(), from.to_string(), t],
            )? > 0
            {
                tx.execute("UPDATE rooms SET unread=unread+1 WHERE id=?", [&gid])?;
                received = true;
            }
        }
        tx.commit()?;
        let room = g.id;
        if received {
            self.incoming_chats.push(room);
        }
        self.rooms.insert(room, g);
        self.packet(addr, Body::GroupAck { to: from, room, id })
    }
    pub(super) fn pump_rooms(&self) -> Result<()> {
        let mut ctr=self.db.prepare("SELECT room,id,recipient,descriptor FROM room_control WHERE due<=unixepoch() ORDER BY due,rowid LIMIT 32")?;
        for row in ctr.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ))
        })? {
            let (room, id, to, desc) = row?;
            self.db.execute(
                "UPDATE room_control SET due=unixepoch()+4 WHERE room=? AND id=? AND recipient=?",
                params![room, id, to],
            )?;
            let recipient = to.parse()?;
            if let Some(p) = self.peers.get(&recipient) {
                self.packet(
                    p.addr,
                    Body::Group {
                        to: recipient,
                        room: serde_json::from_str(&desc)?,
                        id: id.parse()?,
                        text: None,
                    },
                )?;
            }
        }
        let mut q=self.db.prepare("SELECT room,id,recipient,body FROM room_out WHERE due<=unixepoch() ORDER BY due,rowid LIMIT 32")?;
        let rows = q
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, Option<String>>(3)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        for (room, id, to, text) in rows {
            let recipient = to.parse::<Uuid>()?;
            self.db.execute("UPDATE room_out SET due=unixepoch()+CASE WHEN attempts<3 THEN 2 ELSE 30 END,attempts=attempts+1 WHERE room=? AND id=? AND recipient=?",params![room,id,to])?;
            if let Some(p) = self.peers.get(&recipient) {
                self.packet(
                    p.addr,
                    Body::Group {
                        to: recipient,
                        room: self.rooms[&room.parse::<Uuid>()?].clone(),
                        id: id.parse()?,
                        text,
                    },
                )?;
            }
        }
        Ok(())
    }
    pub(super) fn room_history(&self, id: Uuid, offset: usize) -> Result<Vec<Msg>> {
        let mut q=self.db.prepare("SELECT id,body,author,strftime('%m-%d %H:%M',stamp,'localtime'),(SELECT count(*) FROM room_out o WHERE o.room=m.room AND o.id=m.id) FROM room_msgs m WHERE room=? ORDER BY rowid DESC LIMIT 11 OFFSET ?")?;
        let mut rows = q.query(params![id.to_string(), offset])?;
        let mut out = vec![];
        while let Some(r) = rows.next()? {
            let author: Uuid = r.get::<_, String>(2)?.parse()?;
            let pending: i64 = r.get(4)?;
            out.push(Msg {
                sender: author,
                id: r.get::<_, String>(0)?.parse()?,
                text: r.get(1)?,
                mine: author == self.id,
                status: if pending == 0 { 1 } else { 0 },
                stamp: r.get(3)?,
                author: Some(
                    self.rooms[&id]
                        .members
                        .get(&author)
                        .cloned()
                        .or_else(|| self.peers.get(&author).map(|p| p.name.clone()))
                        .unwrap_or_else(|| "已退群成员".into()),
                ),
            });
        }
        Ok(out)
    }
    pub fn unread(&self, id: Uuid) -> Result<i64> {
        if let Some(p) = self.peers.get(&id) {
            Ok(p.unread)
        } else {
            Ok(self.db.query_row(
                "SELECT unread FROM rooms WHERE id=?",
                [id.to_string()],
                |r| r.get(0),
            )?)
        }
    }
    pub fn summary(&self, id: Uuid) -> Result<Option<(String, String, i64)>> {
        use rusqlite::OptionalExtension;
        let sql = if self.rooms.contains_key(&id) {
            "SELECT body,strftime('%H:%M',stamp,'localtime'),unixepoch(stamp) FROM room_msgs WHERE room=? ORDER BY rowid DESC LIMIT 1"
        } else {
            "SELECT text,strftime('%H:%M',stamp,'localtime'),unixepoch(stamp) FROM msgs WHERE peer=? ORDER BY rowid DESC LIMIT 1"
        };
        Ok(self
            .db
            .query_row(sql, [id.to_string()], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })
            .optional()?)
    }
}
