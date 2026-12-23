//! Optional statically linked Cydia Substrate hook backend.

use std::ffi::{c_char, c_void, CString};
use std::sync::{Mutex, OnceLock};

static OPEN_HANDLES: OnceLock<Mutex<Vec<usize>>> = OnceLock::new();

#[cfg(any(target_arch = "arm", target_arch = "x86", target_arch = "x86_64"))]
unsafe extern "C" {
    fn MSHookFunction(symbol: *mut c_void, replace: *mut c_void, result: *mut *mut c_void);
}

pub fn available() -> bool {
    cfg!(any(
        target_arch = "arm",
        target_arch = "x86",
        target_arch = "x86_64"
    ))
}

pub fn find_symbol(image_name: Option<&str>, symbol_name: &str) -> Option<*mut c_void> {
    let symbol_name = CString::new(symbol_name).ok()?;
    let handle = match image_name {
        Some(image_name) => {
            let image_name = CString::new(image_name).ok()?;
            unsafe { libc::dlopen(image_name.as_ptr(), libc::RTLD_NOW) }
        }
        None => unsafe { libc::dlopen(std::ptr::null(), libc::RTLD_NOW) },
    };
    if handle.is_null() {
        return None;
    }

    let symbol = unsafe { libc::dlsym(handle, symbol_name.as_ptr() as *const c_char) };
    if symbol.is_null() {
        unsafe {
            libc::dlclose(handle);
        }
        return None;
    }

    OPEN_HANDLES
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .push(handle as usize);
    Some(symbol)
}

#[cfg(any(target_arch = "arm", target_arch = "x86", target_arch = "x86_64"))]
pub fn hook_function(target: *mut c_void, replacement: *mut c_void) -> Option<*mut c_void> {
    if target.is_null() || replacement.is_null() {
        return None;
    }
    let mut original: *mut c_void = std::ptr::null_mut();
    unsafe {
        MSHookFunction(target, replacement, &mut original);
    }
    (!original.is_null()).then_some(original)
}

#[cfg(not(any(target_arch = "arm", target_arch = "x86", target_arch = "x86_64")))]
pub fn hook_function(_target: *mut c_void, _replacement: *mut c_void) -> Option<*mut c_void> {
    None
}
