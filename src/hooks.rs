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
use std::sync::{Mutex, MutexGuard};
#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
use std::sync::OnceLock;
use std::thread;
use std::time::Duration;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ManagerState {
    Uninitialized,
    Active,
    ShuttingDown,
    Failed(&'static str),
}

#[cfg(all(feature = "host-tests", not(target_os = "android")))]
fn install_all() -> Result<(), String> {
    Err("Dobby-based hooks are unavailable in host-test builds".to_owned())
}

static STATE: Mutex<ManagerState> = Mutex::new(ManagerState::Uninitialized);
static HOOK_STATE: Mutex<HookInstallationState> = Mutex::new(HookInstallationState::NotStarted);
static INITIALIZATION_EPOCH: AtomicU64 = AtomicU64::new(0);
static INITIALIZATION_PENDING: AtomicBool = AtomicBool::new(false);
static IL2CPP_DISCOVERY_PENDING: AtomicBool = AtomicBool::new(false);

const IL2CPP_DISCOVERY_ATTEMPTS: usize = 40;
const IL2CPP_DISCOVERY_POLL_INTERVAL: Duration = Duration::from_millis(25);
const IL2CPP_DISCOVERY_RETRY_DELAY: Duration = Duration::from_millis(500);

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
    Failed(String),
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

#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
fn resolve(image: &str, symbol: &str) -> Result<*mut c_void, String> {
    if crate::includes::tools::obfuscation::with_obfstr!("libil2cpp.so", |library_name| {
        image.contains(library_name)
    }) {
        return Err("IL2CPP hooks must use configured RVAs, not symbol lookup".to_owned());
    }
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
    image: &str,
    symbol: &str,
    replacement: *mut c_void,
    original: &'static AtomicPtr<c_void>,
) -> Result<InstalledHook, String> {
    let addr = resolve(image, symbol)?;
    let orig =
        unsafe { crate::includes::macros::hook_address_with_original(addr as usize, replacement) }
            .map_err(|error| format!("could not hook {symbol}: {error}"))?;
    original.store(orig.as_ptr(), Ordering::Release);
    Ok(InstalledHook {
        target: addr,
        original,
    })
}

#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
fn install_all() -> Result<(), String> {
    let mut installed = Vec::with_capacity(3);
    let hooks = [
        (
            "/system/lib64/libandroid.so",
            "ANativeWindow_getWidth",
            hooked_anativewindow_get_width as *mut c_void,
            &ORIG_ANWINDOW_GET_WIDTH,
        ),
        (
            "/system/lib64/libandroid.so",
            "ANativeWindow_getHeight",
            hooked_anativewindow_get_height as *mut c_void,
            &ORIG_ANWINDOW_GET_HEIGHT,
        ),
        (
            "/system/lib64/libEGL.so",
            "eglSwapBuffers",
            hooked_egl_swap_buffers as *mut c_void,
            &ORIG_EGL_SWAP_BUFFERS,
        ),
    ];

    for (image, symbol, replacement, original) in hooks {
        match install(image, symbol, replacement, original) {
            Ok(hook) => installed.push(hook),
            Err(error) => {
                rollback_hooks(installed);
                return Err(error);
            }
        }
    }
    Ok(())
}

#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
fn rollback_hooks(installed: Vec<InstalledHook>) {
    for hook in installed.into_iter().rev() {
        let rc = unsafe { DobbyDestroy(hook.target) };
        if rc == RT_SUCCESS {
            hook.original.store(ptr::null_mut(), Ordering::Release);
        } else {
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
}

fn ensure_hooks_installed() -> Result<(), String> {
    let result = {
        let mut state = HOOK_STATE
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        match &*state {
            HookInstallationState::Installed => Ok(()),
            HookInstallationState::Failed(error) => Err(error.clone()),
            HookInstallationState::NotStarted => match install_all() {
                Ok(()) => {
                    *state = HookInstallationState::Installed;
                    Ok(())
                }
                Err(error) => {
                    *state = HookInstallationState::Failed(error.clone());
                    Err(error)
                }
            },
        }
    };
    result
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
        log::error!("{}: {}", obfstr!("[coord] Hook installation failed"), error);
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
                true
            }
            Err(error) => {
                *state = ManagerState::Failed(error);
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

fn initialize_il2cpp_async() {
    if IL2CPP_DISCOVERY_PENDING
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return;
    }

    match thread::Builder::new()
        .name("il2cpp-discovery".into())
        .spawn(|| {
            crate::includes::tools::obfuscation::with_obfstr!("libil2cpp.so", |library_name| {
                loop {
                    match crate::includes::il2cpp_sdk::wait_for_il2cpp(
                        library_name,
                        IL2CPP_DISCOVERY_ATTEMPTS,
                        IL2CPP_DISCOVERY_POLL_INTERVAL,
                    ) {
                        Ok(()) => {
                            crate::unity_input::initialize();
                            break;
                        }
                        Err(_) => {
                            thread::sleep(IL2CPP_DISCOVERY_RETRY_DELAY);
                        }
                    }
                }
            });
            IL2CPP_DISCOVERY_PENDING.store(false, Ordering::Release);
        }) {
        Ok(_) => {}
        Err(error) => {
            IL2CPP_DISCOVERY_PENDING.store(false, Ordering::Release);
            log::error!(
                "{}: {}",
                obfstr!("[init] failed to start IL2CPP discovery thread"),
                error
            );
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
    initialize_il2cpp_async();
    if INITIALIZATION_PENDING
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return true;
    }

    let epoch = INITIALIZATION_EPOCH.fetch_add(1, Ordering::AcqRel) + 1;
    match thread::Builder::new()
        .name("integration-init".into())
        .spawn(move || {
            if !initialize_for_epoch(epoch) {
                log::error!(
                    "{}",
                    obfstr!("[init] asynchronous native initialization failed or was cancelled")
                );
            }
            INITIALIZATION_PENDING.store(false, Ordering::Release);
        }) {
        Ok(_) => true,
        Err(error) => {
            INITIALIZATION_PENDING.store(false, Ordering::Release);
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
    use super::ManagerState;

    #[test]
    fn only_active_manager_accepts_callbacks() {
        assert!(super::accepts_callbacks(ManagerState::Active));
        assert!(!super::accepts_callbacks(ManagerState::Uninitialized));
        assert!(!super::accepts_callbacks(ManagerState::ShuttingDown));
        assert!(!super::accepts_callbacks(ManagerState::Failed(
            "registration"
        )));
    }
}
