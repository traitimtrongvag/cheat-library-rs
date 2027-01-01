use crate::includes::kittymemory::{
    try_get_all_maps, try_get_library_base_map_from_maps, try_mem_read, ProcMap,
};
use std::path::Path;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Il2CppLibraryMapping {
    /// Start address of the exact-path map containing the validated ELF header.
    pub base_address: usize,
    /// Total bytes in the file-backed mappings for this ELF image.
    pub mapped_size: usize,
    pub mapping_count: usize,
    pub elf_validation: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Il2CppMappingError {
    InvalidLibraryName,
    MapsUnavailable(String),
    InvalidElf(String),
    MappingSizeOverflow,
}

impl std::fmt::Display for Il2CppMappingError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidLibraryName => formatter.write_str("invalid library basename"),
            Self::MapsUnavailable(error) => {
                write!(formatter, "process mappings unavailable: {error}")
            }
            Self::InvalidElf(error) => write!(formatter, "ELF mapping validation failed: {error}"),
            Self::MappingSizeOverflow => formatter.write_str("mapped size overflow"),
        }
    }
}

impl std::error::Error for Il2CppMappingError {}

/// Finds all exact-basename ELF images currently mapped in this process.
///
/// The returned size sums file-backed map entries belonging to each image;
/// it does not include anonymous BSS mappings.
pub fn discover_library_mappings(
    library_name: &str,
) -> Result<Vec<Il2CppLibraryMapping>, Il2CppMappingError> {
    if library_name.is_empty()
        || library_name.contains('/')
        || library_name.contains('\\')
        || library_name.contains('\0')
    {
        return Err(Il2CppMappingError::InvalidLibraryName);
    }

    let maps = try_get_all_maps()
        .map_err(|error| Il2CppMappingError::MapsUnavailable(error.to_string()))?;
    let library_maps: Vec<_> = maps
        .iter()
        .filter(|map| {
            is_exact_library_path(&map.pathname, library_name) && map.inode != 0 && map.is_valid()
        })
        .cloned()
        .collect();
    if library_maps.is_empty() {
        return Ok(Vec::new());
    }

    let mut headers = Vec::new();
    let mut invalid_headers = Vec::new();
    for map in &library_maps {
        if !map.readable || map.writeable || !map.is_private || map.length < ELF64_HEADER_SIZE {
            continue;
        }

        let is_elf = unsafe {
            try_get_library_base_map_from_maps(std::slice::from_ref(map))
                .map_err(|error| Il2CppMappingError::InvalidElf(error.to_string()))?
                .is_some()
        };
        if !is_elf {
            continue;
        }

        let address = usize::try_from(map.start_address)
            .map_err(|_| Il2CppMappingError::InvalidElf("base address is out of range".into()))?;
        match validate_elf_header(address) {
            Ok(validation) => headers.push((map.clone(), validation)),
            Err(error) => invalid_headers.push(format!("{address:#x}: {error}")),
        }
    }

    if headers.is_empty() {
        let detail = if invalid_headers.is_empty() {
            "exact library mappings exist, but no readable ELF header was found".to_owned()
        } else {
            invalid_headers.join("; ")
        };
        return Err(Il2CppMappingError::InvalidElf(detail));
    }

    headers.sort_by_key(|(map, _)| map.start_address);
    headers.dedup_by(|left, right| {
        left.0.start_address == right.0.start_address && same_file(&left.0, &right.0)
    });

    collect_image_mappings(&library_maps, &headers)
}

fn is_exact_library_path(pathname: &str, library_name: &str) -> bool {
    let pathname = pathname.strip_suffix(" (deleted)").unwrap_or(pathname);
    Path::new(pathname)
        .file_name()
        .and_then(|name| name.to_str())
        == Some(library_name)
}

fn same_file(left: &ProcMap, right: &ProcMap) -> bool {
    left.inode != 0
        && left.inode == right.inode
        && left.dev == right.dev
        && left
            .pathname
            .strip_suffix(" (deleted)")
            .unwrap_or(&left.pathname)
            == right
                .pathname
                .strip_suffix(" (deleted)")
                .unwrap_or(&right.pathname)
}

fn validate_elf_header(address: usize) -> Result<String, String> {
    let mut header = [0u8; ELF64_HEADER_SIZE];
    unsafe {
        try_mem_read(
            header.as_mut_ptr().cast(),
            address as *const std::ffi::c_void,
            header.len(),
        )
    }
    .map_err(|error| error.to_string())?;
    validate_elf_header_bytes(&header)
}

fn read_u16(bytes: &[u8], offset: usize) -> Result<u16, String> {
    let value = bytes
        .get(offset..offset + 2)
        .ok_or_else(|| "truncated ELF header".to_owned())?;
    Ok(u16::from_le_bytes([value[0], value[1]]))
}

fn read_u32(bytes: &[u8], offset: usize) -> Result<u32, String> {
    let value = bytes
        .get(offset..offset + 4)
        .ok_or_else(|| "truncated ELF header".to_owned())?;
    Ok(u32::from_le_bytes([value[0], value[1], value[2], value[3]]))
}

fn expected_elf_machine() -> Option<u16> {
    #[cfg(target_arch = "aarch64")]
    {
        Some(183)
    }
    #[cfg(target_arch = "arm")]
    {
        Some(40)
    }
    #[cfg(target_arch = "x86")]
    {
        Some(3)
    }
    #[cfg(target_arch = "x86_64")]
    {
        Some(62)
    }
    #[cfg(not(any(
        target_arch = "aarch64",
        target_arch = "arm",
        target_arch = "x86",
        target_arch = "x86_64"
    )))]
    {
        None
    }
}

const ELFCLASS32: u8 = 1;
const ELFCLASS64: u8 = 2;
const ELFDATA2LSB: u8 = 1;
const EV_CURRENT: u8 = 1;
const ET_DYN: u16 = 3;
const ELF32_HEADER_SIZE: usize = 52;
const ELF64_HEADER_SIZE: usize = 64;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::includes::kittymemory::parse_maps_line;

    #[test]
    fn library_path_matching_requires_an_exact_basename() {
        assert!(is_exact_library_path(
            "/data/app/lib/arm64/libil2cpp.so",
            "libil2cpp.so"
        ));
        assert!(is_exact_library_path(
            "/data/app/base.apk!/lib/arm64-v8a/libil2cpp.so (deleted)",
            "libil2cpp.so"
        ));
        assert!(!is_exact_library_path(
            "/data/app/lib/arm64/libil2cpp.so.backup",
            "libil2cpp.so"
        ));
        assert!(!is_exact_library_path(
            "/data/app/lib/libother-il2cpp.so",
            "libil2cpp.so"
        ));
    }

    #[test]
    fn mapping_sizes_aggregate_segments_and_keep_duplicate_images_separate() {
        let path = "/data/app/lib/arm64/libil2cpp.so";
        let maps = [
            format!("1000-2000 r--p 00000000 08:01 42 {path}"),
            format!("2000-4000 r-xp 00001000 08:01 42 {path}"),
            format!("4000-5000 rw-p 00003000 08:01 42 {path}"),
            format!("10000-11000 r--p 00000000 08:01 42 {path}"),
            format!("11000-13000 r-xp 00001000 08:01 42 {path}"),
        ]
        .iter()
        .map(|line| parse_maps_line(line).unwrap())
        .collect::<Vec<_>>();
        let headers = [
            (maps[0].clone(), "valid ELF64 ET_DYN".to_owned()),
            (maps[3].clone(), "valid ELF64 ET_DYN".to_owned()),
        ];

        let first = collect_image_mappings(&maps, &headers).unwrap();
        assert_eq!(first.len(), 2);
        assert_eq!(first[0].base_address, 0x1000);
        assert_eq!(first[0].mapped_size, 0x4000);
        assert_eq!(first[0].mapping_count, 3);
        assert_eq!(first[1].base_address, 0x10000);
        assert_eq!(first[1].mapped_size, 0x3000);
        assert_eq!(first[1].mapping_count, 2);
    }

    #[test]
    fn delayed_mapping_discovery_accepts_mapping_on_later_pass() {
        let path = "/data/app/lib/arm64/libil2cpp.so";
        let maps = [
            format!("1000-2000 r--p 00000000 08:01 42 {path}"),
            format!("2000-4000 r-xp 00001000 08:01 42 {path}"),
        ]
        .iter()
        .map(|line| parse_maps_line(line).unwrap())
        .collect::<Vec<_>>();

        assert!(collect_image_mappings(&maps, &[]).unwrap().is_empty());
        let headers = [(maps[0].clone(), "valid ELF64 ET_DYN".to_owned())];
        let discovered = collect_image_mappings(&maps, &headers).unwrap();
        assert_eq!(discovered.len(), 1);
        assert_eq!(discovered[0].base_address, 0x1000);
        assert_eq!(discovered[0].mapping_count, 2);
    }

    #[test]
    fn elf_header_validation_checks_type_class_machine_and_size() {
        let mut header = [0u8; ELF64_HEADER_SIZE];
        header[..4].copy_from_slice(b"\x7fELF");
        header[4] = if usize::BITS == 64 {
            ELFCLASS64
        } else {
            ELFCLASS32
        };
        header[5] = ELFDATA2LSB;
        header[6] = EV_CURRENT;
        header[16..18].copy_from_slice(&ET_DYN.to_le_bytes());
        header[18..20].copy_from_slice(&expected_elf_machine().unwrap_or(0).to_le_bytes());
        header[20..24].copy_from_slice(&(EV_CURRENT as u32).to_le_bytes());
        let size_offset = if header[4] == ELFCLASS64 { 52 } else { 40 };
        let header_size = if header[4] == ELFCLASS64 {
            ELF64_HEADER_SIZE as u16
        } else {
            ELF32_HEADER_SIZE as u16
        };
        header[size_offset..size_offset + 2].copy_from_slice(&header_size.to_le_bytes());

        assert!(validate_elf_header_bytes(&header).is_ok());
        header[4] = if header[4] == ELFCLASS64 {
            ELFCLASS32
        } else {
            ELFCLASS64
        };
        assert!(validate_elf_header_bytes(&header).is_err());
        header[4] = if usize::BITS == 64 {
            ELFCLASS64
        } else {
            ELFCLASS32
        };
        if let Some(machine) = expected_elf_machine() {
            header[18..20].copy_from_slice(&(machine.wrapping_add(1)).to_le_bytes());
            assert!(validate_elf_header_bytes(&header).is_err());
            header[18..20].copy_from_slice(&machine.to_le_bytes());
        }
        let expected_size = header_size;
        header[size_offset..size_offset + 2]
            .copy_from_slice(&(expected_size.wrapping_add(1)).to_le_bytes());
        assert!(validate_elf_header_bytes(&header).is_err());
        header[size_offset..size_offset + 2].copy_from_slice(&expected_size.to_le_bytes());
        header[16..18].copy_from_slice(&0u16.to_le_bytes());
        assert!(validate_elf_header_bytes(&header).is_err());
    }
}

fn collect_image_mappings(
    library_maps: &[ProcMap],
    headers: &[(ProcMap, String)],
) -> Result<Vec<Il2CppLibraryMapping>, Il2CppMappingError> {
    let mut headers: Vec<_> = headers.iter().cloned().collect();
    headers.sort_by_key(|(map, _)| map.start_address);
    headers.dedup_by(|left, right| {
        left.0.start_address == right.0.start_address && same_file(&left.0, &right.0)
    });

    let mut discovered = Vec::with_capacity(headers.len());
    for index in 0..headers.len() {
        let (header_map, validation) = &headers[index];
        let next_base = headers[index + 1..]
            .iter()
            .find(|(next, _)| same_file(header_map, next))
            .map(|(next, _)| next.start_address);
        let segments: Vec<_> = library_maps
            .iter()
            .filter(|map| {
                same_file(header_map, map)
                    && map.start_address >= header_map.start_address
                    && next_base.map_or(true, |end| map.start_address < end)
            })
            .collect();
        let mapped_size = segments
            .iter()
            .try_fold(0usize, |total, map| total.checked_add(map.length));
        let mapped_size = mapped_size.ok_or(Il2CppMappingError::MappingSizeOverflow)?;
        let base_address = usize::try_from(header_map.start_address)
            .map_err(|_| Il2CppMappingError::InvalidElf("base address is out of range".into()))?;
        if mapped_size == 0 || segments.is_empty() {
            return Err(Il2CppMappingError::InvalidElf(format!(
                "ELF image at {base_address:#x} has no file-backed segments"
            )));
        }
        discovered.push(Il2CppLibraryMapping {
            base_address,
            mapped_size,
            mapping_count: segments.len(),
            elf_validation: validation.clone(),
        });
    }
    Ok(discovered)
}

fn validate_elf_header_bytes(header: &[u8; ELF64_HEADER_SIZE]) -> Result<String, String> {
    if &header[..4] != b"\x7fELF" {
        return Err("ELF magic mismatch".to_owned());
    }
    let expected_class = if usize::BITS == 64 {
        ELFCLASS64
    } else {
        ELFCLASS32
    };
    if header[4] != expected_class {
        return Err(format!(
            "ELF class mismatch: expected {expected_class}, found {}",
            header[4]
        ));
    }
    if header[5] != ELFDATA2LSB || header[6] != EV_CURRENT {
        return Err("ELF byte order or identification version is unsupported".to_owned());
    }

    let expected_header_size = if expected_class == ELFCLASS64 {
        ELF64_HEADER_SIZE as u16
    } else {
        ELF32_HEADER_SIZE as u16
    };
    let e_type = read_u16(header, 16)?;
    let e_machine = read_u16(header, 18)?;
    let e_version = read_u32(header, 20)?;
    let e_ehsize = read_u16(header, if expected_class == ELFCLASS64 { 52 } else { 40 })?;
    if e_type != ET_DYN || e_version != EV_CURRENT as u32 || e_ehsize != expected_header_size {
        return Err(format!(
            "invalid ELF header fields: type={e_type}, version={e_version}, header_size={e_ehsize}"
        ));
    }
    if let Some(expected_machine) = expected_elf_machine() {
        if e_machine != expected_machine {
            return Err(format!(
                "ELF machine mismatch: expected {expected_machine}, found {e_machine}"
            ));
        }
    }
    Ok(format!(
        "valid ELF{} ET_DYN, little-endian, machine={e_machine}",
        if expected_class == ELFCLASS64 { 64 } else { 32 }
    ))
}
