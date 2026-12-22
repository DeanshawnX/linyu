//! Windows system tray icon and close-to-tray lifecycle management.
use std::{
    mem::zeroed,
    ptr,
    sync::{
        atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering},
        mpsc,
    },
    thread::{self, JoinHandle},
};
use windows_sys::{
    Win32::{
        Foundation::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Shell::{
                NIF_GUID, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
                Shell_NotifyIconW,
            },
            WindowsAndMessaging::*,
        },
    },
    core::{GUID, w},
};

const WM_TRAY: u32 = WM_APP + 1;
const WM_TRAY_NEW_MESSAGE: u32 = WM_APP + 2;
const WM_TRAY_CLEAR_MESSAGE: u32 = WM_APP + 3;
const NIM_MODIFY: u32 = 0x0000_0001;
const TRAY_UID: u32 = 1;
const ID_OPEN: usize = 1001;
const ID_QUIT: usize = 1002;
const BLINK_TIMER: usize = 1;

static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);
static TRAY_HWND: AtomicIsize = AtomicIsize::new(0);
static QUIT_REQUESTED: AtomicBool = AtomicBool::new(false);
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

fn tray_guid(path: &str) -> GUID {
    // Windows 将图标 GUID 与程序路径关联，同一路径升级时不能更换标识。
    const NAMESPACE: uuid::Uuid = uuid::uuid!("01a29b8e-7301-7421-a8c6-a45b37c815ce");
    GUID::from_u128(uuid::Uuid::new_v5(&NAMESPACE, path.to_lowercase().as_bytes()).as_u128())
}

fn has_legacy_icon(path: &str) -> bool {
    // 已有的数字 ID 继续沿用，避免升级后丢失常显偏好或出现第二条记录。
    let Ok(settings) = windows_registry::CURRENT_USER.open(r"Control Panel\NotifyIconSettings") else {
        return false;
    };
    let Ok(mut keys) = settings.keys() else {
        return false;
    };
    let path = path.to_lowercase();
    keys.any(|name| {
        let Ok(key) = settings.open(name) else { return false };
        key.get_u32("UID").ok() == Some(TRAY_UID)
            && key.get_type("IconGuid").is_err()
            && key.get_string("ExecutablePath").is_ok_and(|p| p.to_lowercase() == path)
    })
}

unsafe fn add_icon(nid: &mut NOTIFYICONDATAW) -> bool {
    unsafe {
        if Shell_NotifyIconW(NIM_ADD, nid) != 0 {
            return true;
        }
        if nid.uFlags & NIF_GUID == 0 {
            return false;
        }
        nid.uFlags &= !NIF_GUID;
        nid.guidItem = GUID::default();
        Shell_NotifyIconW(NIM_ADD, nid) != 0
    }
}

struct TrayState {
    nid: NOTIFYICONDATAW,
    normal_icon: HICON,
    owned_icon: HICON,
    blank_icon: HICON,
    blinking: bool,
}

pub struct Tray {
    tray_hwnd: AtomicIsize,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Tray {
    fn drop(&mut self) {
        let hwnd = self.tray_hwnd.swap(0, Ordering::SeqCst) as HWND;
        if !hwnd.is_null() {
            unsafe {
                PostMessageW(hwnd, WM_CANCELMODE, 0, 0);
                PostMessageW(hwnd, WM_CLOSE, 0, 0);
            }
        }
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}

pub fn is_quit_requested() -> bool {
    QUIT_REQUESTED.load(Ordering::SeqCst)
}

pub fn is_main_window_active() -> bool {
    let h = MAIN_HWND.load(Ordering::SeqCst) as HWND;
    !h.is_null() && unsafe { GetForegroundWindow() == h }
}

pub fn notify_new_message() {
    let h = TRAY_HWND.load(Ordering::SeqCst) as HWND;
    if !h.is_null() {
        unsafe {
            PostMessageW(h, WM_TRAY_NEW_MESSAGE, 0, 0);
        }
    }
}

pub fn clear_message_notification() {
    let h = TRAY_HWND.load(Ordering::SeqCst) as HWND;
    if !h.is_null() {
        unsafe {
            PostMessageW(h, WM_TRAY_CLEAR_MESSAGE, 0, 0);
        }
    }
}

pub fn hide_main_window() {
    let h = MAIN_HWND.load(Ordering::SeqCst) as HWND;
    if !h.is_null() {
        unsafe {
            ShowWindow(h, SW_HIDE);
        }
    }
}

pub fn show_main_window() {
    let h = MAIN_HWND.load(Ordering::SeqCst) as HWND;
    if !h.is_null() {
        unsafe {
            if IsIconic(h) != 0 {
                ShowWindow(h, SW_RESTORE);
            } else {
                ShowWindow(h, SW_SHOW);
            }
            SetForegroundWindow(h);
        }
    }
}

unsafe fn set_blinking(hwnd: HWND, state: &mut TrayState, enabled: bool) {
    unsafe {
        if enabled {
            if !state.blinking {
                state.blinking = true;
                if !state.blank_icon.is_null() {
                    state.nid.hIcon = state.blank_icon;
                    Shell_NotifyIconW(NIM_MODIFY, &state.nid);
                }
                SetTimer(hwnd, BLINK_TIMER, 420, None);
                let mut flash: FLASHWINFO = zeroed();
                flash.cbSize = size_of::<FLASHWINFO>() as u32;
                flash.hwnd = MAIN_HWND.load(Ordering::SeqCst) as HWND;
                flash.dwFlags = FLASHW_TRAY | FLASHW_TIMERNOFG;
                flash.uCount = u32::MAX;
                flash.dwTimeout = 0;
                FlashWindowEx(&flash);
            }
        } else if state.blinking {
            state.blinking = false;
            KillTimer(hwnd, BLINK_TIMER);
            state.nid.hIcon = state.normal_icon;
            Shell_NotifyIconW(NIM_MODIFY, &state.nid);
            let mut flash: FLASHWINFO = zeroed();
            flash.cbSize = size_of::<FLASHWINFO>() as u32;
            flash.hwnd = MAIN_HWND.load(Ordering::SeqCst) as HWND;
            flash.dwFlags = FLASHW_STOP;
            flash.uCount = 0;
            flash.dwTimeout = 0;
            FlashWindowEx(&flash);
        }
    }
}

unsafe fn create_blank_icon(hinstance: HINSTANCE) -> HICON {
    unsafe {
        let cx = GetSystemMetrics(SM_CXSMICON).max(16);
        let cy = GetSystemMetrics(SM_CYSMICON).max(16);
        let stride = (((cx as usize) + 15) / 16) * 2;
        let len = stride * (cy as usize);
        let and_mask = vec![0xFFu8; len];
        let xor_mask = vec![0x00u8; len];
        CreateIcon(
            hinstance,
            cx,
            cy,
            1,
            1,
            and_mask.as_ptr(),
            xor_mask.as_ptr(),
        )
    }
}

fn request_quit() {
    QUIT_REQUESTED.store(true, Ordering::SeqCst);
    let h = MAIN_HWND.load(Ordering::SeqCst) as HWND;
    if !h.is_null() {
        unsafe {
            PostMessageW(h, WM_CLOSE, 0, 0);
        }
    }
}

unsafe fn load_tray_icon(hinstance: HINSTANCE, main_hwnd: HWND) -> (HICON, HICON) {
    unsafe {
        let cx = GetSystemMetrics(SM_CXSMICON).max(16);
        let cy = GetSystemMetrics(SM_CYSMICON).max(16);
        let h = LoadImageW(
            hinstance,
            1 as *const u16,
            IMAGE_ICON,
            cx,
            cy,
            LR_DEFAULTCOLOR,
        ) as HICON;
        if !h.is_null() {
            return (h, h);
        }
        if !main_hwnd.is_null() {
            let small = SendMessageW(main_hwnd, WM_GETICON, ICON_SMALL as usize, 0) as HICON;
            if !small.is_null() {
                return (small, ptr::null_mut());
            }
            let big = SendMessageW(main_hwnd, WM_GETICON, ICON_BIG as usize, 0) as HICON;
            if !big.is_null() {
                return (big, ptr::null_mut());
            }
        }
        (LoadIconW(ptr::null_mut(), IDI_APPLICATION), ptr::null_mut())
    }
}

unsafe fn show_context_menu(tray_hwnd: HWND) {
    unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return;
        }
        AppendMenuW(menu, MF_STRING, ID_OPEN, w!("打开主窗口"));
        AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(menu, MF_STRING, ID_QUIT, w!("关闭应用"));

        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        SetForegroundWindow(tray_hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
            pt.x,
            pt.y,
            0,
            tray_hwnd,
            ptr::null(),
        );
        PostMessageW(tray_hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);

        match cmd as usize {
            ID_OPEN => show_main_window(),
            ID_QUIT => request_quit(),
            _ => {}
        }
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        let taskbar_created = TASKBAR_CREATED.load(Ordering::Relaxed);
        if taskbar_created != 0 && msg == taskbar_created {
            let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut TrayState;
            if !state_ptr.is_null() {
                add_icon(&mut (*state_ptr).nid);
            }
            return 0;
        }
        match msg {
            WM_TRAY => {
                let event = (lparam as u32) & 0xffff;
                match event {
                    WM_LBUTTONUP | WM_LBUTTONDBLCLK => show_main_window(),
                    WM_RBUTTONUP | WM_CONTEXTMENU => show_context_menu(hwnd),
                    _ => {}
                }
                0
            }
            WM_TRAY_NEW_MESSAGE => {
                let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut TrayState;
                if !state_ptr.is_null() {
                    set_blinking(hwnd, &mut *state_ptr, true);
                }
                0
            }
            WM_TRAY_CLEAR_MESSAGE => {
                let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut TrayState;
                if !state_ptr.is_null() {
                    set_blinking(hwnd, &mut *state_ptr, false);
                }
                0
            }
            WM_TIMER if wparam as usize == BLINK_TIMER => {
                let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut TrayState;
                if !state_ptr.is_null() {
                    let state = &mut *state_ptr;
                    if !state.blank_icon.is_null() {
                        state.nid.hIcon = if state.nid.hIcon == state.blank_icon {
                            state.normal_icon
                        } else {
                            state.blank_icon
                        };
                        Shell_NotifyIconW(NIM_MODIFY, &state.nid);
                    }
                }
                0
            }
            WM_CLOSE => {
                DestroyWindow(hwnd);
                0
            }
            WM_DESTROY => {
                let state_ptr = SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) as *mut TrayState;
                if !state_ptr.is_null() {
                    let state = Box::from_raw(state_ptr);
                    Shell_NotifyIconW(NIM_DELETE, &state.nid);
                    if !state.owned_icon.is_null() {
                        DestroyIcon(state.owned_icon);
                    }
                    if !state.blank_icon.is_null() {
                        DestroyIcon(state.blank_icon);
                    }
                }
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

pub fn start(main_hwnd: HWND) -> Option<Tray> {
    if main_hwnd.is_null() {
        return None;
    }
    QUIT_REQUESTED.store(false, Ordering::SeqCst);
    MAIN_HWND.store(main_hwnd as isize, Ordering::SeqCst);

    let (tx, rx) = mpsc::channel::<isize>();
    let main_raw = main_hwnd as isize;

    let handle = thread::Builder::new()
        .name("linyu-tray".into())
        .spawn(move || unsafe {
            let hinstance = GetModuleHandleW(ptr::null());
            let class_name = w!("Linyu.TrayWindow.1");
            let mut wc: WNDCLASSW = zeroed();
            wc.lpfnWndProc = Some(wnd_proc);
            wc.hInstance = hinstance;
            wc.lpszClassName = class_name;
            RegisterClassW(&wc);

            TASKBAR_CREATED.store(
                RegisterWindowMessageW(w!("TaskbarCreated")),
                Ordering::Relaxed,
            );

            let hwnd = CreateWindowExW(
                0,
                class_name,
                w!("LinyuTray"),
                WS_OVERLAPPED,
                0,
                0,
                0,
                0,
                ptr::null_mut(),
                ptr::null_mut(),
                hinstance,
                ptr::null(),
            );
            if hwnd.is_null() {
                let _ = tx.send(0);
                return;
            }

            let (icon, owned_icon) = load_tray_icon(hinstance, main_raw as HWND);
            let blank_icon = create_blank_icon(hinstance);
            let mut nid: NOTIFYICONDATAW = zeroed();
            nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = hwnd;
            nid.uID = TRAY_UID;
            nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            if let Ok(exe) = std::env::current_exe() {
                let path = exe.to_string_lossy();
                let path = path.trim_start_matches(r"\\?\");
                if !has_legacy_icon(path) {
                    nid.guidItem = tray_guid(path);
                    nid.uFlags |= NIF_GUID;
                }
            }
            nid.uCallbackMessage = WM_TRAY;
            nid.hIcon = icon;
            for (dst, src) in nid.szTip.iter_mut().zip("邻语".encode_utf16()) {
                *dst = src;
            }

            let state = Box::new(TrayState {
                nid,
                normal_icon: icon,
                owned_icon,
                blank_icon,
                blinking: false,
            });
            let state_ptr = Box::into_raw(state);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);

            if !add_icon(&mut (*state_ptr).nid) {
                let state = Box::from_raw(SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) as *mut TrayState);
                if !state.owned_icon.is_null() {
                    DestroyIcon(state.owned_icon);
                }
                if !state.blank_icon.is_null() {
                    DestroyIcon(state.blank_icon);
                }
                DestroyWindow(hwnd);
                let _ = tx.send(0);
                return;
            }

            let _ = tx.send(hwnd as isize);
            TRAY_HWND.store(hwnd as isize, Ordering::SeqCst);

            let mut msg: MSG = zeroed();
            while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            TRAY_HWND.store(0, Ordering::SeqCst);
        })
        .ok()?;

    let tray_hwnd = rx.recv().ok()?;
    if tray_hwnd == 0 {
        let _ = handle.join();
        return None;
    }

    Some(Tray {
        tray_hwnd: AtomicIsize::new(tray_hwnd),
        thread: Some(handle),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tray_identity_follows_install_path() {
        let id = tray_guid(r"C:\Apps\linyu.exe");
        assert_eq!(id.data1, tray_guid(r"c:\apps\LINYU.EXE").data1);
        assert_ne!(id.data1, tray_guid(r"D:\Apps\linyu.exe").data1);
    }

    #[test]
    fn blank_placeholder_icon_can_be_created_and_destroyed() {
        unsafe {
            let hinst = GetModuleHandleW(ptr::null());
            let icon = create_blank_icon(hinst);
            assert!(!icon.is_null(), "应成功创建透明占位图标");
            assert_ne!(DestroyIcon(icon), 0);
        }
    }
}
