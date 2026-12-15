//! Thin, safe-ish wrappers over the Win32 calls the app needs. This is the only
//! module with `unsafe`; it is pure FFI (no std::os::windows), so it can be
//! type-checked on any host with `--features win-ffi-check`.

use crate::crypto::hex;
use crate::error::{Error, Result};
use crate::model::Token;
use crate::platform::{Icon, ProcessInfo};
use crate::tray::Rect;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, LocalFree, ERROR_ALREADY_EXISTS, ERROR_NOT_FOUND, ERROR_NO_ASSOCIATION, INVALID_HANDLE_VALUE, POINT,
};
use windows_sys::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND};
use windows_sys::Win32::Graphics::Gdi::{
    DeleteObject, GetDC, GetDIBits, GetMonitorInfoW, GetObjectW, MonitorFromPoint, ReleaseDC, BITMAP, BITMAPINFO, BITMAPINFOHEADER,
    BI_RGB, DIB_RGB_COLORS, HBITMAP, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows_sys::Win32::Security::Credentials::{
    CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC,
};
use windows_sys::Win32::Security::Cryptography::{CryptProtectData, CryptUnprotectData, CRYPT_INTEGER_BLOB};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Threading::{CreateMutexW, OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION};
use windows_sys::Win32::UI::Shell::{ShellExecuteW, SE_ERR_NOASSOC};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DestroyIcon, FindWindowW, GetForegroundWindow, GetIconInfo, IsIconic, IsWindowVisible, PrivateExtractIconsW,
    SetForegroundWindow, ShowWindow, HICON, ICONINFO, SW_RESTORE, SW_SHOW, SW_SHOWNORMAL,
};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Copy a DPAPI-allocated blob into a Vec and free the original.
unsafe fn take_blob(blob: CRYPT_INTEGER_BLOB) -> Vec<u8> {
    if blob.pbData.is_null() {
        return Vec::new();
    }
    let v = std::slice::from_raw_parts(blob.pbData, blob.cbData as usize).to_vec();
    LocalFree(blob.pbData as *mut _);
    v
}

/// DPAPI encrypt for the current Windows user (same description string as the old app).
pub fn dpapi_protect(data: &[u8]) -> Result<Vec<u8>> {
    unsafe {
        let input = CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as *mut u8 };
        let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: null_mut() };
        let desc = wide("EpicToken");
        if CryptProtectData(&input, desc.as_ptr(), null(), null(), null(), 0, &mut out) == 0 {
            return Err(Error::app("dpapi_encrypt_failed", "Windows DPAPI encryption failed."));
        }
        Ok(take_blob(out))
    }
}

pub fn dpapi_unprotect(data: &[u8]) -> Result<Vec<u8>> {
    unsafe {
        let input = CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as *mut u8 };
        let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: null_mut() };
        if CryptUnprotectData(&input, null_mut(), null(), null(), null(), 0, &mut out) == 0 {
            return Err(Error::app("dpapi_decrypt_failed", "Cannot decrypt this profile (saved by a different Windows user or PC?)."));
        }
        Ok(take_blob(out))
    }
}

unsafe fn from_wide_ptr(p: *const u16) -> String {
    if p.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    while *p.add(len) != 0 {
        len += 1;
    }
    String::from_utf16_lossy(std::slice::from_raw_parts(p, len))
}

/// Read a generic credential (user name + raw blob as hex), `None` if it does not exist.
pub fn read_credential(target: &str) -> Option<Token> {
    unsafe {
        let name = wide(target);
        let mut cred: *mut CREDENTIALW = null_mut();
        if CredReadW(name.as_ptr(), CRED_TYPE_GENERIC, 0, &mut cred) == 0 || cred.is_null() {
            return None;
        }
        let c = &*cred;
        let blob: Vec<u8> = if c.CredentialBlobSize > 0 && !c.CredentialBlob.is_null() {
            std::slice::from_raw_parts(c.CredentialBlob, c.CredentialBlobSize as usize).to_vec()
        } else {
            Vec::new()
        };
        let token = Token { username: from_wide_ptr(c.UserName), blob_hex: hex(&blob) };
        CredFree(cred as *const _);
        Some(token)
    }
}

pub fn write_credential(target: &str, username: &str, blob: &[u8]) -> Result<()> {
    unsafe {
        let mut target_w = wide(target);
        let mut user_w = wide(username);
        let mut cred: CREDENTIALW = std::mem::zeroed();
        cred.Type = CRED_TYPE_GENERIC;
        cred.TargetName = target_w.as_mut_ptr();
        cred.UserName = user_w.as_mut_ptr();
        cred.CredentialBlobSize = blob.len() as u32;
        cred.CredentialBlob = blob.as_ptr() as *mut u8;
        cred.Persist = CRED_PERSIST_LOCAL_MACHINE;
        if CredWriteW(&cred, 0) == 0 {
            return Err(Error::app("credential_write_failed", "Could not write the credential to Windows Credential Manager."));
        }
        Ok(())
    }
}

/// Delete a generic credential. One that does not exist is already what the caller wants.
pub fn delete_credential(target: &str) -> Result<()> {
    unsafe {
        let name = wide(target);
        if CredDeleteW(name.as_ptr(), CRED_TYPE_GENERIC, 0) == 0 && GetLastError() != ERROR_NOT_FOUND {
            return Err(Error::app("credential_delete_failed", "Could not remove the old credential from Windows Credential Manager."));
        }
        Ok(())
    }
}

/// Take a named mutex. Returns `false` if another instance already owns it.
/// The handle is intentionally leaked: the mutex must live as long as the process.
pub fn acquire_single_instance(name: &str) -> bool {
    unsafe {
        let n = wide(name);
        let handle = CreateMutexW(null(), 0, n.as_ptr());
        if handle.is_null() {
            return true; // could not create it: do not block startup
        }
        GetLastError() != ERROR_ALREADY_EXISTS
    }
}

/// Bring an already-running instance's window (found by title) to the front.
pub fn focus_window_by_title(title: &str) {
    unsafe {
        let t = wide(title);
        let hwnd = FindWindowW(null(), t.as_ptr());
        if hwnd.is_null() {
            return;
        }
        // The running instance may be minimized or hidden in the tray.
        if IsIconic(hwnd) != 0 {
            ShowWindow(hwnd, SW_RESTORE);
        } else if IsWindowVisible(hwnd) == 0 {
            ShowWindow(hwnd, SW_SHOW);
        }
        SetForegroundWindow(hwnd);
    }
}

/// Every running process with its parent's id and executable name (ToolHelp snapshot).
pub fn process_snapshot() -> Result<Vec<ProcessInfo>> {
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return Err(Error::app("process_list_failed", "Could not list the running processes."));
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut processes = Vec::new();
        let mut more = Process32FirstW(snapshot, &mut entry) != 0;
        while more {
            let len = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(entry.szExeFile.len());
            processes.push(ProcessInfo {
                pid: entry.th32ProcessID,
                parent: entry.th32ParentProcessID,
                name: String::from_utf16_lossy(&entry.szExeFile[..len]),
            });
            more = Process32NextW(snapshot, &mut entry) != 0;
        }
        CloseHandle(snapshot);
        Ok(processes)
    }
}

/// Full path of the program a process runs. `None` for processes Windows does not let us open
/// (other users', protected ones) and for ones that have exited.
pub fn process_image(pid: u32) -> Option<String> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return None;
        }
        let mut buffer = [0u16; 2048];
        let mut len = buffer.len() as u32;
        let ok = QueryFullProcessImageNameW(process, 0, buffer.as_mut_ptr(), &mut len);
        CloseHandle(process);
        (ok != 0).then(|| String::from_utf16_lossy(&buffer[..len as usize]))
    }
}

/// Ask the shell to open an address with whatever is registered for it. `ShellExecuteW` reports
/// success with a value above 32 and the failure code otherwise.
pub fn open_uri(uri: &str) -> Result<()> {
    unsafe {
        let verb = wide("open");
        let target = wide(uri);
        let result = ShellExecuteW(null_mut(), verb.as_ptr(), target.as_ptr(), null(), null(), SW_SHOWNORMAL) as usize;
        if result > 32 {
            return Ok(());
        }
        let detail = result.to_string();
        let message = format!("Windows could not open the game address (code {detail}).");
        Err(if result == ERROR_NO_ASSOCIATION as usize || result == SE_ERR_NOASSOC as usize {
            Error::app_detail("game_launcher_unregistered", message, detail)
        } else {
            Error::app_detail("game_launch_failed", message, detail)
        })
    }
}

/// Large enough to stay sharp in the settings list on a high-DPI screen.
const ICON_SIZE: i32 = 64;

/// Top-down 32-bit BGRA pixels of a bitmap.
unsafe fn bitmap_pixels(bitmap: HBITMAP, width: i32, height: i32) -> Option<Vec<u8>> {
    let mut info: BITMAPINFO = std::mem::zeroed();
    info.bmiHeader = BITMAPINFOHEADER {
        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: width,
        biHeight: -height,
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB,
        ..std::mem::zeroed()
    };
    let mut pixels = vec![0u8; width as usize * height as usize * 4];
    let screen = GetDC(null_mut());
    let lines = GetDIBits(screen, bitmap, 0, height as u32, pixels.as_mut_ptr().cast(), &mut info, DIB_RGB_COLORS);
    ReleaseDC(null_mut(), screen);
    (lines == height).then_some(pixels)
}

unsafe fn icon_pixels(icon: HICON) -> Option<Icon> {
    let mut parts: ICONINFO = std::mem::zeroed();
    if GetIconInfo(icon, &mut parts) == 0 {
        return None;
    }
    let mut bitmap: BITMAP = std::mem::zeroed();
    let size = std::mem::size_of::<BITMAP>() as i32;
    let picture = if !parts.hbmColor.is_null() && GetObjectW(parts.hbmColor, size, (&mut bitmap as *mut BITMAP).cast()) != 0 {
        let (width, height) = (bitmap.bmWidth, bitmap.bmHeight);
        bitmap_pixels(parts.hbmColor, width, height).map(|mut rgba| {
            // Icons without an alpha channel keep their transparency in the mask (white = see-through).
            let (pixels, _) = rgba.as_chunks_mut::<4>();
            if pixels.iter().all(|pixel| pixel[3] == 0) {
                let mask = bitmap_pixels(parts.hbmMask, width, height);
                for (at, pixel) in pixels.iter_mut().enumerate() {
                    pixel[3] = if mask.as_ref().is_some_and(|mask| mask[at * 4] != 0) { 0 } else { 255 };
                }
            }
            pixels.iter_mut().for_each(|pixel| pixel.swap(0, 2));
            Icon { width: width as u32, height: height as u32, rgba }
        })
    } else {
        None
    };
    // GetIconInfo hands out copies that the caller owns.
    DeleteObject(parts.hbmColor);
    DeleteObject(parts.hbmMask);
    picture
}

/// The first icon embedded in a program file.
pub fn executable_icon(path: &str) -> Option<Icon> {
    let path = wide(path);
    // PrivateExtractIconsW reads into a MAX_PATH buffer.
    if path.len() > 260 {
        return None;
    }
    unsafe {
        let mut icon: HICON = null_mut();
        let mut id = 0;
        let found = PrivateExtractIconsW(path.as_ptr(), 0, ICON_SIZE, ICON_SIZE, &mut icon, &mut id, 1, 0);
        if found != 1 || icon.is_null() {
            return None;
        }
        let picture = icon_pixels(icon);
        DestroyIcon(icon);
        picture
    }
}

/// Rounded corners for a window without a frame (Windows 11; older versions ignore the request).
pub fn round_corners(hwnd: isize) {
    unsafe {
        let preference = DWMWCP_ROUND;
        DwmSetWindowAttribute(
            hwnd as _,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            &preference as *const _ as *const _,
            std::mem::size_of_val(&preference) as u32,
        );
    }
}

pub fn foreground_window() -> isize {
    unsafe { GetForegroundWindow() as isize }
}

/// The part of the monitor nearest to a point that windows can use: the screen without the taskbar.
pub fn work_area_near(x: i32, y: i32) -> Option<Rect> {
    unsafe {
        let monitor = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(monitor, &mut info) == 0 {
            return None;
        }
        let r = info.rcWork;
        Some(Rect { left: r.left, top: r.top, right: r.right, bottom: r.bottom })
    }
}
