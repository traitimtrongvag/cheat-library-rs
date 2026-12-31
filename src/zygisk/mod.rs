//! Optional Zygisk lifecycle integration.
//!
//! The C++ adapter preserves Zygisk's API-v2 C++ ABI. Callback state,
//! lifecycle dispatch, and the Rust-facing API live here.

use std::ffi::{c_void, CStr};
use std::marker::PhantomData;
use std::os::fd::{FromRawFd, OwnedFd};
use std::ptr::NonNull;
use std::sync::{Mutex, OnceLock};

/// A process identity copied from the specialization arguments.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProcessIdentity {
    pub uid: i32,
    pub gid: i32,
}

/// Options accepted by Zygisk's `Api::setOption`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(i32)]
pub enum ZygiskOption {
    ForceDenylistUnmount = 0,
    DlcloseModuleLibrary = 1,
}

/// Bit flags returned by Zygisk's `Api::getFlags`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StateFlags(u32);

impl StateFlags {
    pub const PROCESS_GRANTED_ROOT: u32 = 1 << 0;
    pub const PROCESS_ON_DENYLIST: u32 = 1 << 1;

    pub fn contains(self, flag: u32) -> bool {
        self.0 & flag == flag
    }

    pub fn bits(self) -> u32 {
        self.0
    }
}

/// Borrowed view of the Zygisk API, available only during pre-specialization.
///
/// The wrapper cannot be constructed by callers and its lifetime is bounded
/// by the callback that receives it. It must not be retained past that callback.
pub struct ZygiskApi<'callback> {
    raw: NonNull<c_void>,
    _callback: PhantomData<&'callback mut ()>,
}

/// Zygisk API view for `on_load`, where the callback's JNI environment is valid.
pub struct ZygiskLoadApi<'callback> {
    raw: NonNull<c_void>,
    env: NonNull<c_void>,
    _callback: PhantomData<&'callback mut ()>,
}

impl ZygiskLoadApi<'_> {
    /// Hook registered JNI methods for a class.
    ///
    /// # Safety
    /// Every function pointer in `methods` must remain valid for as long as
    /// Zygisk can invoke it.
    pub unsafe fn hook_jni_native_methods(
        &mut self,
        class_name: &CStr,
        methods: &mut [jni::sys::JNINativeMethod],
    ) -> Result<(), std::num::TryFromIntError> {
        let count = i32::try_from(methods.len())?;
        cognac_zygisk_api_hook_jni_methods(
            self.raw.as_ptr(),
            self.env.as_ptr(),
            class_name.as_ptr(),
            methods.as_mut_ptr().cast(),
            count,
        );
        Ok(())
    }
}

impl ZygiskApi<'_> {
    fn raw(&self) -> *mut c_void {
        self.raw.as_ptr()
    }

    pub fn flags(&self) -> StateFlags {
        StateFlags(unsafe { cognac_zygisk_api_flags(self.raw()) })
    }

    pub fn set_option(&mut self, option: ZygiskOption) {
        unsafe { cognac_zygisk_api_set_option(self.raw(), option as i32) }
    }

    pub fn connect_companion(&mut self) -> std::io::Result<OwnedFd> {
        owned_fd(
            unsafe { cognac_zygisk_api_connect_companion(self.raw()) },
            "Zygisk companion connection failed",
        )
    }

    pub fn module_dir(&mut self) -> std::io::Result<OwnedFd> {
        owned_fd(
            unsafe { cognac_zygisk_api_get_module_dir(self.raw()) },
            "Zygisk module directory is unavailable",
        )
    }

    /// Register a PLT hook. Function pointer validity and lifetime are the
    /// caller's responsibility, as required by the underlying native API.
    pub unsafe fn plt_hook_register(
        &mut self,
        regex: &CStr,
        symbol: &CStr,
        new_func: *mut c_void,
    ) -> std::option::Option<*mut c_void> {
        let mut original = std::ptr::null_mut();
        cognac_zygisk_api_plt_hook_register(
            self.raw(),
            regex.as_ptr(),
            symbol.as_ptr(),
            new_func,
            &mut original,
        );
        (!original.is_null()).then_some(original)
    }

    /// Exclude a symbol (or all symbols when `symbol` is `None`) from hooks.
    pub fn plt_hook_exclude(&mut self, regex: &CStr, symbol: std::option::Option<&CStr>) {
        unsafe {
            cognac_zygisk_api_plt_hook_exclude(
                self.raw(),
                regex.as_ptr(),
                symbol.map_or(std::ptr::null(), CStr::as_ptr),
            )
        }
    }

    pub fn plt_hook_commit(&mut self) -> bool {
        unsafe { cognac_zygisk_api_plt_hook_commit(self.raw()) }
    }
}

/// Implement this trait to handle Zygisk's per-process lifecycle callbacks.
///
/// Callbacks run in the forked app or system-server process. The API handle is
/// provided only before specialization; Zygisk API methods are unavailable in
/// post-specialization callbacks.
pub trait ZygiskLifecycle: Send + 'static {
    fn on_load(&mut self, _api: &mut ZygiskLoadApi<'_>) {}

    fn pre_app_specialize(&mut self, _api: &mut ZygiskApi<'_>, _process: ProcessIdentity) {}

    fn post_app_specialize(&mut self, _process: ProcessIdentity) {}

    fn pre_server_specialize(&mut self, _api: &mut ZygiskApi<'_>, _process: ProcessIdentity) {}

    fn post_server_specialize(&mut self, _process: ProcessIdentity) {}
}

static LIFECYCLE_FACTORY: OnceLock<fn() -> Box<dyn ZygiskLifecycle>> = OnceLock::new();

/// Register the lifecycle implementation used for each Zygisk process runtime.
///
/// Registration is process-local and must happen before Zygisk calls
/// `zygisk_module_entry`. A factory must be registered once; later calls fail.
pub fn register_lifecycle<L>() -> Result<(), &'static str>
where
    L: ZygiskLifecycle + Default,
{
    LIFECYCLE_FACTORY
        .set(|| Box::new(L::default()))
        .map_err(|_| "Zygisk lifecycle implementation is already registered")
}

#[derive(Default)]
struct CognacLifecycle;

impl ZygiskLifecycle for CognacLifecycle {
    fn on_load(&mut self, api: &mut ZygiskLoadApi<'_>) {
        android_logger::init_once(
            android_logger::Config::default()
                .with_max_level(log::LevelFilter::Error)
                .with_tag("cognac"),
        );

        let env = match unsafe { jni::JNIEnv::from_raw(api.env.as_ptr().cast()) } {
            Ok(env) => env,
            Err(error) => {
                log::error!("Zygisk supplied an invalid JNI environment: {error}");
                return;
            }
        };
        let vm = match env.get_java_vm() {
            Ok(vm) => vm,
            Err(error) => {
                log::error!("Unable to obtain JavaVM from Zygisk JNI environment: {error}");
                return;
            }
        };
        let vm_ptr = vm.get_java_vm_pointer();

        if let Err(error) = unsafe { crate::helper::initialize(vm_ptr) } {
            log::error!("{}", error);
        }
        if let Err(error) = unsafe { crate::config::initialize(vm_ptr) } {
            log::error!("{}", error);
        }
        crate::includes::init_jvm(&vm);
        if !crate::hooks::initialize_async() {
            log::error!("Cognac hook initialization could not be started");
        }
    }
}

struct Runtime {
    lifecycle: Mutex<Box<dyn ZygiskLifecycle>>,
}

fn owned_fd(fd: i32, error: &'static str) -> std::io::Result<OwnedFd> {
    if fd < 0 {
        Err(std::io::Error::other(error))
    } else {
        Ok(unsafe { OwnedFd::from_raw_fd(fd) })
    }
}

fn invoke(state: *mut c_void, callback: impl FnOnce(&mut dyn ZygiskLifecycle)) {
    let Some(state) = NonNull::new(state.cast::<Runtime>()) else {
        return;
    };
    let runtime = unsafe { state.as_ref() };
    let mut lifecycle = runtime
        .lifecycle
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    callback(lifecycle.as_mut());
}

fn ffi_guard(name: &'static str, callback: impl FnOnce()) {
    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(callback)).is_err() {
        log::error!("panic contained in Zygisk callback: {name}");
    }
}

#[no_mangle]
extern "C" fn cognac_zygisk_create() -> *mut c_void {
    match std::panic::catch_unwind(|| {
        let lifecycle = LIFECYCLE_FACTORY
            .get()
            .map(|factory| factory())
            .unwrap_or_else(|| Box::new(CognacLifecycle::default()));
        Box::into_raw(Box::new(Runtime {
            lifecycle: Mutex::new(lifecycle),
        }))
        .cast()
    }) {
        Ok(state) => state,
        Err(_) => {
            log::error!("panic contained while creating Zygisk runtime");
            std::ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "C" fn zygisk_module_entry(api_table: *mut c_void, env: *mut c_void) {
    ffi_guard("module_entry", || unsafe {
        cognac_zygisk_module_entry(api_table, env)
    });
}

#[no_mangle]
extern "C" fn cognac_zygisk_on_load(state: *mut c_void, api: *mut c_void, env: *mut c_void) {
    ffi_guard("on_load", || {
        let (Some(raw), Some(env)) = (NonNull::new(api), NonNull::new(env)) else {
            log::error!("Zygisk supplied a null API handle or JNI environment");
            return;
        };
        invoke(state, |lifecycle| {
            let mut api = ZygiskLoadApi {
                raw,
                env,
                _callback: PhantomData,
            };
            lifecycle.on_load(&mut api);
        });
    });
}

#[no_mangle]
extern "C" fn cognac_zygisk_pre_app(state: *mut c_void, api: *mut c_void, uid: i32, gid: i32) {
    ffi_guard("pre_app_specialize", || {
        let Some(raw) = NonNull::new(api) else {
            log::error!("Zygisk supplied a null API handle");
            return;
        };
        invoke(state, |lifecycle| {
            let mut api = ZygiskApi {
                raw,
                _callback: PhantomData,
            };
            lifecycle.pre_app_specialize(&mut api, ProcessIdentity { uid, gid });
        });
    });
}

#[no_mangle]
extern "C" fn cognac_zygisk_post_app(state: *mut c_void, uid: i32, gid: i32) {
    ffi_guard("post_app_specialize", || {
        invoke(state, |lifecycle| {
            lifecycle.post_app_specialize(ProcessIdentity { uid, gid })
        })
    });
}

#[no_mangle]
extern "C" fn cognac_zygisk_pre_server(state: *mut c_void, api: *mut c_void, uid: i32, gid: i32) {
    ffi_guard("pre_server_specialize", || {
        let Some(raw) = NonNull::new(api) else {
            log::error!("Zygisk supplied a null API handle");
            return;
        };
        invoke(state, |lifecycle| {
            let mut api = ZygiskApi {
                raw,
                _callback: PhantomData,
            };
            lifecycle.pre_server_specialize(&mut api, ProcessIdentity { uid, gid });
        });
    });
}

#[no_mangle]
extern "C" fn cognac_zygisk_post_server(state: *mut c_void, uid: i32, gid: i32) {
    ffi_guard("post_server_specialize", || {
        invoke(state, |lifecycle| {
            lifecycle.post_server_specialize(ProcessIdentity { uid, gid })
        })
    });
}

unsafe extern "C" {
    fn cognac_zygisk_module_entry(api_table: *mut c_void, env: *mut c_void);
    fn cognac_zygisk_api_flags(api: *mut c_void) -> u32;
    fn cognac_zygisk_api_hook_jni_methods(
        api: *mut c_void,
        env: *mut c_void,
        class_name: *const std::ffi::c_char,
        methods: *mut c_void,
        count: i32,
    );
    fn cognac_zygisk_api_set_option(api: *mut c_void, option: i32);
    fn cognac_zygisk_api_connect_companion(api: *mut c_void) -> i32;
    fn cognac_zygisk_api_get_module_dir(api: *mut c_void) -> i32;
    fn cognac_zygisk_api_plt_hook_register(
        api: *mut c_void,
        regex: *const std::ffi::c_char,
        symbol: *const std::ffi::c_char,
        new_func: *mut c_void,
        old_func: *mut *mut c_void,
    );
    fn cognac_zygisk_api_plt_hook_exclude(
        api: *mut c_void,
        regex: *const std::ffi::c_char,
        symbol: *const std::ffi::c_char,
    );
    fn cognac_zygisk_api_plt_hook_commit(api: *mut c_void) -> bool;
}
