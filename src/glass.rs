use super::*;
use cpui::{Appearance, Bitmap, IconName as I, Sizing};

#[derive(PartialEq, Eq, Copy, Clone)]
pub enum Panel {
    Chat,
    Settings,
    New,
    Members,
    Invite,
    Transfers,
    Search,
    Forward,
}

const SKY: u32 = 0x0a7aff;
const SKY_HOVER: u32 = 0x0066e6;
const SKY_ACTIVE: u32 = 0x0052c2;
const SKY_DARK: u32 = 0x2f95ff;
const INK_LIGHT: u32 = 0x0f172a;
const MUTED_LIGHT: u32 = 0x64748b;
const INK_DARK: u32 = 0xf1f5f9;
const MUTED_DARK: u32 = 0x94a3b8;

const EMOJIS: &[&str] = &[
    "😀", "😄", "😊", "😉", "😎", "🤔", "😅", "😂",
    "👍", "👌", "👏", "🙏", "🤝", "💪", "🎉", "🔥",
    "❤️", "✨", "🚀", "📌", "📎", "📁", "✅", "⚡",
    "☕", "💻", "📝", "📊", "🕒", "🔔", "🔒", "🌟",
];

#[derive(Copy, Clone)]
struct Palette {
    dark: bool,
    ink: Color,
    muted: Color,
    accent: Color,
    rail_bg: Color,
    list_bg: Color,
    canvas_bg: Color,
    card_bg: Color,
    header_bg: Color,
    composer_bg: Color,
    bubble_other: Color,
    border: Color,
    border_soft: Color,
    hover_bg: Color,
    sel_bg: Color,
    sel_border: Color,
    sel_text: Color,
}

impl Palette {
    fn of(dark: bool) -> Self {
        if dark {
            Self {
                dark: true,
                ink: c(INK_DARK),
                muted: c(MUTED_DARK),
                accent: c(SKY_DARK),
                rail_bg: c(0x0f1a2e).alpha(0.72),
                list_bg: c(0x111e34).alpha(0.74),
                canvas_bg: c(0x0e182b).alpha(0.62),
                card_bg: c(0x16243d).alpha(0.78),
                header_bg: c(0x152238).alpha(0.82),
                composer_bg: c(0x16243d).alpha(0.88),
                bubble_other: c(0x1b2b47).alpha(0.92),
                border: c(0xb4d7ff).alpha(0.22),
                border_soft: c(0xb4d7ff).alpha(0.14),
                hover_bg: white(0.08),
                sel_bg: c(SKY_DARK).alpha(0.22),
                sel_border: c(SKY_DARK).alpha(0.45),
                sel_text: c(0x93c5fd),
            }
        } else {
            Self {
                dark: false,
                ink: c(INK_LIGHT),
                muted: c(MUTED_LIGHT),
                accent: c(SKY),
                rail_bg: white(0.60),
                list_bg: white(0.66),
                canvas_bg: white(0.54),
                card_bg: white(0.78),
                header_bg: white(0.76),
                composer_bg: white(0.86),
                bubble_other: white(0.90),
                border: white(0.94),
                border_soft: c(0x94b8e6).alpha(0.26),
                hover_bg: white(0.70),
                sel_bg: c(SKY).alpha(0.13),
                sel_border: c(SKY).alpha(0.30),
                sel_text: c(0x0353b9),
            }
        }
    }
}

pub fn mark() -> Bitmap {
    Bitmap::from_rgba(192, 192, &include_bytes!("../assets/mark.rgba")[..]).unwrap()
}

pub fn theme() -> Theme {
    let mut t = Theme::light().with_accent(c(SKY));
    t.accent = c(SKY);
    t.accent_hover = c(SKY_HOVER);
    t.accent_active = c(SKY_ACTIVE);
    t.accent_foreground = c(0xffffff);
    t.foreground = c(INK_LIGHT);
    t.muted_foreground = c(MUTED_LIGHT);
    t.surface = white(0.78);
    t.muted = c(SKY).alpha(0.09);
    t.secondary = white(0.84);
    t.secondary_foreground = c(0x1e293b);
    t.border = c(0x94b8e6).alpha(0.36);
    t.border_strong = c(SKY).alpha(0.42);
    t.danger = c(0xef4444);
    t.danger_hover = c(0xdc2626);
    t.danger_active = c(0xb91c1c);
    t.ring = c(SKY).alpha(0.28);
    t.shadow = c(0x0f2952).alpha(0.08);
    t.selection = c(SKY).alpha(0.32);
    t.radius_sm = 9.0;
    t.radius = 12.0;
    t.radius_lg = 18.0;
    t.control_height = 36.0;
    t
}

pub fn dark_theme() -> Theme {
    let mut t = Theme::dark().with_accent(c(SKY_DARK));
    t.background = c(0x0b1120);
    t.foreground = c(INK_DARK);
    t.muted_foreground = c(MUTED_DARK);
    t.surface = c(0x16243d).alpha(0.86);
    t.muted = c(SKY_DARK).alpha(0.16);
    t.secondary = c(0x1e2f4d).alpha(0.88);
    t.secondary_foreground = c(INK_DARK);
    t.border = c(0xb4d7ff).alpha(0.22);
    t.border_strong = c(SKY_DARK).alpha(0.5);
    t.accent = c(SKY_DARK);
    t.accent_hover = c(0x1a82f5);
    t.accent_active = c(0x0a6ce0);
    t.accent_foreground = c(0xffffff);
    t.danger = c(0xf87171);
    t.danger_hover = c(0xef4444);
    t.danger_active = c(0xdc2626);
    t.ring = c(SKY_DARK).alpha(0.35);
    t.shadow = c(0x000000).alpha(0.28);
    t.selection = c(SKY_DARK).alpha(0.32);
    t.radius_sm = 9.0;
    t.radius = 12.0;
    t.radius_lg = 18.0;
    t.control_height = 36.0;
    t
}

fn fit_size(w: u32, h: u32, max_w: f32, max_h: f32) -> (i32, i32) {
    if w == 0 || h == 0 {
        return (160, 120);
    }
    let scale = (max_w / w as f32).min(max_h / h as f32).min(1.0);
    let tw = ((w as f32 * scale).round() as i32).max(48);
    let th = ((h as f32 * scale).round() as i32).max(48);
    (tw, th)
}

fn white(a: f32) -> Color {
    c(0xffffff).alpha(a)
}

fn icon(ui: &mut Ui<'_>, label: &str, i: I, active: bool, enabled: bool) -> bool {
    let btn = ui
        .button(label)
        .icon(i)
        .icon_only()
        .tooltip(label)
        .disabled(!enabled);
    if active {
        btn.primary().clicked()
    } else {
        btn.ghost().clicked()
    }
}

fn mini_icon(ui: &mut Ui<'_>, label: &str, i: I) -> bool {
    ui.button(label)
        .icon(i)
        .icon_only()
        .small()
        .ghost()
        .tooltip(label)
        .clicked()
}

fn file_icon(name: &str) -> I {
    let lower = name.to_lowercase();
    if lower.ends_with(".png")
        || lower.ends_with(".jpg")
        || lower.ends_with(".jpeg")
        || lower.ends_with(".bmp")
        || lower.ends_with(".webp")
        || lower.ends_with(".gif")
    {
        I::FileImage
    } else if lower.ends_with(".zip")
        || lower.ends_with(".7z")
        || lower.ends_with(".rar")
        || lower.ends_with(".tar")
        || lower.ends_with(".gz")
    {
        I::FileArchive
    } else if lower.ends_with(".mp3") || lower.ends_with(".wav") || lower.ends_with(".flac") {
        I::FileAudio
    } else if lower.ends_with(".mp4") || lower.ends_with(".mkv") || lower.ends_with(".mov") {
        I::FileVideo
    } else if lower.ends_with(".rs")
        || lower.ends_with(".py")
        || lower.ends_with(".js")
        || lower.ends_with(".ts")
        || lower.ends_with(".java")
        || lower.ends_with(".json")
    {
        I::FileCode
    } else if lower.ends_with(".txt")
        || lower.ends_with(".md")
        || lower.ends_with(".pdf")
        || lower.ends_with(".docx")
    {
        I::FileText
    } else {
        I::File
    }
}

fn avatar(
    ui: &mut Ui<'_>,
    id: Uuid,
    name: &str,
    room: bool,
    size: i32,
    dark: bool,
    custom: Option<&Bitmap>,
) {
    if let Some(bmp) = custom {
        ui.column()
            .size(size, size)
            .rounded(size / 2)
            .center()
            .border(1, if dark { white(0.32) } else { white(0.96) })
            .children(|ui| {
                ui.image(bmp).size(size - 2, size - 2);
            });
        return;
    }
    let light_palette = [
        (0xdbeeff, 0x0a66d6),
        (0xd8f3ff, 0x0284c7),
        (0xe5e3ff, 0x4f46e5),
        (0xdcf5f2, 0x0f766e),
        (0xe6ecff, 0x2563eb),
    ];
    let dark_palette = [
        (0x1b365d, 0x7cc4ff),
        (0x163d54, 0x5eead4),
        (0x2c285e, 0xc4b5fd),
        (0x163d3d, 0x6ee7b7),
        (0x1d3261, 0x93c5fd),
    ];
    let palette = if dark { dark_palette } else { light_palette };
    let (bg_hex, fg_hex) = palette[id.as_bytes()[0] as usize % palette.len()];
    ui.column()
        .size(size, size)
        .rounded(size / 2)
        .center()
        .border(1, if dark { white(0.24) } else { white(0.95) })
        .bg(c(bg_hex))
        .children(|ui| {
            if room {
                ui.icon(I::Users).size(size / 2).text_color(c(fg_hex));
            } else {
                ui.text(name.chars().next().unwrap_or('·'))
                    .font_semibold()
                    .text_size(size / 2)
                    .text_color(c(fg_hex));
            }
        });
}

fn pill_tag(ui: &mut Ui<'_>, label: &str, online: bool, dark: bool) {
    let (bg_col, fg_col) = if online {
        if dark {
            (c(0x10b981).alpha(0.24), c(0x6ee7b7))
        } else {
            (c(0x10b981).alpha(0.14), c(0x047857))
        }
    } else if dark {
        (c(SKY_DARK).alpha(0.22), c(0x93c5fd))
    } else {
        (c(SKY).alpha(0.11), c(0x0369a1))
    };
    ui.row()
        .px(9)
        .py(3)
        .rounded(99)
        .bg(bg_col)
        .border(1, if dark { white(0.16) } else { white(0.75) })
        .items_center()
        .children(|ui| {
            ui.text(label)
                .text_size(11)
                .font_medium()
                .text_color(fg_col);
        });
}

#[derive(Clone)]
struct Row {
    id: Uuid,
    name: String,
    room: bool,
    pinned: bool,
    muted: bool,
    preview: String,
    time: String,
    sort: i64,
    badge: i64,
}

impl Chat {
    fn avatar_for(&self, id: Uuid, room: bool) -> Option<&Bitmap> {
        if room {
            return None;
        }
        if id == self.node.id {
            self.my_avatar.as_ref()
        } else {
            self.peer_avatars.get(&id).map(|(_, b)| b)
        }
    }

    fn select(&mut self, id: Uuid) {
        self.sel = Some(id);
        if self.prefs.hidden.remove(&id) {
            self.save_prefs();
        }
        self.panel = Panel::Chat;
        self.contacts = false;
        self.page = 0;
        self.reply_to = None;
        self.emoji_open = false;
        self.notice.clear();
    }

    fn paste_attachments(&mut self, id: Uuid) {
        match platform::read_clipboard_attachments() {
            Ok(paths) => self.queue_files(id, &paths),
            Err(e) => self.notice = e.to_string(),
        }
    }

    fn queue_files(&mut self, id: Uuid, paths: &[PathBuf]) {
        let list = self.pending_files.entry(id).or_default();
        for p in paths {
            list.push(p.clone());
        }
        self.notice.clear();
    }

    fn send_files_with_caption(&mut self, id: Uuid, paths: &[PathBuf], caption: &str) -> bool {
        let mut ok_count = 0usize;
        for (idx, p) in paths.iter().enumerate() {
            let target = if p.is_dir() {
                match files::pack_folder(p) {
                    Ok(z) => z,
                    Err(e) => {
                        self.notice = e.to_string();
                        continue;
                    }
                }
            } else {
                p.clone()
            };
            let cap = if paths.len() == 1 && idx == 0 {
                caption
            } else {
                ""
            };
            let res = if self.detached_window {
                ipc::send_to_main(
                    &self.root,
                    &ipc::IpcCmd::Offer {
                        chat: id,
                        path: target,
                        caption: cap.to_string(),
                    },
                )
            } else {
                self.files
                    .offer_with_caption(id, &target, cap)
                    .and_then(|v| self.node.send(id, &v))
            };
            match res {
                Ok(()) => ok_count += 1,
                Err(e) => self.notice = e.to_string(),
            }
        }
        if ok_count > 1 {
            self.notice = format!("已发送 {ok_count} 个文件");
        }
        if ok_count > 0 {
            self.page = 0;
        }
        ok_count > 0
    }

    fn send_text_msg(&mut self, id: Uuid, payload: &str) -> Result<()> {
        if self.detached_window {
            ipc::send_to_main(
                &self.root,
                &ipc::IpcCmd::Send {
                    chat: id,
                    text: payload.to_string(),
                },
            )
        } else {
            self.node.send(id, payload)
        }
    }

    fn delete_one_msg(&mut self, chat_id: Uuid, msg_id: Uuid) {
        let r = if self.detached_window {
            ipc::send_to_main(
                &self.root,
                &ipc::IpcCmd::Delete {
                    chat: chat_id,
                    msg_id,
                },
            )
        } else {
            self.node.delete_message(chat_id, msg_id)
        };
        self.check(r);
    }

    fn decode_preview(&mut self, token: Uuid, path: &std::path::Path) -> Option<Bitmap> {
        if let Some(cached) = self.previews.get(&token) {
            return cached.clone();
        }
        let bmp = platform::load_image_preview(path, 560);
        self.previews.insert(token, bmp.clone());
        bmp
    }

    fn decode_pending_thumb(&mut self, path: &std::path::Path) -> Option<Bitmap> {
        if let Some(cached) = self.pending_thumbs.get(path) {
            return cached.clone();
        }
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let bmp = if files::is_image_name(name) {
            platform::load_image_preview(path, 96)
        } else {
            None
        };
        self.pending_thumbs.insert(path.to_path_buf(), bmp.clone());
        bmp
    }

    fn rows(&mut self) -> Vec<Row> {
        let items = self
            .node
            .peers
            .iter()
            .map(|(id, p)| (*id, p.name.clone(), false, p.online()))
            .chain(
                self.node
                    .rooms
                    .iter()
                    .map(|(id, g)| (*id, g.title.clone(), true, false)),
            )
            .collect::<Vec<_>>();
        let mut out = vec![];
        for (id, name, room, online) in items {
            if (self.contacts && (room || !online))
                || !name
                    .to_lowercase()
                    .contains(&self.search.trim().to_lowercase())
            {
                continue;
            }
            let summary = match self.node.summary(id) {
                Ok(v) => v,
                Err(e) => {
                    self.notice = e.to_string();
                    None
                }
            };
            let (mut preview, time, sort) = summary.unwrap_or_else(|| {
                (
                    if room {
                        format!("{} 位成员", self.node.rooms[&id].members.len())
                    } else if online {
                        "在线".into()
                    } else {
                        "离线".into()
                    },
                    String::new(),
                    0,
                )
            });
            if let Some(f) = files::Card::parse(&preview) {
                let cap = net::manage::open_text(&self.prefs.secret, &f.caption);
                let tag = if f.is_image() {
                    "[图片]"
                } else if f.is_video() {
                    "[视频]"
                } else {
                    "[文件]"
                };
                preview = if !cap.trim().is_empty() {
                    format!("{tag} {}", cap.trim())
                } else if f.is_image() || f.is_video() {
                    tag.to_string()
                } else {
                    format!("{tag} {}", f.name)
                };
            } else {
                preview = net::manage::open_text(&self.prefs.secret, &preview);
            }
            let badge = match self.node.unread(id) {
                Ok(n) => n,
                Err(e) => {
                    self.notice = e.to_string();
                    0
                }
            };
            if badge > 0 && self.prefs.hidden.remove(&id) {
                self.save_prefs();
            }
            if !self.contacts
                && self.search.trim().is_empty()
                && self.prefs.hidden.contains(&id)
            {
                continue;
            }
            out.push(Row {
                id,
                name,
                room,
                pinned: self.prefs.pinned.contains(&id),
                muted: self.prefs.muted.contains(&id),
                preview,
                time,
                sort,
                badge,
            });
        }
        out.sort_by(|a, b| {
            if self.contacts {
                a.name.cmp(&b.name)
            } else {
                b.pinned
                    .cmp(&a.pinned)
                    .then_with(|| b.sort.cmp(&a.sort))
                    .then_with(|| a.name.cmp(&b.name))
            }
        });
        out
    }

    fn chat_display_name(&self, id: Uuid, room: bool) -> String {
        if room {
            self.node
                .rooms
                .get(&id)
                .map(|g| g.title.clone())
                .unwrap_or_else(|| "群聊".into())
        } else {
            self.node
                .peers
                .get(&id)
                .map(|p| p.name.clone())
                .unwrap_or_else(|| "联系人".into())
        }
    }

    fn search_message_hits(&mut self, query: &str) -> Vec<net::manage::ChatSearchHit> {
        let q = query.trim();
        if q.is_empty() {
            self.search_msg_query.clear();
            self.search_msg_hits.clear();
            self.search_msg_at = None;
            return Vec::new();
        }
        let stale = self.search_msg_query != q
            || self.search_msg_secret != self.prefs.secret
            || self
                .search_msg_at
                .is_none_or(|t| t.elapsed() >= Duration::from_secs(1));
        if stale {
            match self.node.search_all_messages(q, &self.prefs.secret) {
                Ok(hits) => self.search_msg_hits = hits,
                Err(e) => {
                    self.notice = e.to_string();
                    self.search_msg_hits.clear();
                }
            }
            self.search_msg_query = q.to_string();
            self.search_msg_secret = self.prefs.secret.clone();
            self.search_msg_at = Some(Instant::now());
        }
        self.search_msg_hits.clone()
    }

    fn sidebar(&mut self, ui: &mut Ui<'_>, pal: Palette) {
        let active_transfers = self.files.busy.len();

        // Floating Liquid Glass navigation rail
        ui.column()
            .w(60)
            .h_fill()
            .items_center()
            .py(16)
            .gap(10)
            .rounded(20)
            .bg(pal.rail_bg)
            .border(1, pal.border)
            .children(|ui| {
                let (_, av_tap) = ui.column().children_with_response(|ui| {
                    avatar(
                        ui,
                        self.node.id,
                        &self.node.name,
                        false,
                        38,
                        pal.dark,
                        self.my_avatar.as_ref(),
                    );
                });
                ui.tooltip(&av_tap, "点击修改头像");
                if av_tap.hovered() {
                    ui.set_cursor(cpui::CursorIcon::Pointer);
                }
                if av_tap.clicked() {
                    ui.show_file_dialog(
                        "pick_avatar",
                        cpui::FileDialog::open_file()
                            .title("选择头像图片")
                            .filter("图片文件", &["png", "jpg", "jpeg", "bmp", "gif"]),
                    );
                }
                ui.column()
                    .w(28)
                    .h(1)
                    .bg(pal.border_soft)
                    .children(|_| {});
                if icon(
                    ui,
                    "会话",
                    I::MessageCircle,
                    !self.contacts && self.panel == Panel::Chat,
                    true,
                ) {
                    self.contacts = false;
                    self.panel = Panel::Chat;
                    self.search.clear();
                    self.notice.clear();
                }
                if icon(
                    ui,
                    "通讯录",
                    I::Users,
                    self.contacts && self.panel == Panel::Chat,
                    true,
                ) {
                    self.contacts = true;
                    self.panel = Panel::Chat;
                    self.search.clear();
                    self.notice.clear();
                }
                if icon(
                    ui,
                    if active_transfers > 0 {
                        "传输管理（进行中）"
                    } else {
                        "传输管理"
                    },
                    I::ArrowLeftRight,
                    self.panel == Panel::Transfers,
                    true,
                ) {
                    self.panel = Panel::Transfers;
                    self.notice.clear();
                }
                let refreshing = self
                    .refresh_at
                    .is_some_and(|v| v.elapsed() < Duration::from_secs(2));
                let r = ui
                    .button("刷新在线用户")
                    .icon(I::Refresh)
                    .icon_only()
                    .ghost()
                    .tooltip("刷新在线用户")
                    .loading(refreshing)
                    .disabled(refreshing)
                    .clicked();
                if r {
                    let r = self.node.refresh();
                    self.check(r);
                    self.refresh_at = Some(Instant::now());
                }
                ui.spacer();
                if icon(
                    ui,
                    if pal.dark {
                        "切换到浅色流体玻璃"
                    } else {
                        "切换到深色曜石玻璃"
                    },
                    if pal.dark { I::Sun } else { I::Moon },
                    false,
                    true,
                ) {
                    self.prefs.dark = !self.prefs.dark;
                    self.save_prefs();
                }
                if icon(ui, "设置", I::Settings, self.panel == Panel::Settings, true) {
                    self.panel = Panel::Settings;
                    self.nick = self.node.name.clone();
                    self.secret_draft = self.prefs.secret.clone();
                    self.notice.clear();
                }
            });

        // Floating Liquid Glass conversation list panel
        ui.column()
            .w(252)
            .h_fill()
            .rounded(20)
            .bg(pal.list_bg)
            .border(1, pal.border)
            .children(|ui| {
                ui.row()
                    .w_fill()
                    .px(12)
                    .h(62)
                    .items_center()
                    .gap(6)
                    .children(|ui| {
                        ui.text_input(&mut self.search)
                            .icon(I::Search)
                            .placeholder(if self.contacts {
                                "搜索在线联系人"
                            } else {
                                "搜索会话、联系人或消息"
                            })
                            .clearable()
                            .w_fill();
                        if icon(ui, "发起群聊", I::Plus, self.panel == Panel::New, true) {
                            self.panel = Panel::New;
                            self.group_name.clear();
                            self.picked.clear();
                            self.notice.clear();
                        }
                    });
                let query = self.search.trim().to_string();
                let searching_msgs = !self.contacts && !query.is_empty();
                let rows = self.rows();
                let msg_hits = if searching_msgs {
                    self.search_message_hits(&query)
                } else {
                    if query.is_empty() {
                        self.search_msg_query.clear();
                        self.search_msg_hits.clear();
                        self.search_msg_at = None;
                    }
                    Vec::new()
                };
                if self.contacts {
                    ui.row().w_fill().px(14).py(4).children(|ui| {
                        ui.text(format!("在线联系人 · {}", rows.len()))
                            .text_sm()
                            .font_medium()
                            .muted();
                    });
                }
                ui.scroll().fill().px(8).children(|ui| {
                    ui.column().w_fill().gap(4).children(|ui| {
                        if searching_msgs && rows.is_empty() && msg_hits.is_empty() {
                            ui.row().w_fill().px(10).py(16).children(|ui| {
                                ui.text("没有匹配的会话或聊天记录").text_sm().muted();
                            });
                        }
                        if searching_msgs && !rows.is_empty() {
                            ui.row().w_fill().px(10).pt(4).pb(2).children(|ui| {
                                ui.text("会话").text_size(11).font_medium().muted();
                            });
                        }
                        for r in rows {
                            ui.key(r.id, |ui| {
                                let sel = self.sel == Some(r.id);
                                let (_, tap) = ui
                                    .row()
                                    .w_fill()
                                    .h(64)
                                    .px(10)
                                    .gap(10)
                                    .items_center()
                                    .rounded(14)
                                    .border(1, if sel { pal.sel_border } else { white(0.0) })
                                    .bg(if sel { pal.sel_bg } else { white(0.0) })
                                    .hover(|s| {
                                        s.bg(if sel { pal.sel_bg } else { pal.hover_bg })
                                    })
                                    .children_with_response(|ui| {
                                        avatar(
                                            ui,
                                            r.id,
                                            &r.name,
                                            r.room,
                                            40,
                                            pal.dark,
                                            self.avatar_for(r.id, r.room),
                                        );
                                        ui.column().w_fill().gap(4).children(|ui| {
                                            ui.row().w_fill().gap(4).items_center().children(
                                                |ui| {
                                                    if r.pinned {
                                                        ui.icon(I::Pin)
                                                            .size(11)
                                                            .text_color(pal.accent);
                                                    }
                                                    ui.text(&r.name)
                                                        .w_fill()
                                                        .font_semibold()
                                                        .text_color(if sel {
                                                            pal.sel_text
                                                        } else {
                                                            pal.ink
                                                        })
                                                        .truncate();
                                                    if r.muted {
                                                        ui.icon(I::BellOff)
                                                            .size(11)
                                                            .text_color(pal.muted);
                                                    }
                                                    ui.text(&r.time).text_size(10).muted();
                                                },
                                            );
                                            ui.row().w_fill().gap(4).items_center().children(|ui| {
                                                ui.text(&r.preview)
                                                    .w_fill()
                                                    .text_sm()
                                                    .truncate()
                                                    .muted();
                                                if r.badge > 0 {
                                                    ui.badge(r.badge);
                                                }
                                            });
                                        });
                                    });
                                ui.context_menu(&tap).children(|ui| {
                                    if ui
                                        .menu_item(if r.pinned { "取消置顶" } else { "置顶" })
                                        .icon(I::Pin)
                                        .clicked()
                                    {
                                        if r.pinned {
                                            self.prefs.pinned.remove(&r.id);
                                        } else {
                                            self.prefs.pinned.insert(r.id);
                                        }
                                        self.save_prefs();
                                    }
                                    if ui
                                        .menu_item(if r.badge > 0 {
                                            "标为已读"
                                        } else {
                                            "标为未读"
                                        })
                                        .icon(I::MessageCircle)
                                        .clicked()
                                    {
                                        if r.badge > 0 {
                                            let res = self.node.read(r.id);
                                            self.check(res);
                                        } else {
                                            if self.sel == Some(r.id) {
                                                self.sel = None;
                                            }
                                            let res = self.node.mark_unread(r.id);
                                            self.check(res);
                                        }
                                    }
                                    if ui
                                        .menu_item(if r.muted {
                                            "开启消息提醒"
                                        } else {
                                            "消息免打扰"
                                        })
                                        .icon(if r.muted { I::Bell } else { I::BellOff })
                                        .clicked()
                                    {
                                        if r.muted {
                                            self.prefs.muted.remove(&r.id);
                                        } else {
                                            self.prefs.muted.insert(r.id);
                                        }
                                        self.save_prefs();
                                    }
                                    ui.menu_separator();
                                    if ui
                                        .menu_item("独立窗口显示")
                                        .icon(I::FloatingWindow)
                                        .clicked()
                                    {
                                        let res = ipc::spawn_chat_window(r.id);
                                        self.check(res);
                                    }
                                    if ui.menu_item("不显示").icon(I::EyeOff).clicked() {
                                        self.prefs.hidden.insert(r.id);
                                        if self.sel == Some(r.id) {
                                            self.sel = None;
                                        }
                                        self.save_prefs();
                                    }
                                    ui.menu_separator();
                                    if ui.menu_item("删除").icon(I::Trash).danger().clicked() {
                                        self.delete_chat_target = Some(r.id);
                                        self.open_delete_dialog = true;
                                    }
                                });
                                if tap.hovered() {
                                    ui.set_cursor(cpui::CursorIcon::Pointer);
                                }
                                if tap.clicked() {
                                    self.select(r.id);
                                }
                            });
                        }
                        if searching_msgs && !msg_hits.is_empty() {
                            ui.row().w_fill().px(10).pt(8).pb(2).children(|ui| {
                                ui.text("聊天记录").text_size(11).font_medium().muted();
                            });
                            for hit in msg_hits {
                                let name = self.chat_display_name(hit.chat_id, hit.room);
                                let subtitle = if hit.count == 1 {
                                    hit.latest_text.clone()
                                } else {
                                    format!("{} 条相关聊天记录", hit.count)
                                };
                                ui.key(("msg_hit", hit.chat_id), |ui| {
                                    let sel = self.sel == Some(hit.chat_id)
                                        && self.panel == Panel::Search;
                                    let (_, tap) = ui
                                        .row()
                                        .w_fill()
                                        .h(64)
                                        .px(10)
                                        .gap(10)
                                        .items_center()
                                        .rounded(14)
                                        .border(1, if sel { pal.sel_border } else { white(0.0) })
                                        .bg(if sel { pal.sel_bg } else { white(0.0) })
                                        .hover(|s| {
                                            s.bg(if sel { pal.sel_bg } else { pal.hover_bg })
                                        })
                                        .children_with_response(|ui| {
                                            avatar(
                                                ui,
                                                hit.chat_id,
                                                &name,
                                                hit.room,
                                                40,
                                                pal.dark,
                                                self.avatar_for(hit.chat_id, hit.room),
                                            );
                                            ui.column().w_fill().gap(4).children(|ui| {
                                                ui.row()
                                                    .w_fill()
                                                    .gap(4)
                                                    .items_center()
                                                    .children(|ui| {
                                                        ui.text(&name)
                                                            .w_fill()
                                                            .font_semibold()
                                                            .text_color(if sel {
                                                                pal.sel_text
                                                            } else {
                                                                pal.ink
                                                            })
                                                            .truncate();
                                                        ui.text(&hit.latest_time)
                                                            .text_size(10)
                                                            .muted();
                                                    });
                                                ui.row()
                                                    .w_fill()
                                                    .gap(4)
                                                    .items_center()
                                                    .children(|ui| {
                                                        ui.text(&subtitle)
                                                            .w_fill()
                                                            .text_sm()
                                                            .truncate()
                                                            .muted();
                                                    });
                                            });
                                        });
                                    if tap.hovered() {
                                        ui.set_cursor(cpui::CursorIcon::Pointer);
                                    }
                                    if tap.clicked() {
                                        self.select(hit.chat_id);
                                        if hit.count == 1 {
                                            self.page = hit.latest_pos / 10;
                                        } else {
                                            self.history_query = query.clone();
                                            match self.node.search_chat_messages(
                                                hit.chat_id,
                                                &query,
                                                &self.prefs.secret,
                                                51,
                                            ) {
                                                Ok(hits) => self.history_hits = hits,
                                                Err(e) => {
                                                    self.notice = e.to_string();
                                                    self.history_hits.clear();
                                                }
                                            }
                                            self.panel = Panel::Search;
                                        }
                                    }
                                });
                            }
                        }
                    });
                });
            });
    }

    fn form(&mut self, ui: &mut Ui<'_>, pal: Palette) {
        let heading = match self.panel {
            Panel::New => "发起群聊",
            Panel::Members => "群聊管理",
            Panel::Invite => "邀请成员",
            Panel::Transfers => "文件传输管理",
            Panel::Search => "搜索聊天记录",
            Panel::Forward => "转发消息",
            _ => "设置",
        };
        // Floating frosted glass header bar
        ui.column().w_fill().px(12).pt(12).children(|ui| {
            ui.row()
                .w_fill()
                .h(56)
                .px(16)
                .justify_between()
                .items_center()
                .rounded(16)
                .bg(pal.header_bg)
                .border(1, pal.border)
                .children(|ui| {
                    ui.heading(heading);
                    if icon(ui, "关闭", I::Close, false, true) {
                        self.panel = if self.panel == Panel::Invite {
                            Panel::Members
                        } else {
                            Panel::Chat
                        };
                        self.forward_text = None;
                        self.notice.clear();
                    }
                });
        });

        ui.scroll().fill().children(|ui| {
            ui.column().w_fill().p(12).gap(10).children(|ui| match self.panel {
                Panel::New | Panel::Invite => {
                    let group = if self.panel == Panel::Invite {
                        self.sel.and_then(|id| self.node.rooms.get(&id)).cloned()
                    } else {
                        None
                    };
                    if group.is_none() {
                        ui.column()
                            .w_fill()
                            .p(16)
                            .gap(8)
                            .rounded(16)
                            .bg(pal.card_bg)
                            .border(1, pal.border)
                            .children(|ui| {
                                ui.text("群名称").font_semibold().text_sm();
                                ui.text_input(&mut self.group_name)
                                    .aria_label("群名称")
                                    .placeholder("输入群名称（选填）")
                                    .max_length(40)
                                    .w_fill();
                            });
                    }
                    let mut peers = self
                        .node
                        .peers
                        .iter()
                        .filter(|(id, p)| {
                            p.online() && group.as_ref().is_none_or(|g| !g.members.contains_key(id))
                        })
                        .map(|(id, p)| (*id, p.name.clone()))
                        .collect::<Vec<_>>();
                    peers.sort_by_key(|p| p.1.clone());
                    if group.is_some() {
                        self.picked.retain(|id| peers.iter().any(|p| p.0 == *id));
                    }
                    ui.column()
                        .w_fill()
                        .p(16)
                        .gap(10)
                        .rounded(16)
                        .bg(pal.card_bg)
                        .border(1, pal.border)
                        .children(|ui| {
                            ui.text("选择在线联系人").font_semibold().text_sm();
                            if peers.is_empty() {
                                ui.text("没有可邀请的在线联系人").muted();
                            }
                            for (id, name) in peers {
                                let mut yes = self.picked.contains(&id);
                                ui.key(id, |ui| {
                                    ui.row()
                                        .w_fill()
                                        .px(10)
                                        .py(6)
                                        .rounded(11)
                                        .bg(if yes { pal.sel_bg } else { pal.hover_bg })
                                        .items_center()
                                        .children(|ui| {
                                            ui.checkbox(&mut yes, name);
                                        });
                                });
                                if yes {
                                    self.picked.insert(id);
                                } else {
                                    self.picked.remove(&id);
                                }
                            }
                        });
                    ui.row()
                        .w_fill()
                        .px(16)
                        .py(12)
                        .rounded(16)
                        .bg(pal.card_bg)
                        .border(1, pal.border)
                        .items_center()
                        .justify_between()
                        .children(|ui| {
                            let n = self.picked.len();
                            if let Some(g) = &group {
                                let available = 24usize.saturating_sub(g.members.len());
                                ui.text(format!("已选 {n} 人 · 可邀请 {available} 人"))
                                    .muted();
                                if ui
                                    .button("确认邀请")
                                    .icon(I::UserPlus)
                                    .primary()
                                    .disabled(n == 0 || n > available)
                                    .clicked()
                                {
                                    match self.node.edit_room(
                                        g.id,
                                        None,
                                        &self.picked.iter().copied().collect::<Vec<_>>(),
                                        false,
                                    ) {
                                        Ok(()) => {
                                            self.panel = Panel::Members;
                                            self.picked.clear();
                                            self.notice.clear();
                                        }
                                        Err(e) => self.notice = e.to_string(),
                                    }
                                }
                                return;
                            }
                            ui.text(if n < 2 {
                                "至少选择 2 位联系人".into()
                            } else {
                                format!("已选 {n} 人")
                            })
                            .muted();
                            if icon(ui, "创建群聊", I::Check, true, (2..=23).contains(&n)) {
                                match self.node.create_room(
                                    &self.group_name,
                                    &self.picked.iter().copied().collect::<Vec<_>>(),
                                ) {
                                    Ok(id) => {
                                        self.search.clear();
                                        self.select(id);
                                    }
                                    Err(e) => self.notice = e.to_string(),
                                }
                            }
                        });
                }
                Panel::Settings => {
                    // Profile & quick switches glass card
                    ui.column()
                        .w_fill()
                        .p(12)
                        .gap(8)
                        .rounded(16)
                        .bg(pal.card_bg)
                        .border(1, pal.border)
                        .children(|ui| {
                            ui.row().w_fill().gap(10).items_center().children(|ui| {
                                avatar(
                                    ui,
                                    self.node.id,
                                    &self.node.name,
                                    false,
                                    40,
                                    pal.dark,
                                    self.my_avatar.as_ref(),
                                );
                                if ui.button("更换头像").icon(I::Camera).small().clicked() {
                                    ui.show_file_dialog(
                                        "pick_avatar",
                                        cpui::FileDialog::open_file()
                                            .title("选择头像图片")
                                            .filter("图片文件", &["png", "jpg", "jpeg", "bmp", "gif"]),
                                    );
                                }
                                if self.my_avatar.is_some()
                                    && ui.button("恢复默认").ghost().small().clicked()
                                {
                                    self.prefs.has_avatar = false;
                                    if self.save_prefs() {
                                        self.my_avatar = None;
                                        self.node.avatar = None;
                                        let _ = std::fs::remove_file(self.root.join("avatar.rgba"));
                                        let _ = self.node.refresh();
                                        self.notice = "已恢复默认头像".into();
                                    }
                                }
                                ui.text("昵称").font_semibold();
                                let enter = ui.text_input(&mut self.nick).w_fill().submitted();
                                if icon(ui, "保存昵称", I::Check, true, true) || enter {
                                    match self.node.rename(&self.nick) {
                                        Ok(()) => self.panel = Panel::Chat,
                                        Err(e) => self.notice = e.to_string(),
                                    }
                                }
                            });
                            ui.row().w_fill().gap(18).items_center().children(|ui| {
                                let mut dark = self.prefs.dark;
                                if ui.switch(&mut dark, "深色曜石主题").changed() {
                                    self.prefs.dark = dark;
                                    self.save_prefs();
                                }
                                let mut sound = self.prefs.sound;
                                if ui.switch(&mut sound, "新消息提示音").changed() {
                                    self.prefs.sound = sound;
                                    self.save_prefs();
                                }
                            });
                            ui.row().w_fill().gap(8).items_center().children(|ui| {
                                let sound_label = match &self.prefs.custom_sound {
                                    Some(p) if p.is_file() => format!(
                                        "提示音：自定义（{}）",
                                        p.file_name()
                                            .and_then(|s| s.to_str())
                                            .unwrap_or("已上传")
                                    ),
                                    _ => "提示音：默认".into(),
                                };
                                ui.text(sound_label).text_sm().muted().w_fill().truncate();
                                if ui.button("试听").small().clicked() {
                                    platform::notify_incoming(
                                        true,
                                        self.prefs.custom_sound.as_deref(),
                                        &self.root,
                                    );
                                }
                                if ui.button("上传提示音").small().clicked() {
                                    ui.show_file_dialog(
                                        "pick_sound",
                                        cpui::FileDialog::open_file()
                                            .title("选择消息提示音")
                                            .filter("音频文件", &["mp3", "wav", "wma", "m4a"]),
                                    );
                                }
                                if self.prefs.custom_sound.is_some()
                                    && ui.button("恢复默认").small().ghost().clicked()
                                {
                                    self.prefs.custom_sound = None;
                                    if self.save_prefs() {
                                        self.notice = "已恢复默认提示音".into();
                                    }
                                }
                            });
                            ui.row().w_fill().gap(18).items_center().children(|ui| {
                                let mut autostart = self.prefs.autostart;
                                if ui.switch(&mut autostart, "开机自启动").changed() {
                                    let result = self.change_autostart(autostart);
                                    self.check(result);
                                }
                                if let Some(cmd) = &self.startup_command
                                    && !cmd.eq_ignore_ascii_case(&self.current_command)
                                {
                                    ui.text(cmd.trim_matches('"')).text_sm().muted().w_fill().truncate();
                                    if ui.button("改用当前程序").small().clicked() {
                                        let result = self.change_autostart(true);
                                        self.check(result);
                                    }
                                }
                            });
                        });

                    // Optional LAN Encryption glass card
                    ui.column()
                        .w_fill()
                        .p(12)
                        .gap(6)
                        .rounded(16)
                        .bg(pal.card_bg)
                        .border(1, pal.border)
                        .children(|ui| {
                            ui.row().gap(6).items_center().children(|ui| {
                                ui.icon(if self.prefs.secret.is_empty() {
                                    I::Unlock
                                } else {
                                    I::ShieldCheck
                                })
                                .size(15)
                                .text_color(pal.accent);
                                ui.text("局域网传输加密（可选）").font_semibold();
                                ui.text("留空明文互通，设相同口令自动加密")
                                    .text_sm()
                                    .muted();
                            });
                            ui.row().w_fill().gap(8).items_center().children(|ui| {
                                let enter = ui
                                    .text_input(&mut self.secret_draft)
                                    .placeholder("输入共享加密口令（留空关闭）")
                                    .password()
                                    .revealable()
                                    .w_fill()
                                    .submitted();
                                if ui.button("应用口令").primary().clicked() || enter {
                                    self.prefs.secret = self.secret_draft.trim().to_string();
                                    if self.save_prefs() {
                                        self.files.set_secret(&self.prefs.secret);
                                        self.notice = if self.prefs.secret.is_empty() {
                                            "已关闭局域网传输加密".into()
                                        } else {
                                            "已启用局域网共享口令加密".into()
                                        };
                                    }
                                }
                            });
                        });

                    // Cross-subnet manual IP discovery glass card
                    ui.row()
                        .w_fill()
                        .px(12)
                        .py(10)
                        .gap(8)
                        .rounded(16)
                        .bg(pal.card_bg)
                        .border(1, pal.border)
                        .items_center()
                        .children(|ui| {
                            ui.icon(I::Users).size(15).text_color(pal.accent);
                            ui.text("跨网段发现").font_semibold();
                            let enter = ui
                                .text_input(&mut self.probe_ip)
                                .placeholder("输入对方 IP（如 172.16.1.20）")
                                .w_fill()
                                .submitted();
                            if ui.button("探测").primary().clicked() || enter {
                                match self.node.probe_ip(&self.probe_ip) {
                                    Ok(addr) => {
                                        self.probe_ip.clear();
                                        self.notice = format!("已向 {addr} 发送探测，对方在线后将自动加入并同步邻居");
                                    }
                                    Err(e) => self.notice = e.to_string(),
                                }
                            }
                        });

                    // Storage & Backup glass card
                    ui.column()
                        .w_fill()
                        .p(12)
                        .gap(10)
                        .rounded(16)
                        .bg(pal.card_bg)
                        .border(1, pal.border)
                        .children(|ui| {
                            for (idx, (key, label, path)) in [
                                ("chatdir", "聊天记录", &self.prefs.chats),
                                ("filedir", "接收文件", &self.prefs.downloads),
                            ]
                            .into_iter()
                            .enumerate()
                            {
                                if idx > 0 {
                                    ui.column()
                                        .w_fill()
                                        .h(1)
                                        .bg(pal.border_soft)
                                        .children(|_| {});
                                }
                                ui.row().w_fill().gap(8).items_center().children(|ui| {
                                    ui.text(label).font_semibold();
                                    let display = path.display().to_string();
                                    ui.text(display.trim_start_matches(r"\\?\"))
                                        .w_fill()
                                        .text_sm()
                                        .muted()
                                        .truncate()
                                        .tooltip(&display);
                                    if icon(
                                        ui,
                                        &format!("更改{label}目录"),
                                        I::Folder,
                                        false,
                                        true,
                                    ) {
                                        ui.show_file_dialog(
                                            key,
                                            cpui::FileDialog::open_folder()
                                                .title(format!("选择{label}目录"))
                                                .directory(path),
                                        );
                                    }
                                });
                            }
                            ui.column()
                                .w_fill()
                                .h(1)
                                .bg(pal.border_soft)
                                .children(|_| {});
                            ui.row()
                                .w_fill()
                                .justify_between()
                                .items_center()
                                .children(|ui| {
                                    ui.text("记录备份与恢复 (.linyu)").font_semibold();
                                    ui.row().gap(8).children(|ui| {
                                        if ui.button("导出备份").icon(I::Upload).clicked() {
                                            ui.show_file_dialog(
                                                "export_hist",
                                                cpui::FileDialog::save_file()
                                                    .title("导出聊天记录备份")
                                                    .file_name("邻语聊天记录.linyu"),
                                            );
                                        }
                                        if ui.button("恢复备份").icon(I::Download).clicked() {
                                            ui.show_file_dialog(
                                                "import_hist",
                                                cpui::FileDialog::open_file()
                                                    .title("选择邻语备份文件"),
                                            );
                                        }
                                    });
                                });
                        });

                    // Danger zone glass card
                    ui.row()
                        .w_fill()
                        .px(12)
                        .py(10)
                        .rounded(16)
                        .bg(pal.card_bg)
                        .border(1, c(0xef4444).alpha(0.28))
                        .items_center()
                        .justify_between()
                        .children(|ui| {
                            ui.text("数据清理").font_semibold();
                            ui.row().gap(8).children(|ui| {
                                if ui
                                    .button("清除已下载文件")
                                    .icon(I::Folder)
                                    .clicked()
                                {
                                    self.clear_files_request = true;
                                    ui.open_dialog("erase-files");
                                }
                                if ui
                                    .button("清空全部聊天记录")
                                    .icon(I::Trash)
                                    .danger()
                                    .clicked()
                                {
                                    self.clear_request = Some(None);
                                    ui.open_dialog("erase");
                                }
                            });
                        });
                }
                Panel::Members => {
                    if let Some(g) = self.sel.and_then(|id| self.node.rooms.get(&id)).cloned() {
                        ui.column()
                            .w_fill()
                            .p(16)
                            .gap(8)
                            .rounded(16)
                            .bg(pal.card_bg)
                            .border(1, pal.border)
                            .children(|ui| {
                                ui.text("群名称").font_semibold();
                                ui.row().w_fill().gap(8).items_center().children(|ui| {
                                    let enter = ui
                                        .text_input(&mut self.group_name)
                                        .aria_label("群名称")
                                        .max_length(40)
                                        .w_fill()
                                        .submitted();
                                    let changed = self.group_name.trim() != g.title
                                        && !self.group_name.trim().is_empty();
                                    if icon(ui, "保存群名", I::Check, true, changed)
                                        || (enter && changed)
                                    {
                                        let result = self.node.edit_room(
                                            g.id,
                                            Some(&self.group_name),
                                            &[],
                                            false,
                                        );
                                        if result.is_ok() {
                                            self.group_name = self.group_name.trim().into();
                                            self.notice = "群名已保存".into();
                                        }
                                        self.check(result);
                                    }
                                });
                            });

                        ui.column()
                            .w_fill()
                            .p(16)
                            .gap(12)
                            .rounded(16)
                            .bg(pal.card_bg)
                            .border(1, pal.border)
                            .children(|ui| {
                                ui.row()
                                    .w_fill()
                                    .items_center()
                                    .justify_between()
                                    .children(|ui| {
                                        ui.text(format!("群成员 · {}", g.members.len()))
                                            .font_semibold();
                                        if ui
                                            .button("邀请成员")
                                            .icon(I::UserPlus)
                                            .primary()
                                            .disabled(g.members.len() >= 24)
                                            .clicked()
                                        {
                                            self.picked.clear();
                                            self.notice.clear();
                                            self.panel = Panel::Invite;
                                        }
                                    });
                                for (&id, n) in &g.members {
                                    ui.row()
                                        .w_fill()
                                        .px(10)
                                        .py(6)
                                        .gap(10)
                                        .rounded(12)
                                        .bg(pal.hover_bg)
                                        .items_center()
                                        .children(|ui| {
                                            avatar(
                                                ui,
                                                id,
                                                n,
                                                false,
                                                32,
                                                pal.dark,
                                                self.avatar_for(id, false),
                                            );
                                            ui.text(n).font_medium();
                                        });
                                }
                            });

                        ui.row()
                            .w_fill()
                            .px(16)
                            .py(10)
                            .rounded(16)
                            .bg(pal.card_bg)
                            .border(1, c(0xef4444).alpha(0.28))
                            .justify_end()
                            .children(|ui| {
                                if ui.button("退出群聊").icon(I::LogOut).danger().clicked() {
                                    self.leave_target = Some(g.id);
                                    ui.open_dialog("leave-room");
                                }
                            });
                    }
                }
                Panel::Transfers => {
                    let list = self.files.transfers().to_vec();
                    if list.is_empty() {
                        ui.column()
                            .w_fill()
                            .p(28)
                            .gap(8)
                            .items_center()
                            .rounded(16)
                            .bg(pal.card_bg)
                            .border(1, pal.border)
                            .children(|ui| {
                                ui.icon(I::ArrowLeftRight).size(32).text_color(pal.muted);
                                ui.text("暂无本次运行的文件传输记录").muted();
                            });
                    } else {
                        for rec in list {
                            ui.column()
                                .w_fill()
                                .p(14)
                                .gap(8)
                                .rounded(16)
                                .bg(pal.card_bg)
                                .border(1, pal.border)
                                .children(|ui| {
                                    ui.row().w_fill().gap(10).items_center().children(|ui| {
                                        ui.column()
                                            .size(38, 38)
                                            .rounded(11)
                                            .center()
                                            .bg(pal.sel_bg)
                                            .children(|ui| {
                                                ui.icon(file_icon(&rec.name))
                                                    .size(20)
                                                    .text_color(pal.accent);
                                            });
                                        ui.column().w_fill().gap(2).children(|ui| {
                                            ui.text(&rec.name).font_semibold().truncate();
                                            let dir_label =
                                                if rec.outgoing { "已发送" } else { "接收" };
                                            let detail = match &rec.state {
                                                files::TransferState::Active => {
                                                    let (got, bps) = self.files.stats(rec.token);
                                                    let pct = if rec.size > 0 {
                                                        (got * 100 / rec.size).min(100)
                                                    } else {
                                                        100
                                                    };
                                                    format!(
                                                        "{dir_label}中 {pct}% · {}/s · {}",
                                                        files::format_size(bps),
                                                        files::format_size(rec.size)
                                                    )
                                                }
                                                files::TransferState::Done => format!(
                                                    "{dir_label}完成 · {}",
                                                    files::format_size(rec.size)
                                                ),
                                                files::TransferState::Cancelled => "已取消".into(),
                                                files::TransferState::Failed(e) => {
                                                    format!("失败：{e}")
                                                }
                                            };
                                            ui.text(detail).text_sm().muted();
                                        });
                                        if rec.state == files::TransferState::Active {
                                            if ui.button("取消").small().danger().clicked() {
                                                self.files.cancel(rec.token);
                                            }
                                        } else if let Some(path) = &rec.local_path {
                                            if mini_icon(ui, "打开文件", I::FileOpen) {
                                                let r = platform::open_file(path);
                                                self.check(r);
                                            }
                                            if mini_icon(ui, "打开所在目录", I::FolderOpen) {
                                                let r = platform::reveal_in_folder(path);
                                                self.check(r);
                                            }
                                        }
                                    });
                                    if rec.state == files::TransferState::Active {
                                        let (got, _) = self.files.stats(rec.token);
                                        let frac = if rec.size > 0 {
                                            (got as f64 / rec.size as f64).clamp(0.0, 1.0)
                                        } else {
                                            1.0
                                        };
                                        ui.progress(frac).w_fill();
                                    }
                                });
                        }
                    }
                }
                Panel::Search => {
                    if let Some(chat_id) = self.sel {
                        ui.column()
                            .w_fill()
                            .p(16)
                            .gap(10)
                            .rounded(16)
                            .bg(pal.card_bg)
                            .border(1, pal.border)
                            .children(|ui| {
                                ui.row().w_fill().gap(8).items_center().children(|ui| {
                                    let enter = ui
                                        .text_input(&mut self.history_query)
                                        .icon(I::Search)
                                        .placeholder("输入关键词搜索当前会话聊天记录")
                                        .clearable()
                                        .w_fill()
                                        .submitted();
                                    if ui.button("搜索").primary().clicked() || enter {
                                        let q = self.history_query.trim().to_string();
                                        if q.is_empty() {
                                            self.history_hits.clear();
                                        } else {
                                            match self.node.search_chat_messages(
                                                chat_id,
                                                &q,
                                                &self.prefs.secret,
                                                51,
                                            ) {
                                                Ok(hits) => self.history_hits = hits,
                                                Err(e) => self.notice = e.to_string(),
                                            }
                                        }
                                    }
                                });
                            });
                        if self.history_hits.is_empty() && !self.history_query.trim().is_empty() {
                            ui.text("没有匹配的聊天记录").muted();
                        }
                        let hits = self.history_hits.clone();
                        for (shown, stamp, pos) in hits {
                            let (_, tap) = ui
                                .column()
                                .w_fill()
                                .p(12)
                                .gap(4)
                                .rounded(14)
                                .bg(pal.card_bg)
                                .border(1, pal.border)
                                .hover(|s| s.bg(pal.sel_bg))
                                .children_with_response(|ui| {
                                    ui.text(stamp).text_size(11).muted();
                                    ui.text(shown).truncate();
                                });
                            if tap.hovered() {
                                ui.set_cursor(cpui::CursorIcon::Pointer);
                            }
                            if tap.clicked() {
                                self.page = pos / 10;
                                self.panel = Panel::Chat;
                            }
                        }
                    }
                }
                Panel::Forward => {
                    if let Some(payload) = self.forward_text.clone() {
                        let shown = files::Card::parse(&payload)
                            .map(|f| format!("[文件] {}", f.name))
                            .unwrap_or_else(|| payload.clone());
                        ui.column()
                            .w_fill()
                            .p(14)
                            .gap(4)
                            .rounded(14)
                            .bg(pal.sel_bg)
                            .border(1, pal.sel_border)
                            .children(|ui| {
                                ui.text("待转发内容").text_size(11).muted();
                                ui.text(shown).truncate();
                            });
                        let targets = self.rows();
                        for r in targets {
                            let (_, tap) = ui
                                .row()
                                .w_fill()
                                .px(14)
                                .py(10)
                                .gap(10)
                                .rounded(14)
                                .bg(pal.card_bg)
                                .border(1, pal.border)
                                .hover(|s| s.bg(pal.sel_bg))
                                .items_center()
                                .children_with_response(|ui| {
                                    avatar(
                                        ui,
                                        r.id,
                                        &r.name,
                                        r.room,
                                        32,
                                        pal.dark,
                                        self.avatar_for(r.id, r.room),
                                    );
                                    ui.text(&r.name).w_fill().font_medium();
                                    ui.icon(I::Send).size(15).text_color(pal.accent);
                                });
                            if tap.hovered() {
                                ui.set_cursor(cpui::CursorIcon::Pointer);
                            }
                            if tap.clicked() {
                                let sealed = net::manage::seal_text(&self.prefs.secret, &payload);
                                let res = self.node.send(r.id, &sealed);
                                self.check(res);
                                self.forward_text = None;
                                self.select(r.id);
                                self.notice = "消息已转发".into();
                                break;
                            }
                        }
                    }
                }
                Panel::Chat => {}
            });
        });
    }

    fn thread(&mut self, ui: &mut Ui<'_>, id: Uuid, pal: Palette) {
        let room = self.node.rooms.get(&id);
        let group = room.is_some();
        let peer_online = self.node.peers.get(&id).is_some_and(|p| p.online());
        let title = room
            .map(|g| g.title.clone())
            .unwrap_or_else(|| self.node.peers[&id].name.clone());
        let badge_text = room
            .map(|g| format!("{} 人群聊", g.members.len()))
            .unwrap_or_else(|| if peer_online { "在线".into() } else { "离线".into() });
        let is_pinned = self.prefs.pinned.contains(&id);
        let is_muted = self.prefs.muted.contains(&id);

        // Floating frosted glass chat header
        ui.column().w_fill().px(12).pt(12).children(|ui| {
            ui.row()
                .w_fill()
                .h(56)
                .px(14)
                .items_center()
                .gap(8)
                .rounded(16)
                .bg(pal.header_bg)
                .border(1, pal.border)
                .children(|ui| {
                    avatar(
                        ui,
                        id,
                        &title,
                        group,
                        34,
                        pal.dark,
                        self.avatar_for(id, group),
                    );
                    ui.column().w_fill().gap(2).children(|ui| {
                        ui.row().gap(8).items_center().children(|ui| {
                            ui.heading(&title).truncate();
                            pill_tag(ui, &badge_text, !group && peer_online, pal.dark);
                            if !self.prefs.secret.is_empty() {
                                ui.icon(I::Lock)
                                    .size(13)
                                    .text_color(pal.accent)
                                    .tooltip("已启用共享口令加密");
                            }
                        });
                    });
                    if icon(
                        ui,
                        if is_pinned { "取消置顶" } else { "置顶会话" },
                        I::Pin,
                        is_pinned,
                        true,
                    ) {
                        if is_pinned {
                            self.prefs.pinned.remove(&id);
                        } else {
                            self.prefs.pinned.insert(id);
                        }
                        self.save_prefs();
                    }
                    if icon(
                        ui,
                        if is_muted { "开启消息提醒" } else { "消息免打扰" },
                        if is_muted { I::BellOff } else { I::Bell },
                        is_muted,
                        true,
                    ) {
                        if is_muted {
                            self.prefs.muted.remove(&id);
                        } else {
                            self.prefs.muted.insert(id);
                        }
                        self.save_prefs();
                    }
                    if icon(ui, "搜索聊天记录", I::Search, false, true) {
                        self.history_query.clear();
                        self.history_hits.clear();
                        self.panel = Panel::Search;
                    }
                    if icon(ui, "清空此会话", I::Trash, false, true) {
                        self.clear_request = Some(Some(id));
                        ui.open_dialog("erase");
                    }
                    if group && ui.button("群聊管理").icon(I::Users).clicked() {
                        self.group_name = title.clone();
                        self.notice.clear();
                        self.panel = Panel::Members;
                    }
                });
        });

        let mut msgs = match self.node.history(id, self.page * 10) {
            Ok(v) => v,
            Err(e) => {
                self.notice = e.to_string();
                vec![]
            }
        };
        if msgs.len() > 10 || self.page > 0 {
            ui.row()
                .w_fill()
                .px(14)
                .py(6)
                .justify_between()
                .children(|ui| {
                    if icon(ui, "较早消息", I::ChevronUp, false, msgs.len() > 10) {
                        self.page += 1;
                    }
                    if icon(ui, "最近消息", I::ChevronDown, false, self.page > 0) {
                        self.page = 0;
                    }
                });
        }
        msgs.truncate(10);

        ui.key((id, self.page), |ui| {
            ui.scroll().fill().p(16).children(|ui| {
                ui.column().w_fill().gap(14).children(|ui| {
                    for m in msgs.iter().rev() {
                        let mine = m.mine;
                        let width = (ui.window_size().0 - 480.).clamp(160., 520.);
                        let who = if mine {
                            self.node.name.clone()
                        } else {
                            m.author
                                .clone()
                                .or_else(|| self.node.peers.get(&m.sender).map(|p| p.name.clone()))
                                .unwrap_or_default()
                        };
                        let sender = if mine { self.node.id } else { m.sender };
                        let card = files::Card::parse(&m.text);
                        let plain_text = if card.is_some() {
                            String::new()
                        } else {
                            net::manage::open_text(&self.prefs.secret, &m.text)
                        };

                        ui.key(m.id, |ui| {
                        ui.row()
                            .w_fill()
                            .gap(10)
                            .items_start()
                            .when(mine, |r| r.justify_end())
                            .children(|ui| {
                                if !mine {
                                    avatar(
                                        ui,
                                        sender,
                                        &who,
                                        false,
                                        34,
                                        pal.dark,
                                        self.avatar_for(sender, false),
                                    );
                                }
                                ui.column()
                                    .w_fill()
                                    .when(mine, |s| s.items_end())
                                    .when(!mine, |s| s.items_start())
                                    .gap(4)
                                    .children(|ui| {
                                        ui.row().gap(6).items_center().children(|ui| {
                                            if group && !mine {
                                                ui.text(m.author.as_deref().unwrap_or(""))
                                                    .font_semibold()
                                                    .text_sm();
                                            }
                                            ui.text(&m.stamp[6..]).text_size(11).muted();
                                            if mine {
                                                ui.icon(if m.status == 1 {
                                                    I::Check
                                                } else if m.status == 0 {
                                                    I::Clock
                                                } else {
                                                    I::Error
                                                })
                                                .size(13)
                                                .text_color(if m.status == 1 {
                                                    pal.accent
                                                } else if m.status < 0 {
                                                    c(0xef4444)
                                                } else {
                                                    pal.muted
                                                })
                                                .tooltip(if m.status == 1 {
                                                    "已送达"
                                                } else {
                                                    "未确认送达"
                                                });
                                            }
                                        });

        if let Some(ref f) = card
            && !mine
            && f.is_image()
            && !self.files.busy(f)
            && !self.auto_fetched.contains(&f.token)
            && self
                .files
                .resolve_local_path(f, &self.prefs.downloads, &self.root)
                .is_none()
        {
            if self.detached_window {
                self.auto_fetched.insert(f.token);
                let _ = ipc::send_to_main(
                    &self.root,
                    &ipc::IpcCmd::Receive {
                        card: f.clone(),
                        sender: m.sender,
                        target: None,
                    },
                );
            } else if let Some(peer) = self.node.peers.get(&m.sender) {
                self.auto_fetched.insert(f.token);
                self.files.receive(
                    f.clone(),
                    std::net::SocketAddr::new(peer.addr.ip(), PORT),
                    self.prefs.downloads.clone(),
                );
            }
        }
                                        // Message content: standalone image/video renders without bubble; text or captioned media uses bubble
                                        let card_for_menu = card.clone();
                                        let card_caption = card
                                            .as_ref()
                                            .map(|f| {
                                                net::manage::open_text(&self.prefs.secret, &f.caption)
                                            })
                                            .unwrap_or_default();
                                        let has_caption = !card_caption.trim().is_empty();
                                        let standalone_media = card.as_ref().is_some_and(|f| {
                                            (f.is_image() || f.is_video()) && !has_caption
                                        });
                                        let bubble_resp = if standalone_media {
                                            let f = card.unwrap();
                                            let busy = self.files.busy(&f);
                                            let local = self.files.resolve_local_path(
                                                &f,
                                                &self.prefs.downloads,
                                                &self.root,
                                            );
                                            if f.is_image() {
                                                if let Some((p, bmp)) = local.as_ref().and_then(
                                                    |p| {
                                                        self.decode_preview(f.token, p)
                                                            .map(|b| (p.clone(), b))
                                                    },
                                                ) {
                                                    let (bw, bh) = bmp.size();
                                                    let (dw, dh) = fit_size(bw, bh, 240., 220.);
                                                    let (img_resp, tap) = ui
                                                        .column()
                                                        .rounded(12)
                                                        .border(1, pal.border)
                                                        .children_with_response(|ui| {
                                                            ui.image(&bmp)
                                                                .alt(&f.name)
                                                                .size(dw, dh)
                                                                .response()
                                                        });
                                                    if img_resp.hovered() || tap.hovered() {
                                                        ui.set_cursor(cpui::CursorIcon::Pointer);
                                                    }
                                                    if img_resp.clicked() || tap.clicked() {
                                                        let r = platform::open_file(&p);
                                                        self.check(r);
                                                    }
                                                    tap
                                                } else {
                                                    let (_, tap) = ui
                                                        .column()
                                                        .w(210)
                                                        .p(12)
                                                        .gap(8)
                                                        .rounded(12)
                                                        .bg(pal.card_bg)
                                                        .border(1, pal.border)
                                                        .children_with_response(|ui| {
                                                            ui.row().gap(10).items_center().children(
                                                                |ui| {
                                                                    ui.icon(I::FileImage)
                                                                        .size(22)
                                                                        .text_color(pal.accent);
                                                                    ui.column().w_fill().gap(2).children(
                                                                        |ui| {
                                                                            ui.text(&f.name)
                                                                                .font_medium()
                                                                                .truncate();
                                                                            ui.text(f.label())
                                                                                .text_sm()
                                                                                .muted();
                                                                        },
                                                                    );
                                                                    if busy {
                                                                        if icon(
                                                                            ui,
                                                                            "取消接收",
                                                                            I::Close,
                                                                            false,
                                                                            true,
                                                                        ) {
                                                                            self.files
                                                                                .cancel(f.token);
                                                                        }
                                                                    } else if !mine
                                                                        && icon(
                                                                            ui,
                                                                            "接收图片",
                                                                            I::Download,
                                                                            true,
                                                                            true,
                                                                        )
                                                                    {
                                                                        if let Some(peer) =
                                                                            self.node
                                                                                .peers
                                                                                .get(&m.sender)
                                                                        {
                                                                            self.files.receive(
                                                                                f.clone(),
                                                                                std::net::SocketAddr::new(
                                                                                    peer.addr.ip(),
                                                                                    PORT,
                                                                                ),
                                                                                self.prefs
                                                                                    .downloads
                                                                                    .clone(),
                                                                            );
                                                                        } else {
                                                                            self.notice = "未发现发送方，请刷新在线用户".into();
                                                                        }
                                                                    }
                                                                },
                                                            );
                                                            if busy {
                                                                let (got, _) =
                                                                    self.files.stats(f.token);
                                                                let frac = if f.size > 0 {
                                                                    (got as f64 / f.size as f64)
                                                                        .clamp(0.0, 1.0)
                                                                } else {
                                                                    1.0
                                                                };
                                                                ui.progress(frac).w_fill();
                                                            }
                                                        });
                                                    tap
                                                }
                                            } else {
                                                // Standalone video poster card (no chat bubble)
                                                let (_, tap) = ui
                                                    .column()
                                                    .w(224)
                                                    .p(12)
                                                    .gap(10)
                                                    .rounded(12)
                                                    .bg(c(0x0f172a).alpha(0.92))
                                                    .border(1, white(0.16))
                                                    .children_with_response(|ui| {
                                                        ui.column()
                                                            .w_fill()
                                                            .h(78)
                                                            .center()
                                                            .children(|ui| {
                                                                ui.column()
                                                                    .size(44, 44)
                                                                    .rounded(22)
                                                                    .center()
                                                                    .bg(white(0.18))
                                                                    .border(1, white(0.32))
                                                                    .children(|ui| {
                                                                        ui.icon(if busy {
                                                                            I::Close
                                                                        } else if local.is_some()
                                                                            || mine
                                                                        {
                                                                            I::FileVideo
                                                                        } else {
                                                                            I::Download
                                                                        })
                                                                        .size(22)
                                                                        .text_color(c(0xffffff));
                                                                    });
                                                            });
                                                        ui.row().w_fill().gap(6).items_center().children(
                                                            |ui| {
                                                                ui.text(&f.name)
                                                                    .w_fill()
                                                                    .text_sm()
                                                                    .font_medium()
                                                                    .text_color(c(0xf8fafc))
                                                                    .truncate();
                                                                ui.text(f.label())
                                                                    .text_size(11)
                                                                    .text_color(white(0.72));
                                                            },
                                                        );
                                                        if busy {
                                                            let (got, _) =
                                                                self.files.stats(f.token);
                                                            let frac = if f.size > 0 {
                                                                (got as f64 / f.size as f64)
                                                                    .clamp(0.0, 1.0)
                                                            } else {
                                                                1.0
                                                            };
                                                            ui.progress(frac).w_fill();
                                                        }
                                                    });
                                                if tap.clicked() {
                                                    if busy {
                                                        self.files.cancel(f.token);
                                                    } else if let Some(ref p) = local {
                                                        let r = platform::open_file(p);
                                                        self.check(r);
                                                    } else if !mine {
                                                        if let Some(peer) =
                                                            self.node.peers.get(&m.sender)
                                                        {
                                                            self.files.receive(
                                                                f.clone(),
                                                                std::net::SocketAddr::new(
                                                                    peer.addr.ip(),
                                                                    PORT,
                                                                ),
                                                                self.prefs.downloads.clone(),
                                                            );
                                                        } else {
                                                            self.notice =
                                                                "未发现发送方，请刷新在线用户"
                                                                    .into();
                                                        }
                                                    }
                                                }
                                                if tap.hovered() {
                                                    ui.set_cursor(cpui::CursorIcon::Pointer);
                                                }
                                                tap
                                            }
                                        } else if card.is_none() {
                                            ui.column()
                                                .max_w(width)
                                                .px(14)
                                                .py(10)
                                                .rounded(16)
                                                .border(
                                                    1,
                                                    if mine { white(0.28) } else { pal.border },
                                                )
                                                .when(mine, |b| {
                                                    b.shadow(10, 3, pal.accent.alpha(0.22))
                                                })
                                                .bg(if mine {
                                                    pal.accent
                                                } else {
                                                    pal.bubble_other
                                                })
                                                .children(|ui| {
                                                    ui.text(&plain_text)
                                                        .text_color(if mine {
                                                            c(0xffffff)
                                                        } else {
                                                            pal.ink
                                                        })
                                                        .selectable()
                                                        .response()
                                                })
                                        } else {
                                            let (_, resp) = ui
                                                .column()
                                                .max_w(width)
                                                .px(14)
                                                .py(10)
                                                .gap(8)
                                                .rounded(16)
                                                .border(
                                                    1,
                                                    if mine { white(0.28) } else { pal.border },
                                                )
                                                .when(mine, |b| {
                                                    b.shadow(10, 3, pal.accent.alpha(0.22))
                                                })
                                                .bg(if mine {
                                                    pal.accent
                                                } else {
                                                    pal.bubble_other
                                                })
                                                .children_with_response(|ui| {
                                                    if let Some(f) = card {
                                                        let busy = self.files.busy(&f);
                                                        let local = self.files.resolve_local_path(
                                                            &f,
                                                            &self.prefs.downloads,
                                                            &self.root,
                                                        );
                                                        let mut media_shown = false;
                                                        if f.is_image()
                                                            && let Some(ref p) = local
                                                            && let Some(bmp) =
                                                                self.decode_preview(f.token, p)
                                                        {
                                                            let (bw, bh) = bmp.size();
                                                            let (dw, dh) =
                                                                fit_size(bw, bh, 220., 180.);
                                                            let (img_resp, tap) = ui
                                                                .column()
                                                                .rounded(10)
                                                                .children_with_response(|ui| {
                                                                    ui.image(&bmp)
                                                                        .alt(&f.name)
                                                                        .size(dw, dh)
                                                                        .response()
                                                                });
                                                            if img_resp.hovered() || tap.hovered() {
                                                                ui.set_cursor(
                                                                    cpui::CursorIcon::Pointer,
                                                                );
                                                            }
                                                            if img_resp.clicked() || tap.clicked() {
                                                                let r = platform::open_file(p);
                                                                self.check(r);
                                                            }
                                                            media_shown = true;
                                                        }
                                                        if !media_shown {
                                                            ui.row().gap(12).items_center().children(
                                                                |ui| {
                                                                    ui.column()
                                                                        .size(40, 40)
                                                                        .rounded(12)
                                                                        .center()
                                                                        .bg(if mine {
                                                                            white(0.22)
                                                                        } else {
                                                                            pal.sel_bg
                                                                        })
                                                                        .children(|ui| {
                                                                            ui.icon(file_icon(
                                                                                &f.name,
                                                                            ))
                                                                            .size(22)
                                                                            .text_color(if mine {
                                                                                c(0xffffff)
                                                                            } else {
                                                                                pal.accent
                                                                            });
                                                                        });
                                                                    ui.column().gap(3).children(
                                                                        |ui| {
                                                                            ui.text(&f.name)
                                                                                .font_semibold()
                                                                                .text_color(
                                                                                    if mine {
                                                                                        c(0xffffff)
                                                                                    } else {
                                                                                        pal.ink
                                                                                    },
                                                                                );
                                                                            let sub = if busy {
                                                                                let (got, bps) =
                                                                                    self.files
                                                                                        .stats(
                                                                                            f.token,
                                                                                        );
                                                                                let pct =
                                                                                    if f.size > 0 {
                                                                                        (got * 100
                                                                                            / f.size)
                                                                                            .min(100)
                                                                                    } else {
                                                                                        100
                                                                                    };
                                                                                format!(
                                                                                    "{pct}% · {}/s · {}",
                                                                                    files::format_size(
                                                                                        bps
                                                                                    ),
                                                                                    f.label()
                                                                                )
                                                                            } else if local
                                                                                .is_some()
                                                                            {
                                                                                format!(
                                                                                    "{} · 已就绪",
                                                                                    f.label()
                                                                                )
                                                                            } else {
                                                                                f.label()
                                                                            };
                                                                            ui.text(sub)
                                                                                .text_sm()
                                                                                .text_color(
                                                                                    if mine {
                                                                                        white(0.84)
                                                                                    } else {
                                                                                        pal.muted
                                                                                    },
                                                                                );
                                                                        },
                                                                    );
                                                                    if busy {
                                                                        if icon(
                                                                            ui,
                                                                            "取消接收",
                                                                            I::Close,
                                                                            false,
                                                                            true,
                                                                        ) {
                                                                            self.files
                                                                                .cancel(f.token);
                                                                        }
                                                                    } else if let Some(ref p) =
                                                                        local
                                                                    {
                                                                        if icon(
                                                                            ui,
                                                                            "打开文件",
                                                                            I::FileOpen,
                                                                            false,
                                                                            true,
                                                                        ) {
                                                                            let r =
                                                                                platform::open_file(
                                                                                    p,
                                                                                );
                                                                            self.check(r);
                                                                        }
                                                                    } else if !mine
                                                                        && icon(
                                                                            ui,
                                                                            "接收文件",
                                                                            I::Download,
                                                                            true,
                                                                            true,
                                                                        )
                                                                    {
                                                                        if let Some(peer) =
                                                                            self.node
                                                                                .peers
                                                                                .get(&m.sender)
                                                                        {
                                                                            self.files.receive(
                                                                                f.clone(),
                                                                                std::net::SocketAddr::new(
                                                                                    peer.addr.ip(),
                                                                                    PORT,
                                                                                ),
                                                                                self.prefs
                                                                                    .downloads
                                                                                    .clone(),
                                                                            );
                                                                        } else {
                                                                            self.notice = "未发现发送方，请刷新在线用户".into();
                                                                        }
                                                                    }
                                                                },
                                                            );
                                                        }
                                                        if busy {
                                                            let (got, _) =
                                                                self.files.stats(f.token);
                                                            let frac = if f.size > 0 {
                                                                (got as f64 / f.size as f64)
                                                                    .clamp(0.0, 1.0)
                                                            } else {
                                                                1.0
                                                            };
                                                            ui.progress(frac).w_fill();
                                                        }
                                                        if has_caption {
                                                            ui.text(&card_caption)
                                                                .text_color(if mine {
                                                                    c(0xffffff)
                                                                } else {
                                                                    pal.ink
                                                                })
                                                                .selectable();
                                                        }
                                                    } else {
                                                        ui.text(&plain_text)
                                                            .text_color(if mine {
                                                                c(0xffffff)
                                                            } else {
                                                                pal.ink
                                                            })
                                                            .selectable();
                                                    }
                                                });
                                            resp
                                        };
                                        ui.context_menu(&bubble_resp).children(|ui| {
                                            if let Some(ref f) = card_for_menu {
                                                let local = self.files.resolve_local_path(
                                                    f,
                                                    &self.prefs.downloads,
                                                    &self.root,
                                                );
                                                let busy = self.files.busy(f);
                                                if let Some(ref p) = local {
                                                    if ui.menu_item("打开").icon(I::FileOpen).clicked() {
                                                        let r = platform::open_file(p);
                                                        self.check(r);
                                                    }
                                                    if ui
                                                        .menu_item("在文件夹中显示")
                                                        .icon(I::FolderOpen)
                                                        .clicked()
                                                    {
                                                        let r = platform::reveal_in_folder(p);
                                                        self.check(r);
                                                    }
                                                } else if !mine && !busy {
                                                    if ui.menu_item("下载").icon(I::Download).clicked() {
                                                        if let Some(peer) =
                                                            self.node.peers.get(&m.sender)
                                                        {
                                                            self.files.receive(
                                                                f.clone(),
                                                                std::net::SocketAddr::new(
                                                                    peer.addr.ip(),
                                                                    PORT,
                                                                ),
                                                                self.prefs.downloads.clone(),
                                                            );
                                                        } else {
                                                            self.notice =
                                                                "未发现发送方，请刷新在线用户".into();
                                                        }
                                                    }
                                                }
                                                if ui
                                                    .menu_item("另存为...")
                                                    .icon(I::Save)
                                                    .clicked()
                                                {
                                                    let peer_addr = self
                                                        .node
                                                        .peers
                                                        .get(&m.sender)
                                                        .map(|p| {
                                                            std::net::SocketAddr::new(
                                                                p.addr.ip(),
                                                                PORT,
                                                            )
                                                        });
                                                    self.save_as_target =
                                                        Some((f.clone(), local.clone(), peer_addr));
                                                    ui.show_file_dialog(
                                                        "save_as",
                                                        cpui::FileDialog::save_file()
                                                            .title("文件另存为")
                                                            .file_name(&f.name),
                                                    );
                                                }
                                                ui.menu_separator();
                                                if ui.menu_item("引用回复").icon(I::Quote).clicked() {
                                                    self.reply_to = Some((
                                                        who.clone(),
                                                        format!("[文件] {}", f.name),
                                                    ));
                                                }
                                                ui.menu_separator();
                                                if ui
                                                    .menu_item("删除")
                                                    .icon(I::Trash)
                                                    .danger()
                                                    .clicked()
                                                {
                                                    self.delete_one_msg(id, m.id);
                                                }
                                            } else {
                                                if ui.menu_item("复制").icon(I::Copy).clicked() {
                                                    match platform::copy_text(&plain_text) {
                                                        Ok(()) => {
                                                            self.notice = "已复制到剪贴板".into()
                                                        }
                                                        Err(e) => self.notice = e.to_string(),
                                                    }
                                                }
                                                if ui.menu_item("引用回复").icon(I::Quote).clicked() {
                                                    let snippet: String =
                                                        plain_text.chars().take(48).collect();
                                                    self.reply_to = Some((who.clone(), snippet));
                                                }
                                                if !self.detached_window
                                                    && ui.menu_item("转发").icon(I::Share).clicked()
                                                {
                                                    self.forward_text = Some(plain_text.clone());
                                                    self.panel = Panel::Forward;
                                                }
                                                ui.menu_separator();
                                                if ui
                                                    .menu_item("删除")
                                                    .icon(I::Trash)
                                                    .danger()
                                                    .clicked()
                                                {
                                                    self.delete_one_msg(id, m.id);
                                                }
                                            }
                                        });
                                        if mine
                                            && m.status < 0
                                            && icon(ui, "重新发送", I::Refresh, false, true)
                                        {
                                            let r = self.node.retry(id, m.id, m.text.clone());
                                            self.check(r);
                                        }
                                    });
                                if mine {
                                    avatar(
                                        ui,
                                        sender,
                                        &who,
                                        false,
                                        34,
                                        pal.dark,
                                        self.my_avatar.as_ref(),
                                    );
                                }
                            });
                        });
                    }
                });
            });
        });

        // Optional Reply quote bar
        if let Some((ref who, ref snippet)) = self.reply_to.clone() {
            ui.column().w_fill().px(14).children(|ui| {
                ui.row()
                    .w_fill()
                    .px(12)
                    .py(6)
                    .gap(8)
                    .rounded(12)
                    .bg(pal.sel_bg)
                    .border(1, pal.sel_border)
                    .items_center()
                    .children(|ui| {
                        ui.icon(I::Quote).size(13).text_color(pal.accent);
                        ui.text(format!("回复 {who}：{snippet}"))
                            .w_fill()
                            .text_sm()
                            .truncate();
                        if mini_icon(ui, "取消引用", I::Close) {
                            self.reply_to = None;
                        }
                    });
            });
        }

        // Optional Emoji glass popover
        if self.emoji_open {
            ui.column().w_fill().px(14).pt(6).children(|ui| {
                ui.column()
                    .w_fill()
                    .p(10)
                    .gap(6)
                    .rounded(16)
                    .bg(pal.composer_bg)
                    .border(1, pal.border)
                    .children(|ui| {
                        for chunk in EMOJIS.chunks(8) {
                            ui.row().w_fill().gap(4).children(|ui| {
                                for &em in chunk {
                                    if ui.button(em).ghost().small().clicked() {
                                        self.drafts.entry(id).or_default().push_str(em);
                                    }
                                }
                            });
                        }
                    });
            });
        }

        // Support Ctrl+V pasting screenshots or files into the pending composer area (do not auto-send)
        if ui.raw_shortcut_pressed(cpui::Shortcut::command('v'))
            && platform::has_clipboard_attachments()
        {
            self.paste_attachments(id);
        }

        // WeChat-style composer: pending attachments + multiline input on top, emoji + folder icons on bottom-left, Send on bottom-right
        ui.column().w_fill().px(14).py(12).children(|ui| {
            ui.column()
                .w_fill()
                .px(14)
                .pt(12)
                .pb(10)
                .gap(8)
                .rounded(16)
                .bg(pal.composer_bg)
                .border(1, pal.border)
                .children(|ui| {
                    let pending_list = self.pending_files.get(&id).cloned().unwrap_or_default();
                    let mut remove_idx: Option<usize> = None;
                    if !pending_list.is_empty() {
                        ui.row().w_fill().gap(8).items_center().children(|ui| {
                            for (idx, path) in pending_list.iter().enumerate() {
                                let name = path
                                    .file_name()
                                    .and_then(|n| n.to_str())
                                    .unwrap_or("文件")
                                    .to_string();
                                let thumb = self.decode_pending_thumb(path);
                                ui.row()
                                    .px(6)
                                    .py(4)
                                    .gap(6)
                                    .rounded(10)
                                    .bg(pal.card_bg)
                                    .border(1, pal.border_soft)
                                    .items_center()
                                    .children(|ui| {
                                        if let Some(bmp) = thumb {
                                            let (bw, bh) = bmp.size();
                                            let (dw, dh) = fit_size(bw, bh, 56., 42.);
                                            ui.image(&bmp).size(dw, dh);
                                        } else {
                                            ui.icon(file_icon(&name))
                                                .size(16)
                                                .text_color(pal.accent);
                                            ui.column().max_w(110).children(|ui| {
                                                ui.text(&name).text_sm().truncate();
                                            });
                                        }
                                        if mini_icon(ui, "移除附件", I::Close) {
                                            remove_idx = Some(idx);
                                        }
                                    });
                            }
                        });
                    }
                    if let Some(idx) = remove_idx {
                        if let Some(list) = self.pending_files.get_mut(&id) {
                            if idx < list.len() {
                                list.remove(idx);
                            }
                            if list.is_empty() {
                                self.pending_files.remove(&id);
                            }
                        }
                    }

                    let (enter, draft_val, paste_files) = {
                        let d = self.drafts.entry(id).or_default();
                        let input = ui
                            .textarea(d)
                            .multiline(3)
                            .borderless()
                            .submit_on_enter()
                            .aria_label("消息")
                            .placeholder("输入消息，Enter 发送，Shift+Enter 换行，Ctrl+V 粘贴截图/文件")
                            .w_fill()
                            .response();
                        let mut paste_files = false;
                        let chosen = ui.context_menu(&input).children(|ui| {
                            use cpui::Shortcut;
                            let range = ui.text_selection(&input);
                            let empty = range.is_empty();
                            let cut = ui.menu_item("剪切").shortcut(Shortcut::command('x')).disabled(empty).clicked();
                            let copy = ui.menu_item("复制").shortcut(Shortcut::command('c')).disabled(empty).clicked();
                            let paste = ui.menu_item("粘贴").shortcut(Shortcut::command('v')).clicked();
                            let delete = ui.menu_item("删除").disabled(empty).clicked();
                            ui.menu_separator();
                            let all = ui.menu_item("全选").shortcut(Shortcut::command('a')).disabled(d.is_empty()).clicked();
                            if cut || copy {
                                ui.copy_text(&d[range.clone()]);
                            }
                            if all {
                                ui.set_text_selection(&input, 0..d.len());
                            } else if cut || delete || paste {
                                let replacement = if !paste {
                                    Some(String::new())
                                } else if platform::has_clipboard_attachments() {
                                    paste_files = true;
                                    None
                                } else {
                                    ui.clipboard_text().filter(|s| !s.is_empty())
                                };
                                if let Some(text) = replacement {
                                    let end = range.start + text.len();
                                    d.replace_range(range, &text);
                                    ui.set_text_selection(&input, end..end);
                                }
                            }
                            cut || copy || paste || delete || all
                        });
                        if chosen == Some(true) {
                            ui.focus(&input);
                        }
                        (input.submitted() && chosen.is_none(), d.clone(), paste_files)
                    };
                    if paste_files {
                        self.paste_attachments(id);
                    }
                    let has_pending = self
                        .pending_files
                        .get(&id)
                        .is_some_and(|list| !list.is_empty());
                    let can_send = !draft_val.trim().is_empty() || has_pending;
                    let mut send_clicked = false;
                    ui.row()
                        .w_fill()
                        .items_center()
                        .gap(4)
                        .children(|ui| {
                            if icon(ui, "表情", I::Smile, self.emoji_open, true) {
                                self.emoji_open = !self.emoji_open;
                            }
                            if icon(ui, "发送文件（支持多选）", I::Folder, false, true) {
                                self.attachment_for = Some(id);
                                ui.show_file_dialog(
                                    "attach",
                                    cpui::FileDialog::open_files().title("选择要发送的文件"),
                                );
                            }
                            ui.spacer();
                            send_clicked = ui
                                .button("发送")
                                .primary()
                                .disabled(!can_send)
                                .clicked();
                        });
                    if (send_clicked || enter) && can_send {
                        let pending = self.pending_files.remove(&id).unwrap_or_default();
                        let trimmed = draft_val.trim();
                        let raw = if trimmed.is_empty() {
                            String::new()
                        } else if let Some((who, snippet)) = self.reply_to.take() {
                            format!("「回复 {who}：{snippet}」\n{trimmed}")
                        } else {
                            draft_val.clone()
                        };
                        let sealed_text = if raw.is_empty() {
                            String::new()
                        } else {
                            net::manage::seal_text(&self.prefs.secret, &raw)
                        };
                        let mut sent_ok = true;
                        if !pending.is_empty() {
                            if pending.len() == 1 && !sealed_text.is_empty() {
                                sent_ok = self.send_files_with_caption(id, &pending, &sealed_text);
                            } else {
                                sent_ok = self.send_files_with_caption(id, &pending, "");
                                if !sealed_text.is_empty() {
                                    if let Err(e) = self.send_text_msg(id, &sealed_text) {
                                        self.notice = e.to_string();
                                        sent_ok = false;
                                    }
                                }
                            }
                        } else if !sealed_text.is_empty() {
                            if let Err(e) = self.send_text_msg(id, &sealed_text) {
                                self.notice = e.to_string();
                                sent_ok = false;
                            }
                        }
                        if sent_ok {
                            self.drafts.entry(id).or_default().clear();
                            self.page = 0;
                            self.emoji_open = false;
                            self.notice.clear();
                        }
                    }
                });
        });
    }

    pub fn layout(&mut self, ui: &mut Ui<'_>) {
        if self.theme_applied != Some(self.prefs.dark) {
            self.theme_applied = Some(self.prefs.dark);
            ui.set_appearance(if self.prefs.dark {
                Appearance::Dark
            } else {
                Appearance::Light
            });
        }

        if let Some((token, msg)) = self.files.status() {
            if !self.auto_fetched.contains(&token) || msg.contains("失败") {
                self.notice = msg;
            }
        }
        // Auto-dismiss AntD-style floating message after 4 seconds
        if self.notice.is_empty() {
            self.notice_seen.clear();
            self.notice_at = None;
        } else if self.notice != self.notice_seen {
            self.notice_seen = self.notice.clone();
            self.notice_at = Some(Instant::now());
        } else if self
            .notice_at
            .is_some_and(|t| t.elapsed() >= Duration::from_secs(4))
        {
            self.notice.clear();
            self.notice_seen.clear();
            self.notice_at = None;
        }
        for (key, chat) in [("chatdir", true), ("filedir", false)] {
            if let Some([p]) = ui.file_dialog_result(key) {
                match self.prefs.change(&mut self.node, p, chat) {
                    Ok(()) => self.notice = "存储目录已更新".into(),
                    Err(e) => self.notice = e.to_string(),
                }
            }
        }
        if let Some(paths) = ui.file_dialog_result("attach") {
            let list = paths.to_vec();
            if let Some(id) = self.attachment_for.take() {
                self.queue_files(id, &list);
            }
        }
        if let Some([p]) = ui.file_dialog_result("export_hist") {
            match self.node.export_history(p) {
                Ok(()) => self.notice = format!("聊天记录已导出至 {}", p.display()),
                Err(e) => self.notice = e.to_string(),
            }
        }
        if let Some([p]) = ui.file_dialog_result("import_hist") {
            match self.node.import_history(p) {
                Ok(n) => self.notice = format!("已恢复 {n} 条聊天记录"),
                Err(e) => self.notice = e.to_string(),
            }
        }
        if let Some([src]) = ui.file_dialog_result("pick_sound") {
            let imported = self.prefs.update(|prefs| {
                let dst = platform::import_notify_sound(src, &self.root)?;
                prefs.custom_sound = Some(dst.clone());
                Ok(dst)
            });
            match imported {
                Ok(dst) => {
                    platform::notify_incoming(true, Some(&dst), &self.root);
                    self.notice = "提示音已更新".into();
                }
                Err(e) => self.notice = e.to_string(),
            }
        }
        if let Some([src]) = ui.file_dialog_result("pick_avatar") {
            let dst = self.root.join("avatar.rgba");
            let imported = self.prefs.update(|prefs| {
                let bmp = platform::import_avatar(src, &dst)?;
                prefs.has_avatar = true;
                Ok(bmp)
            });
            match imported {
                Ok(bmp) => {
                    self.my_avatar = Some(bmp);
                    if !self.detached_window
                        && let Ok(tok) = self.files.share_avatar(&dst)
                    {
                        self.node.avatar = Some(tok);
                        let _ = self.node.refresh();
                    }
                    self.notice = "头像已更新".into();
                }
                Err(e) => self.notice = e.to_string(),
            }
        }
        if let Some([dest]) = ui.file_dialog_result("save_as") {
            let dest = dest.clone();
            if let Some((card, local, peer_addr)) = self.save_as_target.take() {
                if let Some(src) = local {
                    match std::fs::copy(&src, &dest) {
                        Ok(_) => self.notice = format!("已另存为：{}", dest.display()),
                        Err(e) => self.notice = format!("另存失败：{e}"),
                    }
                } else if let Some(addr) = peer_addr {
                    self.files.receive_as(card, addr, dest);
                } else {
                    self.notice = "未发现发送方，请刷新在线用户".into();
                }
            }
        }
        if let Some(id) = self
            .sel
            .filter(|_| self.panel == Panel::Chat && self.page == 0)
        {
            let r = self.node.read(id);
            self.check(r);
        }

        let pal = Palette::of(self.prefs.dark);

        ui.stack().fill().children(|ui| {
            let bg_img = if pal.dark {
                &self.water_dark
            } else {
                &self.water
            };
            ui.image(bg_img).size(Sizing::FILL, Sizing::FILL);
            ui.row().fill().p(10).gap(10).children(|ui| {
                if !self.detached_window {
                    self.sidebar(ui, pal);
                }
                // Floating main glass canvas
                ui.column()
                    .fill()
                    .rounded(20)
                    .bg(pal.canvas_bg)
                    .border(1, pal.border)
                    .children(|ui| {
                        if self.panel != Panel::Chat {
                            self.form(ui, pal);
                        } else if let Some(id) = self.sel {
                            self.thread(ui, id, pal);
                        } else {
                            // Modern Liquid Glass welcome empty state
                            ui.column().fill().center().children(|ui| {
                                ui.column()
                                    .px(36)
                                    .py(30)
                                    .gap(12)
                                    .items_center()
                                    .rounded(24)
                                    .bg(pal.card_bg)
                                    .border(1, pal.border)
                                    .children(|ui| {
                                        ui.canvas(110, 86).paint(|p| {
                                            use cpui::Rect;
                                            let back = c(0x7cc4ff).alpha(0.88);
                                            let front = pal.accent;
                                            p.rounded(Rect::new(45., 34., 47., 33.), 14., back);
                                            p.line((79., 61.), (84., 69.), 5., back);
                                            p.rounded(Rect::new(19., 16., 55., 39.), 16., front);
                                            p.line((33., 51.), (29., 58.), 5., front);
                                            p.rounded(
                                                Rect::new(26., 20., 41., 8.),
                                                4.,
                                                white(0.24),
                                            );
                                            for x in [34., 46., 58.] {
                                                p.rounded(
                                                    Rect::new(x, 33., 4.5, 4.5),
                                                    2.25,
                                                    white(0.96),
                                                );
                                            }
                                        });
                                        ui.heading("邻语");
                                        ui.text("局域网即时聊天 · 极速文件与文件夹快传")
                                            .text_sm()
                                            .muted();
                                    });
                            });
                        }
                    });
            });

            // AntD-style floating top-center message toast (zero layout footprint)
            if !self.notice.is_empty() {
                let text = self.notice.clone();
                let is_err = text.contains("失败")
                    || text.contains("无法")
                    || text.contains("无效")
                    || text.contains("未发现")
                    || text.contains("找不到")
                    || text.contains("超过")
                    || text.contains("不可用")
                    || text.contains("错误");
                let is_ok = !is_err
                    && (text.contains("已保存")
                        || text.contains("已更新")
                        || text.contains("已复制")
                        || text.contains("已清空")
                        || text.contains("已删除")
                        || text.contains("已恢复")
                        || text.contains("已导出")
                        || text.contains("已启用")
                        || text.contains("已发送")
                        || text.contains("已清除")
                        || text.contains("已另存")
                        || text.contains("已转发"));
                let (badge_icon, badge_color) = if is_err {
                    (I::Error, c(0xef4444))
                } else if is_ok {
                    (I::Success, c(0x10b981))
                } else {
                    (I::Info, pal.accent)
                };
                ui.column()
                    .w_fill()
                    .pt(18)
                    .items_center()
                    .children(|ui| {
                        ui.row()
                            .max_w(520)
                            .px(14)
                            .py(8)
                            .gap(8)
                            .rounded(14)
                            .items_center()
                            .bg(if pal.dark {
                                c(0x182742).alpha(0.96)
                            } else {
                                white(0.95)
                            })
                            .border(
                                1,
                                if is_err {
                                    c(0xef4444).alpha(0.35)
                                } else if is_ok {
                                    c(0x10b981).alpha(0.35)
                                } else {
                                    pal.sel_border
                                },
                            )
                            .shadow(
                                16,
                                6,
                                c(if pal.dark { 0x000000 } else { 0x0f2952 }).alpha(
                                    if pal.dark { 0.36 } else { 0.12 },
                                ),
                            )
                            .children(|ui| {
                                ui.icon(badge_icon).size(16).text_color(badge_color);
                                ui.text(&text).text_sm().font_medium().truncate();
                                if mini_icon(ui, "关闭提示", I::Close) {
                                    self.notice.clear();
                                    self.notice_seen.clear();
                                    self.notice_at = None;
                                }
                            });
                    });
            }
        });

        if let Some(id) = self.leave_target {
            if ui
                .alert_dialog("leave-room", "退出这个群聊？")
                .description("本机的群聊天记录将被删除，已下载的文件会保留。")
                .cancel("取消")
                .confirm("确认退出")
                .danger()
                .confirmed()
            {
                self.leave_target = None;
                let result = self.node.edit_room(id, None, &[], true);
                if result.is_ok() {
                    self.sel = None;
                    self.panel = Panel::Chat;
                    self.page = 0;
                    self.files.revoke(Some(id));
                    self.drafts.remove(&id);
                    self.picked.clear();
                    self.notice.clear();
                }
                self.check(result);
            }
        }
        if self.clear_files_request {
            if ui
                .alert_dialog("erase-files", "清除全部已下载文件？")
                .description("将删除“接收文件”目录中的所有文件，聊天记录会保留。")
                .cancel("取消")
                .confirm("确认清除")
                .danger()
                .confirmed()
            {
                match files::clear_downloads_dir(&self.prefs.downloads) {
                    Ok(n) => {
                        self.files.clear_downloaded();
                        self.previews.clear();
                        self.notice = if n == 0 {
                            "接收文件目录中暂无可清除的文件".into()
                        } else {
                            format!("已清除 {n} 个已下载文件")
                        };
                    }
                    Err(e) => self.notice = format!("清除失败：{e}"),
                }
                self.clear_files_request = false;
            }
        }
        if self.open_delete_dialog {
            self.open_delete_dialog = false;
            ui.open_dialog("delete-chat");
        }
        if let Some(target_id) = self.delete_chat_target {
            if ui
                .alert_dialog("delete-chat", "删除这个会话？")
                .description("将清空本机该会话的聊天记录并从会话列表中移除，已下载的文件会保留。")
                .cancel("取消")
                .confirm("确认删除")
                .danger()
                .confirmed()
            {
                let r = self.node.clear(Some(target_id));
                if r.is_ok() {
                    self.files.revoke(Some(target_id));
                    self.prefs.hidden.insert(target_id);
                    self.prefs.pinned.remove(&target_id);
                    if self.sel == Some(target_id) {
                        self.sel = None;
                    }
                    self.page = 0;
                    self.save_prefs();
                    self.notice = "已删除该会话".into();
                }
                self.check(r);
                self.delete_chat_target = None;
            }
        }
        if let Some(scope) = self.clear_request {
            if ui
                .alert_dialog(
                    "erase",
                    if scope.is_some() {
                        "清空此会话的聊天记录？"
                    } else {
                        "清空本机全部聊天记录？"
                    },
                )
                .description("无法撤销。已下载的文件和对方的记录不会删除。")
                .cancel("取消")
                .confirm("清空记录")
                .danger()
                .confirmed()
            {
                let r = if self.detached_window {
                    if let Some(cid) = scope {
                        ipc::send_to_main(&self.root, &ipc::IpcCmd::Clear { chat: cid })
                    } else {
                        Ok(())
                    }
                } else {
                    self.node.clear(scope)
                };
                if r.is_ok() {
                    self.files.revoke(scope);
                    self.page = 0;
                    self.notice = "聊天记录已清空".into();
                }
                self.check(r);
                self.clear_request = None;
            }
        }
    }
}
