use std::collections::HashMap;
use std::ffi::{c_void, CStr, CString};
use std::fmt;
use std::ptr::NonNull;
use std::sync::{Mutex, OnceLock};

#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
use crate::includes::dobby::{DobbyDestroy, DobbyHook, RT_SUCCESS};
use crate::includes::kittymemory::{get_library_base_map_by_name, MemoryError, MemoryPatch};

#[derive(Debug)]
pub enum MacroError {
    InvalidAddress,
    HookTargetNotExecutable(usize),
    InvalidHex,
    LibraryNotMapped(String),
    SymbolLookup(String),
    Il2CppMethodNotFound,
    PatchNotFound(usize),
    PatchConflict(usize),
    AddressNotReadable(usize),
    PatchTooLarge(usize),
    PatchSnapshotFailed {
        address: usize,
        source: MemoryError,
    },
    PatchFailed {
        address: usize,
        operation: &'static str,
    },
    ProtectionRestoreFailed(usize),
    HookFailed(i32),
    DobbyUnavailable,
    HookMissingOriginal,
    RollbackFailed(i32),
    InteriorNul,
    StatePoisoned,
}

impl fmt::Display for MacroError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidAddress => write!(f, "address or replacement pointer is null"),
            Self::HookTargetNotExecutable(address) => {
                write!(f, "hook target is not executable at {address:#x}")
            }
            Self::InvalidHex => write!(f, "patch bytes must be non-empty, even-length hexadecimal"),
            Self::LibraryNotMapped(name) => write!(f, "library is not mapped: {name}"),
            Self::SymbolLookup(message) => write!(f, "symbol lookup failed: {message}"),
            Self::Il2CppMethodNotFound => {
                write!(f, "IL2CPP method was not found or IL2CPP is not attached")
            }
            Self::PatchNotFound(address) => write!(f, "no patch is registered at {address:#x}"),
            Self::PatchConflict(address) => {
                write!(f, "a different patch is already registered at {address:#x}")
            }
            Self::AddressNotReadable(address) => {
                write!(f, "patch target is not readable at {address:#x}")
            }
            Self::PatchTooLarge(size) => {
                write!(f, "patch size exceeds the supported limit: {size} bytes")
            }
            Self::PatchSnapshotFailed { address, source } => {
                write!(
                    f,
                    "could not snapshot patch target at {address:#x}: {source}"
                )
            }
            Self::PatchFailed { address, operation } => {
                write!(f, "patch {operation} failed at {address:#x}")
            }
            Self::HookFailed(code) => write!(f, "Dobby hook failed with status {code}"),
            Self::DobbyUnavailable => {
                write!(f, "Dobby hooks are unavailable in host-test builds")
            }
            Self::HookMissingOriginal => {
                write!(f, "hook succeeded without returning an original function")
            }
            Self::RollbackFailed(code) => write!(f, "hook rollback failed with status {code}"),
            Self::ProtectionRestoreFailed(address) => {
                write!(f, "could not restore memory protection at {address:#x}")
            }
            Self::InteriorNul => write!(f, "library or symbol name contains an interior NUL byte"),
            Self::StatePoisoned => write!(f, "macro helper state lock is poisoned"),
        }
    }
}

impl std::error::Error for MacroError {}

pub type MacroResult<T> = std::result::Result<T, MacroError>;
type Result<T> = MacroResult<T>;

static PATCHES: OnceLock<Mutex<HashMap<usize, MemoryPatch>>> = OnceLock::new();
static LIBRARY_HANDLES: OnceLock<Mutex<HashMap<String, usize>>> = OnceLock::new();

fn patches() -> &'static Mutex<HashMap<usize, MemoryPatch>> {
    PATCHES.get_or_init(|| Mutex::new(HashMap::new()))
}

fn library_handles() -> &'static Mutex<HashMap<String, usize>> {
    LIBRARY_HANDLES.get_or_init(|| Mutex::new(HashMap::new()))
}

/// # Safety
/// The library must remain loaded while its mapped ELF headers are inspected.
unsafe fn library_base(library: &str) -> Result<usize> {
    let map = unsafe { get_library_base_map_by_name(library) };
    if !map.is_valid() {
        return Err(MacroError::LibraryNotMapped(library.to_owned()));
    }
    usize::try_from(map.start_address).map_err(|_| MacroError::InvalidAddress)
}

/// # Safety
/// The library mapping must remain stable while its base address is resolved.
unsafe fn library_address(library: &str, offset: usize) -> Result<usize> {
    unsafe { library_base(library) }?
        .checked_add(offset)
        .filter(|address| *address != 0)
        .ok_or(MacroError::InvalidAddress)
}

fn cached_library_handle(library: &str) -> Result<usize> {
    let mut handles = library_handles()
        .lock()
        .map_err(|_| MacroError::StatePoisoned)?;
    if let Some(&handle) = handles.get(library) {
        return Ok(handle);
    }

    let library_c = CString::new(library).map_err(|_| MacroError::InteriorNul)?;
    let handle = unsafe { libc::dlopen(library_c.as_ptr(), libc::RTLD_NOW) };
    if handle.is_null() {
        let detail = unsafe {
            let error = libc::dlerror();
            if error.is_null() {
                "unknown dynamic-loader error".to_owned()
            } else {
                CStr::from_ptr(error).to_string_lossy().into_owned()
            }
        };
        return Err(MacroError::SymbolLookup(format!("{library}: {detail}")));
    }

    let handle = handle as usize;
    // Keep the handle alive so returned symbol addresses remain mapped.
    handles.insert(library.to_owned(), handle);
    Ok(handle)
}

fn symbol_address(library: &str, symbol: &str) -> Result<usize> {
    let handle = cached_library_handle(library)?;
    let symbol_c = CString::new(symbol).map_err(|_| MacroError::InteriorNul)?;
    unsafe {
        libc::dlerror();
    }
    let address = unsafe { libc::dlsym(handle as *mut c_void, symbol_c.as_ptr()) };
    if address.is_null() {
        let detail = unsafe {
            let error = libc::dlerror();
            if error.is_null() {
                "symbol resolved to a null address".to_owned()
            } else {
                CStr::from_ptr(error).to_string_lossy().into_owned()
            }
        };
        return Err(MacroError::SymbolLookup(format!(
            "{library}!{symbol}: {detail}"
        )));
    }
    Ok(address as usize)
}

fn checked_hook_target(
    target: usize,
    replacement: *mut c_void,
) -> Result<(*mut c_void, *mut c_void)> {
    if target == 0 || replacement.is_null() {
        return Err(MacroError::InvalidAddress);
    }
    let map = crate::includes::kittymemory::get_address_map(target as *const c_void);
    if !map.is_valid() || target as u64 >= map.end_address || !map.executable {
        return Err(MacroError::HookTargetNotExecutable(target));
    }
    Ok((target as *mut c_void, replacement))
}

fn ensure_dobby_available() -> Result<()> {
    #[cfg(all(feature = "host-tests", not(target_os = "android")))]
    {
        Err(MacroError::DobbyUnavailable)
    }
    #[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
    {
        Ok(())
    }
}

/// Installs a Dobby inline hook and returns its original function pointer.
///
/// # Safety
/// `target` must be a valid executable function address and `replacement` must
/// have a compatible ABI and signature. The caller must use the returned
/// pointer only with that original function signature.
pub unsafe fn hook_address_with_original(
    target: usize,
    replacement: *mut c_void,
) -> Result<NonNull<c_void>> {
    #[cfg(all(feature = "host-tests", not(target_os = "android")))]
    {
        let _ = (target, replacement);
        Err(MacroError::DobbyUnavailable)
    }
    #[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
    {
        let (target, replacement) = checked_hook_target(target, replacement)?;
        let mut original = std::ptr::null_mut();
        let status = unsafe { DobbyHook(target, replacement, &mut original) };
        if status != RT_SUCCESS {
            return Err(MacroError::HookFailed(status));
        }
        match NonNull::new(original) {
            Some(original) => Ok(original),
            None => {
                let status = unsafe { DobbyDestroy(target) };
                if status != RT_SUCCESS {
                    Err(MacroError::RollbackFailed(status))
                } else {
                    Err(MacroError::HookMissingOriginal)
                }
            }
        }
    }
}

/// Installs a Dobby inline hook without requesting an original function.
///
/// # Safety
/// `target` must be a valid executable function address and `replacement` must
/// have a compatible ABI and signature.
pub unsafe fn hook_address_without_original(target: usize, replacement: *mut c_void) -> Result<()> {
    #[cfg(all(feature = "host-tests", not(target_os = "android")))]
    {
        let _ = (target, replacement);
        Err(MacroError::DobbyUnavailable)
    }
    #[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
    {
        let (target, replacement) = checked_hook_target(target, replacement)?;
        let status = unsafe { DobbyHook(target, replacement, std::ptr::null_mut()) };
        if status == RT_SUCCESS {
            Ok(())
        } else {
            Err(MacroError::HookFailed(status))
        }
    }
}

/// Hooks a function at a library-relative offset and returns its original.
///
/// # Safety
/// The library must remain loaded while resolving the target. The target and
/// replacement must satisfy [`hook_address_with_original`]'s safety contract.
pub unsafe fn hook_library_with_original(
    library: &str,
    offset: usize,
    replacement: *mut c_void,
) -> Result<NonNull<c_void>> {
    ensure_dobby_available()?;
    let target = unsafe { library_address(library, offset)? };
    unsafe { hook_address_with_original(target, replacement) }
}

/// Hooks a library-relative function without requesting its original.
///
/// # Safety
/// The library must remain loaded while resolving the target. The target and
/// replacement must satisfy [`hook_address_without_original`]'s safety contract.
pub unsafe fn hook_library_without_original(
    library: &str,
    offset: usize,
    replacement: *mut c_void,
) -> Result<()> {
    ensure_dobby_available()?;
    let target = unsafe { library_address(library, offset)? };
    unsafe { hook_address_without_original(target, replacement) }
}

/// Hooks a dynamic-library symbol and returns its original function.
///
/// # Safety
/// The symbol and replacement must have compatible function ABIs and signatures.
pub unsafe fn hook_symbol_with_original(
    library: &str,
    symbol: &str,
    replacement: *mut c_void,
) -> Result<NonNull<c_void>> {
    ensure_dobby_available()?;
    let target = symbol_address(library, symbol)?;
    unsafe { hook_address_with_original(target, replacement) }
}

/// Hooks a dynamic-library symbol without requesting its original.
///
/// # Safety
/// The symbol and replacement must have compatible function ABIs and signatures.
pub unsafe fn hook_symbol_without_original(
    library: &str,
    symbol: &str,
    replacement: *mut c_void,
) -> Result<()> {
    ensure_dobby_available()?;
    let target = symbol_address(library, symbol)?;
    unsafe { hook_address_without_original(target, replacement) }
}

/// Hooks a library-relative function through the existing page-protection helper.
///
/// # Safety
/// The library must remain loaded while resolving the target, and `replacement`
/// must have a compatible ABI and signature with the target.
pub unsafe fn direct_hook_library(
    library: &str,
    offset: usize,
    replacement: *mut c_void,
) -> Result<NonNull<c_void>> {
    #[cfg(all(feature = "host-tests", not(target_os = "android")))]
    {
        let _ = (library, offset, replacement);
        Err(MacroError::DobbyUnavailable)
    }
    #[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
    {
        let target = unsafe { library_address(library, offset)? };
        let (_, replacement) = checked_hook_target(target, replacement)?;
        let original_protection =
            crate::includes::kittymemory::get_address_map(target as *const c_void).protection;

        let mut original = std::ptr::null_mut();
        let hooked =
            crate::includes::tools::tools::hook(target as *mut c_void, replacement, &mut original);
        let current_protection =
            crate::includes::kittymemory::get_address_map(target as *const c_void).protection;
        if current_protection != original_protection
            && !crate::includes::tools::tools::set_page_protection(
                target as *mut c_void,
                original_protection,
            )
        {
            if hooked {
                let status = unsafe { DobbyDestroy(target as *mut c_void) };
                if status != RT_SUCCESS {
                    return Err(MacroError::RollbackFailed(status));
                }
            }
            return Err(MacroError::ProtectionRestoreFailed(target));
        }
        if !hooked {
            return Err(MacroError::HookFailed(-1));
        }
        if let Some(original) = NonNull::new(original) {
            return Ok(original);
        }

        let status = unsafe { DobbyDestroy(target as *mut c_void) };
        if status != RT_SUCCESS {
            Err(MacroError::RollbackFailed(status))
        } else {
            Err(MacroError::HookMissingOriginal)
        }
    }
}

fn il2cpp_method_address(
    image: &str,
    namespace: &str,
    class_name: &str,
    method: &str,
    argument_count: i32,
) -> Result<usize> {
    crate::includes::il2cpp_sdk::get_method_offset(
        image,
        namespace,
        class_name,
        method,
        argument_count,
    )
    .and_then(|address| NonNull::new(address).map(|p| p.as_ptr() as usize))
    .ok_or(MacroError::Il2CppMethodNotFound)
}

/// Hooks an IL2CPP method by image, namespace, class, method, and arity.
///
/// # Safety
/// IL2CPP must be attached and the replacement must match the resolved method's ABI.
pub unsafe fn hook_il2cpp_with_original(
    image: &str,
    namespace: &str,
    class_name: &str,
    method: &str,
    argument_count: i32,
    replacement: *mut c_void,
) -> Result<NonNull<c_void>> {
    ensure_dobby_available()?;
    let target = il2cpp_method_address(image, namespace, class_name, method, argument_count)?;
    unsafe { hook_address_with_original(target, replacement) }
}

/// Hooks an IL2CPP method without requesting its original.
///
/// # Safety
/// IL2CPP must be attached and the replacement must match the resolved method's ABI.
pub unsafe fn hook_il2cpp_without_original(
    image: &str,
    namespace: &str,
    class_name: &str,
    method: &str,
    argument_count: i32,
    replacement: *mut c_void,
) -> Result<()> {
    ensure_dobby_available()?;
    let target = il2cpp_method_address(image, namespace, class_name, method, argument_count)?;
    unsafe { hook_address_without_original(target, replacement) }
}

/// Compatibility wrapper around [`hook_il2cpp_with_original`].
///
/// # Safety
/// Has the same safety requirements as [`hook_il2cpp_with_original`].
pub unsafe fn hook_il2cpp_logged(
    image: &str,
    namespace: &str,
    class_name: &str,
    method: &str,
    argument_count: i32,
    replacement: *mut c_void,
) -> Result<NonNull<c_void>> {
    ensure_dobby_available()?;
    unsafe {
        hook_il2cpp_with_original(
            image,
            namespace,
            class_name,
            method,
            argument_count,
            replacement,
        )
    }
}

fn normalized_hex(hex: &str) -> Result<String> {
    let mut normalized = hex.to_owned();
    if !crate::includes::kittymemory::validate_hex_string(&mut normalized) {
        return Err(MacroError::InvalidHex);
    }
    Ok(normalized.to_ascii_lowercase())
}

unsafe fn set_patch(address: usize, hex: Option<&str>, enabled: bool) -> Result<()> {
    if address == 0 {
        return Err(MacroError::InvalidAddress);
    }
    let mut registered = patches().lock().map_err(|_| MacroError::StatePoisoned)?;

    if let Some(existing) = registered.get(&address) {
        if let Some(hex) = hex {
            if normalized_hex(hex)? != existing.get_patch_bytes() {
                return Err(MacroError::PatchConflict(address));
            }
        } else if enabled {
            return Err(MacroError::InvalidHex);
        }
        let operation = if enabled {
            unsafe { existing.try_modify() }
        } else {
            unsafe { existing.try_restore() }
        };
        return operation.map_err(|_| MacroError::PatchFailed {
            address,
            operation: if enabled { "apply" } else { "restore" },
        });
    }

    let hex = hex.ok_or(MacroError::PatchNotFound(address))?;
    let normalized = normalized_hex(hex)?;
    let map = crate::includes::kittymemory::get_address_map(address as *const c_void);
    let patch_len = normalized.len() / 2;
    if patch_len > i32::MAX as usize {
        return Err(MacroError::PatchTooLarge(patch_len));
    }
    let address_u64 = u64::try_from(address).map_err(|_| MacroError::InvalidAddress)?;
    let remaining = map
        .end_address
        .checked_sub(address_u64)
        .and_then(|length| usize::try_from(length).ok());
    if !map.is_valid()
        || address_u64 >= map.end_address
        || !map.readable
        || remaining.map_or(true, |length| patch_len > length)
    {
        return Err(MacroError::AddressNotReadable(address));
    }
    let patch = unsafe { MemoryPatch::try_create_with_hex_absolute(address, &normalized) }
        .map_err(|source| MacroError::PatchSnapshotFailed { address, source })?;
    if !patch.is_valid() {
        return Err(MacroError::PatchSnapshotFailed {
            address,
            source: MemoryError::InvalidInput,
        });
    }
    registered.insert(address, patch);
    let patch = registered
        .get(&address)
        .ok_or(MacroError::PatchNotFound(address))?;
    let operation = if enabled {
        unsafe { patch.try_modify() }
    } else {
        unsafe { patch.try_restore() }
    };
    operation.map_err(|_| MacroError::PatchFailed {
        address,
        operation: if enabled { "apply" } else { "restore" },
    })?;
    Ok(())
}

/// Applies a hexadecimal patch at an absolute process address.
///
/// # Safety
/// `address` must refer to readable memory for the full patch length. The
/// caller must ensure concurrent execution cannot observe unsafe partial code.
pub unsafe fn patch_address(address: usize, hex: &str) -> Result<()> {
    unsafe { set_patch(address, Some(hex), true) }
}

/// Applies or restores a patch at an absolute address.
///
/// # Safety
/// Has the same safety requirements as [`patch_address`].
pub unsafe fn switch_patch_address(address: usize, hex: &str, enabled: bool) -> Result<()> {
    unsafe { set_patch(address, Some(hex), enabled) }
}

/// Restores a previously registered patch at an absolute address.
///
/// # Safety
/// The address must be the same valid patch target previously registered.
pub unsafe fn restore_patch_address(address: usize) -> Result<()> {
    unsafe { set_patch(address, None, false) }
}

/// Applies a hexadecimal patch at a library-relative offset.
///
/// # Safety
/// The library must remain loaded. The resolved address must be readable for
/// the patch length and safe to modify.
pub unsafe fn patch_library(library: &str, offset: usize, hex: &str) -> Result<()> {
    let address = unsafe { library_address(library, offset)? };
    unsafe { patch_address(address, hex) }
}

/// Applies or restores a library-relative patch.
///
/// # Safety
/// Has the same safety requirements as [`patch_library`].
pub unsafe fn switch_patch_library(
    library: &str,
    offset: usize,
    hex: &str,
    enabled: bool,
) -> Result<()> {
    let address = unsafe { library_address(library, offset)? };
    unsafe { switch_patch_address(address, hex, enabled) }
}

/// Restores a previously registered library-relative patch.
///
/// # Safety
/// The library mapping must remain loaded, and the library and offset must
/// identify the same valid patch target.
pub unsafe fn restore_patch_library(library: &str, offset: usize) -> Result<()> {
    let address = unsafe { library_address(library, offset)? };
    unsafe { restore_patch_address(address) }
}

/// Applies a hexadecimal patch to a dynamic-library symbol.
///
/// # Safety
/// The symbol must refer to readable memory and patching must be safe while the
/// process is running.
pub unsafe fn patch_symbol(library: &str, symbol: &str, hex: &str) -> Result<()> {
    unsafe { patch_address(symbol_address(library, symbol)?, hex) }
}

/// Applies or restores a patch to a dynamic-library symbol.
///
/// # Safety
/// Has the same safety requirements as [`patch_symbol`].
pub unsafe fn switch_patch_symbol(
    library: &str,
    symbol: &str,
    hex: &str,
    enabled: bool,
) -> Result<()> {
    unsafe { switch_patch_address(symbol_address(library, symbol)?, hex, enabled) }
}

/// Restores a previously registered symbol patch.
///
/// # Safety
/// The library and symbol must identify the same valid patch target.
pub unsafe fn restore_patch_symbol(library: &str, symbol: &str) -> Result<()> {
    unsafe { restore_patch_address(symbol_address(library, symbol)?) }
}

/// Applies a hexadecimal patch to an IL2CPP method.
///
/// # Safety
/// IL2CPP must be attached; the method address must be safe to patch.
pub unsafe fn patch_il2cpp(
    image: &str,
    namespace: &str,
    class_name: &str,
    method: &str,
    argument_count: i32,
    hex: &str,
) -> Result<()> {
    let address = il2cpp_method_address(image, namespace, class_name, method, argument_count)?;
    unsafe { patch_address(address, hex) }
}

/// Applies or restores a patch to an IL2CPP method.
///
/// # Safety
/// Has the same safety requirements as [`patch_il2cpp`].
pub unsafe fn switch_patch_il2cpp(
    image: &str,
    namespace: &str,
    class_name: &str,
    method: &str,
    argument_count: i32,
    hex: &str,
    enabled: bool,
) -> Result<()> {
    let address = il2cpp_method_address(image, namespace, class_name, method, argument_count)?;
    unsafe { switch_patch_address(address, hex, enabled) }
}

/// Restores a previously registered IL2CPP method patch.
///
/// # Safety
/// IL2CPP must be attached and the method must resolve to the original target.
pub unsafe fn restore_patch_il2cpp(
    image: &str,
    namespace: &str,
    class_name: &str,
    method: &str,
    argument_count: i32,
) -> Result<()> {
    let address = il2cpp_method_address(image, namespace, class_name, method, argument_count)?;
    unsafe { restore_patch_address(address) }
}

#[macro_export]
macro_rules! hook_library {
    ($library:expr, $offset:expr, $replacement:expr) => {
        $crate::hook_library_with_original(
            $library,
            $offset,
            $replacement as *mut ::core::ffi::c_void,
        )
    };
}

#[macro_export]
macro_rules! hook_library_no_original {
    ($library:expr, $offset:expr, $replacement:expr) => {
        $crate::hook_library_without_original(
            $library,
            $offset,
            $replacement as *mut ::core::ffi::c_void,
        )
    };
}

#[macro_export]
macro_rules! hook_address {
    ($address:expr, $replacement:expr) => {
        $crate::hook_address_with_original($address, $replacement as *mut ::core::ffi::c_void)
    };
}

#[macro_export]
macro_rules! hook_address_no_original {
    ($address:expr, $replacement:expr) => {
        $crate::hook_address_without_original($address, $replacement as *mut ::core::ffi::c_void)
    };
}

#[macro_export]
macro_rules! hook_symbol {
    ($library:expr, $symbol:expr, $replacement:expr) => {
        $crate::hook_symbol_with_original(
            $library,
            $symbol,
            $replacement as *mut ::core::ffi::c_void,
        )
    };
}

#[macro_export]
macro_rules! hook_symbol_no_original {
    ($library:expr, $symbol:expr, $replacement:expr) => {
        $crate::hook_symbol_without_original(
            $library,
            $symbol,
            $replacement as *mut ::core::ffi::c_void,
        )
    };
}

#[macro_export]
macro_rules! hook_direct {
    ($library:expr, $offset:expr, $replacement:expr) => {
        $crate::direct_hook_library($library, $offset, $replacement as *mut ::core::ffi::c_void)
    };
}

#[macro_export]
macro_rules! hook_il2cpp {
    ($image:expr, $namespace:expr, $class:expr, $method:expr, $args:expr, $replacement:expr) => {
        $crate::hook_il2cpp_with_original(
            $image,
            $namespace,
            $class,
            $method,
            $args,
            $replacement as *mut ::core::ffi::c_void,
        )
    };
}

#[macro_export]
macro_rules! hook_il2cpp_no_original {
    ($image:expr, $namespace:expr, $class:expr, $method:expr, $args:expr, $replacement:expr) => {
        $crate::hook_il2cpp_without_original(
            $image,
            $namespace,
            $class,
            $method,
            $args,
            $replacement as *mut ::core::ffi::c_void,
        )
    };
}

#[macro_export]
macro_rules! hook_il2cpp_logged {
    ($image:expr, $namespace:expr, $class:expr, $method:expr, $args:expr, $replacement:expr) => {
        $crate::hook_il2cpp_logged(
            $image,
            $namespace,
            $class,
            $method,
            $args,
            $replacement as *mut ::core::ffi::c_void,
        )
    };
}

#[macro_export]
macro_rules! patch_address {
    ($address:expr, $hex:expr) => {
        $crate::patch_address($address, $hex)
    };
}

#[macro_export]
macro_rules! patch_address_switch {
    ($address:expr, $hex:expr, $enabled:expr) => {
        $crate::switch_patch_address($address, $hex, $enabled)
    };
}

#[macro_export]
macro_rules! restore_address_patch {
    ($address:expr) => {
        $crate::restore_patch_address($address)
    };
}

#[macro_export]
macro_rules! patch_library {
    ($library:expr, $offset:expr, $hex:expr) => {
        $crate::patch_library($library, $offset, $hex)
    };
}

#[macro_export]
macro_rules! patch_library_switch {
    ($library:expr, $offset:expr, $hex:expr, $enabled:expr) => {
        $crate::switch_patch_library($library, $offset, $hex, $enabled)
    };
}

#[macro_export]
macro_rules! restore_library_patch {
    ($library:expr, $offset:expr) => {
        $crate::restore_patch_library($library, $offset)
    };
}

#[macro_export]
macro_rules! patch_symbol {
    ($library:expr, $symbol:expr, $hex:expr) => {
        $crate::patch_symbol($library, $symbol, $hex)
    };
}

#[macro_export]
macro_rules! patch_symbol_switch {
    ($library:expr, $symbol:expr, $hex:expr, $enabled:expr) => {
        $crate::switch_patch_symbol($library, $symbol, $hex, $enabled)
    };
}

#[macro_export]
macro_rules! restore_symbol_patch {
    ($library:expr, $symbol:expr) => {
        $crate::restore_patch_symbol($library, $symbol)
    };
}

#[macro_export]
macro_rules! patch_il2cpp {
    ($image:expr, $namespace:expr, $class:expr, $method:expr, $args:expr, $hex:expr) => {
        $crate::patch_il2cpp($image, $namespace, $class, $method, $args, $hex)
    };
}

#[macro_export]
macro_rules! patch_il2cpp_switch {
    ($image:expr, $namespace:expr, $class:expr, $method:expr, $args:expr, $hex:expr, $enabled:expr) => {
        $crate::switch_patch_il2cpp($image, $namespace, $class, $method, $args, $hex, $enabled)
    };
}

#[macro_export]
macro_rules! restore_il2cpp_patch {
    ($image:expr, $namespace:expr, $class:expr, $method:expr, $args:expr) => {
        $crate::restore_patch_il2cpp($image, $namespace, $class, $method, $args)
    };
}

#[cfg(all(test, feature = "host-tests", not(target_os = "android")))]
mod host_tests {
    use super::{hook_address_with_original, MacroError};
    use std::ptr;

    #[test]
    fn reports_dobby_unavailable_without_calling_native_code() {
        let error = unsafe { hook_address_with_original(0, ptr::null_mut()) }.unwrap_err();
        assert!(matches!(error, MacroError::DobbyUnavailable));
    }
}
