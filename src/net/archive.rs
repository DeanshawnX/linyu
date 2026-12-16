use super::*;
use std::{
    fs::File,
    io::{BufRead, BufReader, BufWriter, Write},
};
#[derive(Serialize, Deserialize)]
enum Record {
    LinyuHistory1(Uuid, String),
    Contact(Uuid, String),
    Group(Room),
    Direct(Uuid, Uuid, bool, String, i64, String),
    Message(Uuid, Uuid, Uuid, String, String),
}
impl Node {
    pub fn export_history(&self, path: &Path) -> Result<()> {
        let mut w = BufWriter::new(File::create(path)?);
        let mut emit = |r: Record| -> Result<()> {
            serde_json::to_writer(&mut w, &r)?;
            w.write_all(b"\n")?;
            Ok(())
        };
        emit(Record::LinyuHistory1(self.id, self.name.clone()))?;
        for (&id, p) in &self.peers {
            emit(Record::Contact(id, p.name.clone()))?;
        }
        for g in self.rooms.values() {
            emit(Record::Group(g.clone()))?;
        }
        let mut q = self
            .db
            .prepare("SELECT peer,id,mine,text,status,stamp FROM msgs ORDER BY rowid")?;
        let mut rs = q.query([])?;
        while let Some(r) = rs.next()? {
            emit(Record::Direct(
                r.get::<_, String>(0)?.parse()?,
                r.get::<_, String>(1)?.parse()?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
            ))?;
        }
        let mut q = self
            .db
            .prepare("SELECT room,id,author,body,stamp FROM room_msgs ORDER BY rowid")?;
        let mut rs = q.query([])?;
        while let Some(r) = rs.next()? {
            emit(Record::Message(
                r.get::<_, String>(0)?.parse()?,
                r.get::<_, String>(1)?.parse()?,
                r.get::<_, String>(2)?.parse()?,
                r.get(3)?,
                r.get(4)?,
            ))?;
        }
        w.flush()?;
        Ok(())
    }
    pub fn import_history(&mut self, path: &Path) -> Result<usize> {
        let mut r = BufReader::new(File::open(path)?);
        let mut line = String::new();
        let mut next = || -> Result<Option<Record>> {
            line.clear();
            use std::io::Read;
            if (&mut r).take(131072).read_line(&mut line)? == 0 {
                return Ok(None);
            }
            if line.len() >= 131072 {
                return Err("备份记录过长".into());
            }
            Ok(Some(serde_json::from_str(&line)?))
        };
        let Some(Record::LinyuHistory1(owner, name)) = next()? else {
            return Err("不是邻语聊天记录备份".into());
        };
        if name.trim().is_empty() || name.chars().count() > 32 {
            return Err("备份昵称无效".into());
        }
        let tx = self.db.transaction()?;
        let adopt = owner != self.id;
        if adopt {
            let used:i64=tx.query_row("SELECT EXISTS(SELECT 1 FROM msgs UNION ALL SELECT 1 FROM rooms UNION ALL SELECT 1 FROM cleared UNION ALL SELECT 1 FROM room_left)",[],|r|r.get(0))?;
            if used != 0 {
                return Err("其他设备的备份只能恢复到没有聊天记录的新客户端".into());
            }
            tx.execute(
                "UPDATE me SET id=?,name=?",
                params![owner.to_string(), name],
            )?;
        }
        let mut contacts = vec![];
        let mut rooms = vec![];
        let mut count = 0;
        while let Some(rec) = next()? {
            match rec{
 Record::Contact(i,n) if i!=owner && !n.is_empty() && n.chars().count()<=32=>{if tx.execute("INSERT OR IGNORE INTO peers(id,name,addr)VALUES(?,?,'0.0.0.0:0')",params![i.to_string(),n])?>0{contacts.push((i,n));}},
 Record::Group(g) if g.members.contains_key(&owner) && !g.title.is_empty() && g.title.chars().count()<=40 && g.joined.values().chain(g.left.values()).all(|&x|x<i64::MAX as u64)=>{if tx.execute("INSERT OR IGNORE INTO rooms(id,descriptor) SELECT ?,? WHERE NOT EXISTS(SELECT 1 FROM room_left WHERE room=?)",params![g.id.to_string(),serde_json::to_string(&g)?,g.id.to_string()])?>0{rooms.push(g);}},
 Record::Direct(chat,id,mine,text,status,stamp) if text.len()<=4096 && tx.query_row("SELECT strftime('%Y',?) IS NOT NULL",[&stamp],|r|r.get::<_,bool>(0))?=>{let c=chat.to_string();let i=id.to_string();tx.execute("DELETE FROM cleared WHERE chat=? AND id=? AND author=? AND ?=0",params![c,i,c,mine])?;count+=tx.execute("INSERT OR IGNORE INTO msgs(peer,id,mine,text,status,stamp) SELECT ?,?,?,?,?,? WHERE EXISTS(SELECT 1 FROM peers WHERE id=?)",params![c,i,mine,text,if mine && status!=1{-1}else{1},stamp,c])?;},
 Record::Message(chat,id,author,text,stamp) if text.len()<=4096 && tx.query_row("SELECT strftime('%Y',?) IS NOT NULL",[&stamp],|r|r.get::<_,bool>(0))?=>{let c=chat.to_string();let i=id.to_string();let a=author.to_string();tx.execute("DELETE FROM cleared WHERE chat=? AND id=? AND author=?",params![c,i,a])?;count+=tx.execute("INSERT OR IGNORE INTO room_msgs(room,id,author,body,stamp) SELECT ?,?,?,?,? WHERE EXISTS(SELECT 1 FROM rooms WHERE id=?)",params![c,i,a,text,stamp,c])?;},_=>return Err("备份内容无效".into())}
        }
        if adopt {
            tx.execute("DELETE FROM peers WHERE id=?", [owner.to_string()])?;
        }
        tx.commit()?;
        if adopt {
            self.peers.remove(&owner);
            self.id = owner;
            self.name = name;
        }
        for (i, n) in contacts {
            self.peers.insert(
                i,
                Peer {
                    name: n,
                    addr: "0.0.0.0:0".parse()?,
                    seen: None,
                    unread: 0,
                    avatar: None,
                },
            );
        }
        for g in rooms {
            self.rooms.insert(g.id, g);
        }
        Ok(count)
    }
}
