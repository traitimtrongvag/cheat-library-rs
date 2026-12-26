use crate::includes::kittymemory::kitty_utils::try_from_hex;
use crate::includes::kittymemory::{try_mem_read, validate_readable_range, ProcMap};
use core::ffi::c_void;
use std::mem::MaybeUninit;

fn valid_mask(mask: &str, pattern_length: usize) -> bool {
    !mask.is_empty()
        && mask.len() == pattern_length
        && mask.bytes().all(|byte| matches!(byte, b'x' | b'?'))
}

fn matches_at(data: &[u8], pattern: &[u8], mask: Option<&[u8]>) -> bool {
    data.iter()
        .zip(pattern)
        .enumerate()
        .all(|(index, (actual, expected))| {
            mask.map_or(actual == expected, |mask| {
                mask[index] == b'?' || actual == expected
            })
        })
}

fn find_first_in_slice(data: &[u8], pattern: &[u8], mask: Option<&[u8]>) -> Option<usize> {
    if pattern.is_empty() || pattern.len() > data.len() {
        return None;
    }
    data.windows(pattern.len())
        .position(|window| matches_at(window, pattern, mask))
}

fn find_all_in_slice(data: &[u8], pattern: &[u8], mask: Option<&[u8]>) -> Vec<usize> {
    if pattern.is_empty() || pattern.len() > data.len() {
        return Vec::new();
    }
    let mut found = Vec::new();
    let mut offset = 0usize;
    while offset <= data.len() - pattern.len() {
        if matches_at(&data[offset..offset + pattern.len()], pattern, mask) {
            found.push(offset);
            offset += pattern.len();
        } else {
            offset += 1;
        }
    }
    found
}

fn checked_scan_length(start: usize, end: usize, pattern_length: usize) -> Option<usize> {
    if start == 0 || start >= end || pattern_length == 0 {
        return None;
    }
    let length = end.checked_sub(start)?;
    if pattern_length > length || length > isize::MAX as usize {
        return None;
    }
    start.checked_add(length)?;
    Some(length)
}

unsafe fn scan_memory(
    start: usize,
    end: usize,
    pattern: &[u8],
    mask: Option<&[u8]>,
    all: bool,
) -> Vec<usize> {
    let Some(length) = checked_scan_length(start, end, pattern.len()) else {
        return Vec::new();
    };
    if let Some(mask) = mask {
        if !valid_mask_bytes(mask, pattern.len()) {
            return Vec::new();
        }
    }
    if validate_readable_range(start, length).is_err() {
        return Vec::new();
    }

    let data = unsafe { std::slice::from_raw_parts(start as *const u8, length) };
    if all {
        find_all_in_slice(data, pattern, mask)
            .into_iter()
            .filter_map(|offset| start.checked_add(offset))
            .collect()
    } else {
        find_first_in_slice(data, pattern, mask)
            .and_then(|offset| start.checked_add(offset))
            .into_iter()
            .collect()
    }
}

fn valid_mask_bytes(mask: &[u8], pattern_length: usize) -> bool {
    !mask.is_empty()
        && mask.len() == pattern_length
        && mask.iter().all(|byte| matches!(byte, b'x' | b'?'))
}

/// Scans an arbitrary process-memory range using KittyMemory `x`/`?` masks.
///
/// # Safety
/// `pattern` must point to `mask.len()` readable bytes.
/// `start..end` must remain mapped and readable for the duration of the scan.
/// The range is checked against `/proc/self/maps`, but that check cannot prevent
/// concurrent unmapping or replacement by another thread.
pub unsafe fn find_in_range(start: usize, end: usize, pattern: *const u8, mask: &str) -> usize {
    if pattern.is_null() || !valid_mask(mask, mask.len()) {
        return 0;
    }
    let pattern = unsafe { std::slice::from_raw_parts(pattern, mask.len()) };
    unsafe { scan_memory(start, end, pattern, Some(mask.as_bytes()), false) }
        .into_iter()
        .next()
        .unwrap_or(0)
}

/// # Safety
/// See [`find_in_range`].
pub unsafe fn find_bytes_all(start: usize, end: usize, bytes: &[u8], mask: &str) -> Vec<usize> {
    if !valid_mask(mask, bytes.len()) {
        return Vec::new();
    }
    unsafe { scan_memory(start, end, bytes, Some(mask.as_bytes()), true) }
}

/// # Safety
/// See [`find_in_range`].
pub unsafe fn find_bytes_first(start: usize, end: usize, bytes: &[u8], mask: &str) -> usize {
    if !valid_mask(mask, bytes.len()) {
        return 0;
    }
    unsafe { scan_memory(start, end, bytes, Some(mask.as_bytes()), false) }
        .into_iter()
        .next()
        .unwrap_or(0)
}

/// # Safety
/// The scanned range must remain mapped and readable for the duration of the
/// operation. `/proc/self/maps` validation cannot prevent concurrent remapping.
pub unsafe fn find_hex_all(start: usize, end: usize, hex: &str, mask: &str) -> Vec<usize> {
    let Ok(pattern) = try_from_hex(hex) else {
        return Vec::new();
    };
    if !valid_mask(mask, pattern.len()) {
        return Vec::new();
    }
    unsafe { scan_memory(start, end, &pattern, Some(mask.as_bytes()), true) }
}

/// # Safety
/// See [`find_hex_all`].
pub unsafe fn find_hex_first(start: usize, end: usize, hex: &str, mask: &str) -> usize {
    let Ok(pattern) = try_from_hex(hex) else {
        return 0;
    };
    if !valid_mask(mask, pattern.len()) {
        return 0;
    }
    unsafe { scan_memory(start, end, &pattern, Some(mask.as_bytes()), false) }
        .into_iter()
        .next()
        .unwrap_or(0)
}

/// # Safety
/// The scanned range must remain mapped and readable for the duration of the
/// operation. `/proc/self/maps` validation cannot prevent concurrent remapping.
pub unsafe fn find_data_all(start: usize, end: usize, data: &[u8]) -> Vec<usize> {
    unsafe { scan_memory(start, end, data, None, true) }
}

/// # Safety
/// See [`find_data_all`].
pub unsafe fn find_data_first(start: usize, end: usize, data: &[u8]) -> usize {
    unsafe { scan_memory(start, end, data, None, false) }
        .into_iter()
        .next()
        .unwrap_or(0)
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RegisterNativeFn {
    pub name_ptr: usize,
    pub sig_ptr: usize,
    pub fn_ptr: usize,
}

/// Locates a `JNINativeMethod`-style registration entry in supplied maps.
///
/// # Safety
/// The maps must describe current process mappings and remain stable during the
/// search. Returned addresses must be revalidated before dereferencing.
pub unsafe fn find_register_native_fn(maps: &[ProcMap], name: &str) -> Option<RegisterNativeFn> {
    if name.is_empty() {
        return None;
    }

    let mut string_address = 0usize;
    for map in maps {
        if !map.is_rx || !map.readable || !map.is_valid() {
            continue;
        }
        let (Ok(start), Ok(end)) = (
            usize::try_from(map.start_address),
            usize::try_from(map.end_address),
        ) else {
            continue;
        };
        string_address = unsafe { find_data_first(start, end, name.as_bytes()) };
        if string_address != 0 {
            break;
        }
    }
    if string_address == 0 {
        return None;
    }

    let pointer_bytes = string_address.to_ne_bytes();
    let mut xref_address = 0usize;
    for map in maps {
        if !map.is_rw || !map.readable || !map.is_valid() {
            continue;
        }
        let (Ok(start), Ok(end)) = (
            usize::try_from(map.start_address),
            usize::try_from(map.end_address),
        ) else {
            continue;
        };
        xref_address = unsafe { find_data_first(start, end, &pointer_bytes) };
        if xref_address != 0 {
            break;
        }
    }
    if xref_address == 0 {
        return None;
    }

    let mut entry = MaybeUninit::<RegisterNativeFn>::uninit();
    unsafe {
        try_mem_read(
            entry.as_mut_ptr().cast::<c_void>(),
            xref_address as *const c_void,
            std::mem::size_of::<RegisterNativeFn>(),
        )
        .ok()?;
    }
    let entry = unsafe { entry.assume_init() };
    Some(entry)
}

pub struct Scanner {
    pub start: usize,
    pub end: usize,
}

impl Scanner {
    pub fn from_range(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    pub fn get_lib_base(lib_name: &str) -> Option<usize> {
        if lib_name.is_empty() {
            return None;
        }
        crate::includes::kittymemory::get_maps_by_name(lib_name)
            .first()
            .and_then(|map| usize::try_from(map.start_address).ok())
    }

    pub fn get_lib_size(lib_name: &str) -> Option<usize> {
        if lib_name.is_empty() {
            return None;
        }
        crate::includes::kittymemory::get_maps_by_name(lib_name)
            .first()
            .and_then(|map| map.end_address.checked_sub(map.start_address))
            .and_then(|length| usize::try_from(length).ok())
    }

    /// # Safety
    /// The scanner range must remain mapped and readable.
    pub unsafe fn find_bytes_first(&self, bytes: &[u8], mask: &str) -> Option<usize> {
        let address = unsafe { find_bytes_first(self.start, self.end, bytes, mask) };
        (address != 0).then_some(address)
    }

    /// # Safety
    /// The scanner range must remain mapped and readable.
    pub unsafe fn find_bytes_all(&self, bytes: &[u8], mask: &str) -> Vec<usize> {
        unsafe { find_bytes_all(self.start, self.end, bytes, mask) }
    }

    /// # Safety
    /// The scanner range must remain mapped and readable.
    pub unsafe fn find_hex_first(&self, hex: &str, mask: &str) -> Option<usize> {
        let address = unsafe { find_hex_first(self.start, self.end, hex, mask) };
        (address != 0).then_some(address)
    }

    /// # Safety
    /// The scanner range must remain mapped and readable.
    pub unsafe fn find_hex_all(&self, hex: &str, mask: &str) -> Vec<usize> {
        unsafe { find_hex_all(self.start, self.end, hex, mask) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_first_and_all_matches_with_masks() {
        let haystack = [0x10, 0x20, 0x30, 0x10, 0x2f, 0x30, 0x10, 0x20];
        let pattern = [0x10, 0x20, 0x30];
        assert_eq!(
            find_first_in_slice(&haystack, &pattern, Some(b"xxx")),
            Some(0)
        );
        assert_eq!(find_all_in_slice(&haystack, &pattern, Some(b"x?x")), [0, 3]);
        assert_eq!(find_all_in_slice(&haystack, &pattern, None), [0]);
    }

    #[test]
    fn scans_a_readable_process_range() {
        let haystack: [u8; 6] = [0x10, 0x20, 0x30, 0x10, 0x2f, 0x30];
        let pattern = [0x10, 0x20, 0x30];
        let start = haystack.as_ptr() as usize;
        let end = start.checked_add(haystack.len()).unwrap();

        assert_eq!(
            unsafe { find_bytes_first(start, end, &pattern, "x?x") },
            start
        );
        assert_eq!(
            unsafe { find_bytes_all(start, end, &pattern, "x?x") },
            [start, start + 3]
        );
    }

    #[test]
    fn rejects_empty_mismatched_and_invalid_masks() {
        assert!(find_first_in_slice(&[1, 2], &[], None).is_none());
        assert!(!valid_mask("xx", 1));
        assert!(!valid_mask("xz", 2));
        assert!(!valid_mask("", 0));
        assert!(find_all_in_slice(&[1, 2], &[1, 2, 3], None).is_empty());
        assert_eq!(checked_scan_length(0x1000, 0x1004, 4), Some(4));
        assert_eq!(checked_scan_length(0x1000, 0x1003, 4), None);
        assert_eq!(checked_scan_length(usize::MAX - 1, usize::MAX, 2), None);
    }

    #[test]
    fn empty_library_names_are_rejected() {
        assert!(crate::includes::kittymemory::get_maps_by_name("").is_empty());
        assert_eq!(Scanner::get_lib_base(""), None);
        assert_eq!(Scanner::get_lib_size(""), None);
    }
}
