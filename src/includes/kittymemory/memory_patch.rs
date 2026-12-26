use crate::includes::kittymemory::kitty_utils::{try_from_hex, HexError};
use crate::includes::kittymemory::{
    try_mem_read, try_mem_write, try_read2hexstr, validate_readable_range, MemoryError, ProcMap,
};
use core::ffi::c_void;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct MemoryPatch {
    address: usize,
    size: usize,
    orig_code: Vec<u8>,
    patch_code: Vec<u8>,
}

impl MemoryPatch {
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a patch after taking a complete, owned snapshot of the target.
    ///
    /// # Safety
    /// The target address must refer to the intended process mapping, which
    /// must not be concurrently unmapped or replaced during the snapshot.
    pub unsafe fn try_from_absolute(address: usize, patch: &[u8]) -> Result<Self, MemoryError> {
        if address == 0 || patch.is_empty() || patch.len() > i32::MAX as usize {
            return Err(MemoryError::InvalidInput);
        }
        validate_readable_range(address, patch.len())?;
        let mut patch_code = Vec::new();
        patch_code
            .try_reserve_exact(patch.len())
            .map_err(|_| MemoryError::AllocationFailed)?;
        patch_code.extend_from_slice(patch);

        let mut orig_code = Vec::new();
        orig_code
            .try_reserve_exact(patch.len())
            .map_err(|_| MemoryError::AllocationFailed)?;
        orig_code.resize(patch.len(), 0);
        unsafe {
            try_mem_read(
                orig_code.as_mut_ptr().cast(),
                address as *const c_void,
                patch.len(),
            )?;
        }

        Ok(Self {
            address,
            size: patch.len(),
            orig_code,
            patch_code,
        })
    }

    /// Compatibility constructor. Failed reads produce an invalid patch.
    ///
    /// # Safety
    /// See [`Self::try_from_absolute`].
    pub unsafe fn from_absolute(address: usize, patch: &[u8]) -> Self {
        unsafe { Self::try_from_absolute(address, patch) }.unwrap_or_default()
    }

    /// Creates a patch at an offset within a process map.
    ///
    /// # Safety
    /// The mapped region must remain stable while its snapshot is read.
    pub unsafe fn try_from_map(
        map: &ProcMap,
        relative_address: usize,
        patch: &[u8],
    ) -> Result<Self, MemoryError> {
        if !map.is_valid() || relative_address == 0 || patch.is_empty() {
            return Err(MemoryError::InvalidInput);
        }
        if relative_address >= map.length || patch.len() > map.length - relative_address {
            return Err(MemoryError::UnmappedRange);
        }
        let base = usize::try_from(map.start_address).map_err(|_| MemoryError::InvalidRange)?;
        let address = base
            .checked_add(relative_address)
            .ok_or(MemoryError::InvalidRange)?;
        unsafe { Self::try_from_absolute(address, patch) }
    }

    /// Compatibility constructor. Failed reads produce an invalid patch.
    ///
    /// # Safety
    /// See [`Self::try_from_map`].
    pub unsafe fn from_map(map: &ProcMap, relative_address: usize, patch: &[u8]) -> Self {
        unsafe { Self::try_from_map(map, relative_address, patch) }.unwrap_or_default()
    }

    /// Creates a patch from compatible KittyMemory hexadecimal input.
    ///
    /// # Safety
    /// The target address must remain mapped and readable during snapshotting.
    pub unsafe fn try_create_with_hex_absolute(
        address: usize,
        hex: &str,
    ) -> Result<Self, MemoryError> {
        let bytes = try_from_hex(hex).map_err(map_hex_error)?;
        unsafe { Self::try_from_absolute(address, &bytes) }
    }

    /// Compatibility constructor. Invalid hex or failed reads produce an
    /// invalid patch.
    ///
    /// # Safety
    /// See [`Self::try_create_with_hex_absolute`].
    pub unsafe fn create_with_hex_absolute(address: usize, hex: &str) -> Self {
        unsafe { Self::try_create_with_hex_absolute(address, hex) }.unwrap_or_default()
    }

    /// Creates a patch from a map-relative address and hexadecimal bytes.
    ///
    /// # Safety
    /// The target mapping must remain stable during snapshotting.
    pub unsafe fn try_create_with_hex(
        map: &ProcMap,
        relative_address: usize,
        hex: &str,
    ) -> Result<Self, MemoryError> {
        let bytes = try_from_hex(hex).map_err(map_hex_error)?;
        unsafe { Self::try_from_map(map, relative_address, &bytes) }
    }

    /// Compatibility constructor. Invalid input or failed reads produce an
    /// invalid patch.
    ///
    /// # Safety
    /// See [`Self::try_create_with_hex`].
    pub unsafe fn create_with_hex(map: &ProcMap, relative_address: usize, hex: &str) -> Self {
        unsafe { Self::try_create_with_hex(map, relative_address, hex) }.unwrap_or_default()
    }

    pub fn is_valid(&self) -> bool {
        self.address != 0
            && self.size > 0
            && self.orig_code.len() == self.size
            && self.patch_code.len() == self.size
    }

    pub fn get_patch_size(&self) -> usize {
        self.size
    }

    pub fn get_target_address(&self) -> usize {
        self.address
    }

    /// Restores the owned snapshot to the target process address.
    ///
    /// # Safety
    /// The target mapping must remain stable and identify the original target.
    pub unsafe fn try_restore(&self) -> Result<(), MemoryError> {
        if !self.is_valid() {
            return Err(MemoryError::InvalidInput);
        }
        unsafe {
            try_mem_write(
                self.address as *mut c_void,
                self.orig_code.as_ptr().cast(),
                self.size,
            )
        }
    }

    /// Compatibility wrapper for [`Self::try_restore`].
    ///
    /// # Safety
    /// See [`Self::try_restore`].
    pub unsafe fn restore(&self) -> bool {
        unsafe { self.try_restore() }.is_ok()
    }

    /// Applies the owned patch bytes to the target process address.
    ///
    /// # Safety
    /// The target mapping must remain stable and identify the intended target.
    pub unsafe fn try_modify(&self) -> Result<(), MemoryError> {
        if !self.is_valid() {
            return Err(MemoryError::InvalidInput);
        }
        unsafe {
            try_mem_write(
                self.address as *mut c_void,
                self.patch_code.as_ptr().cast(),
                self.size,
            )
        }
    }

    /// Compatibility wrapper for [`Self::try_modify`].
    ///
    /// # Safety
    /// See [`Self::try_modify`].
    pub unsafe fn modify(&self) -> bool {
        unsafe { self.try_modify() }.is_ok()
    }

    /// Reads the current bytes from the target.
    ///
    /// # Safety
    /// The target mapping must remain stable for the duration of the read.
    pub unsafe fn try_get_curr_bytes(&self) -> Result<String, MemoryError> {
        if !self.is_valid() {
            return Err(MemoryError::InvalidInput);
        }
        unsafe { try_read2hexstr(self.address as *const c_void, self.size) }
    }

    /// Compatibility wrapper for [`Self::try_get_curr_bytes`].
    ///
    /// # Safety
    /// See [`Self::try_get_curr_bytes`].
    pub unsafe fn get_curr_bytes(&self) -> String {
        unsafe { self.try_get_curr_bytes() }.unwrap_or_default()
    }

    pub fn get_orig_bytes(&self) -> String {
        if self.is_valid() {
            crate::includes::kittymemory::to_hex(&self.orig_code)
        } else {
            String::new()
        }
    }

    pub fn get_patch_bytes(&self) -> String {
        if self.is_valid() {
            crate::includes::kittymemory::to_hex(&self.patch_code)
        } else {
            String::new()
        }
    }
}

fn map_hex_error(error: HexError) -> MemoryError {
    match error {
        HexError::InvalidInput => MemoryError::InvalidInput,
        HexError::AllocationFailed => MemoryError::AllocationFailed,
    }
}
