#[path = "../../../src/files.rs"]
mod files;
#[path = "../../../src/net.rs"]
mod net;
#[path = "../../../src/storage.rs"]
mod storage;
use jni::{
    JNIEnv,
    objects::{JClass, JString},
    sys::jstring,
};
use net::{Node, PORT, Result};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    net::{Ipv4Addr, SocketAddr},
    path::{Path, PathBuf},
    sync::Mutex,
    time::Duration,
};
use uuid::Uuid;

// Android 只使用应用私有目录。没有注册表或覆盖确认窗口，遇到外部改动时保留原文件。
mod platform {
    use super::{Path, PathBuf, Result};

    pub fn config_path() -> Result<Option<PathBuf>> {
        Ok(None)
    }

    pub fn register_config(_: &Path) -> Result<()> {
        Err("Android 不支持注册 Windows 共享配置".into())
    }

    pub fn confirm_overwrite(_: &str) -> bool {
        false
    }
}

struct Mobile {
    node: Node,
    files: files::Files,
    paths: storage::Paths,
}
static APP: Mutex<Option<Mobile>> = Mutex::new(None);
fn run(arg: &str) -> Result<Value> {
    let q: Value = serde_json::from_str(arg)?;
    let mut lock = APP.lock().map_err(|_| "聊天引擎不可用")?;
    let cmd = q["cmd"].as_str().ok_or("无效操作")?;
    if cmd == "init" && lock.is_none() {
        let root = PathBuf::from(q["path"].as_str().ok_or("存储不可用")?);
        let paths = storage::Paths::load_from_dir(&root)?;
        let path = paths.chats.join("chat.sqlite3");
        let new = !path.exists();
        let mut node = Node::open(&path, (Ipv4Addr::UNSPECIFIED, PORT).into())?;
        if new {
            node.rename(
                &q["name"]
                    .as_str()
                    .unwrap_or("安卓手机")
                    .chars()
                    .take(32)
                    .collect::<String>(),
            )?;
        }
        *lock = Some(Mobile {
            node,
            files: Default::default(),
            paths,
        });
    }
    let app = lock.as_mut().ok_or("聊天引擎未启动")?;
    let n = &mut app.node;
    // Android 按未读数生成通知，每次调用时清空上一轮的桌面提醒队列。
    drop(n.drain_incoming_chats());
    let id = || -> Result<Uuid> { Ok(q["id"].as_str().ok_or("请选择会话")?.parse()?) };
    let val = |k: &str| q[k].as_str().unwrap_or("");
    match cmd {
        "init" => {}
        "export" => n.export_history(Path::new(val("path")))?,
        "import" => return Ok(json!({"count":n.import_history(Path::new(val("path")))?})),
        "poll" => {
            let _ = n.tick(true);
            let mut notes = vec![];
            for (i, name) in n
                .peers
                .iter()
                .map(|(i, p)| (i, &p.name))
                .chain(n.rooms.iter().map(|(i, g)| (i, &g.title)))
            {
                let count = n.unread(*i)?;
                if count > 0 {
                    let (mid, text) = n.latest_incoming(*i)?;
                    notes.push(json!({"id":i,"mid":mid,"name":name,"count":count,"text":files::Card::parse(&text).map(|c|format!("[文件] {}",c.name)).unwrap_or(text)}));
                }
            }
            return Ok(json!({"notes":notes}));
        }
        "editRoom" => {
            let ids: Vec<Uuid> = serde_json::from_value(q["ids"].clone())?;
            let rid = id()?;
            let leave = q["leave"].as_bool() == Some(true);
            n.edit_room(rid, q["name"].as_str(), &ids, leave)?;
            if leave {
                app.files.revoke(Some(rid));
            }
        }
        "search" => {
            let rows = n.search_history(
                id()?,
                val("query"),
                q["offset"].as_u64().unwrap_or(0) as usize,
            )?;
            return Ok(
                json!({"results":rows.into_iter().map(|(t,s,i)|json!([files::Card::parse(&t).map(|c|c.name).unwrap_or(t),s,i/10])).collect::<Vec<_>>()}),
            );
        }
        "refresh" => n.refresh()?,
        "probe" => {
            let addr = n.probe_ip(val("addr"))?;
            return Ok(json!({"addr": addr.to_string()}));
        }
        "rename" => n.rename(val("name"))?,
        "send" => n.send(id()?, val("text"))?,
        "retry" => n.retry(id()?, val("mid").parse()?, val("text").into())?,
        "group" => {
            let ids: Vec<Uuid> = serde_json::from_value(q["ids"].clone())?;
            return Ok(json!({"id":n.create_room(val("name"),&ids)?}));
        }
        "clear" => {
            let scope = if q["id"].is_null() { None } else { Some(id()?) };
            n.clear(scope)?;
            app.files.revoke(scope);
        }
        "store" => {
            let dir = Path::new(val("dir"));
            std::fs::create_dir_all(dir)?;
            app.paths.change(n, dir, true)?;
        }
        "offer" => {
            let r = id()?;
            let card = app
                .files
                .offer_with_thumb_and_caption(r, Path::new(val("path")), val("thumb"), "")?;
            n.send(r, &card)?;
            return Ok(json!({"token":files::Card::parse(&card).unwrap().token}));
        }
        "download" => {
            let c = files::Card::parse(val("text")).ok_or("附件无效")?;
            if app.files.busy(&c) {
                return Err("文件正在接收".into());
            }
            let sender: Uuid = val("sender").parse()?;
            let peer = n.peers.get(&sender).ok_or("请先刷新在线联系人")?;
            app.files.receive(
                c,
                SocketAddr::new(peer.addr.ip(), PORT),
                PathBuf::from(val("dir")),
            );
        }
        "state" => {
            let network_warning = match n.tick(true) {
                Ok(()) => false,
                Err(e) if e.downcast_ref::<std::io::Error>().is_some() => true,
                Err(e) => return Err(e),
            };
            let mut rows = vec![];
            for (id, name, group, online) in n
                .peers
                .iter()
                .map(|(i, p)| (*i, &p.name, false, p.online()))
                .chain(n.rooms.iter().map(|(i, r)| (*i, &r.title, true, false)))
            {
                let (t, time, sort) = n.summary(id)?.unwrap_or_default();
                let last = files::Card::parse(&t)
                    .map(|c| format!("[文件] {}", c.name))
                    .unwrap_or(t);
                rows.push(json!({"id":id,"name":name,"group":group,"online":online,"last":last,"time":time,"sort":sort,"unread":n.unread(id)?}));
            }
            rows.sort_by(|a, b| {
                b["sort"]
                    .as_i64()
                    .cmp(&a["sort"].as_i64())
                    .then_with(|| a["name"].as_str().cmp(&b["name"].as_str()))
            });
            let mut messages = vec![];
            let mut older = false;
            let mut members = vec![];
            if let Ok(id) = id() {
                if n.peers.contains_key(&id) || n.rooms.contains_key(&id) {
                    let offset = q["page"].as_u64().unwrap_or(0) as usize * 10;
                    let mut ms = n.history(id, offset)?;
                    older = ms.len() > 10;
                    ms.truncate(10);
                    if offset == 0 {
                        n.read(id)?;
                    }
                    if let Some(g) = n.rooms.get(&id) {
                        members.extend(g.members.values().cloned());
                    }
                    for m in ms.into_iter().rev() {
                        let card = files::Card::parse(&m.text).map(
                            |c| json!({"thumb":c.thumb,"name":c.name,"size":c.label(),"busy":app.files.busy(&c),"token":c.token,"pct":app.files.stats(c.token).0*100/c.size.max(1)}),
                        );
                        messages.push(json!({"id":m.id,"text":m.text,"mine":m.mine,"status":m.status,"stamp":m.stamp,"author":m.author,"sender":m.sender,"file":card}));
                    }
                }
            }
            let done = app.files.take_tagged().map(|(token, res)| match res {
                Ok(p) => json!({"path":p,"token":token}),
                Err(e) => json!({"error":e}),
            });
            return Ok(
                json!({"networkWarning":network_warning,"rows":rows,"messages":messages,"memberIds":id().ok().and_then(|id|n.rooms.get(&id)).map(|g|g.members.keys().collect::<Vec<_>>()),"members":members,"older":older,"nick":n.name,"chats":app.paths.chats,"done":done}),
            );
        }
        _ => return Err("未知操作".into()),
    };
    Ok(json!({}))
}
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_linyu_Main_call(
    mut env: JNIEnv,
    _: JClass,
    arg: JString,
) -> jstring {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let arg: String = env.get_string(&arg).map(|s| s.into()).unwrap_or_default();
        run(&arg).unwrap_or_else(|e| json!({"error":e.to_string()}))
    }))
    .unwrap_or_else(|_| json!({"error":"聊天引擎异常"}));
    env.new_string(result.to_string())
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}
