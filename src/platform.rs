use super::Result;
use std::{
    fs,
    path::{Path, PathBuf},
};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[cfg(windows)]
fn clean_win_path(path: &Path) -> String {
    let abs = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let s = abs.to_string_lossy();
    s.strip_prefix(r"\\?\").unwrap_or(&s).replace('/', "\\")
}

pub fn open_file(path: &Path) -> Result<()> {
    #[cfg(test)]
    {
        let _ = path;
        return Ok(());
    }
    #[cfg(all(windows, not(test)))]
    {
        let clean = clean_win_path(path);
        std::process::Command::new("cmd")
            .args(["/C", "start", "", &clean])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()?;
        Ok(())
    }
    #[cfg(all(not(windows), not(test)))]
    {
        let _ = path;
        Err("当前平台暂不支持直接打开".into())
    }
}

pub fn reveal_in_folder(path: &Path) -> Result<()> {
    #[cfg(windows)]
    {
        let clean = clean_win_path(path);
        std::process::Command::new("explorer.exe")
            .raw_arg(format!("/select,\"{clean}\""))
            .spawn()?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Err("当前平台暂不支持定位目录".into())
    }
}

const DEFAULT_NOTIFY_MP3: &[u8] = include_bytes!("../assets/chime.mp3");
const MAX_CUSTOM_SOUND_BYTES: u64 = 10 * 1024 * 1024;

pub fn import_notify_sound(src: &Path, root: &Path) -> Result<PathBuf> {
    let meta = fs::metadata(src).map_err(|_| "所选音频文件不存在或无法读取")?;
    if !meta.is_file() || meta.len() == 0 {
        return Err("请选择有效的音频文件".into());
    }
    if meta.len() > MAX_CUSTOM_SOUND_BYTES {
        return Err("提示音文件不能超过 10 MB".into());
    }
    let ext = src
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    if !matches!(ext.as_str(), "mp3" | "wav" | "wma" | "m4a") {
        return Err("仅支持 MP3、WAV、WMA、M4A 格式的提示音".into());
    }
    fs::create_dir_all(root)?;
    for old_ext in ["mp3", "wav", "wma", "m4a"] {
        let old = root.join(format!("custom_notify.{old_ext}"));
        if old.is_file() {
            let _ = fs::remove_file(&old);
        }
    }
    let dst = root.join(format!("custom_notify.{ext}"));
    fs::copy(src, &dst)?;
    Ok(dst)
}

fn ensure_default_notify_sound(root: &Path) -> Option<PathBuf> {
    let dir = if root == Path::new(".") {
        std::env::temp_dir().join("Linyu")
    } else {
        root.to_path_buf()
    };
    let _ = fs::create_dir_all(&dir);
    let dst = dir.join("default_notify.mp3");
    let up_to_date = fs::metadata(&dst)
        .map(|m| m.is_file() && m.len() == DEFAULT_NOTIFY_MP3.len() as u64)
        .unwrap_or(false);
    if !up_to_date {
        fs::write(&dst, DEFAULT_NOTIFY_MP3).ok()?;
    }
    Some(dst)
}

pub fn resolve_notify_sound_path(custom_sound: Option<&Path>, root: &Path) -> Option<PathBuf> {
    if let Some(p) = custom_sound
        && p.is_file()
    {
        return Some(p.to_path_buf());
    }
    ensure_default_notify_sound(root)
}

#[cfg(all(windows, not(test)))]
fn mci_exec(cmd: &str) -> u32 {
    #[link(name = "winmm")]
    unsafe extern "system" {
        fn mciSendStringW(
            lpsz_command: *const u16,
            lpsz_return_string: *mut u16,
            cch_return: u32,
            hwnd_callback: usize,
        ) -> u32;
    }
    let wide: Vec<u16> = cmd.encode_utf16().chain(Some(0)).collect();
    unsafe { mciSendStringW(wide.as_ptr(), core::ptr::null_mut(), 0, 0) }
}

pub fn notify_incoming(sound: bool, custom_sound: Option<&Path>, root: &Path) {
    if !sound {
        return;
    }
    #[cfg(all(windows, not(test)))]
    {
        let Some(path) = resolve_notify_sound_path(custom_sound, root) else {
            return;
        };
        static PLAYER: std::sync::OnceLock<std::sync::mpsc::Sender<PathBuf>> =
            std::sync::OnceLock::new();
        let tx = PLAYER.get_or_init(|| {
            let (tx, rx) = std::sync::mpsc::channel::<PathBuf>();
            let _ = std::thread::Builder::new()
                .name("linyu-sound".into())
                .spawn(move || {
                    while let Ok(p) = rx.recv() {
                        let clean = clean_win_path(&p);
                        let _ = mci_exec("close linyu_notify");
                        let open_cmd =
                            format!("open \"{clean}\" type mpegvideo alias linyu_notify");
                        if mci_exec(&open_cmd) == 0 {
                            let _ = mci_exec("play linyu_notify from 0");
                        }
                    }
                });
            tx
        });
        let _ = tx.send(path);
    }
    #[cfg(any(not(windows), test))]
    {
        let _ = (custom_sound, root);
    }
}

pub fn copy_text(text: &str) -> Result<()> {
    #[cfg(windows)]
    unsafe {
        #[link(name = "user32")]
        unsafe extern "system" {
            fn OpenClipboard(hwnd: usize) -> i32;
            fn EmptyClipboard() -> i32;
            fn SetClipboardData(fmt: u32, hmem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
            fn CloseClipboard() -> i32;
        }
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GlobalAlloc(flags: u32, bytes: usize) -> *mut core::ffi::c_void;
            fn GlobalLock(hmem: *mut core::ffi::c_void) -> *mut u8;
            fn GlobalUnlock(hmem: *mut core::ffi::c_void) -> i32;
            fn GlobalFree(hmem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
        }
        let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
        let bytes = wide.len() * 2;
        if OpenClipboard(0) == 0 {
            return Err("无法打开系统剪贴板".into());
        }
        let hmem = GlobalAlloc(0x0002, bytes); // GMEM_MOVEABLE
        if hmem.is_null() {
            CloseClipboard();
            return Err("剪贴板内存分配失败".into());
        }
        let dst = GlobalLock(hmem);
        if dst.is_null() {
            GlobalFree(hmem);
            CloseClipboard();
            return Err("剪贴板内存锁定失败".into());
        }
        core::ptr::copy_nonoverlapping(wide.as_ptr() as *const u8, dst, bytes);
        GlobalUnlock(hmem);
        EmptyClipboard();
        if SetClipboardData(13, hmem).is_null() {
            // CF_UNICODETEXT = 13
            GlobalFree(hmem);
            CloseClipboard();
            return Err("写入剪贴板失败".into());
        }
        CloseClipboard();
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = text;
        Err("当前平台暂不支持剪贴板写入".into())
    }
}

#[cfg(windows)]
fn dib_to_bmp(dib: &[u8]) -> Option<Vec<u8>> {
    if dib.len() < 40 {
        return None;
    }
    let header_size = u32::from_le_bytes(dib[0..4].try_into().ok()?);
    if (header_size as usize) < 40 || (header_size as usize) > dib.len() {
        return None;
    }
    let bpp = u16::from_le_bytes(dib[14..16].try_into().ok()?);
    let compression = u32::from_le_bytes(dib[16..20].try_into().ok()?);
    let colors_used = u32::from_le_bytes(dib[32..36].try_into().ok()?);
    let palette_bytes = if colors_used > 0 {
        colors_used * 4
    } else if bpp <= 8 {
        (1u32 << bpp) * 4
    } else {
        0
    };
    let mask_bytes = if header_size == 40 {
        match compression {
            3 => 12, // BI_BITFIELDS
            6 => 16, // BI_ALPHABITFIELDS
            _ => 0,
        }
    } else {
        0
    };
    let pixel_offset = 14u32
        .checked_add(header_size)?
        .checked_add(mask_bytes)?
        .checked_add(palette_bytes)?;
    let file_size = 14u32.checked_add(u32::try_from(dib.len()).ok()?)?;
    let mut bmp = Vec::with_capacity(file_size as usize);
    bmp.extend_from_slice(b"BM");
    bmp.extend_from_slice(&file_size.to_le_bytes());
    bmp.extend_from_slice(&0u32.to_le_bytes());
    bmp.extend_from_slice(&pixel_offset.to_le_bytes());
    bmp.extend_from_slice(dib);
    Some(bmp)
}

#[cfg(windows)]
fn clips_dir() -> Result<PathBuf> {
    let dir = std::env::var_os("LOCALAPPDATA")
        .map(|d| PathBuf::from(d).join("Linyu").join("clips"))
        .unwrap_or_else(|| std::env::temp_dir().join("linyu-clips"));
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[cfg(windows)]
fn clipboard_png_format() -> u32 {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn RegisterClipboardFormatW(name: *const u16) -> u32;
    }
    static PNG_FMT: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *PNG_FMT.get_or_init(|| {
        let name: [u16; 4] = ['P' as u16, 'N' as u16, 'G' as u16, 0];
        unsafe { RegisterClipboardFormatW(name.as_ptr()) }
    })
}

#[cfg(test)]
thread_local! {
    pub static TEST_CLIPBOARD_FILES: std::cell::RefCell<Option<Vec<PathBuf>>> = const { std::cell::RefCell::new(None) };
}

/// Returns whether the system clipboard currently holds files or screenshot image data.
pub fn has_clipboard_attachments() -> bool {
    #[cfg(test)]
    if TEST_CLIPBOARD_FILES.with_borrow(Option::is_some) {
        return true;
    }
    #[cfg(windows)]
    unsafe {
        #[link(name = "user32")]
        unsafe extern "system" {
            fn IsClipboardFormatAvailable(fmt: u32) -> i32;
        }
        const CF_DIB: u32 = 8;
        const CF_HDROP: u32 = 15;
        const CF_DIBV5: u32 = 17;
        let png_fmt = clipboard_png_format();
        IsClipboardFormatAvailable(CF_HDROP) != 0
            || (png_fmt != 0 && IsClipboardFormatAvailable(png_fmt) != 0)
            || IsClipboardFormatAvailable(CF_DIB) != 0
            || IsClipboardFormatAvailable(CF_DIBV5) != 0
    }
    #[cfg(not(windows))]
    false
}

/// Reads copied files (CF_HDROP) or a screenshot image (PNG / CF_DIB / CF_DIBV5) from the system clipboard.
pub fn read_clipboard_attachments() -> Result<Vec<PathBuf>> {
    #[cfg(test)]
    if let Some(paths) = TEST_CLIPBOARD_FILES.take() {
        return Ok(paths);
    }
    #[cfg(windows)]
    unsafe {
        #[link(name = "user32")]
        unsafe extern "system" {
            fn OpenClipboard(hwnd: usize) -> i32;
            fn GetClipboardData(fmt: u32) -> *mut core::ffi::c_void;
            fn CloseClipboard() -> i32;
            fn IsClipboardFormatAvailable(fmt: u32) -> i32;
        }
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GlobalLock(hmem: *mut core::ffi::c_void) -> *mut u8;
            fn GlobalUnlock(hmem: *mut core::ffi::c_void) -> i32;
            fn GlobalSize(hmem: *mut core::ffi::c_void) -> usize;
        }
        #[link(name = "shell32")]
        unsafe extern "system" {
            fn DragQueryFileW(
                hdrop: *mut core::ffi::c_void,
                ifile: u32,
                lpszfile: *mut u16,
                cch: u32,
            ) -> u32;
        }

        const CF_DIB: u32 = 8;
        const CF_HDROP: u32 = 15;
        const CF_DIBV5: u32 = 17;

        let mut opened = false;
        for _ in 0..5 {
            if OpenClipboard(0) != 0 {
                opened = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        if !opened {
            return Err("无法访问剪贴板".into());
        }

        let mut out = Vec::new();
        if IsClipboardFormatAvailable(CF_HDROP) != 0 {
            let hdrop = GetClipboardData(CF_HDROP);
            if !hdrop.is_null() {
                let count = DragQueryFileW(hdrop, 0xffff_ffff, core::ptr::null_mut(), 0);
                for idx in 0..count {
                    let len = DragQueryFileW(hdrop, idx, core::ptr::null_mut(), 0);
                    if len > 0 {
                        let mut buf = vec![0u16; (len + 1) as usize];
                        DragQueryFileW(hdrop, idx, buf.as_mut_ptr(), len + 1);
                        let p = PathBuf::from(String::from_utf16_lossy(&buf[..len as usize]));
                        if p.exists() {
                            out.push(p);
                        }
                    }
                }
            }
            if !out.is_empty() {
                CloseClipboard();
                return Ok(out);
            }
        }

        let read_global_bytes = |fmt: u32| -> Option<Vec<u8>> {
            if fmt == 0 || IsClipboardFormatAvailable(fmt) == 0 {
                return None;
            }
            let hmem = GetClipboardData(fmt);
            if hmem.is_null() {
                return None;
            }
            let size = GlobalSize(hmem);
            let ptr = GlobalLock(hmem);
            if ptr.is_null() || size == 0 {
                if !ptr.is_null() {
                    GlobalUnlock(hmem);
                }
                return None;
            }
            let data = core::slice::from_raw_parts(ptr, size).to_vec();
            GlobalUnlock(hmem);
            Some(data)
        };

        let png_fmt = clipboard_png_format();
        if let Some(png) = read_global_bytes(png_fmt)
            && png.starts_with(b"\x89PNG\r\n\x1a\n")
        {
            CloseClipboard();
            let dir = clips_dir()?;
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis()
                % 1_000_000_000;
            let path = dir.join(format!("截图_{stamp}.png"));
            fs::write(&path, &png)?;
            return Ok(vec![path]);
        }

        for fmt in [CF_DIB, CF_DIBV5] {
            if let Some(dib) = read_global_bytes(fmt)
                && let Some(bmp) = dib_to_bmp(&dib)
            {
                CloseClipboard();
                let dir = clips_dir()?;
                let stamp = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis()
                    % 1_000_000_000;
                let path = dir.join(format!("截图_{stamp}.bmp"));
                fs::write(&path, &bmp)?;
                return Ok(vec![path]);
            }
        }

        CloseClipboard();
        Err("剪贴板中没有图片或文件（请先截图或复制文件）".into())
    }
    #[cfg(not(windows))]
    Err("当前平台暂不支持读取剪贴板附件".into())
}

/// Decodes common image formats (PNG/JPG/BMP/GIF) into a downscaled `cpui::Bitmap` preserving aspect ratio.
pub fn load_image_preview(path: &Path, max_side: u32) -> Option<cpui::Bitmap> {
    #[cfg(windows)]
    if let Some(bmp) = load_gdiplus_preview(path, max_side) {
        return Some(bmp);
    }
    load_bmp_preview(path, max_side)
}

#[cfg(windows)]
fn load_gdiplus_preview(path: &Path, max_side: u32) -> Option<cpui::Bitmap> {
    #[repr(C)]
    struct GdiplusStartupInput {
        gdiplus_version: u32,
        debug_event_callback: usize,
        suppress_background_thread: i32,
        suppress_external_codecs: i32,
    }
    #[repr(C)]
    struct GpRect {
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    }
    #[repr(C)]
    struct BitmapData {
        width: u32,
        height: u32,
        stride: i32,
        pixel_format: i32,
        scan0: *mut u8,
        reserved: usize,
    }
    #[link(name = "gdiplus")]
    unsafe extern "system" {
        fn GdiplusStartup(
            token: *mut usize,
            input: *const GdiplusStartupInput,
            output: *mut core::ffi::c_void,
        ) -> i32;
        fn GdipCreateBitmapFromFile(
            filename: *const u16,
            bitmap: *mut *mut core::ffi::c_void,
        ) -> i32;
        fn GdipCreateBitmapFromScan0(
            width: i32,
            height: i32,
            stride: i32,
            format: i32,
            scan0: *mut u8,
            bitmap: *mut *mut core::ffi::c_void,
        ) -> i32;
        fn GdipGetImageGraphicsContext(
            image: *mut core::ffi::c_void,
            graphics: *mut *mut core::ffi::c_void,
        ) -> i32;
        fn GdipSetInterpolationMode(graphics: *mut core::ffi::c_void, mode: i32) -> i32;
        fn GdipSetPixelOffsetMode(graphics: *mut core::ffi::c_void, mode: i32) -> i32;
        fn GdipSetSmoothingMode(graphics: *mut core::ffi::c_void, mode: i32) -> i32;
        fn GdipDrawImageRectI(
            graphics: *mut core::ffi::c_void,
            image: *mut core::ffi::c_void,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
        ) -> i32;
        fn GdipDeleteGraphics(graphics: *mut core::ffi::c_void) -> i32;
        fn GdipGetImageWidth(image: *mut core::ffi::c_void, width: *mut u32) -> i32;
        fn GdipGetImageHeight(image: *mut core::ffi::c_void, height: *mut u32) -> i32;
        fn GdipBitmapLockBits(
            bitmap: *mut core::ffi::c_void,
            rect: *const GpRect,
            flags: u32,
            format: i32,
            locked_data: *mut BitmapData,
        ) -> i32;
        fn GdipBitmapUnlockBits(
            bitmap: *mut core::ffi::c_void,
            locked_data: *mut BitmapData,
        ) -> i32;
        fn GdipDisposeImage(image: *mut core::ffi::c_void) -> i32;
    }

    static GDIPLUS_OK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let ok = *GDIPLUS_OK.get_or_init(|| {
        let mut token = 0usize;
        let input = GdiplusStartupInput {
            gdiplus_version: 1,
            debug_event_callback: 0,
            suppress_background_thread: 0,
            suppress_external_codecs: 0,
        };
        unsafe { GdiplusStartup(&mut token, &input, core::ptr::null_mut()) == 0 }
    });
    if !ok {
        return None;
    }

    let wide: Vec<u16> = path
        .to_string_lossy()
        .encode_utf16()
        .chain(Some(0))
        .collect();
    unsafe {
        let mut img: *mut core::ffi::c_void = core::ptr::null_mut();
        if GdipCreateBitmapFromFile(wide.as_ptr(), &mut img) != 0 || img.is_null() {
            return None;
        }
        let mut w = 0u32;
        let mut h = 0u32;
        if GdipGetImageWidth(img, &mut w) != 0
            || GdipGetImageHeight(img, &mut h) != 0
            || w == 0
            || h == 0
        {
            GdipDisposeImage(img);
            return None;
        }

        let scale = ((w.max(h) as f32) / max_side as f32).max(1.0);
        let tw = ((w as f32 / scale).round() as u32).max(1);
        let th = ((h as f32 / scale).round() as u32).max(1);

        const IMAGE_LOCK_MODE_READ: u32 = 1;
        const PIXEL_FORMAT_32BPP_ARGB: i32 = 0x0026_200A;

        // Downscale with GDI+ HighQualityBicubic so screenshots and photos stay crisp
        let mut target_img = img;
        let mut scaled: *mut core::ffi::c_void = core::ptr::null_mut();
        if tw < w || th < h {
            if GdipCreateBitmapFromScan0(
                tw as i32,
                th as i32,
                0,
                PIXEL_FORMAT_32BPP_ARGB,
                core::ptr::null_mut(),
                &mut scaled,
            ) == 0
                && !scaled.is_null()
            {
                let mut g: *mut core::ffi::c_void = core::ptr::null_mut();
                if GdipGetImageGraphicsContext(scaled, &mut g) == 0 && !g.is_null() {
                    GdipSetInterpolationMode(g, 7); // InterpolationModeHighQualityBicubic
                    GdipSetPixelOffsetMode(g, 4); // PixelOffsetModeHighQuality
                    GdipSetSmoothingMode(g, 4); // SmoothingModeHighQuality
                    if GdipDrawImageRectI(g, img, 0, 0, tw as i32, th as i32) == 0 {
                        target_img = scaled;
                    }
                    GdipDeleteGraphics(g);
                }
            }
        }

        let lock_w = if target_img == scaled { tw } else { w };
        let lock_h = if target_img == scaled { th } else { h };
        let rect = GpRect {
            x: 0,
            y: 0,
            width: lock_w as i32,
            height: lock_h as i32,
        };
        let mut bd = BitmapData {
            width: 0,
            height: 0,
            stride: 0,
            pixel_format: 0,
            scan0: core::ptr::null_mut(),
            reserved: 0,
        };
        if GdipBitmapLockBits(
            target_img,
            &rect,
            IMAGE_LOCK_MODE_READ,
            PIXEL_FORMAT_32BPP_ARGB,
            &mut bd,
        ) != 0
            || bd.scan0.is_null()
        {
            if !scaled.is_null() {
                GdipDisposeImage(scaled);
            }
            GdipDisposeImage(img);
            return None;
        }

        let mut rgba = vec![0u8; (tw * th * 4) as usize];
        let step_scale = if target_img == scaled { 1.0 } else { scale };
        for ty in 0..th {
            let sy = ((ty as f32 * step_scale) as u32).min(lock_h - 1);
            let row_ptr = bd.scan0.offset((sy as isize) * (bd.stride as isize));
            for tx in 0..tw {
                let sx = ((tx as f32 * step_scale) as u32).min(lock_w - 1) as isize;
                let px = row_ptr.offset(sx * 4);
                let dst = ((ty * tw + tx) * 4) as usize;
                rgba[dst] = *px.offset(2);
                rgba[dst + 1] = *px.offset(1);
                rgba[dst + 2] = *px.offset(0);
                rgba[dst + 3] = *px.offset(3);
            }
        }

        GdipBitmapUnlockBits(target_img, &mut bd);
        if !scaled.is_null() {
            GdipDisposeImage(scaled);
        }
        GdipDisposeImage(img);
        cpui::Bitmap::from_rgba(tw, th, rgba)
    }
}

/// Decodes a standard uncompressed 24-bit or 32-bit BMP file into a downscaled `cpui::Bitmap`.
pub fn load_bmp_preview(path: &Path, max_side: u32) -> Option<cpui::Bitmap> {
    let data = fs::read(path).ok()?;
    if data.len() < 54 || &data[0..2] != b"BM" {
        return None;
    }
    let offset = u32::from_le_bytes(data[10..14].try_into().ok()?) as usize;
    let width = i32::from_le_bytes(data[18..22].try_into().ok()?);
    let height = i32::from_le_bytes(data[22..26].try_into().ok()?);
    let bpp = u16::from_le_bytes(data[28..30].try_into().ok()?);
    let compression = u32::from_le_bytes(data[30..34].try_into().ok()?);
    if width <= 0 || height == 0 || (bpp != 24 && bpp != 32) || (compression != 0 && compression != 3)
    {
        return None;
    }
    let w = width as u32;
    let h = height.unsigned_abs();
    let top_down = height < 0;
    let bytes_per_px = (bpp / 8) as usize;
    let stride = (w as usize * bytes_per_px).div_ceil(4) * 4;
    if offset + stride * (h as usize) > data.len() {
        return None;
    }

    let scale = ((w.max(h) as f32) / max_side as f32).max(1.0);
    let tw = ((w as f32 / scale).round() as u32).max(1);
    let th = ((h as f32 / scale).round() as u32).max(1);
    let mut rgba = vec![0u8; (tw * th * 4) as usize];

    for ty in 0..th {
        let sy = ((ty as f32 * scale) as u32).min(h - 1);
        let row_idx = if top_down { sy } else { h - 1 - sy } as usize;
        let row_start = offset + row_idx * stride;
        for tx in 0..tw {
            let sx = ((tx as f32 * scale) as u32).min(w - 1) as usize;
            let src = row_start + sx * bytes_per_px;
            let dst = ((ty * tw + tx) * 4) as usize;
            rgba[dst] = data[src + 2];
            rgba[dst + 1] = data[src + 1];
            rgba[dst + 2] = data[src];
            rgba[dst + 3] = if bytes_per_px == 4 && data[src + 3] > 0 {
                data[src + 3]
            } else {
                255
            };
        }
    }
    cpui::Bitmap::from_rgba(tw, th, rgba)
}

pub fn load_saved_avatar(path: &Path) -> Option<cpui::Bitmap> {
    let bytes = fs::read(path).ok()?;
    if bytes.len() != 96 * 96 * 4 {
        return None;
    }
    cpui::Bitmap::from_rgba(96, 96, bytes)
}

/// Converts any Windows-supported image (PNG/JPG/BMP/GIF) to a 96x96 circular RGBA avatar.
pub fn import_avatar(src: &Path, dst_rgba: &Path) -> Result<cpui::Bitmap> {
    #[cfg(windows)]
    {
        let script = r#"
param($src, $dst)
Add-Type -AssemblyName System.Drawing
$img = [System.Drawing.Image]::FromFile($src)
try {
    $side = [Math]::Min($img.Width, $img.Height)
    $sx = [int](($img.Width - $side) / 2)
    $sy = [int](($img.Height - $side) / 2)
    $bmp = New-Object System.Drawing.Bitmap(96, 96, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    try {
        $g = [System.Drawing.Graphics]::FromImage($bmp)
        $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
        $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
        $g.DrawImage($img, (New-Object System.Drawing.Rectangle(0, 0, 96, 96)), (New-Object System.Drawing.Rectangle($sx, $sy, $side, $side)), [System.Drawing.GraphicsUnit]::Pixel)
        $g.Dispose()
        $out = New-Object byte[] (96 * 96 * 4)
        $idx = 0
        for ($y = 0; $y -lt 96; $y++) {
            for ($x = 0; $x -lt 96; $x++) {
                $dx = ($x + 0.5) - 48.0
                $dy = ($y + 0.5) - 48.0
                $dist = [Math]::Sqrt($dx * $dx + $dy * $dy)
                $px = $bmp.GetPixel($x, $y)
                $alpha = if ($dist -le 46.5) { $px.A } elseif ($dist -lt 48.0) { [int]($px.A * (48.0 - $dist) / 1.5) } else { 0 }
                $out[$idx] = $px.R
                $out[$idx + 1] = $px.G
                $out[$idx + 2] = $px.B
                $out[$idx + 3] = [byte]$alpha
                $idx += 4
            }
        }
        [System.IO.File]::WriteAllBytes($dst, $out)
    } finally {
        $bmp.Dispose()
    }
} finally {
    $img.Dispose()
}
"#;
        if let Some(parent) = dst_rgba.parent() {
            fs::create_dir_all(parent)?;
        }
        let ps = std::env::temp_dir().join("linyu-avatar.ps1");
        fs::write(&ps, script)?;
        let status = std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
                &ps.to_string_lossy(),
                &src.to_string_lossy(),
                &dst_rgba.to_string_lossy(),
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .status()?;
        let _ = fs::remove_file(&ps);
        if !status.success() {
            return Err("无法解析所选图片，请选择常见 PNG/JPG/BMP 图片".into());
        }
        load_saved_avatar(dst_rgba).ok_or_else(|| "头像生成失败".into())
    }
    #[cfg(not(windows))]
    {
        let _ = (src, dst_rgba);
        Err("当前平台暂不支持自定义头像".into())
    }
}

#[cfg(windows)]
const SETTINGS_KEY: &str = r"Software\Linyu";
#[cfg(windows)]
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

#[cfg(windows)]
fn user_string(key: &str, name: &str) -> Result<Option<String>> {
    let value = windows_registry::CURRENT_USER.open(key).and_then(|k| k.get_string(name));
    match value {
        Ok(value) => Ok(Some(value)),
        // 仅 ERROR_FILE_NOT_FOUND 表示未配置，权限或类型错误不能当成首次运行。
        Err(e) if e.code().0 as u32 == 0x8007_0002 => Ok(None),
        Err(e) => Err(format!(r"读取 HKCU\{key}\{name} 失败：{e}").into()),
    }
}

pub fn config_path() -> Result<Option<PathBuf>> {
    #[cfg(windows)]
    if let Some(path) = user_string(SETTINGS_KEY, "ConfigPath")? {
        let path = PathBuf::from(path);
        if !path.is_absolute() || !path.extension().is_some_and(|s| s.eq_ignore_ascii_case("json")) {
            return Err(format!("共享配置路径无效：{}", path.display()).into());
        }
        return Ok(Some(path));
    }
    Ok(None)
}

pub fn register_config(path: &Path) -> Result<()> {
    #[cfg(windows)]
    match config_path()? {
        Some(old) if old != path => return Err("共享配置路径已更改，请重新启动邻语".into()),
        Some(_) => {}
        None => windows_registry::CURRENT_USER.create(SETTINGS_KEY)?
            .set_string("ConfigPath", path.to_str().ok_or("配置路径无法转换为文本")?)?,
    }
    Ok(())
}

pub fn autostart_command() -> Result<Option<String>> {
    #[cfg(windows)]
    return user_string(RUN_KEY, "Linyu");
    #[cfg(not(windows))]
    Ok(None)
}

pub fn current_command() -> Result<String> {
    let exe = std::env::current_exe()?;
    let path = exe.to_str().ok_or("程序路径无法转换为文本")?.trim_start_matches(r"\\?\");
    Ok(format!("\"{path}\""))
}

pub fn set_autostart(expected: Option<&str>, desired: Option<&str>) -> Result<()> {
    #[cfg(windows)]
    {
        if autostart_command()?.as_deref() != expected {
            return Err("自启程序已被其他副本更改，请核对后重试".into());
        }
        if expected == desired {
            return Ok(());
        }
        let key = windows_registry::CURRENT_USER.create(RUN_KEY)?;
        if let Some(command) = desired {
            key.set_string("Linyu", command)?;
        } else {
            key.remove_value("Linyu")?;
        }
        Ok(())
    }
    #[cfg(not(windows))]
    Err("当前平台暂不支持开机自启动".into())
}

pub fn confirm_overwrite(message: &str) -> bool {
    #[cfg(all(windows, not(test)))]
    unsafe {
        use windows_sys::{core::w, Win32::UI::WindowsAndMessaging::*};
        let text: Vec<_> = message.encode_utf16().chain(Some(0)).collect();
        MessageBoxW(
            std::ptr::null_mut(), text.as_ptr(), w!("邻语 · 确认覆盖"),
            MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2 | MB_TASKMODAL,
        ) == IDYES
    }
    #[cfg(any(not(windows), test))]
    {
        let _ = message;
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_and_custom_notify_sound_lifecycle() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let def = resolve_notify_sound_path(None, dir.path()).unwrap();
        assert!(def.is_file());
        assert_eq!(fs::read(&def)?, DEFAULT_NOTIFY_MP3);

        // 不支持的格式应拒绝
        let bad = dir.path().join("bad.txt");
        fs::write(&bad, b"hello")?;
        assert!(import_notify_sound(&bad, dir.path()).is_err());

        // 合法音频格式应成功导入并优先解析
        let src = dir.path().join("my_tone.mp3");
        fs::write(&src, b"ID3dummy-audio")?;
        let imported = import_notify_sound(&src, dir.path())?;
        assert!(imported.is_file());
        assert_eq!(
            resolve_notify_sound_path(Some(&imported), dir.path()),
            Some(imported.clone())
        );

        // 删除自定义文件后自动回退到默认提示音
        fs::remove_file(&imported)?;
        assert_eq!(resolve_notify_sound_path(Some(&imported), dir.path()), Some(def));
        Ok(())
    }
}
