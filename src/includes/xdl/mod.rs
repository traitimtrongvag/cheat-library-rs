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

extern "C" {
    fn xdl_open(filename: *const c_char, flags: i32) -> *mut c_void;
    fn xdl_close(handle: *mut c_void) -> *mut c_void;
    fn xdl_sym(handle: *mut c_void, symbol: *const c_char, symbol_size: *mut usize) -> *mut c_void;
    fn xdl_dsym(handle: *mut c_void, symbol: *const c_char, symbol_size: *mut usize)
        -> *mut c_void;
    fn xdl_addr(addr: *mut c_void, info: *mut XdlInfo, cache: *mut *mut c_void) -> i32;
    fn xdl_addr_clean(cache: *mut *mut c_void);
}

pub fn open(filename: &str, force_load: bool) -> Option<*mut c_void> {
    let filename = CString::new(filename).ok()?;
    let handle = unsafe { xdl_open(filename.as_ptr(), if force_load { 1 } else { 0 }) };
    (!handle.is_null()).then_some(handle)
}

pub fn close(handle: *mut c_void) -> Option<*mut c_void> {
    if handle.is_null() {
        return None;
    }
    Some(unsafe { xdl_close(handle) })
}

pub fn symbol(handle: *mut c_void, name: &str, dynamic: bool) -> Option<(*mut c_void, usize)> {
    if handle.is_null() {
        return None;
    }
    let name = CString::new(name).ok()?;
    let mut size = 0usize;
    let address = unsafe {
        if dynamic {
            xdl_dsym(handle, name.as_ptr(), &mut size)
        } else {
            xdl_sym(handle, name.as_ptr(), &mut size)
        }
    };
    (!address.is_null()).then_some((address, size))
}
