//! Synchronous HTTPS on the existing IPC worker. Only public GitHub endpoints are reachable.
use crate::error::{Error, Result};
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};
use windows_sys::Win32::Networking::WinHttp::*;

struct Handle(*mut c_void);

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { WinHttpCloseHandle(self.0) };
    }
}

fn network() -> Error {
    Error::app("update_network", "Could not reach GitHub. Try again later.")
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn handle(ptr: *mut c_void) -> Result<Handle> {
    if ptr.is_null() {
        Err(network())
    } else {
        Ok(Handle(ptr))
    }
}

fn header(request: &Handle, key: u32) -> Result<String> {
    let mut buffer = [0u16; 8192];
    let mut len = std::mem::size_of_val(&buffer) as u32;
    let ok =
        unsafe { WinHttpQueryHeaders(request.0, key, null(), buffer.as_mut_ptr().cast(), &mut len, null_mut()) };
    if ok == 0 {
        return Err(network());
    }
    String::from_utf16(&buffer[..len as usize / 2]).map_err(|_| network())
}

pub fn get(host: &str, path: &str, limit: usize) -> Result<Vec<u8>> {
    let start = Instant::now();
    let agent = wide(concat!("Epic-Account-Manager/", env!("CARGO_PKG_VERSION")));
    // SAFETY: all handles are owned until their children are dropped. Calls are synchronous,
    // input strings are NUL-terminated and the buffers stay alive through each call.
    let (_session, _connection, req) = unsafe {
        let session = handle(WinHttpOpen(
            agent.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        ))?;
        if WinHttpSetTimeouts(session.0, 5000, 8000, 8000, 15000) == 0 {
            return Err(network());
        }
        let connection = handle(WinHttpConnect(session.0, wide(host).as_ptr(), 443, 0))?;
        let request = handle(WinHttpOpenRequest(
            connection.0,
            null(),
            wide(path).as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE | WINHTTP_FLAG_REFRESH,
        ))?;
        let disable = WINHTTP_DISABLE_AUTHENTICATION | WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_REDIRECTS;
        if WinHttpSetOption(
            request.0,
            WINHTTP_OPTION_DISABLE_FEATURE,
            (&disable as *const u32).cast(),
            4,
        ) == 0
            || WinHttpSendRequest(request.0, null(), 0, null(), 0, 0, 0) == 0
            || WinHttpReceiveResponse(request.0, null_mut()) == 0
        {
            return Err(network());
        }
        (session, connection, request)
    };
    match header(&req, WINHTTP_QUERY_STATUS_CODE)?.as_str() {
        "200" => {}
        "403" | "429" => {
            return Err(Error::app(
                "update_limit",
                "GitHub refused the request. Try again later.",
            ))
        }
        "302" | "307" if host == "github.com" => {
            let location = header(&req, WINHTTP_QUERY_LOCATION)?;
            let path = location
                .strip_prefix("https://release-assets.githubusercontent.com/")
                .ok_or_else(network)?;
            return get("release-assets.githubusercontent.com", &format!("/{path}"), limit);
        }
        _ => return Err(network()),
    }
    let mut data = Vec::new();
    let mut buffer = [0u8; 32768];
    loop {
        let mut read = 0;
        let ok = unsafe { WinHttpReadData(req.0, buffer.as_mut_ptr().cast(), buffer.len() as u32, &mut read) };
        if ok == 0 || data.len() + read as usize > limit || start.elapsed() > Duration::from_secs(90) {
            return Err(network());
        }
        if read == 0 {
            return Ok(data);
        }
        data.extend_from_slice(&buffer[..read as usize]);
    }
}
