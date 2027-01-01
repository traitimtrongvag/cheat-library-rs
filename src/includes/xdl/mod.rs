//! Optional xdl loader wrapper. xdl source is MIT licensed.

use std::ffi::{c_char, c_void, CString};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct XdlInfo {
    pub dli_fname: *const c_char,
    pub dli_fbase: *mut c_void,
    pub dli_sname: *const c_char,
    pub dli_saddr: *mut c_void,
    pub dli_ssize: usize,
    pub dlpi_phdr: *const c_void,
    pub dlpi_phnum: usize,
}

#[cfg(target_os = "android")]
extern "C" {
    fn xdl_open2(info: *mut libc::dl_phdr_info) -> *mut c_void;
    fn xdl_close(handle: *mut c_void) -> *mut c_void;
    fn xdl_sym(handle: *mut c_void, symbol: *const c_char, symbol_size: *mut usize) -> *mut c_void;
}

/// Opens a mapping produced by ordinary public `dl_iterate_phdr`.
///
/// This wrapper deliberately has no filename-loading or private-linker path:
/// callers enumerate public linker mappings themselves and pass one result to
/// `xdl_open2`. The upstream implementation was pinned at commit
/// `1e0b6254165a2ddcbd32f77a371700c69155acf8` (v2.4.0).
pub fn open2(info: &mut libc::dl_phdr_info) -> Option<*mut c_void> {
    #[cfg(target_os = "android")]
    {
        let handle = unsafe { xdl_open2(info) };
        (!handle.is_null()).then_some(handle)
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = info;
        None
    }
}

pub fn close(handle: *mut c_void) -> Option<*mut c_void> {
    if handle.is_null() {
        return None;
    }
    #[cfg(target_os = "android")]
    {
        Some(unsafe { xdl_close(handle) })
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = handle;
        None
    }
}

pub fn symbol(handle: *mut c_void, name: &str) -> Option<(*mut c_void, usize)> {
    if handle.is_null() {
        return None;
    }
    let name = CString::new(name).ok()?;
    #[cfg(target_os = "android")]
    {
        let mut size = 0usize;
        let address = unsafe { xdl_sym(handle, name.as_ptr(), &mut size) };
        (!address.is_null()).then_some((address, size))
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = (handle, name);
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn close_rejects_null_handle() {
        assert_eq!(close(std::ptr::null_mut()), None);
    }

    #[test]
    fn symbol_names_reject_embedded_nuls() {
        assert_eq!(
            symbol(std::ptr::NonNull::dangling().as_ptr(), "bad\0name"),
            None
        );
    }
}
