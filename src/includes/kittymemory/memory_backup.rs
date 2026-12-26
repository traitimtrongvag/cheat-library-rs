use crate::includes::kittymemory::{
    try_mem_read, try_mem_write, try_read2hexstr, validate_readable_range, MemoryError, ProcMap,
};
use core::ffi::c_void;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct MemoryBackup {
    address: usize,
    size: usize,
    orig_code: Vec<u8>,
}

impl MemoryBackup {
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates an owned snapshot of an absolute process-memory range.
    ///
    /// # Safety
    /// The address must refer to the intended mapping, which must remain
    /// readable and stable while the snapshot is taken.
    pub unsafe fn try_from_absolute(
        address: usize,
        backup_size: usize,
    ) -> Result<Self, MemoryError> {
        if address == 0 || backup_size == 0 || backup_size > i32::MAX as usize {
            return Err(MemoryError::InvalidInput);
        }
        validate_readable_range(address, backup_size)?;
        let mut original = Vec::new();
        original
            .try_reserve_exact(backup_size)
            .map_err(|_| MemoryError::AllocationFailed)?;
        original.resize(backup_size, 0);
        unsafe {
            try_mem_read(
                original.as_mut_ptr().cast(),
                address as *const c_void,
                backup_size,
            )?;
        }
        Ok(Self {
            address,
            size: backup_size,
            orig_code: original,
        })
    }

    /// Compatibility constructor. Failed snapshots produce an invalid backup.
    ///
    /// # Safety
    /// See [`Self::try_from_absolute`].
    pub unsafe fn from_absolute(address: usize, backup_size: usize) -> Self {
        unsafe { Self::try_from_absolute(address, backup_size) }.unwrap_or_default()
    }

    /// Creates an owned snapshot at a map-relative address.
    ///
    /// # Safety
    /// The map must describe the intended process mapping, which must remain
    /// stable while the snapshot is taken.
    pub unsafe fn try_from_map(
        map: &ProcMap,
        relative_address: usize,
        backup_size: usize,
    ) -> Result<Self, MemoryError> {
        if !map.is_valid() || relative_address == 0 || backup_size == 0 {
            return Err(MemoryError::InvalidInput);
        }
        if relative_address >= map.length || backup_size > map.length - relative_address {
            return Err(MemoryError::UnmappedRange);
        }
        let base = usize::try_from(map.start_address).map_err(|_| MemoryError::InvalidRange)?;
        let address = base
            .checked_add(relative_address)
            .ok_or(MemoryError::InvalidRange)?;
        unsafe { Self::try_from_absolute(address, backup_size) }
    }

    /// Compatibility constructor. Failed snapshots produce an invalid backup.
    ///
    /// # Safety
    /// See [`Self::try_from_map`].
    pub unsafe fn from_map(map: &ProcMap, relative_address: usize, backup_size: usize) -> Self {
        unsafe { Self::try_from_map(map, relative_address, backup_size) }.unwrap_or_default()
    }

    pub fn is_valid(&self) -> bool {
        self.address != 0 && self.size > 0 && self.orig_code.len() == self.size
    }

    pub fn get_backup_size(&self) -> usize {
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
}
