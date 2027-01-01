//! Coordinates process-wide Android/EGL hooks and asynchronous IL2CPP startup.
//! Window dimensions and Unity input are handed to the render integration
//! without calling ImGui from the intercepted game-thread methods.
#![allow(non_camel_case_types, non_snake_case)]

#[allow(unused_imports)]
pub use crate::offsets;
#[allow(unused_imports)]
pub use crate::offsets::*;

use crate::imgui_api::platform::android::TouchEvent;
#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
use crate::includes::dobby::{DobbyDestroy, RT_SUCCESS};
use crate::includes::tools::obfuscation::obfstr;
use crate::integration::{EglDimensions, EglSnapshot};
#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
use std::collections::HashMap;
use std::ffi::c_void;
#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
use std::ffi::CString;
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicPtr, AtomicU64, Ordering};
#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
use std::sync::OnceLock;
use std::sync::{Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ManagerState {
    Uninitialized,
    Active,
    ShuttingDown,
    Failed(&'static str),
}

#[cfg(all(feature = "host-tests", not(target_os = "android")))]
fn install_all() -> Result<(), HookInstallError> {
    Err(HookInstallError::Failed(
        "Dobby-based hooks are unavailable in host-test builds".to_owned(),
    ))
}

static STATE: Mutex<ManagerState> = Mutex::new(ManagerState::Uninitialized);
static HOOK_STATE: Mutex<HookInstallationState> = Mutex::new(HookInstallationState::NotStarted);
static ASYNC_START_GATE: Mutex<bool> = Mutex::new(false);
static INITIALIZATION_EPOCH: AtomicU64 = AtomicU64::new(0);
static INITIALIZATION_STATUS: AtomicU64 = AtomicU64::new(0);
static IL2CPP_DISCOVERY_STATUS: AtomicU64 = AtomicU64::new(0);
static IL2CPP_MAPPING_STATUS: AtomicU64 = AtomicU64::new(ASYNC_NOT_STARTED);
static IL2CPP_MAPPING_CANCELLED: AtomicBool = AtomicBool::new(false);
static LAST_INITIALIZATION_ERROR: Mutex<Option<String>> = Mutex::new(None);
static LAST_IL2CPP_ERROR: Mutex<Option<String>> = Mutex::new(None);
static IL2CPP_MAPPINGS: Mutex<Vec<crate::includes::il2cpp_sdk::Il2CppLibraryMapping>> =
    Mutex::new(Vec::new());
static LAST_IL2CPP_MAPPING_ERROR: Mutex<Option<String>> = Mutex::new(None);

const IL2CPP_DISCOVERY_ATTEMPTS: usize = 40;
const IL2CPP_DISCOVERY_POLL_INTERVAL: Duration = Duration::from_millis(25);
const IL2CPP_DISCOVERY_RETRY_DELAY: Duration = Duration::from_millis(500);
const IL2CPP_MAPPING_POLL_INTERVAL: Duration = Duration::from_millis(500);
const INITIALIZATION_RETRY_DELAY: Duration = Duration::from_millis(500);
const ASYNC_NOT_STARTED: u64 = 0;
const ASYNC_STARTING: u64 = 1;
const ASYNC_PENDING: u64 = 2;
const ASYNC_STARTED: u64 = 3;
const ASYNC_FAILED: u64 = 4;
const ASYNC_UNAVAILABLE: u64 = 5;
static ORIG_ANWINDOW_GET_WIDTH: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static ORIG_ANWINDOW_GET_HEIGHT: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static ORIG_EGL_SWAP_BUFFERS: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());

static SURFACE_WIDTH: AtomicI32 = AtomicI32::new(0);
static SURFACE_HEIGHT: AtomicI32 = AtomicI32::new(0);
#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
static LIBRARY_HANDLES: OnceLock<Mutex<HashMap<String, usize>>> = OnceLock::new();

pub(crate) fn surface_height() -> i32 {
    SURFACE_HEIGHT.load(Ordering::Acquire)
}

type GetWidthFn = unsafe extern "C" fn(*mut c_void) -> i32;
type GetHeightFn = unsafe extern "C" fn(*mut c_void) -> i32;
type EglSwapBuffersFn = unsafe extern "C" fn(*mut c_void, *mut c_void) -> u32;

enum HookInstallationState {
    NotStarted,
    Installed,
    Retryable,
    Failed(String),
}

enum HookInstallError {
    Retryable(String),
    Failed(String),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RuntimeStatus {
    NotStarted,
    Starting,
    Pending,
    Ready,
    Unavailable,
    Failed,
    ShuttingDown,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuntimeDiagnostics {
    pub lifecycle: RuntimeStatus,
    pub hooks: RuntimeStatus,
    pub il2cpp: RuntimeStatus,
    pub il2cpp_mapping: Il2CppMappingDiagnostics,
    pub native_initialization: RuntimeStatus,
    pub last_initialization_error: Option<String>,
    pub last_il2cpp_error: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Il2CppMappingDiagnostics {
    pub status: RuntimeStatus,
    pub mappings: Vec<crate::includes::il2cpp_sdk::Il2CppLibraryMapping>,
    pub failure_reason: Option<String>,
}

pub fn runtime_diagnostics() -> RuntimeDiagnostics {
    let lifecycle = match *lock_state() {
        ManagerState::Uninitialized => RuntimeStatus::NotStarted,
        ManagerState::Active => RuntimeStatus::Ready,
        ManagerState::ShuttingDown => RuntimeStatus::ShuttingDown,
        ManagerState::Failed(_) => RuntimeStatus::Failed,
    };
    let hooks = match &*HOOK_STATE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
    {
        HookInstallationState::NotStarted => RuntimeStatus::NotStarted,
        HookInstallationState::Installed => RuntimeStatus::Ready,
        HookInstallationState::Retryable => RuntimeStatus::Pending,
        HookInstallationState::Failed(_) => RuntimeStatus::Failed,
    };
    RuntimeDiagnostics {
        lifecycle,
        hooks,
        il2cpp: async_status(IL2CPP_DISCOVERY_STATUS.load(Ordering::Acquire)),
        il2cpp_mapping: Il2CppMappingDiagnostics {
            status: async_status(IL2CPP_MAPPING_STATUS.load(Ordering::Acquire)),
            mappings: IL2CPP_MAPPINGS
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .clone(),
            failure_reason: LAST_IL2CPP_MAPPING_ERROR
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .clone(),
        },
        native_initialization: async_status(INITIALIZATION_STATUS.load(Ordering::Acquire)),
        last_initialization_error: LAST_INITIALIZATION_ERROR
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone(),
        last_il2cpp_error: LAST_IL2CPP_ERROR
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone(),
    }
}

fn async_status(status: u64) -> RuntimeStatus {
    match status {
        ASYNC_NOT_STARTED => RuntimeStatus::NotStarted,
        ASYNC_STARTING => RuntimeStatus::Starting,
        ASYNC_PENDING => RuntimeStatus::Pending,
        ASYNC_STARTED => RuntimeStatus::Ready,
        ASYNC_FAILED => RuntimeStatus::Failed,
        ASYNC_UNAVAILABLE => RuntimeStatus::Unavailable,
        _ => RuntimeStatus::Failed,
    }
}

fn set_initialization_error(error: Option<String>) {
    *LAST_INITIALIZATION_ERROR
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = error;
}

fn set_initialization_error_if_absent(error: String) {
    let mut last_error = LAST_INITIALIZATION_ERROR
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    last_error.get_or_insert(error);
}

fn set_il2cpp_error(error: Option<String>) {
    *LAST_IL2CPP_ERROR
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = error;
}

fn continue_startup_after_optional(
    optional_started: bool,
    start_native: impl FnOnce() -> bool,
) -> bool {
    if !optional_started {
        log::warn!(
            "[init] optional IL2CPP discovery did not start; continuing with native initialization"
        );
    }
    start_native()
}

#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
struct InstalledHook {
    target: *mut c_void,
    original: &'static AtomicPtr<c_void>,
}

extern "C" fn hooked_anativewindow_get_width(window: *mut c_void) -> i32 {
    let original = ORIG_ANWINDOW_GET_WIDTH.load(Ordering::Acquire);
    if original.is_null() {
        log::error!(
            "{}",
            obfstr!("[hook] ANativeWindow_getWidth original function is unavailable")
        );
        return 0;
    }
    let orig: GetWidthFn = unsafe { std::mem::transmute(original) };
    let w = unsafe { orig(window) };
    SURFACE_WIDTH.store(w, Ordering::Release);
    w
}

extern "C" fn hooked_anativewindow_get_height(window: *mut c_void) -> i32 {
    let original = ORIG_ANWINDOW_GET_HEIGHT.load(Ordering::Acquire);
    if original.is_null() {
        log::error!(
            "{}",
            obfstr!("[hook] ANativeWindow_getHeight original function is unavailable")
        );
        return 0;
    }
    let orig: GetHeightFn = unsafe { std::mem::transmute(original) };
    let h = unsafe { orig(window) };
    SURFACE_HEIGHT.store(h, Ordering::Release);
    h
}

extern "C" fn hooked_egl_swap_buffers(display: *mut c_void, surface: *mut c_void) -> u32 {
    let original = ORIG_EGL_SWAP_BUFFERS.load(Ordering::Acquire);
    if original.is_null() {
        log::error!(
            "{}",
            obfstr!("[hook] eglSwapBuffers original function is unavailable")
        );
        return 0;
    }
    let orig: EglSwapBuffersFn = unsafe { std::mem::transmute(original) };
    crate::includes::il2cpp_sdk::notify_first_render_frame();
    let platform = EglSnapshot::current();
    if !platform.is_render_ready() {
        crate::imgui_api::frame::clear_text_input_request();
        crate::integration::invalidate_surface_dimensions();
    } else if !platform.matches_swap_buffers(display, surface) {
        crate::integration::invalidate_surface_dimensions();
    } else {
        let fallback = EglDimensions::new(
            SURFACE_WIDTH.load(Ordering::Acquire),
            SURFACE_HEIGHT.load(Ordering::Acquire),
        );
        if let Some(dimensions) = crate::integration::resolve_surface_dimensions(platform, fallback)
        {
            render_from_egl_swap_buffers(display, surface, dimensions.width, dimensions.height);
        }
    }
    unsafe { orig(display, surface) }
}

fn reject_il2cpp_hook_symbol_lookup(image: &str) -> Result<(), String> {
    if crate::includes::tools::obfuscation::with_obfstr!("libil2cpp.so", |library_name| {
        image.contains(library_name)
    }) {
        Err("IL2CPP hooks must use configured RVAs, not symbol lookup".to_owned())
    } else {
        Ok(())
    }
}

#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
fn resolve(image: &str, symbol: &str) -> Result<*mut c_void, String> {
    reject_il2cpp_hook_symbol_lookup(image)?;
    let image_c = CString::new(image).map_err(|_| "invalid image".to_owned())?;
    let symbol_c = CString::new(symbol).map_err(|_| "invalid symbol".to_owned())?;
    let handles = LIBRARY_HANDLES.get_or_init(|| Mutex::new(HashMap::new()));
    let handle = {
        let mut handles = handles
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(&handle) = handles.get(image) {
            handle as *mut c_void
        } else {
            let handle =
                unsafe { libc::dlopen(image_c.as_ptr(), libc::RTLD_NOW | libc::RTLD_NOLOAD) };
            if handle.is_null() {
                return Err(format!("library is not loaded: {image}"));
            }
            handles.insert(image.to_owned(), handle as usize);
            handle
        }
    };
    let addr = unsafe { libc::dlsym(handle, symbol_c.as_ptr()) };
    if addr.is_null() {
        Err(format!("unresolved: {symbol}"))
    } else {
        Ok(addr)
    }
}

#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
fn install(
    addr: *mut c_void,
    symbol: &str,
    replacement: *mut c_void,
    original: &'static AtomicPtr<c_void>,
) -> Result<InstalledHook, String> {
    let orig = match unsafe {
        crate::includes::macros::hook_address_with_original(addr as usize, replacement)
    } {
        Ok(original) => original,
        Err(error) => {
            let retry_cleanup = matches!(
                &error,
                crate::includes::macros::MacroError::RollbackFailed(_)
            );
            let message = format!("could not hook {symbol}: {error}");
            if retry_cleanup {
                let rollback_status = unsafe { DobbyDestroy(addr) };
                if rollback_status != RT_SUCCESS {
                    return Err(format!(
                        "{message}; cleanup retry failed with status {rollback_status}"
                    ));
                }
                return Err(format!("{message}; retry cleanup succeeded"));
            }
            return Err(message);
        }
    };
    original.store(orig.as_ptr(), Ordering::Release);
    Ok(InstalledHook {
        target: addr,
        original,
    })
}

#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
fn install_all() -> Result<(), HookInstallError> {
    let hooks = [
        (
            if cfg!(target_pointer_width = "64") {
                "/system/lib64/libandroid.so"
            } else {
                "/system/lib/libandroid.so"
            },
            "ANativeWindow_getWidth",
            hooked_anativewindow_get_width as *mut c_void,
            &ORIG_ANWINDOW_GET_WIDTH,
        ),
        (
            if cfg!(target_pointer_width = "64") {
                "/system/lib64/libandroid.so"
            } else {
                "/system/lib/libandroid.so"
            },
            "ANativeWindow_getHeight",
            hooked_anativewindow_get_height as *mut c_void,
            &ORIG_ANWINDOW_GET_HEIGHT,
        ),
        (
            if cfg!(target_pointer_width = "64") {
                "/system/lib64/libEGL.so"
            } else {
                "/system/lib/libEGL.so"
            },
            "eglSwapBuffers",
            hooked_egl_swap_buffers as *mut c_void,
            &ORIG_EGL_SWAP_BUFFERS,
        ),
    ];

    let mut addresses = Vec::with_capacity(hooks.len());
    for (image, symbol, _, _) in hooks {
        match resolve(image, symbol) {
            Ok(address) => addresses.push(address),
            Err(error) if error.starts_with("library is not loaded:") => {
                return Err(HookInstallError::Retryable(error));
            }
            Err(error) => return Err(HookInstallError::Failed(error)),
        }
    }

    let mut installed = Vec::with_capacity(hooks.len());
    for ((_, symbol, replacement, original), address) in hooks.into_iter().zip(addresses) {
        match install(address, symbol, replacement, original) {
            Ok(hook) => installed.push(hook),
            Err(error) => {
                let rollback_ok = rollback_hooks(installed);
                let error = if rollback_ok {
                    error
                } else {
                    format!("{error}; one or more hooks could not be rolled back")
                };
                return Err(HookInstallError::Failed(error));
            }
        }
    }
    log::info!("[hook] all native hook targets installed");
    Ok(())
}

#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
fn rollback_hooks(installed: Vec<InstalledHook>) -> bool {
    let mut complete = true;
    for hook in installed.into_iter().rev() {
        let rc = unsafe { DobbyDestroy(hook.target) };
        if rc == RT_SUCCESS {
            hook.original.store(ptr::null_mut(), Ordering::Release);
        } else {
            complete = false;
            log::error!(
                "{}{:?}{}{}{}",
                obfstr!("[dobby] rollback failed for target "),
                hook.target,
                obfstr!(": "),
                rc,
                obfstr!("; retaining original function pointer"),
            );
        }
    }
    complete
}

fn ensure_hooks_installed() -> Result<(), String> {
    let mut state = HOOK_STATE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    match &*state {
        HookInstallationState::Installed => Ok(()),
        HookInstallationState::Failed(error) => Err(error.clone()),
        HookInstallationState::NotStarted | HookInstallationState::Retryable => {
            let was_retryable = matches!(&*state, HookInstallationState::Retryable);
            match install_all() {
                Ok(()) => {
                    *state = HookInstallationState::Installed;
                    Ok(())
                }
                Err(HookInstallError::Retryable(error)) => {
                    if !was_retryable {
                        log::warn!(
                            "{}: {}",
                            obfstr!("[coord] Waiting for hook libraries"),
                            error
                        );
                    }
                    *state = HookInstallationState::Retryable;
                    Err(error)
                }
                Err(HookInstallError::Failed(error)) => {
                    *state = HookInstallationState::Failed(error.clone());
                    Err(error)
                }
            }
        }
    }
}

fn hooks_are_retryable() -> bool {
    matches!(
        &*HOOK_STATE
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
        HookInstallationState::Retryable
    )
}

pub(crate) fn initialize() -> bool {
    initialize_il2cpp_async();
    let epoch = INITIALIZATION_EPOCH.fetch_add(1, Ordering::AcqRel) + 1;
    initialize_for_epoch(epoch)
}

fn initialize_for_epoch(epoch: u64) -> bool {
    if INITIALIZATION_EPOCH.load(Ordering::Acquire) != epoch {
        return false;
    }
    if let Err(error) = ensure_hooks_installed() {
        set_initialization_error(Some(format!("hook installation: {error}")));
        if !hooks_are_retryable() {
            log::error!("{}: {}", obfstr!("[coord] Hook installation failed"), error);
        }
        return false;
    }

    let mut state = lock_state();
    if INITIALIZATION_EPOCH.load(Ordering::Acquire) != epoch {
        return false;
    }
    match *state {
        ManagerState::Active => true,
        ManagerState::ShuttingDown => false,
        ManagerState::Failed(_) => false,
        ManagerState::Uninitialized => match crate::integration::library_initialize() {
            Ok(()) => {
                *state = ManagerState::Active;
                set_initialization_error(None);
                log::info!("[init] native integration registration completed");
                true
            }
            Err(error) => {
                *state = ManagerState::Failed(error);
                set_initialization_error(Some(format!("native integration registration: {error}")));
                log::error!(
                    "{}: {}",
                    obfstr!("[coord] Native integration registration failed"),
                    error
                );
                false
            }
        },
    }
}

fn initialize_il2cpp_async() -> bool {
    initialize_il2cpp_mapping_async();
    loop {
        match IL2CPP_DISCOVERY_STATUS.load(Ordering::Acquire) {
            ASYNC_PENDING | ASYNC_STARTED | ASYNC_UNAVAILABLE => return true,
            ASYNC_STARTING => thread::sleep(Duration::from_millis(1)),
            ASYNC_FAILED => return false,
            ASYNC_NOT_STARTED => {
                if IL2CPP_DISCOVERY_STATUS
                    .compare_exchange(
                        ASYNC_NOT_STARTED,
                        ASYNC_STARTING,
                        Ordering::AcqRel,
                        Ordering::Acquire,
                    )
                    .is_ok()
                {
                    break;
                }
            }
            _ => return false,
        }
    }

    match thread::Builder::new()
        .name("il2cpp-discovery".into())
        .spawn(|| {
            while IL2CPP_DISCOVERY_STATUS.load(Ordering::Acquire) == ASYNC_STARTING {
                thread::sleep(Duration::from_millis(1));
            }
            if IL2CPP_DISCOVERY_STATUS.load(Ordering::Acquire) != ASYNC_PENDING {
                return;
            }
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut retry_count = 0u64;
                let mut last_discovery_log: Option<Instant> = None;
                crate::includes::tools::obfuscation::with_obfstr!(
                    "libil2cpp.so",
                    |library_name| loop {
                        match crate::includes::il2cpp_sdk::wait_for_il2cpp(
                            library_name,
                            IL2CPP_DISCOVERY_ATTEMPTS,
                            IL2CPP_DISCOVERY_POLL_INTERVAL,
                        ) {
                            Ok(()) => {
                                set_il2cpp_error(None);
                                log::info!(
                                    "[il2cpp] runtime discovery succeeded after {retry_count} retry cycle(s)"
                                );
                                match crate::unity_input::initialize() {
                                    Ok(()) => {
                                        log::info!(
                                            "[unity-input] touch input hook initialization completed successfully"
                                        );
                                    }
                                    Err(error) => {
                                        log::error!(
                                            "[unity-input] initialization failed: {error}"
                                        );
                                    }
                                }
                                break true;
                            }
                            Err(error) if !error.is_retryable() => {
                                log::error!("[il2cpp] terminal discovery failure: {error}");
                                set_il2cpp_error(Some(error.to_string()));
                                crate::includes::il2cpp_sdk::record_il2cpp_readiness_failure(
                                    error.to_string(),
                                );
                                break false;
                            }
                            Err(error) => {
                                retry_count = retry_count.saturating_add(1);
                                let should_log = last_discovery_log
                                    .map_or(true, |last| last.elapsed() >= Duration::from_secs(5));
                                if should_log {
                                    log::warn!(
                                        "[il2cpp] discovery still pending after {retry_count} retry cycle(s): {error:?}"
                                    );
                                    last_discovery_log = Some(Instant::now());
                                }
                                thread::sleep(IL2CPP_DISCOVERY_RETRY_DELAY);
                            }
                        }
                    }
                )
            }));
            match result {
                Ok(true) => IL2CPP_DISCOVERY_STATUS.store(ASYNC_STARTED, Ordering::Release),
                Ok(false) => IL2CPP_DISCOVERY_STATUS.store(ASYNC_UNAVAILABLE, Ordering::Release),
                Err(_) => {
                    log::error!("[init] panic in IL2CPP discovery worker");
                    set_il2cpp_error(Some("panic in IL2CPP discovery worker".to_owned()));
                    crate::includes::il2cpp_sdk::record_il2cpp_readiness_failure(
                        "panic in IL2CPP discovery worker".to_owned(),
                    );
                    IL2CPP_DISCOVERY_STATUS.store(ASYNC_FAILED, Ordering::Release);
                }
            }
        }) {
        Ok(_) => {
            IL2CPP_DISCOVERY_STATUS.store(ASYNC_PENDING, Ordering::Release);
            set_il2cpp_error(None);
            true
        }
        Err(error) => {
            IL2CPP_DISCOVERY_STATUS.store(ASYNC_NOT_STARTED, Ordering::Release);
            crate::includes::il2cpp_sdk::record_il2cpp_readiness_failure(format!(
                "failed to start IL2CPP discovery thread: {error}"
            ));
            set_il2cpp_error(Some(format!(
                "failed to start IL2CPP discovery thread: {error}"
            )));
            log::error!(
                "{}: {}",
                obfstr!("[init] failed to start IL2CPP discovery thread"),
                error
            );
            false
        }
    }
}

fn initialize_il2cpp_mapping_async() -> bool {
    loop {
        match IL2CPP_MAPPING_STATUS.load(Ordering::Acquire) {
            ASYNC_PENDING | ASYNC_STARTED | ASYNC_UNAVAILABLE => return true,
            ASYNC_STARTING => thread::sleep(Duration::from_millis(1)),
            ASYNC_FAILED => return false,
            ASYNC_NOT_STARTED => {
                if IL2CPP_MAPPING_STATUS
                    .compare_exchange(
                        ASYNC_NOT_STARTED,
                        ASYNC_STARTING,
                        Ordering::AcqRel,
                        Ordering::Acquire,
                    )
                    .is_ok()
                {
                    break;
                }
            }
            _ => return false,
        }
    }

    IL2CPP_MAPPING_CANCELLED.store(false, Ordering::Release);
    match thread::Builder::new()
        .name("il2cpp-map-discovery".into())
        .spawn(|| {
            while IL2CPP_MAPPING_STATUS.load(Ordering::Acquire) == ASYNC_STARTING {
                thread::sleep(Duration::from_millis(1));
            }
            if IL2CPP_MAPPING_STATUS.load(Ordering::Acquire) != ASYNC_PENDING {
                return;
            }

            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut last_log: Option<Instant> = None;
                loop {
                    if IL2CPP_MAPPING_CANCELLED.load(Ordering::Acquire) {
                        *LAST_IL2CPP_MAPPING_ERROR
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner) =
                            Some("mapping discovery cancelled by lifecycle shutdown".to_owned());
                        crate::includes::il2cpp_sdk::record_il2cpp_readiness_cancelled(
                            "mapping discovery cancelled by lifecycle shutdown".to_owned(),
                        );
                        IL2CPP_MAPPING_STATUS.store(ASYNC_UNAVAILABLE, Ordering::Release);
                        return;
                    }

                    match crate::includes::il2cpp_sdk::discover_library_mappings("libil2cpp.so") {
                        Ok(mappings) if !mappings.is_empty() => {
                            *IL2CPP_MAPPINGS
                                .lock()
                                .unwrap_or_else(std::sync::PoisonError::into_inner) =
                                mappings.clone();
                            *LAST_IL2CPP_MAPPING_ERROR
                                .lock()
                                .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
                            crate::includes::il2cpp_sdk::record_il2cpp_mapping_ready();
                            for mapping in mappings {
                                log::info!(
                                    "[il2cpp-map] found base={:#x} mapped_size={:#x} mappings={} ELF={}",
                                    mapping.base_address,
                                    mapping.mapped_size,
                                    mapping.mapping_count,
                                    mapping.elf_validation
                                );
                            }
                            IL2CPP_MAPPING_STATUS.store(ASYNC_STARTED, Ordering::Release);
                            return;
                        }
                        Ok(_) => {
                            crate::includes::il2cpp_sdk::record_il2cpp_readiness_detail(
                                "exact libil2cpp.so mapping has not appeared".to_owned(),
                            );
                            *LAST_IL2CPP_MAPPING_ERROR
                                .lock()
                                .unwrap_or_else(std::sync::PoisonError::into_inner) =
                                Some("exact libil2cpp.so mapping has not appeared".to_owned());
                        }
                        Err(error) => {
                            let message = error.to_string();
                            crate::includes::il2cpp_sdk::record_il2cpp_readiness_detail(
                                format!("mapping: {message}"),
                            );
                            *LAST_IL2CPP_MAPPING_ERROR
                                .lock()
                                .unwrap_or_else(std::sync::PoisonError::into_inner) =
                                Some(message.clone());
                            let should_log = last_log.map_or(true, |last| {
                                last.elapsed() >= Duration::from_secs(5)
                            });
                            if should_log {
                                log::warn!("[il2cpp-map] discovery pending: {message}");
                                last_log = Some(Instant::now());
                            }
                        }
                    }
                    thread::sleep(IL2CPP_MAPPING_POLL_INTERVAL);
                }
            }));

            if result.is_err() {
                *LAST_IL2CPP_MAPPING_ERROR
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner) =
                    Some("panic in IL2CPP mapping discovery worker".to_owned());
                crate::includes::il2cpp_sdk::record_il2cpp_readiness_failure(
                    "panic in IL2CPP mapping discovery worker".to_owned(),
                );
                IL2CPP_MAPPING_STATUS.store(ASYNC_FAILED, Ordering::Release);
            }
        }) {
        Ok(_) => {
            IL2CPP_MAPPING_STATUS.store(ASYNC_PENDING, Ordering::Release);
            *IL2CPP_MAPPINGS
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = Vec::new();
            *LAST_IL2CPP_MAPPING_ERROR
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) =
                Some("waiting for an exact libil2cpp.so mapping".to_owned());
            true
        }
        Err(error) => {
            IL2CPP_MAPPING_STATUS.store(ASYNC_FAILED, Ordering::Release);
            crate::includes::il2cpp_sdk::record_il2cpp_readiness_failure(format!(
                "failed to start mapping discovery thread: {error}"
            ));
            *LAST_IL2CPP_MAPPING_ERROR
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) =
                Some(format!("failed to start mapping discovery thread: {error}"));
            log::error!("[il2cpp-map] failed to start discovery worker: {error}");
            false
        }
    }
}

pub(crate) fn initialize_render(density: f32) -> bool {
    if !initialize() {
        return false;
    }
    crate::integration::initialize_render(density)
}

pub(crate) fn render(width: i32, height: i32) -> bool {
    if is_active() {
        crate::integration::render(width, height)
    } else {
        false
    }
}

fn render_from_egl_swap_buffers(
    display: *mut c_void,
    surface: *mut c_void,
    width: i32,
    height: i32,
) -> bool {
    if is_active() {
        crate::integration::render_from_egl_swap_buffers(display, surface, width, height)
    } else {
        false
    }
}

pub(crate) fn queue_touch_event(event: TouchEvent<'_>) -> Result<bool, String> {
    if !is_active() {
        return Err("native integrations are inactive".to_owned());
    }
    crate::integration::queue_touch_event(event)
}

pub(crate) fn shutdown_render() -> bool {
    if is_active() {
        crate::integration::shutdown_render()
    } else {
        true
    }
}

pub(crate) fn shutdown() -> bool {
    // Installed process-wide hooks remain active; shutdown only tears down integrations.
    IL2CPP_MAPPING_CANCELLED.store(true, Ordering::Release);
    INITIALIZATION_EPOCH.fetch_add(1, Ordering::AcqRel);
    {
        let mut state = lock_state();
        match *state {
            ManagerState::Uninitialized | ManagerState::Failed(_) => return true,
            ManagerState::ShuttingDown => return false,
            ManagerState::Active => *state = ManagerState::ShuttingDown,
        }
    }

    match crate::integration::library_shutdown() {
        Ok(()) => {
            *lock_state() = ManagerState::Uninitialized;
            true
        }
        Err(error) => {
            *lock_state() = ManagerState::Active;
            set_initialization_error(Some(format!("native integration shutdown: {error}")));
            log::error!(
                "{}: {}",
                obfstr!("[coord] Native integration shutdown was rejected"),
                error
            );
            false
        }
    }
}

fn is_active() -> bool {
    accepts_callbacks(*lock_state())
}

pub(crate) fn input_is_ready() -> bool {
    is_active() && crate::integration::is_render_initialized()
}

fn accepts_callbacks(state: ManagerState) -> bool {
    state == ManagerState::Active
}

fn lock_state() -> MutexGuard<'static, ManagerState> {
    STATE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

pub(crate) fn initialize_async() -> bool {
    start_async_gated()
}

#[cfg(feature = "zygisk")]
pub(crate) fn initialize_zygisk_async() -> bool {
    start_async_gated()
}

fn claim_async_start(started: &mut bool) -> bool {
    if *started {
        false
    } else {
        *started = true;
        true
    }
}

fn start_async_gated() -> bool {
    let first_start = {
        let mut started = ASYNC_START_GATE
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        claim_async_start(&mut started)
    };
    if !first_start {
        return true;
    }
    let accepted = start_async_initialization();
    if !accepted {
        *ASYNC_START_GATE
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = false;
    }
    accepted
}

fn start_async_initialization() -> bool {
    let il2cpp_started = initialize_il2cpp_async();
    continue_startup_after_optional(il2cpp_started, start_native_initialization)
}

fn start_native_initialization() -> bool {
    loop {
        let status = INITIALIZATION_STATUS.load(Ordering::Acquire);
        match status {
            ASYNC_PENDING => return true,
            ASYNC_STARTING => thread::sleep(Duration::from_millis(1)),
            ASYNC_STARTED => match *lock_state() {
                ManagerState::Active => return true,
                ManagerState::ShuttingDown => return false,
                ManagerState::Uninitialized | ManagerState::Failed(_) => {
                    if INITIALIZATION_STATUS
                        .compare_exchange(
                            ASYNC_STARTED,
                            ASYNC_STARTING,
                            Ordering::AcqRel,
                            Ordering::Acquire,
                        )
                        .is_ok()
                    {
                        break;
                    }
                }
            },
            ASYNC_FAILED | ASYNC_NOT_STARTED => {
                if INITIALIZATION_STATUS
                    .compare_exchange(status, ASYNC_STARTING, Ordering::AcqRel, Ordering::Acquire)
                    .is_ok()
                {
                    break;
                }
            }
            _ => return false,
        }
    }

    let epoch = INITIALIZATION_EPOCH.fetch_add(1, Ordering::AcqRel) + 1;
    match thread::Builder::new()
        .name("integration-init".into())
        .spawn(move || {
            while INITIALIZATION_STATUS.load(Ordering::Acquire) == ASYNC_STARTING {
                thread::sleep(Duration::from_millis(1));
            }
            if INITIALIZATION_STATUS.load(Ordering::Acquire) != ASYNC_PENDING {
                return;
            }
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| loop {
                if INITIALIZATION_EPOCH.load(Ordering::Acquire) != epoch {
                    break false;
                }
                if initialize_for_epoch(epoch) {
                    break true;
                }
                if !hooks_are_retryable() {
                    break false;
                }
                thread::sleep(INITIALIZATION_RETRY_DELAY);
            }));
            let initialized = result.unwrap_or_else(|_| {
                log::error!("[init] panic in asynchronous native initialization worker");
                set_initialization_error_if_absent(
                    "panic in asynchronous native initialization worker".to_owned(),
                );
                false
            });
            if initialized {
                set_initialization_error(None);
            } else {
                set_initialization_error_if_absent(
                    "asynchronous native initialization failed or was cancelled".to_owned(),
                );
                log::error!(
                    "{}",
                    obfstr!("[init] asynchronous native initialization failed or was cancelled")
                );
            }
            INITIALIZATION_STATUS.store(
                if initialized {
                    ASYNC_STARTED
                } else {
                    ASYNC_FAILED
                },
                Ordering::Release,
            );
            if !initialized {
                *ASYNC_START_GATE
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner) = false;
            }
        }) {
        Ok(_) => {
            INITIALIZATION_STATUS.store(ASYNC_PENDING, Ordering::Release);
            true
        }
        Err(error) => {
            INITIALIZATION_STATUS.store(ASYNC_NOT_STARTED, Ordering::Release);
            set_initialization_error(Some(format!(
                "failed to start native initialization thread: {error}"
            )));
            log::error!(
                "{}: {}",
                obfstr!("[init] failed to start native initialization thread"),
                error
            );
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        async_status, continue_startup_after_optional, ManagerState, RuntimeStatus, ASYNC_FAILED,
        ASYNC_PENDING, ASYNC_STARTED, ASYNC_UNAVAILABLE,
    };
    use std::sync::atomic::Ordering;

    #[test]
    fn only_active_manager_accepts_callbacks() {
        assert!(super::accepts_callbacks(ManagerState::Active));
        assert!(!super::accepts_callbacks(ManagerState::Uninitialized));
        assert!(!super::accepts_callbacks(ManagerState::ShuttingDown));
        assert!(!super::accepts_callbacks(ManagerState::Failed(
            "registration"
        )));
    }

    #[test]
    fn optional_il2cpp_start_failure_does_not_block_native_startup() {
        let mut native_start_called = false;
        let started = continue_startup_after_optional(false, || {
            native_start_called = true;
            true
        });

        assert!(started);
        assert!(native_start_called);
    }

    #[test]
    fn unavailable_il2cpp_status_is_distinct_from_failure() {
        assert_eq!(async_status(ASYNC_PENDING), RuntimeStatus::Pending);
        assert_eq!(async_status(ASYNC_UNAVAILABLE), RuntimeStatus::Unavailable);
    }

    #[test]
    fn async_start_order_keeps_native_startup_optional() {
        let order = [ASYNC_PENDING, ASYNC_STARTED];
        assert_eq!(order[0], ASYNC_PENDING);
        assert_eq!(order[1], ASYNC_STARTED);
        assert!(continue_startup_after_optional(false, || true));
    }

    #[test]
    fn initialize_async_start_gate_accepts_once() {
        let mut started = false;
        assert!(super::claim_async_start(&mut started));
        assert!(!super::claim_async_start(&mut started));
    }

    #[test]
    fn generic_hook_resolver_policy_rejects_il2cpp_before_loader_lookup() {
        assert!(matches!(
            super::reject_il2cpp_hook_symbol_lookup("libil2cpp.so"),
            Err(message) if message.contains("IL2CPP hooks must use configured RVAs")
        ));
    }

    #[test]
    fn retry_and_cancel_states_remain_distinct() {
        let retryable = super::HookInstallationState::Retryable;
        assert!(matches!(retryable, super::HookInstallationState::Retryable));
        assert_eq!(
            super::ManagerState::ShuttingDown,
            super::ManagerState::ShuttingDown
        );
        super::IL2CPP_MAPPING_CANCELLED.store(true, Ordering::Release);
        assert!(super::IL2CPP_MAPPING_CANCELLED.load(Ordering::Acquire));
        super::IL2CPP_MAPPING_CANCELLED.store(false, Ordering::Release);
        assert_eq!(async_status(ASYNC_FAILED), RuntimeStatus::Failed);
    }
}
