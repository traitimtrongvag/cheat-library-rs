use std::ffi::{CStr, CString};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::os::raw::{c_char, c_int, c_void};
use std::ptr;

const MREMAP_MAYMOVE: c_int = 1;
const MREMAP_FIXED: c_int = 2;

unsafe extern "C" {
    fn mremap(
        old_address: *mut c_void,
        old_size: usize,
        new_size: usize,
        flags: c_int,
        new_address: *mut c_void,
    ) -> *mut c_void;
}

#[derive(Debug, Clone)]
pub struct ProcMapInfo {
    pub start: usize,
    pub end: usize,
    pub offset: usize,
    pub perms: i32,
    pub inode: u64,
    pub dev: String,
    pub path: String,
}

pub struct Remapper;

impl Remapper {
    pub fn list_modules_with_name(name: &str) -> Vec<ProcMapInfo> {
        let mut result = Vec::new();
        if let Ok(file) = File::open("/proc/self/maps") {
            for line in BufReader::new(file).lines().flatten() {
                if line.contains(name) {
                    if let Some(info) = Self::parse_map_line(&line) {
                        result.push(info);
                    }
                }
            }
        }
        result
    }

    fn parse_map_line(line: &str) -> Option<ProcMapInfo> {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 6 {
            return None;
        }
        let addr_parts: Vec<&str> = parts[0].split('-').collect();
        if addr_parts.len() != 2 {
            return None;
        }
        let start = usize::from_str_radix(addr_parts[0], 16).ok()?;
        let end = usize::from_str_radix(addr_parts[1], 16).ok()?;
        let perms_str = parts[1];
        let mut perms = 0;
        if perms_str.contains('r') {
            perms |= libc::PROT_READ;
        }
        if perms_str.contains('w') {
            perms |= libc::PROT_WRITE;
        }
        if perms_str.contains('x') {
            perms |= libc::PROT_EXEC;
        }
        let offset = usize::from_str_radix(parts[2], 16).ok()?;
        let dev = parts[3].to_string();
        let inode = parts[4].parse::<u64>().ok()?;
        let path = if parts.len() > 5 {
            parts[5].to_string()
        } else {
            String::new()
        };
        Some(ProcMapInfo {
            start,
            end,
            offset,
            perms,
            inode,
            dev,
            path,
        })
    }

    pub fn remap_simple(libname: &str) {
        for info in Self::list_modules_with_name(libname) {
            unsafe {
                if info.perms & libc::PROT_EXEC != 0 {
                    continue;
                }

                let addr = info.start as *mut c_void;
                let size = info.end - info.start;
                let map = libc::mmap(
                    ptr::null_mut(),
                    size,
                    libc::PROT_READ | libc::PROT_WRITE,
                    libc::MAP_ANONYMOUS | libc::MAP_PRIVATE,
                    -1,
                    0,
                );
                if map == libc::MAP_FAILED {
                    continue;
                }

                ptr::copy_nonoverlapping(addr as *const u8, map as *mut u8, size);

                let remapped = mremap(map, size, size, MREMAP_MAYMOVE | MREMAP_FIXED, addr);
                if remapped == libc::MAP_FAILED {
                    libc::munmap(map, size);
                    continue;
                }

                libc::mprotect(addr, size, info.perms);
            }
        }
    }

    unsafe extern "C" fn iterate_phdr_callback(
        info: *mut libc::dl_phdr_info,
        _size: usize,
        data: *mut c_void,
    ) -> c_int {
        if info.is_null() || data.is_null() {
            return 0;
        }

        let library_name = CStr::from_ptr(data as *const c_char);
        let library_name = match library_name.to_str() {
            Ok(name) => name,
            Err(_) => return 0,
        };

        let dlpi_name = (*info).dlpi_name;
        if !dlpi_name.is_null() {
            if let Ok(name) = CStr::from_ptr(dlpi_name).to_str() {
                if name.contains(library_name) {
                    Self::remap_simple(library_name);
                }
            }
        }
        0
    }

    pub fn remap(libname: &str) {
        if let Ok(library_name) = CString::new(libname) {
            unsafe {
                libc::dl_iterate_phdr(
                    Some(Self::iterate_phdr_callback),
                    library_name.as_ptr() as *mut c_void,
                );
            }
        }
    }
}
