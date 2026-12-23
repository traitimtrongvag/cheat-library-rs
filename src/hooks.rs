#![allow(non_camel_case_types, non_snake_case)]

use crate::imgui_api::platform::android::TouchEvent;
use crate::includes::dobby::*;
use std::ffi::{c_void, CString};
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicPtr, AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::thread;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ManagerState {
    Uninitialized,
    Active,
    ShuttingDown,
    Failed(&'static str),
}

static STATE: Mutex<ManagerState> = Mutex::new(ManagerState::Uninitialized);
static HOOK_STATE: Mutex<HookInstallationState> = Mutex::new(HookInstallationState::NotStarted);
static INITIALIZATION_EPOCH: AtomicU64 = AtomicU64::new(0);
static INITIALIZATION_PENDING: AtomicBool = AtomicBool::new(false);

static ORIG_ANWINDOW_GET_WIDTH: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static ORIG_ANWINDOW_GET_HEIGHT: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static ORIG_EGL_SWAP_BUFFERS: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());

static SURFACE_WIDTH: AtomicI32 = AtomicI32::new(0);
static SURFACE_HEIGHT: AtomicI32 = AtomicI32::new(0);
static SURFACE_SIZE_WARNING_LOGGED: AtomicBool = AtomicBool::new(false);

type GetWidthFn = unsafe extern "C" fn(*mut c_void) -> i32;
type GetHeightFn = unsafe extern "C" fn(*mut c_void) -> i32;
type EglSwapBuffersFn = unsafe extern "C" fn(*mut c_void, *mut c_void) -> u32;

enum HookInstallationState {
    NotStarted,
    Installed,
    Failed(String),
}

struct InstalledHook {
    target: *mut c_void,
    original: &'static AtomicPtr<c_void>,
}

extern "C" fn hooked_anativewindow_get_width(window: *mut c_void) -> i32 {
    let original = ORIG_ANWINDOW_GET_WIDTH.load(Ordering::Acquire);
    if original.is_null() {
        log::error!("[hook] ANativeWindow_getWidth original function is unavailable");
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
        log::error!("[hook] ANativeWindow_getHeight original function is unavailable");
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
        log::error!("[hook] eglSwapBuffers original function is unavailable");
        return 0;
    }
    let orig: EglSwapBuffersFn = unsafe { std::mem::transmute(original) };
    let w = SURFACE_WIDTH.load(Ordering::Acquire);
    let h = SURFACE_HEIGHT.load(Ordering::Acquire);
    if w > 0 && h > 0 {
        SURFACE_SIZE_WARNING_LOGGED.store(false, Ordering::Release);
        render_from_egl_swap_buffers(display, surface, w, h);
    } else if !SURFACE_SIZE_WARNING_LOGGED.swap(true, Ordering::AcqRel) {
        log::warn!(
            "[hook] eglSwapBuffers has no positive cached window dimensions \
             (width={w}, height={h}); overlay rendering is deferred"
        );
    }
    unsafe { orig(display, surface) }
}

fn resolve(image: &str, symbol: &str) -> Result<*mut c_void, String> {
    log::info!("[dobby] resolve image={image} symbol={symbol}");
    let image_c = CString::new(image).map_err(|_| "invalid image".to_owned())?;
    let symbol_c = CString::new(symbol).map_err(|_| "invalid symbol".to_owned())?;
    let addr = unsafe { DobbySymbolResolver(image_c.as_ptr(), symbol_c.as_ptr()) };
    if addr.is_null() {
        log::error!("[dobby] resolve null: {symbol}");
        Err(format!("unresolved: {symbol}"))
    } else {
        log::info!("[dobby] resolve ok: {symbol} -> {addr:?}");
        Ok(addr)
    }
}

fn install(
    image: &str,
    symbol: &str,
    replacement: *mut c_void,
    original: &'static AtomicPtr<c_void>,
) -> Result<InstalledHook, String> {
    let addr = resolve(image, symbol)?;
    let mut orig: dobby_dummy_func_t = ptr::null_mut();
    let rc = unsafe { DobbyHook(addr, replacement, &mut orig) };
    log::info!("[dobby] DobbyHook {symbol} rc={rc} orig={orig:?}");
    if rc != RT_SUCCESS || orig.is_null() {
        log::error!("[dobby] DobbyHook failed {symbol}: rc={rc}");
        if rc == RT_SUCCESS {
            let destroy_rc = unsafe { DobbyDestroy(addr) };
            if destroy_rc != RT_SUCCESS {
                log::error!(
                    "[dobby] Could not roll back {symbol} after receiving a null original: \
                     {destroy_rc}"
                );
            }
        }
        return Err(format!("DobbyHook failed for {symbol}: {rc}"));
    }
    original.store(orig, Ordering::Release);
    Ok(InstalledHook {
        target: addr,
        original,
    })
}

fn install_all() -> Result<(), String> {
    log::info!("[dobby] install_all: begin");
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
    log::info!("[dobby] install_all: all rendering hooks installed");
    Ok(())
}

fn rollback_hooks(installed: Vec<InstalledHook>) {
    for hook in installed.into_iter().rev() {
        let rc = unsafe { DobbyDestroy(hook.target) };
        if rc == RT_SUCCESS {
            hook.original.store(ptr::null_mut(), Ordering::Release);
        } else {
            log::error!(
                "[dobby] rollback failed for target {:?}: {rc}; retaining original function pointer",
                hook.target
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
    let epoch = INITIALIZATION_EPOCH.fetch_add(1, Ordering::AcqRel) + 1;
    initialize_for_epoch(epoch, false)
}

fn initialize_for_epoch(epoch: u64, wait_for_il2cpp: bool) -> bool {
    if INITIALIZATION_EPOCH.load(Ordering::Acquire) != epoch {
        return false;
    }
    if wait_for_il2cpp {
        match crate::includes::il2cpp_sdk::wait_for_il2cpp_default() {
            Ok(()) => log::info!("[init] IL2CPP runtime attached"),
            Err(error) => log::error!("[init] IL2CPP runtime unavailable: {error}"),
        }
    }
    if let Err(error) = ensure_hooks_installed() {
        log::error!("[coord] Hook installation failed: {error}");
        return false;
    }

    let mut state = lock_state();
    if INITIALIZATION_EPOCH.load(Ordering::Acquire) != epoch {
        return false;
    }
    match *state {
        ManagerState::Active => {
            log::info!("[coord] initialize: already active");
            true
        }
        ManagerState::ShuttingDown => {
            log::warn!("[coord] initialize: shutting down");
            false
        }
        ManagerState::Failed(error) => {
            log::error!("[coord] Native integration manager remains unavailable: {error}");
            false
        }
        ManagerState::Uninitialized => match crate::integration::library_initialize() {
            Ok(()) => {
                *state = ManagerState::Active;
                log::info!("[coord] Application-owned native integrations registered");
                true
            }
            Err(error) => {
                *state = ManagerState::Failed(error);
                log::error!("[coord] Native integration registration failed: {error}");
                false
            }
        },
    }
}

pub(crate) fn initialize_render(density: f32) -> bool {
    log::info!("[coord] initialize_render density={density}");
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
    log::info!("[coord] shutdown_render");
    if is_active() {
        crate::integration::shutdown_render()
    } else {
        true
    }
}

pub(crate) fn shutdown() -> bool {
    log::info!("[coord] shutdown: begin");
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
            log::info!("[coord] shutdown: complete");
            true
        }
        Err(error) => {
            *lock_state() = ManagerState::Active;
            log::error!("[coord] Native integration shutdown was rejected: {error}");
            false
        }
    }
}

fn is_active() -> bool {
    accepts_callbacks(*lock_state())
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
            if !initialize_for_epoch(epoch, true) {
                log::error!("[init] asynchronous native initialization failed or was cancelled");
            }
            INITIALIZATION_PENDING.store(false, Ordering::Release);
        }) {
        Ok(_) => true,
        Err(error) => {
            INITIALIZATION_PENDING.store(false, Ordering::Release);
            log::error!("[init] failed to start native initialization thread: {error}");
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
