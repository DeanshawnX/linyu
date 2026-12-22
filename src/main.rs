#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod files;
mod glass;
#[cfg(windows)]
mod instance;
mod ipc;
mod net;
mod platform;
mod storage;
#[cfg(windows)]
mod tray;
use cpui::{App, Appearance, Color, Options, Theme, Ui};
use glass::Panel;
use net::{Node, PORT, Result};
use std::{
    collections::HashMap,
    net::Ipv4Addr,
    path::PathBuf,
    time::{Duration, Instant},
};
use uuid::Uuid;
fn c(x: u32) -> Color {
    Color::hex(x)
}
struct Chat {
    node: Node,
    sel: Option<Uuid>,
    drafts: HashMap<Uuid, String>,
    pending_files: HashMap<Uuid, Vec<PathBuf>>,
    pending_thumbs: HashMap<PathBuf, Option<cpui::Bitmap>>,
    prefs: storage::Paths,
    startup_command: Option<String>,
    current_command: String,
    root: PathBuf,
    files: files::Files,
    attachment_for: Option<Uuid>,
    leave_target: Option<Uuid>,
    clear_request: Option<Option<Uuid>>,
    refresh_at: Option<Instant>,
    nick: String,
    panel: Panel,
    contacts: bool,
    search: String,
    search_msg_query: String,
    search_msg_secret: String,
    search_msg_at: Option<Instant>,
    search_msg_hits: Vec<net::manage::ChatSearchHit>,
    group_name: String,
    picked: std::collections::BTreeSet<Uuid>,
    water: cpui::Bitmap,
    water_dark: cpui::Bitmap,
    emoji_open: bool,
    reply_to: Option<(String, String)>,
    forward_text: Option<String>,
    history_query: String,
    history_hits: Vec<(String, String, usize)>,
    secret_draft: String,
    probe_ip: String,
    previews: HashMap<Uuid, Option<cpui::Bitmap>>,
    my_avatar: Option<cpui::Bitmap>,
    peer_avatars: HashMap<Uuid, (Option<Uuid>, cpui::Bitmap)>,
    avatar_fetching: std::collections::HashSet<Uuid>,
    avatar_tx: std::sync::mpsc::Sender<(Uuid, Uuid, Vec<u8>)>,
    avatar_rx: std::sync::mpsc::Receiver<(Uuid, Uuid, Vec<u8>)>,
    auto_fetched: std::collections::HashSet<Uuid>,
    detached_window: bool,
    ipc_server: Option<ipc::Server>,
    delete_chat_target: Option<Uuid>,
    open_delete_dialog: bool,
    clear_files_request: bool,
    save_as_target: Option<(files::Card, Option<PathBuf>, Option<std::net::SocketAddr>)>,
    theme_applied: Option<bool>,

    notice: String,
    notice_seen: String,
    notice_at: Option<Instant>,
    page: usize,
    started: bool,
    #[cfg(windows)]
    tray: Option<tray::Tray>,
}
impl Chat {
    fn new(node: Node) -> Self {
        let (avatar_tx, avatar_rx) = std::sync::mpsc::channel();
        Self {
            nick: node.name.clone(),
            node,
            sel: None,
            drafts: HashMap::new(),
            pending_files: HashMap::new(),
            pending_thumbs: HashMap::new(),
            prefs: storage::Paths::defaults(std::path::Path::new(".")),
            startup_command: None,
            current_command: String::new(),
            root: PathBuf::from("."),
            files: Default::default(),
            attachment_for: None,
            leave_target: None,
            clear_request: None,
            refresh_at: None,
            panel: Panel::Chat,
            contacts: false,
            search: String::new(),
            search_msg_query: String::new(),
            search_msg_secret: String::new(),
            search_msg_at: None,
            search_msg_hits: Vec::new(),
            group_name: String::new(),
            picked: Default::default(),
            water: cpui::Bitmap::from_rgba(600, 360, &include_bytes!("../assets/water.rgba")[..])
                .unwrap(),
            water_dark: cpui::Bitmap::from_rgba(
                600,
                360,
                &include_bytes!("../assets/water_dark.rgba")[..],
            )
            .unwrap(),
            emoji_open: false,
            reply_to: None,
            forward_text: None,
            history_query: String::new(),
            history_hits: Vec::new(),
            secret_draft: String::new(),
            probe_ip: String::new(),
            previews: HashMap::new(),
            my_avatar: None,
            peer_avatars: HashMap::new(),
            avatar_fetching: Default::default(),
            avatar_tx,
            avatar_rx,
            auto_fetched: Default::default(),
            detached_window: false,
            ipc_server: None,
            delete_chat_target: None,
            open_delete_dialog: false,
            clear_files_request: false,
            save_as_target: None,
            theme_applied: None,

            notice: String::new(),
            notice_seen: String::new(),
            notice_at: None,
            page: 0,
            started: false,
            #[cfg(windows)]
            tray: None,
        }
    }
    fn notify_incoming(&mut self) {
        #[cfg(windows)]
        let active = tray::is_main_window_active();
        #[cfg(windows)]
        if active {
            tray::clear_message_notification();
        }
        for id in self.node.drain_incoming_chats() {
            if self.prefs.muted.contains(&id) {
                continue;
            }
            platform::notify_incoming(
                self.prefs.sound,
                self.prefs.custom_sound.as_deref(),
                &self.root,
            );
            #[cfg(windows)]
            if !active {
                tray::notify_new_message();
            }
        }
    }
    fn poll_background(&mut self) {
        if self.detached_window {
            return;
        }
        let r = self.node.tick(true);
        self.notify_incoming();
        self.check(r);
        let mut cmds = Vec::new();
        if let Some(ref srv) = self.ipc_server {
            while let Some(cmd) = srv.try_recv() {
                cmds.push(cmd);
            }
        }
        for cmd in cmds {
            match cmd {
                ipc::IpcCmd::Send { chat, text } => {
                    let r = self.node.send(chat, &text);
                    self.check(r);
                }
                ipc::IpcCmd::Offer {
                    chat,
                    path,
                    caption,
                } => {
                    let r = self
                        .files
                        .offer_with_caption(chat, &path, &caption)
                        .and_then(|v| self.node.send(chat, &v));
                    self.check(r);
                }
                ipc::IpcCmd::Delete { chat, msg_id } => {
                    let r = self.node.delete_message(chat, msg_id);
                    self.check(r);
                }
                ipc::IpcCmd::Clear { chat } => {
                    let r = self.node.clear(Some(chat));
                    if r.is_ok() {
                        self.files.revoke(Some(chat));
                    }
                    self.check(r);
                }
                ipc::IpcCmd::Receive {
                    card,
                    sender,
                    target,
                } => {
                    if let Some(peer) = self.node.peers.get(&sender) {
                        let addr = std::net::SocketAddr::new(peer.addr.ip(), PORT);
                        if let Some(dest) = target {
                            self.files.receive_as(card, addr, dest);
                        } else {
                            self.files.receive(card, addr, self.prefs.downloads.clone());
                        }
                    }
                }
            }
        }
        self.sync_peer_avatars();
    }
    fn sync_peer_avatars(&mut self) {
        while let Ok((peer_id, tok, bytes)) = self.avatar_rx.try_recv() {
            if let Some(bmp) = cpui::Bitmap::from_rgba(96, 96, bytes.clone()) {
                if self.root != PathBuf::from(".") {
                    let dir = self.root.join("avatars");
                    if std::fs::create_dir_all(&dir).is_ok() {
                        let _ = std::fs::write(dir.join(format!("{peer_id}.rgba")), &bytes);
                    }
                }
                self.peer_avatars.insert(peer_id, (Some(tok), bmp));
            }
        }
        let secret = self.prefs.secret.clone();
        let peers: Vec<(Uuid, std::net::SocketAddr, Option<Uuid>, bool)> = self
            .node
            .peers
            .iter()
            .map(|(&id, p)| (id, p.addr, p.avatar, p.online()))
            .collect();
        for (peer_id, addr, tok_opt, online) in peers {
            if !online {
                continue;
            }
            let Some(tok) = tok_opt else {
                self.peer_avatars.remove(&peer_id);
                continue;
            };
            let already_has = self
                .peer_avatars
                .get(&peer_id)
                .is_some_and(|(cached_tok, _)| *cached_tok == Some(tok));
            if already_has || !self.avatar_fetching.insert(tok) {
                continue;
            }
            let tx = self.avatar_tx.clone();
            let secret = secret.clone();
            let target = std::net::SocketAddr::new(addr.ip(), PORT);
            std::thread::spawn(move || {
                if let Ok(bytes) = files::fetch_avatar(target, tok, &secret) {
                    let _ = tx.send((peer_id, tok, bytes));
                }
            });
        }
    }

    fn load_cached_peer_avatars(&mut self, root: &std::path::Path) {
        let dir = root.join("avatars");
        let Ok(entries) = std::fs::read_dir(&dir) else {
            return;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().and_then(|e| e.to_str()) == Some("rgba")
                && let Some(stem) = p.file_stem().and_then(|s| s.to_str())
                && let Ok(peer_id) = stem.parse::<Uuid>()
                && let Some(bmp) = platform::load_saved_avatar(&p)
            {
                self.peer_avatars.insert(peer_id, (None, bmp));
            }
        }
    }

    fn save_prefs(&mut self) -> bool {
        if self.root != PathBuf::from(".") && let Err(e) = self.prefs.save() {
            self.prefs.undo_changes();
            self.prefs.autostart = self.startup_command.is_some();
            self.notice = e.to_string();
            return false;
        }
        true
    }

    fn change_autostart(&mut self, enabled: bool) -> Result<()> {
        if self.root == std::path::Path::new(".") {
            self.prefs.autostart = enabled;
            return Ok(());
        }
        let old = platform::autostart_command()?;
        let next = enabled.then(|| self.current_command.clone());
        if old != self.startup_command {
            self.prefs.autostart = old.is_some();
            self.startup_command = old;
            return Err("自启程序已被其他副本更改，请核对后重试".into());
        }
        if let (Some(previous), Some(new)) = (&old, &next)
            && !previous.eq_ignore_ascii_case(new)
            && !platform::confirm_overwrite(&format!(
                "将覆盖此 Windows 用户的邻语自启设置。\n\n原程序\n{previous}\n\n新程序\n{new}\n\n是否更换自启程序？"
            ))
        {
            return Ok(());
        }
        if self.prefs.autostart == enabled {
            platform::set_autostart(old.as_deref(), next.as_deref())?;
        } else {
            let mut written = false;
            let change = self.prefs.update(|prefs| {
                platform::set_autostart(old.as_deref(), next.as_deref())?;
                written = true;
                prefs.autostart = enabled;
                Ok(())
            });
            if let Err(e) = change {
                if written && let Err(rollback) = platform::set_autostart(next.as_deref(), old.as_deref()) {
                    self.startup_command = platform::autostart_command()?;
                    self.prefs.autostart = self.startup_command.is_some();
                    return Err(format!("{e}，恢复自启设置失败：{rollback}").into());
                }
                return Err(e);
            }
        }
        self.startup_command = next;
        Ok(())
    }
    fn check(&mut self, r: Result<()>) {
        if let Err(e) = r {
            self.notice = e.to_string();
        }
    }
}
impl App for Chat {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if !self.started {
            self.started = true;
            #[cfg(windows)]
            if !self.detached_window {
                let hwnd = instance::mark();
                self.tray = tray::start(hwnd);
            }
            let wake = ui.waker();
            std::thread::spawn(move || {
                loop {
                    std::thread::sleep(Duration::from_millis(300));
                    wake.wake();
                }
            });
        }
        self.poll_background();
        self.layout(ui);
    }

    fn on_wake(&mut self) {
        self.poll_background();
    }

    fn close_requested(&mut self, _window: cpui::Window) -> bool {
        #[cfg(windows)]
        if !self.detached_window && self.tray.is_some() && !tray::is_quit_requested() {
            tray::hide_main_window();
            return false;
        }
        true
    }
}
fn parse_detached_chat() -> Option<Uuid> {
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == "--chat" {
            return args.next().and_then(|s| s.parse().ok());
        }
    }
    None
}
fn run() -> Result<()> {
    let detached = parse_detached_chat();
    #[cfg(windows)]
    let _instance = if detached.is_none() {
        let Some(guard) = instance::enter()? else {
            return Ok(());
        };
        Some(guard)
    } else {
        None
    };
    let mut prefs = storage::Paths::shared()?;
    let dir = prefs.root().to_owned();
    let bind_addr = if detached.is_some() {
        (Ipv4Addr::LOCALHOST, 0).into()
    } else {
        (Ipv4Addr::UNSPECIFIED, PORT).into()
    };
    let node = Node::open(&prefs.chats.join("chat.sqlite3"), bind_addr)?;
    let current_command = platform::current_command()?;
    let mut startup_command = None;
    let mut autostart_err = None;
    if detached.is_none() {
        let first_run = prefs.register()?;
        match platform::autostart_command() {
            Ok(None) if first_run && prefs.autostart => {
                match platform::set_autostart(None, Some(&current_command)) {
                    Ok(()) => startup_command = Some(current_command.clone()),
                    Err(e) => autostart_err = Some(e.to_string()),
                }
            }
            Ok(command) => startup_command = command,
            Err(e) => autostart_err = Some(e.to_string()),
        }
        prefs.autostart = startup_command.is_some();
    }
    let ipc_server = if detached.is_none() {
        ipc::Server::start(&dir).ok()
    } else {
        None
    };
    let theme = glass::theme();
    let dark = glass::dark_theme();
    let initial_appearance = if prefs.dark {
        Appearance::Dark
    } else {
        Appearance::Light
    };
    let win_title = if let Some(cid) = detached {
        let name = node
            .rooms
            .get(&cid)
            .map(|g| g.title.clone())
            .or_else(|| node.peers.get(&cid).map(|p| p.name.clone()))
            .unwrap_or_else(|| "独立聊天".into());
        format!("邻语 · {name}")
    } else {
        "邻语".into()
    };
    let opts = if detached.is_some() {
        Options::new(win_title)
            .icon(glass::mark())
            .size(660, 580)
            .min_size(460, 420)
    } else {
        Options::new(win_title)
            .icon(glass::mark())
            .size(980, 660)
            .min_size(760, 500)
    };
    cpui::run(
        opts.appearance(initial_appearance).themes(theme, dark),
        {
            let mut chat = Chat::new(node);
            chat.secret_draft = prefs.secret.clone();
            chat.files.set_secret(&prefs.secret);
            chat.files.load_index(&dir);
            chat.load_cached_peer_avatars(&dir);
            if prefs.has_avatar {
                let av_path = dir.join("avatar.rgba");
                chat.my_avatar = platform::load_saved_avatar(&av_path);
                if chat.my_avatar.is_some()
                    && !chat.detached_window
                    && let Ok(tok) = chat.files.share_avatar(&av_path)
                {
                    chat.node.avatar = Some(tok);
                }
            }
            chat.detached_window = detached.is_some();
            chat.sel = detached;
            chat.ipc_server = ipc_server;
            chat.prefs = prefs;
            chat.startup_command = startup_command;
            chat.current_command = current_command;
            chat.root = dir;
            if let Some(err) = autostart_err {
                chat.notice = err;
            }
            chat
        },
    )?;
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        #[cfg(windows)]
        {
            #[link(name = "user32")]
            unsafe extern "system" {
                fn MessageBoxW(hwnd: usize, text: *const u16, title: *const u16, kind: u32) -> i32;
            }
            let w = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
            unsafe {
                MessageBoxW(
                    0,
                    w(&e.to_string()).as_ptr(),
                    w("邻语无法启动").as_ptr(),
                    16,
                );
            }
        }
        eprintln!("{e}");
    }
}

#[cfg(test)]
mod ui_tests {
    use super::*;
    use cpui::{Context, Offscreen, accesskit::Role};
    struct Page(Chat);
    impl App for Page {
        fn ui(&mut self, u: &mut Ui<'_>) {
            self.0.layout(u);
        }
    }
    fn click(ctx: &mut Context, r: &mut Offscreen, page: &mut Page, at: (f32, f32)) {
        ctx.input.pointer = Some(at);
        ctx.input.pressed = true;
        ctx.input.down = true;
        ctx.frame(r, page);
        ctx.input.down = false;
        ctx.input.released = true;
        ctx.frame(r, page);
        ctx.frame(r, page);
    }
    fn capture(r: &Offscreen, name: &str) -> Result<()> {
        if let Some(dir) = std::env::var_os("LINYU_TEST_RENDER") {
            use std::io::Write;
            let s = r.snapshot();
            let mut f =
                std::io::BufWriter::new(std::fs::File::create(PathBuf::from(dir).join(name))?);
            write!(f, "P6\n{} {}\n255\n", s.width, s.height)?;
            for &x in &s.pixels {
                f.write_all(&[(x >> 16) as u8, (x >> 8) as u8, x as u8])?;
            }
        }
        Ok(())
    }
    fn center(ctx: &Context, role: Role, label: Option<&str>) -> (f32, f32) {
        let n = ctx
            .accessibility()
            .nodes
            .into_iter()
            .find(|(_, n)| n.role() == role && label.is_none_or(|l| n.label() == Some(l)))
            .unwrap_or_else(|| panic!("missing {role:?} with label {label:?}"))
            .1
            .bounds()
            .unwrap();
        (((n.x0 + n.x1) / 2.) as f32, ((n.y0 + n.y1) / 2.) as f32)
    }
    #[test]
    fn composer_context_menu() -> Result<()> {
        let (a, b) = net::tests::pair()?;
        let mut page = Page(Chat::new(a));
        page.0.sel = Some(b.id);
        let mut ctx = Context::new(glass::theme());
        let mut r = Offscreen::new(920., 630., 1.)?;
        ctx.frame(&mut r, &mut page);
        let input = center(&ctx, Role::MultilineTextInput, Some("消息"));
        click(&mut ctx, &mut r, &mut page, input);
        ctx.input.text.push_str("你好👋");
        ctx.frame(&mut r, &mut page);
        let dir = tempfile::tempdir()?;
        let paths = vec![dir.path().join("会议.txt"), dir.path().join("笔记.txt")];
        for path in &paths {
            std::fs::write(path, "测试")?;
        }
        platform::TEST_CLIPBOARD_FILES.set(Some(paths.clone()));
        for item in ["全选", "剪切", "粘贴"] {
            let input = center(&ctx, Role::MultilineTextInput, Some("消息"));
            ctx.input.pointer = Some(input);
            ctx.input.secondary = true;
            ctx.frame(&mut r, &mut page);
            ctx.frame(&mut r, &mut page);
            for label in ["剪切", "复制", "粘贴", "删除", "全选"] {
                center(&ctx, Role::MenuItem, Some(label));
            }
            let at = center(&ctx, Role::MenuItem, Some(item));
            click(&mut ctx, &mut r, &mut page, at);
            if item == "剪切" {
                assert!(page.0.drafts[&b.id].is_empty());
                ctx.input.text.push_str("继续输入");
                ctx.frame(&mut r, &mut page);
            }
        }
        assert_eq!(page.0.pending_files[&b.id], paths);
        assert_eq!(page.0.drafts[&b.id], "继续输入");
        assert!(page.0.node.history(b.id, 0)?.is_empty());
        Ok(())
    }

    #[test]
    fn select_type_send_receive() -> Result<()> {
        let (a, mut b) = net::tests::pair()?;
        let mut page = Page(Chat::new(a));
        let mut ctx = Context::new(glass::theme());
        let mut r = Offscreen::new(920., 630., 1.)?;
        ctx.frame(&mut r, &mut page);
        capture(&r, "welcome.ppm")?;
        click(&mut ctx, &mut r, &mut page, (145., 108.));
        assert_eq!(page.0.sel, Some(b.id));
        let at = center(&ctx, Role::MultilineTextInput, Some("消息"));
        click(&mut ctx, &mut r, &mut page, at);
        ctx.input.text.push_str("会议室见。");
        ctx.frame(&mut r, &mut page);
        let at = center(&ctx, Role::Button, Some("发送"));
        click(&mut ctx, &mut r, &mut page, at);
        page.0.node.tick(false)?;
        b.tick(false)?;
        page.0.node.tick(false)?;
        assert_eq!(b.history(page.0.node.id, 0)?[0].text, "会议室见。");
        b.send(page.0.node.id, "好，我带上笔记本。")?;
        b.tick(false)?;
        page.0.node.tick(false)?;
        ctx.frame(&mut r, &mut page);
        capture(&r, "chat.ppm")?;
        page.0.prefs.dark = true;
        ctx.set_themes(glass::theme(), glass::dark_theme());
        ctx.frame(&mut r, &mut page);
        ctx.frame(&mut r, &mut page);
        capture(&r, "chat_dark.ppm")?;
        page.0.prefs.dark = false;
        ctx.frame(&mut r, &mut page);
        ctx.frame(&mut r, &mut page);
        let at = center(&ctx, Role::Button, Some("清空此会话"));
        click(&mut ctx, &mut r, &mut page, at);
        let at = center(&ctx, Role::Button, Some("取消"));
        click(&mut ctx, &mut r, &mut page, at);
        assert_eq!(page.0.node.history(b.id, 0)?.len(), 2);
        let at = center(&ctx, Role::Button, Some("设置"));
        click(&mut ctx, &mut r, &mut page, at);
        assert!(page.0.prefs.autostart);
        let at = center(&ctx, Role::Switch, Some("开机自启动"));
        click(&mut ctx, &mut r, &mut page, at);
        assert!(!page.0.prefs.autostart);
        click(&mut ctx, &mut r, &mut page, at);
        assert!(page.0.prefs.autostart);
        capture(&r, "settings.ppm")?;
        // The history controls sit below the fold in the settings panel.
        ctx.input.pointer = Some((700., 470.));
        ctx.input.scroll = 1500.;
        ctx.frame(&mut r, &mut page);
        ctx.frame(&mut r, &mut page);
        let at = center(&ctx, Role::Button, Some("清空全部聊天记录"));
        click(&mut ctx, &mut r, &mut page, at);
        let at = center(&ctx, Role::Button, Some("清空记录"));
        click(&mut ctx, &mut r, &mut page, at);
        assert!(page.0.node.history(b.id, 0)?.is_empty());
        Ok(())
    }
    #[test]
    fn build_group_in_ui() -> Result<()> {
        let (a, mut b, mut c) = net::tests::trio()?;
        let mut page = Page(Chat::new(a));
        let mut ctx = Context::new(glass::theme());
        let mut r = Offscreen::new(920., 630., 1.)?;
        ctx.frame(&mut r, &mut page);
        let tap = |ctx: &mut Context, r: &mut Offscreen, page: &mut Page, role, label| {
            let at = center(ctx, role, Some(label));
            click(ctx, r, page, at);
        };
        tap(&mut ctx, &mut r, &mut page, Role::Button, "发起群聊");
        tap(&mut ctx, &mut r, &mut page, Role::TextInput, "群名称");
        ctx.input.text.push_str("设计讨论组");
        ctx.frame(&mut r, &mut page);
        tap(&mut ctx, &mut r, &mut page, Role::CheckBox, "陈可");
        tap(&mut ctx, &mut r, &mut page, Role::CheckBox, "林夏");
        capture(&r, "create.ppm")?;
        tap(&mut ctx, &mut r, &mut page, Role::Button, "创建群聊");
        let id = page.0.sel.unwrap();
        assert!(page.0.node.rooms.contains_key(&id));
        page.0.node.tick(false)?;
        b.tick(false)?;
        c.tick(false)?;
        b.send(id, "大家下午有空吗？")?;
        c.send(id, "我三点以后都可以。")?;
        b.tick(false)?;
        c.tick(false)?;
        page.0.node.tick(false)?;
        page.0.node.send(id, "好，那我们三点见。")?;
        page.0.node.tick(false)?;
        b.tick(false)?;
        c.tick(false)?;
        page.0.node.tick(false)?;
        ctx.frame(&mut r, &mut page);
        capture(&r, "group.ppm")?;
        tap(&mut ctx, &mut r, &mut page, Role::Button, "群聊管理");
        capture(&r, "manage.ppm")?;
        tap(&mut ctx, &mut r, &mut page, Role::TextInput, "群名称");
        ctx.input.text.push_str("甲");
        ctx.frame(&mut r, &mut page);
        tap(&mut ctx, &mut r, &mut page, Role::Button, "保存群名");
        assert!(page.0.node.rooms[&id].title.contains("甲"));
        let (mut d, _) = net::tests::pair()?;
        d.rename("小周")?;
        d.probe(page.0.node.local_address()?)?;
        page.0.node.tick(false)?;
        d.tick(false)?;
        tap(&mut ctx, &mut r, &mut page, Role::Button, "邀请成员");
        tap(&mut ctx, &mut r, &mut page, Role::CheckBox, "小周");
        tap(&mut ctx, &mut r, &mut page, Role::Button, "确认邀请");
        assert_eq!(page.0.node.rooms[&id].members.len(), 4);
        page.0.node.tick(false)?;
        d.tick(false)?;
        assert_eq!(d.rooms[&id].title, page.0.node.rooms[&id].title);
        tap(&mut ctx, &mut r, &mut page, Role::Button, "退出群聊");
        tap(&mut ctx, &mut r, &mut page, Role::Button, "取消");
        assert!(page.0.node.rooms.contains_key(&id));
        tap(&mut ctx, &mut r, &mut page, Role::Button, "退出群聊");
        tap(&mut ctx, &mut r, &mut page, Role::Button, "确认退出");
        assert!(page.0.sel.is_none());
        assert!(!page.0.node.rooms.contains_key(&id));

        Ok(())
    }

    #[test]
    fn text_selection_and_media_interactions() -> Result<()> {
        let (a, mut b) = net::tests::pair()?;
        let mut page = Page(Chat::new(a));
        let mut ctx = Context::new(glass::theme());
        let mut r = Offscreen::new(920., 630., 1.)?;
        ctx.frame(&mut r, &mut page);
        click(&mut ctx, &mut r, &mut page, (145., 108.));
        assert_eq!(page.0.sel, Some(b.id));

        // 1. Send a text message, drag-select it, and verify Ctrl+C copies the selected text
        page.0.node.send(b.id, "选我复制测试")?;
        ctx.frame(&mut r, &mut page);
        let bounds = ctx
            .accessibility()
            .nodes
            .into_iter()
            .filter_map(|(_, n)| {
                let b = n.bounds()?;
                (n.role() == Role::Label
                    && b.x0 > 350.0
                    && (n.label() == Some("选我复制测试") || n.value() == Some("选我复制测试")))
                .then_some(b)
            })
            .next()
            .unwrap();
        let mid_y = ((bounds.y0 + bounds.y1) / 2.) as f32;
        ctx.input.pointer = Some((bounds.x0 as f32 + 2., mid_y));
        ctx.input.pressed = true;
        ctx.input.down = true;
        ctx.frame(&mut r, &mut page);
        ctx.input.pointer = Some((bounds.x1 as f32 - 2., mid_y));
        ctx.frame(&mut r, &mut page);
        ctx.input.down = false;
        ctx.input.released = true;
        ctx.frame(&mut r, &mut page);
        ctx.input.keys.push(cpui::Key::Copy);
        let out = ctx.frame(&mut r, &mut page);
        assert!(
            out.clipboard.as_deref().is_some_and(|s| !s.is_empty()),
            "expected drag-selected text to be copied, got {:?}",
            out.clipboard
        );

        // 2. Right-clicking on the text opens the context menu
        ctx.input.pointer = Some((((bounds.x0 + bounds.x1) / 2.) as f32, mid_y));
        ctx.input.secondary = true;
        ctx.frame(&mut r, &mut page);
        ctx.frame(&mut r, &mut page);
        let has_copy_item = ctx
            .accessibility()
            .nodes
            .into_iter()
            .any(|(_, n)| n.role() == Role::MenuItem && n.label() == Some("复制"));
        assert!(has_copy_item, "expected text bubble right-click menu to open");
        // Close menu by pressing Escape
        ctx.input.keys.push(cpui::Key::Escape);
        ctx.frame(&mut r, &mut page);

        // 3. Create a valid 2x2 BMP image, send it standalone, verify left-click opens lightbox & right-click opens menu
        let tmp = tempfile::tempdir()?;
        let img_path = tmp.path().join("sample.bmp");
        let mut bmp = vec![0u8; 54 + 16];
        bmp[0..2].copy_from_slice(b"BM");
        bmp[2..6].copy_from_slice(&(70u32).to_le_bytes());
        bmp[10..14].copy_from_slice(&(54u32).to_le_bytes());
        bmp[14..18].copy_from_slice(&(40u32).to_le_bytes());
        bmp[18..22].copy_from_slice(&(2i32).to_le_bytes());
        bmp[22..26].copy_from_slice(&(2i32).to_le_bytes());
        bmp[26..28].copy_from_slice(&(1u16).to_le_bytes());
        bmp[28..30].copy_from_slice(&(24u16).to_le_bytes());
        std::fs::write(&img_path, &bmp)?;
        let card_str = page.0.files.register_local_for_test(&img_path)?;
        page.0.node.send(b.id, &card_str)?;
        ctx.frame(&mut r, &mut page);
        ctx.frame(&mut r, &mut page);

        let (img_x, img_y) = center(&ctx, Role::Image, Some("sample.bmp"));
        click(&mut ctx, &mut r, &mut page, (img_x, img_y));
        assert!(page.0.notice.is_empty(), "left-clicking image failed: {}", page.0.notice);

        ctx.input.pointer = Some((img_x, img_y));
        ctx.input.secondary = true;
        ctx.frame(&mut r, &mut page);
        ctx.frame(&mut r, &mut page);
        let has_open_item = ctx
            .accessibility()
            .nodes
            .into_iter()
            .any(|(_, n)| n.role() == Role::MenuItem && n.label() == Some("打开"));
        assert!(
            has_open_item,
            "expected right-clicking standalone image to open context menu"
        );

        // 4. Verify persisted files.json index restores local image path after restart
        let card = files::Card::parse(&card_str).unwrap();
        let mut fresh_files = files::Files::default();
        fresh_files.load_index(tmp.path());
        assert_eq!(
            fresh_files.resolve_local_path(&card, tmp.path(), tmp.path()),
            Some(img_path.clone())
        );
        let _ = b.tick(false);
        Ok(())
    }

    #[test]
    fn sidebar_search_finds_messages_like_wechat() -> Result<()> {
        let (mut a, b, c) = net::tests::trio()?;
        let room = a.create_room("产品讨论", &[b.id, c.id])?;
        a.send(b.id, "历史周报记录")?;
        for i in 0..11 {
            a.send(b.id, &format!("日常消息 {i}"))?;
        }
        a.send(room, "本周周报初稿")?;
        a.send(room, "本周周报终稿")?;

        let mut page = Page(Chat::new(a));
        let mut ctx = Context::new(glass::theme());
        let mut r = Offscreen::new(920., 630., 1.)?;
        ctx.frame(&mut r, &mut page);

        // 在会话顶部搜索框输入消息关键词 "周报"
        page.0.search = "周报".into();
        ctx.frame(&mut r, &mut page);
        ctx.frame(&mut r, &mut page);

        let has_label = |ctx: &Context, text: &str| {
            ctx.accessibility()
                .nodes
                .into_iter()
                .any(|(_, n)| n.label() == Some(text) || n.value() == Some(text))
        };
        assert!(has_label(&ctx, "聊天记录"), "应显示聊天记录分组标题");
        assert!(has_label(&ctx, "历史周报记录"), "单条命中应直接展示消息摘要");
        assert!(
            has_label(&ctx, "2 条相关聊天记录"),
            "多条命中应展示相关聊天记录条数"
        );

        let label_center = |ctx: &Context, text: &str| {
            let n = ctx
                .accessibility()
                .nodes
                .into_iter()
                .find(|(_, n)| {
                    n.role() == Role::Label && (n.label() == Some(text) || n.value() == Some(text))
                })
                .unwrap()
                .1
                .bounds()
                .unwrap();
            (((n.x0 + n.x1) / 2.) as f32, ((n.y0 + n.y1) / 2.) as f32)
        };

        // 点击单条命中项：直接打开对应会话并跳转到消息所在页
        let single_at = label_center(&ctx, "历史周报记录");
        click(&mut ctx, &mut r, &mut page, single_at);
        assert_eq!(page.0.sel, Some(b.id));
        assert!(page.0.panel == Panel::Chat);
        assert_eq!(page.0.page, 1);

        // 点击多条命中项：打开对应会话并进入搜索面板展示全部匹配
        let multi_at = label_center(&ctx, "2 条相关聊天记录");
        click(&mut ctx, &mut r, &mut page, multi_at);
        assert_eq!(page.0.sel, Some(room));
        assert!(page.0.panel == Panel::Search);
        assert_eq!(page.0.history_query, "周报");
        assert_eq!(page.0.history_hits.len(), 2);

        Ok(())
    }
}
