use core::ffi::c_void;
use libc::{mprotect, sysconf, _SC_PAGESIZE, PROT_EXEC, PROT_READ, PROT_WRITE};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::ptr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcMap {
    pub start_address: u64,
    pub end_address: u64,
    pub length: usize,
    pub protection: i32,
    pub readable: bool,
    pub writeable: bool,
    pub executable: bool,
    pub is_private: bool,
    pub is_shared: bool,
    pub is_ro: bool,
    pub is_rw: bool,
    pub is_rx: bool,
    pub offset: u64,
    pub dev: String,
    pub inode: u64,
    pub pathname: String,
}

impl ProcMap {
    pub fn new() -> Self {
        Self {
            start_address: 0,
            end_address: 0,
            length: 0,
            protection: 0,
            readable: false,
            writeable: false,
            executable: false,
            is_private: false,
            is_shared: false,
            is_ro: false,
            is_rw: false,
            is_rx: false,
            offset: 0,
            dev: String::new(),
            inode: 0,
            pathname: String::new(),
        }
    }

    pub fn is_valid(&self) -> bool {
        self.start_address < self.end_address
            && self.length > 0
            && u64::try_from(self.length)
                .is_ok_and(|length| self.end_address - self.start_address == length)
    }

    pub fn is_unknown(&self) -> bool {
        self.pathname.is_empty()
    }

    pub fn contains_address(&self, address: usize) -> bool {
        let Ok(address) = u64::try_from(address) else {
            return false;
        };
        self.start_address <= address && address < self.end_address
    }

    pub fn contains_range(&self, address: usize, length: usize) -> bool {
        if length == 0 {
            return false;
        }
        let Some(end) = address.checked_add(length) else {
            return false;
        };
        let (Ok(address), Ok(end)) = (u64::try_from(address), u64::try_from(end)) else {
            return false;
        };
        self.is_valid() && self.start_address <= address && end <= self.end_address
    }
}

impl Default for ProcMap {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryError {
    InvalidRange,
    InvalidInput,
    UnmappedRange,
    UnreadableRange,
    MapsUnavailable,
    AllocationFailed,
    ProtectionChangeFailed(i32),
}

impl std::fmt::Display for MemoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidRange => f.write_str("invalid or overflowing memory range"),
            Self::InvalidInput => f.write_str("invalid KittyMemory input"),
            Self::UnmappedRange => f.write_str("memory range is not fully mapped"),
            Self::UnreadableRange => f.write_str("memory range is not fully readable"),
            Self::MapsUnavailable => f.write_str("unable to read /proc/self/maps"),
            Self::AllocationFailed => f.write_str("unable to allocate memory operation buffer"),
            Self::ProtectionChangeFailed(errno) => {
                write!(f, "unable to change memory protection (errno {errno})")
            }
        }
    }
}

impl std::error::Error for MemoryError {}

fn parse_protection(perms: &str) -> Option<i32> {
    if perms.len() != 4 {
        return None;
    }
    let bytes = perms.as_bytes();
    if !matches!(bytes[0], b'r' | b'-')
        || !matches!(bytes[1], b'w' | b'-')
        || !matches!(bytes[2], b'x' | b'-')
        || !matches!(bytes[3], b'p' | b's')
    {
        return None;
    }

    let mut protection = 0;
    if bytes[0] == b'r' {
        protection |= PROT_READ;
    }
    if bytes[1] == b'w' {
        protection |= PROT_WRITE;
    }
    if bytes[2] == b'x' {
        protection |= PROT_EXEC;
    }
    Some(protection)
}

fn take_field<'a>(input: &mut &'a str) -> Option<&'a str> {
    let trimmed = input.trim_start_matches(char::is_whitespace);
    if trimmed.is_empty() {
        *input = trimmed;
        return None;
    }

    let end = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
    let (field, remainder) = trimmed.split_at(end);
    *input = remainder.trim_start_matches(char::is_whitespace);
    Some(field)
}

pub fn parse_maps_line(line: &str) -> Option<ProcMap> {
    let mut remaining = line.trim_end_matches(['\n', '\r']);
    let range = take_field(&mut remaining)?;
    let perms = take_field(&mut remaining)?;
    let offset = u64::from_str_radix(take_field(&mut remaining)?, 16).ok()?;
    let dev = take_field(&mut remaining)?;
    let inode = take_field(&mut remaining)?.parse::<u64>().ok()?;

    let (start, end) = range.split_once('-')?;
    let start_address = u64::from_str_radix(start, 16).ok()?;
    let end_address = u64::from_str_radix(end, 16).ok()?;
    let range_length = end_address.checked_sub(start_address)?;
    if range_length == 0 {
        return None;
    }
    let length = usize::try_from(range_length).ok()?;
    let protection = parse_protection(perms)?;

    Some(ProcMap {
        start_address,
        end_address,
        length,
        protection,
        readable: perms.as_bytes()[0] == b'r',
        writeable: perms.as_bytes()[1] == b'w',
        executable: perms.as_bytes()[2] == b'x',
        is_private: perms.as_bytes()[3] == b'p',
        is_shared: perms.as_bytes()[3] == b's',
        is_ro: perms.starts_with("r--"),
        is_rw: perms.starts_with("rw-"),
        is_rx: perms.starts_with("r-x"),
        offset,
        dev: dev.to_owned(),
        inode,
        pathname: remaining.to_owned(),
    })
}

fn maps_reader() -> Result<BufReader<File>, MemoryError> {
    File::open("/proc/self/maps")
        .map(BufReader::new)
        .map_err(|_| MemoryError::MapsUnavailable)
}

fn read_maps() -> Result<Vec<ProcMap>, MemoryError> {
    let file = maps_reader()?;
    let mut maps = Vec::new();
    for line in BufReader::new(file).lines() {
        let line = line.map_err(|_| MemoryError::MapsUnavailable)?;
        if let Some(map) = parse_maps_line(&line) {
            maps.push(map);
        }
    }
    Ok(maps)
}

pub fn get_all_maps() -> Vec<ProcMap> {
    try_get_all_maps().unwrap_or_default()
}

pub fn try_get_all_maps() -> Result<Vec<ProcMap>, MemoryError> {
    read_maps()
}

pub fn get_maps_by_name(name: &str) -> Vec<ProcMap> {
    if name.is_empty() {
        return Vec::new();
    }
    let Ok(reader) = maps_reader() else {
        return Vec::new();
    };
    reader
        .lines()
        .map_while(Result::ok)
        .filter_map(|line| parse_maps_line(&line))
        .filter(|map| map.pathname.contains(name))
        .collect()
}

pub fn get_address_map(address: *const c_void) -> ProcMap {
    if address.is_null() {
        return ProcMap::new();
    }
    let address = address as usize;
    let Ok(reader) = maps_reader() else {
        return ProcMap::new();
    };
    reader
        .lines()
        .map_while(Result::ok)
        .filter_map(|line| parse_maps_line(&line))
        .find(|map| map.contains_address(address))
        .unwrap_or_default()
}

#[derive(Clone, Copy)]
struct RangeSegment {
    start: usize,
    length: usize,
    protection: i32,
}

fn visit_range_segments(
    address: usize,
    length: usize,
    require_readable: bool,
    mut visit: impl FnMut(RangeSegment),
) -> Result<(), MemoryError> {
    if address == 0 || length == 0 || length > isize::MAX as usize {
        return Err(MemoryError::InvalidRange);
    }
    let end = address
        .checked_add(length)
        .ok_or(MemoryError::InvalidRange)?;
    let end_u64 = u64::try_from(end).map_err(|_| MemoryError::InvalidRange)?;
    let mut cursor = u64::try_from(address).map_err(|_| MemoryError::InvalidRange)?;
    let reader = maps_reader()?;

    for line in reader.lines() {
        let line = line.map_err(|_| MemoryError::MapsUnavailable)?;
        let Some(map) = parse_maps_line(&line) else {
            continue;
        };
        if map.end_address <= cursor {
            continue;
        }
        if map.start_address > cursor {
            return Err(MemoryError::UnmappedRange);
        }
        if require_readable && !map.readable {
            return Err(MemoryError::UnreadableRange);
        }

        let segment_end = map.end_address.min(end_u64);
        let segment_start = usize::try_from(cursor).map_err(|_| MemoryError::InvalidRange)?;
        let segment_end = usize::try_from(segment_end).map_err(|_| MemoryError::InvalidRange)?;
        visit(RangeSegment {
            start: segment_start,
            length: segment_end - segment_start,
            protection: map.protection,
        });
        cursor = segment_end as u64;
        if cursor == end_u64 {
            return Ok(());
        }
    }

    Err(MemoryError::UnmappedRange)
}

fn range_segments(
    address: usize,
    length: usize,
    require_readable: bool,
) -> Result<Vec<RangeSegment>, MemoryError> {
    let mut segments = Vec::new();
    visit_range_segments(address, length, require_readable, |segment| {
        segments.push(segment)
    })?;
    Ok(segments)
}

pub(crate) fn validate_readable_range(address: usize, length: usize) -> Result<(), MemoryError> {
    visit_range_segments(address, length, true, |_| {})
}

fn page_size() -> Result<usize, MemoryError> {
    let size = unsafe { sysconf(_SC_PAGESIZE) };
    usize::try_from(size)
        .ok()
        .filter(|size| *size > 0)
        .ok_or(MemoryError::InvalidRange)
}

fn page_aligned_range(address: usize, length: usize) -> Result<(usize, usize), MemoryError> {
    if address == 0 || length == 0 {
        return Err(MemoryError::InvalidRange);
    }
    let page = page_size()?;
    let end = address
        .checked_add(length)
        .ok_or(MemoryError::InvalidRange)?;
    let page_start = address - address % page;
    let remainder = end % page;
    let page_end = if remainder == 0 {
        end
    } else {
        end.checked_add(page - remainder)
            .ok_or(MemoryError::InvalidRange)?
    };
    Ok((
        page_start,
        page_end
            .checked_sub(page_start)
            .ok_or(MemoryError::InvalidRange)?,
    ))
}

/// Changes protection on the pages covering an arbitrary process-memory range.
///
/// # Safety
/// The caller must ensure that the range refers to the intended mapping and that
/// changing its protection is safe for all threads using that mapping.
pub unsafe fn set_address_protection(address: *mut c_void, length: usize, protection: i32) -> i32 {
    let Ok((page_start, page_length)) = page_aligned_range(address as usize, length) else {
        return -1;
    };
    unsafe { mprotect(page_start as *mut c_void, page_length, protection) }
}

/// Reads arbitrary process memory after checking that the complete source range
/// is currently readable.
///
/// # Safety
/// `buffer` must be writable for `length` bytes. The source mapping must not be
/// concurrently unmapped or replaced while the copy is in progress.
pub unsafe fn try_mem_read(
    buffer: *mut c_void,
    address: *const c_void,
    length: usize,
) -> Result<(), MemoryError> {
    if buffer.is_null() {
        return Err(MemoryError::InvalidRange);
    }
    validate_readable_range(address as usize, length)?;
    unsafe {
        ptr::copy(address.cast::<u8>(), buffer.cast::<u8>(), length);
    }
    Ok(())
}

/// Compatibility wrapper for [`try_mem_read`].
///
/// # Safety
/// See [`try_mem_read`].
pub unsafe fn mem_read(buffer: *mut c_void, address: *const c_void, length: usize) -> bool {
    unsafe { try_mem_read(buffer, address, length) }.is_ok()
}

struct ProtectionChange {
    address: usize,
    length: usize,
    protection: i32,
    restored: bool,
}

#[derive(Default)]
struct ProtectionGuard {
    changes: Vec<ProtectionChange>,
}

impl ProtectionGuard {
    fn make_writable(&mut self, segment: RangeSegment) -> Result<(), MemoryError> {
        self.changes.push(ProtectionChange {
            address: segment.start,
            length: segment.length,
            protection: segment.protection,
            restored: false,
        });
        if unsafe {
            set_address_protection(
                segment.start as *mut c_void,
                segment.length,
                segment.protection | PROT_WRITE,
            )
        } != 0
        {
            return Err(MemoryError::ProtectionChangeFailed(
                std::io::Error::last_os_error().raw_os_error().unwrap_or(-1),
            ));
        }
        Ok(())
    }

    fn restore(&mut self) -> bool {
        let mut success = true;
        for change in self.changes.iter_mut().rev() {
            if change.restored {
                continue;
            }
            let result = unsafe {
                set_address_protection(
                    change.address as *mut c_void,
                    change.length,
                    change.protection,
                )
            };
            if result == 0 {
                change.restored = true;
            } else {
                success = false;
            }
        }
        success
    }
}

impl Drop for ProtectionGuard {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}

/// Writes arbitrary process memory, temporarily adding write permission when
/// needed and attempting to restore every changed mapping on all exits.
///
/// # Safety
/// `buffer` must be readable for `length` bytes. The caller must ensure that the
/// destination mapping is the intended target and is not concurrently unmapped
/// or replaced while this operation runs.
pub unsafe fn try_mem_write(
    address: *mut c_void,
    buffer: *const c_void,
    length: usize,
) -> Result<(), MemoryError> {
    if buffer.is_null() {
        return Err(MemoryError::InvalidRange);
    }
    let segments = range_segments(address as usize, length, false)?;
    let mut guard = ProtectionGuard::default();

    for segment in segments {
        if segment.protection & PROT_WRITE == 0 {
            guard.make_writable(segment)?;
        }
    }

    unsafe {
        ptr::copy(buffer.cast::<u8>(), address.cast::<u8>(), length);
    }
    guard
        .restore()
        .then_some(())
        .ok_or(MemoryError::ProtectionChangeFailed(
            std::io::Error::last_os_error().raw_os_error().unwrap_or(-1),
        ))
}

/// Compatibility wrapper for [`try_mem_write`].
///
/// # Safety
/// See [`try_mem_write`].
pub unsafe fn mem_write(address: *mut c_void, buffer: *const c_void, length: usize) -> bool {
    unsafe { try_mem_write(address, buffer, length) }.is_ok()
}

/// Reads arbitrary memory and converts it to uppercase hexadecimal.
///
/// # Safety
/// The source mapping must not be concurrently unmapped or replaced.
pub unsafe fn try_read2hexstr(
    address: *const c_void,
    length: usize,
) -> Result<String, MemoryError> {
    if length == 0 {
        return Ok(String::new());
    }
    let mut bytes = Vec::<u8>::new();
    bytes
        .try_reserve_exact(length)
        .map_err(|_| MemoryError::AllocationFailed)?;
    bytes.resize(length, 0);
    unsafe { try_mem_read(bytes.as_mut_ptr().cast(), address, length)? };

    let capacity = length.checked_mul(2).ok_or(MemoryError::AllocationFailed)?;
    let mut output = String::new();
    output
        .try_reserve_exact(capacity)
        .map_err(|_| MemoryError::AllocationFailed)?;
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    for byte in bytes {
        output.push(HEX[(byte >> 4) as usize] as char);
        output.push(HEX[(byte & 0x0f) as usize] as char);
    }
    Ok(output)
}

/// Compatibility wrapper for [`try_read2hexstr`].
///
/// # Safety
/// See [`try_read2hexstr`].
pub unsafe fn read2hexstr(address: *const c_void, length: usize) -> String {
    unsafe { try_read2hexstr(address, length) }.unwrap_or_default()
}

/// # Safety
/// `address` must be a valid process-memory range for the duration of the read.
pub unsafe fn read_hex_str(address: usize, length: usize) -> String {
    unsafe { read2hexstr(address as *const c_void, length) }
}

/// Finds the last private, non-writable map containing an ELF header.
///
/// # Safety
/// The supplied maps must still describe the current process, and their memory
/// must remain stable while headers are read.
pub unsafe fn try_get_library_base_map_from_maps(
    maps: &[ProcMap],
) -> Result<Option<ProcMap>, MemoryError> {
    let mut result = None;
    let mut header = [0u8; 4];
    for map in maps {
        if !map.is_valid() || map.writeable || !map.is_private || map.length < header.len() {
            continue;
        }
        let Ok(address) = usize::try_from(map.start_address) else {
            continue;
        };
        if unsafe { try_mem_read(header.as_mut_ptr().cast(), address as *const c_void, 4) }.is_ok()
            && header == *b"\x7fELF"
        {
            result = Some(map.clone());
        }
    }
    Ok(result)
}

/// Finds the last private, non-writable map containing an ELF header.
///
/// # Safety
/// The mapped regions must remain stable while their headers are read.
pub unsafe fn get_library_base_map_from_maps(maps: &[ProcMap]) -> ProcMap {
    unsafe { try_get_library_base_map_from_maps(maps) }
        .ok()
        .flatten()
        .unwrap_or_default()
}

/// # Safety
/// The library mappings must remain stable while their ELF headers are read.
pub unsafe fn get_library_base_map_by_name(name: &str) -> ProcMap {
    if name.is_empty() {
        return ProcMap::new();
    }
    unsafe { get_library_base_map_from_maps(&get_maps_by_name(name)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_maps_pathnames_with_spaces() {
        let map = parse_maps_line(
            "7f1000-7f3000 r-xp 00001000 08:01 42 /data/app/My Game/libsample.so\n",
        )
        .unwrap();
        assert_eq!(map.pathname, "/data/app/My Game/libsample.so");
        assert_eq!(map.length, 0x2000);
        assert!(map.is_rx);
    }

    #[test]
    fn map_ranges_are_half_open_and_checked() {
        let map = parse_maps_line("1000-2000 rw-p 00000000 00:00 0 [heap]").unwrap();
        assert!(map.contains_address(0x1000));
        assert!(map.contains_address(0x1fff));
        assert!(!map.contains_address(0x2000));
        assert!(map.contains_range(0x1ff0, 0x10));
        assert!(!map.contains_range(0x1ff0, 0x11));
        assert!(!map.contains_range(usize::MAX - 1, 4));
    }

    #[test]
    fn rejects_invalid_memory_ranges_before_map_lookup() {
        assert!(matches!(
            range_segments(0, 1, true),
            Err(MemoryError::InvalidRange)
        ));
        assert!(matches!(
            range_segments(usize::MAX - 1, 4, false),
            Err(MemoryError::InvalidRange)
        ));
    }

    #[test]
    fn invalid_map_lines_are_rejected() {
        assert!(parse_maps_line("").is_none());
        assert!(parse_maps_line("2000-1000 rw-p 0 00:00 0").is_none());
        assert!(parse_maps_line("1000-2000 rw 0 00:00 0").is_none());
        assert!(parse_maps_line("1000-2000 rw-p invalid 00:00 0").is_none());
    }

    #[cfg(target_os = "linux")]
    struct MappedPage {
        address: *mut c_void,
        length: usize,
    }

    #[cfg(target_os = "linux")]
    impl MappedPage {
        fn new(protection: i32) -> Self {
            let length = page_size().unwrap();
            let address = unsafe {
                libc::mmap(
                    ptr::null_mut(),
                    length,
                    protection,
                    libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                    -1,
                    0,
                )
            };
            assert_ne!(address, libc::MAP_FAILED);
            Self { address, length }
        }
    }

    #[cfg(target_os = "linux")]
    impl Drop for MappedPage {
        fn drop(&mut self) {
            unsafe {
                libc::munmap(self.address, self.length);
            }
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn memory_write_restores_original_protection() {
        let page = MappedPage::new(PROT_READ | PROT_WRITE);
        unsafe {
            ptr::write_bytes(page.address.cast::<u8>(), 0, page.length);
            assert_eq!(
                set_address_protection(page.address, page.length, PROT_READ),
                0
            );
            let bytes: [u8; 3] = [0x11, 0x22, 0x33];
            let unaligned = page.address.cast::<u8>().add(1);
            assert!(mem_write(
                unaligned.cast(),
                bytes.as_ptr().cast(),
                bytes.len()
            ));
        }
        let map = get_address_map(page.address);
        assert_eq!(map.protection, PROT_READ);
        let mut actual = [0u8; 3];
        let unaligned = unsafe { page.address.cast::<u8>().add(1) };
        assert!(unsafe { mem_read(actual.as_mut_ptr().cast(), unaligned.cast(), actual.len()) });
        assert_eq!(actual, [0x11, 0x22, 0x33]);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn reads_require_the_entire_range_to_be_readable() {
        let page_length = page_size().unwrap();
        let mapping_length = page_length.checked_mul(2).unwrap();
        let address = unsafe {
            libc::mmap(
                ptr::null_mut(),
                mapping_length,
                PROT_READ | PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                -1,
                0,
            )
        };
        assert_ne!(address, libc::MAP_FAILED);
        let mapping = MappedPage {
            address,
            length: mapping_length,
        };
        let second_page = unsafe { address.cast::<u8>().add(page_length) };
        assert_eq!(
            unsafe { libc::mprotect(second_page.cast(), page_length, 0) },
            0
        );

        let mut bytes = [0u8; 2];
        let result = unsafe {
            try_mem_read(
                bytes.as_mut_ptr().cast(),
                second_page.sub(1).cast(),
                bytes.len(),
            )
        };
        assert!(matches!(result, Err(MemoryError::UnreadableRange)));
        drop(mapping);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn owned_patch_and_backup_snapshots_restore_bytes() {
        let page = MappedPage::new(PROT_READ | PROT_WRITE);
        let address = page.address.cast::<u8>();
        unsafe {
            address.copy_from_nonoverlapping([0x10u8, 0x20, 0x30].as_ptr(), 3);
        }

        let patch = unsafe {
            crate::includes::kittymemory::MemoryPatch::try_from_absolute(
                address as usize,
                &[0xa0, 0xb0],
            )
        }
        .unwrap();
        assert_eq!(patch.get_orig_bytes(), "1020");
        unsafe { patch.try_modify() }.unwrap();
        assert_eq!(unsafe { patch.try_get_curr_bytes() }.unwrap(), "A0B0");
        unsafe { patch.try_restore() }.unwrap();
        assert_eq!(unsafe { patch.try_get_curr_bytes() }.unwrap(), "1020");

        let backup = unsafe {
            crate::includes::kittymemory::MemoryBackup::try_from_absolute(address as usize, 3)
        }
        .unwrap();
        unsafe {
            address.write_bytes(0, 3);
            backup.try_restore().unwrap();
        }
        let mut actual = [0u8; 3];
        unsafe {
            try_mem_read(actual.as_mut_ptr().cast(), address.cast(), actual.len()).unwrap();
        }
        assert_eq!(actual, [0x10, 0x20, 0x30]);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn unreadable_snapshot_ranges_are_rejected() {
        let page = MappedPage::new(0);
        let result = unsafe {
            crate::includes::kittymemory::MemoryBackup::try_from_absolute(page.address as usize, 1)
        };
        assert!(matches!(
            result,
            Err(crate::includes::kittymemory::MemoryError::UnreadableRange)
        ));
        let patch = unsafe {
            crate::includes::kittymemory::MemoryPatch::try_from_absolute(
                page.address as usize,
                &[0x90],
            )
        };
        assert!(matches!(
            patch,
            Err(crate::includes::kittymemory::MemoryError::UnreadableRange)
        ));
    }
}
