//! Claim startup before opening the database or LAN socket. A window property identifies
//! our actual chat window even if the executable was renamed or moved between releases.
use std::{
    io, ptr,
    time::{Duration, Instant},
};
use windows_sys::{
    Win32::{Foundation::*, System::Threading::*, UI::WindowsAndMessaging::*},
    core::w,
};
const MARK: *const u16 = w!("Linyu.MainWindow.1");
pub struct Guard(HANDLE);
impl Drop for Guard {
    fn drop(&mut self) {
        unsafe {
            ReleaseMutex(self.0);
            CloseHandle(self.0);
        }
    }
}
struct Search {
    own: bool,
    window: HWND,
}
unsafe extern "system" fn candidate(h: HWND, data: LPARAM) -> i32 {
    unsafe {
        let s = &mut *(data as *mut Search);
        let mut pid = 0;
        GetWindowThreadProcessId(h, &mut pid);
        if (pid == std::process::id()) != s.own {
            return 1;
        }
        let mut title = [0u16; 32];
        let n = GetWindowTextW(h, title.as_mut_ptr(), 32) as usize;
        let title = &title[..n];
        if !(title.iter().copied().eq("邻语".encode_utf16())
            || title.iter().copied().eq("邻语 · 局域网通信".encode_utf16()))
        {
            return 1;
        }
        if GetPropW(h, MARK).is_null() {
            let mut class = [0u16; 32];
            let n = GetClassNameW(h, class.as_mut_ptr(), 32) as usize;
            if !class[..n].iter().copied().eq("Window Class".encode_utf16()) {
                return 1;
            }
            if !s.own {
                // 0.1/0.2/0.2.1 did not mark their window. Check the owner as well as its title.
                let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
                if process.is_null() {
                    return 1;
                }
                let mut path = [0u16; 32768];
                let mut len = path.len() as u32;
                let ok = QueryFullProcessImageNameW(process, 0, path.as_mut_ptr(), &mut len);
                CloseHandle(process);
                if ok == 0 {
                    return 1;
                }
                let path = String::from_utf16_lossy(&path[..len as usize]);
                let name = path.rsplit('\\').next().unwrap_or("");
                if name != "邻语.exe" && !name.eq_ignore_ascii_case("linyu.exe") {
                    return 1;
                }
            }
        }
        s.window = h;
        0
    }
}
fn window(own: bool) -> HWND {
    let mut s = Search {
        own,
        window: ptr::null_mut(),
    };
    unsafe { EnumWindows(Some(candidate), &mut s as *mut _ as isize) };
    s.window
}
pub fn mark() -> HWND {
    let h = window(true);
    if !h.is_null() {
        unsafe {
            SetPropW(h, MARK, 1usize as HANDLE);
        }
    }
    h
}
fn activate() -> bool {
    let h = window(false);
    if h.is_null() {
        return false;
    }
    unsafe {
        if IsIconic(h) != 0 {
            ShowWindowAsync(h, SW_RESTORE);
        } else if IsWindowVisible(h) == 0 {
            ShowWindowAsync(h, SW_SHOW);
        }
        if SetForegroundWindow(h) == 0 {
            let flash = FLASHWINFO {
                cbSize: size_of::<FLASHWINFO>() as u32,
                hwnd: h,
                dwFlags: FLASHW_TRAY,
                uCount: 3,
                dwTimeout: 0,
            };
            FlashWindowEx(&flash);
        }
    }
    true
}
pub fn enter() -> io::Result<Option<Guard>> {
    let h = unsafe { CreateMutexW(ptr::null(), 0, w!("Local\\Linyu.Desktop.Singleton.1")) };
    if h.is_null() {
        return Err(io::Error::last_os_error());
    }
    let start = Instant::now();
    loop {
        match unsafe { WaitForSingleObject(h, 60) } {
            WAIT_OBJECT_0 | WAIT_ABANDONED => {
                let guard = Guard(h);
                return Ok(if activate() { None } else { Some(guard) });
            }
            WAIT_TIMEOUT => {
                if activate() {
                    unsafe {
                        CloseHandle(h);
                    }
                    return Ok(None);
                }
                if start.elapsed() > Duration::from_secs(15) {
                    unsafe {
                        CloseHandle(h);
                    }
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "邻语仍在启动，主窗口尚未就绪",
                    ));
                }
            }
            _ => {
                let e = io::Error::last_os_error();
                unsafe {
                    CloseHandle(h);
                }
                return Err(e);
            }
        }
    }
}
