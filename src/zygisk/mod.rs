//! Optional Zygisk lifecycle integration.
//!
//! The C++ adapter preserves Zygisk's API-v2 C++ ABI. Callback state,
//! lifecycle dispatch, and the Rust-facing API live here.

use std::ffi::{c_void, CStr};
use std::io::Read;
use std::marker::PhantomData;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::ptr::NonNull;
use std::sync::{Mutex, OnceLock};

use crate::process_filter::{valid_process_name, MAX_CONFIG_BYTES};
pub use crate::process_filter::{ProcessFilterError, ZygiskProcessFilter};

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
/// The API handle is available only in `on_load` and pre-specialization
/// callbacks; it must not be retained past the callback.
pub trait ZygiskLifecycle: Send + 'static {
    fn on_load(&mut self, _api: &mut ZygiskLoadApi<'_>) {}

    fn pre_app_specialize(&mut self, _api: &mut ZygiskApi<'_>, _process: ProcessIdentity) {}

    fn post_app_specialize(&mut self, _process: ProcessIdentity) {}

    fn pre_server_specialize(&mut self, _api: &mut ZygiskApi<'_>, _process: ProcessIdentity) {}

    fn post_server_specialize(&mut self, _process: ProcessIdentity) {}

    fn post_app_specialize_with_vm(&mut self, process: ProcessIdentity, _vm: &jni::JavaVM) -> bool {
        self.post_app_specialize(process);
        true
    }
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
    fn post_app_specialize_with_vm(&mut self, _process: ProcessIdentity, vm: &jni::JavaVM) -> bool {
        let vm_ptr = vm.get_java_vm_pointer();
        if let Err(error) = unsafe { crate::helper::initialize(vm_ptr) } {
            log::error!("Unable to initialize media-volume JNI helper: {error}");
        }
        if let Err(error) = unsafe { crate::config::initialize(vm_ptr) } {
            log::error!("Unable to initialize menu-config JNI helper: {error}");
        }
        if let Err(error) = crate::includes::tools::jni_stuff::initialize_jvm(vm) {
            log::error!("Unable to initialize JNI helpers: {error}");
        }
        if !crate::hooks::initialize_zygisk_async() {
            log::error!("Cognac hook initialization could not be started");
            return false;
        }
        log::info!("[zygisk] native initialization startup accepted; IL2CPP discovery is optional");
        true
    }
}

fn process_name_from_jni(env: *mut c_void, raw_name: *mut c_void) -> Result<String, String> {
    let env = NonNull::new(env).ok_or_else(|| "JNIEnv is null".to_owned())?;
    let raw_name = NonNull::new(raw_name).ok_or_else(|| "process name is null".to_owned())?;
    let mut env = unsafe { jni::JNIEnv::from_raw(env.as_ptr().cast()) }
        .map_err(|error| format!("invalid JNIEnv: {error}"))?;
    let raw_name = unsafe { jni::objects::JString::from_raw(raw_name.as_ptr().cast()) };
    let name = match env.get_string(&raw_name) {
        Ok(name) => {
            let name: String = name.into();
            name
        }
        Err(_) => {
            if env.exception_check().unwrap_or(false) {
                let _ = env.exception_clear();
            }
            return Err("could not read process name from JNI".to_owned());
        }
    };
    if valid_process_name(&name) {
        Ok(name)
    } else {
        Err("process name is invalid".to_owned())
    }
}

fn load_process_filter(api: &mut ZygiskApi<'_>) -> Result<ZygiskProcessFilter, String> {
    let module_dir = api
        .module_dir()
        .map_err(|error| format!("could not obtain Zygisk module directory: {error}"))?;
    let config_name = CStr::from_bytes_with_nul(b"processes.conf\0")
        .map_err(|error| format!("invalid process configuration filename: {error}"))?;
    let fd = unsafe {
        libc::openat(
            module_dir.as_raw_fd(),
            config_name.as_ptr(),
            libc::O_RDONLY | libc::O_CLOEXEC | libc::O_NOFOLLOW,
        )
    };
    if fd < 0 {
        return Err(format!(
            "could not open processes.conf: {}",
            std::io::Error::last_os_error()
        ));
    }

    let file = unsafe { std::fs::File::from_raw_fd(fd) };
    if !file
        .metadata()
        .map_err(|error| format!("could not inspect processes.conf: {error}"))?
        .is_file()
    {
        return Err("processes.conf is not a regular file".to_owned());
    }

    let mut contents = Vec::new();
    file.take((MAX_CONFIG_BYTES + 1) as u64)
        .read_to_end(&mut contents)
        .map_err(|error| format!("could not read processes.conf: {error}"))?;
    if contents.len() > MAX_CONFIG_BYTES {
        return Err(format!(
            "processes.conf exceeds the {MAX_CONFIG_BYTES}-byte limit"
        ));
    }

    let contents = std::str::from_utf8(&contents)
        .map_err(|error| format!("processes.conf is not valid UTF-8: {error}"))?;
    ZygiskProcessFilter::parse(contents).map_err(|error| error.to_string())
}

fn selected_process(api: *mut c_void, env: *mut c_void, raw_name: *mut c_void) -> bool {
    let process_name = match process_name_from_jni(env, raw_name) {
        Ok(process_name) => process_name,
        Err(error) => {
            log::error!("[zygisk] process selection failed: {error}");
            return false;
        }
    };
    let Some(raw_api) = NonNull::new(api) else {
        log::error!("[zygisk] process selection failed: Zygisk API is null");
        return false;
    };

    let mut api = ZygiskApi {
        raw: raw_api,
        _callback: PhantomData,
    };
    let filter = match load_process_filter(&mut api) {
        Ok(filter) => filter,
        Err(error) => {
            log::error!("[zygisk] process selection failed: {error}");
            return false;
        }
    };
    let selected = filter.matches(&process_name);
    if selected {
        log::info!("[zygisk] process filter selected {process_name}");
    } else {
        log::info!("[zygisk] process filter rejected {process_name}");
    }
    selected
}

struct Runtime {
    lifecycle: Mutex<Box<dyn ZygiskLifecycle>>,
    startup: Mutex<RuntimeStartupState>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RuntimeStartupState {
    Uninitialized,
    Starting,
    Started,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RuntimeStartupClaim {
    Start,
    AlreadyStarted,
    Reject,
}

fn claim_runtime_startup(state: &mut RuntimeStartupState) -> RuntimeStartupClaim {
    match *state {
        RuntimeStartupState::Started => RuntimeStartupClaim::AlreadyStarted,
        RuntimeStartupState::Uninitialized => {
            *state = RuntimeStartupState::Starting;
            RuntimeStartupClaim::Start
        }
        RuntimeStartupState::Starting | RuntimeStartupState::Failed => RuntimeStartupClaim::Reject,
    }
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

fn init_zygisk_logger() {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("cognac"),
    );
}

#[no_mangle]
extern "C" fn cognac_zygisk_log_bridge(level: i32, message: *const std::ffi::c_char) {
    ffi_guard("bridge_log", || {
        let Some(message) = NonNull::new(message.cast_mut()) else {
            log::error!("[zygisk] native bridge supplied a null diagnostic");
            return;
        };
        let message = unsafe { CStr::from_ptr(message.as_ptr()) }.to_string_lossy();
        match level {
            0 => log::info!("[zygisk] {message}"),
            1 => log::warn!("[zygisk] {message}"),
            _ => log::error!("[zygisk] {message}"),
        }
    });
}

#[no_mangle]
extern "C" fn cognac_zygisk_create() -> *mut c_void {
    match std::panic::catch_unwind(|| {
        init_zygisk_logger();
        let lifecycle = LIFECYCLE_FACTORY
            .get()
            .map(|factory| factory())
            .unwrap_or_else(|| Box::new(CognacLifecycle::default()));
        Box::into_raw(Box::new(Runtime {
            lifecycle: Mutex::new(lifecycle),
            startup: Mutex::new(RuntimeStartupState::Uninitialized),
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
    init_zygisk_logger();
    log::info!("[zygisk] module entry started");
    ffi_guard("module_entry", || unsafe {
        cognac_zygisk_module_entry(api_table, env)
    });
}

#[no_mangle]
extern "C" fn cognac_zygisk_process_selected(
    api: *mut c_void,
    env: *mut c_void,
    process_name: *mut c_void,
) -> bool {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        selected_process(api, env, process_name)
    }))
    .unwrap_or(false)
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
extern "C" fn cognac_zygisk_post_app_with_vm(
    state: *mut c_void,
    vm: *mut c_void,
    uid: i32,
    gid: i32,
) -> bool {
    let Some(state) = NonNull::new(state.cast::<Runtime>()) else {
        return false;
    };
    let runtime = unsafe { state.as_ref() };
    let mut startup = runtime
        .startup
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    match claim_runtime_startup(&mut startup) {
        RuntimeStartupClaim::AlreadyStarted => return true,
        RuntimeStartupClaim::Start => {}
        RuntimeStartupClaim::Reject => return false,
    }
    let Some(vm) = NonNull::new(vm.cast::<jni::sys::JavaVM>()) else {
        *startup = RuntimeStartupState::Failed;
        return false;
    };

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let vm = unsafe { jni::JavaVM::from_raw(vm.as_ptr()) }
            .map_err(|error| format!("invalid JavaVM supplied by Zygisk: {error}"))?;
        let mut lifecycle = runtime
            .lifecycle
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        Ok::<bool, String>(lifecycle.post_app_specialize_with_vm(ProcessIdentity { uid, gid }, &vm))
    }));

    let started = match result {
        Ok(Ok(started)) => started,
        Ok(Err(error)) => {
            log::error!("{error}");
            false
        }
        Err(_) => {
            log::error!("panic contained while starting Zygisk runtime");
            false
        }
    };
    *startup = if started {
        RuntimeStartupState::Started
    } else {
        RuntimeStartupState::Failed
    };
    started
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

#[cfg(test)]
mod tests {
    use super::{claim_runtime_startup, RuntimeStartupClaim, RuntimeStartupState};

    #[test]
    fn duplicate_post_specialize_initialization_is_not_restarted() {
        let mut state = RuntimeStartupState::Uninitialized;
        assert_eq!(
            claim_runtime_startup(&mut state),
            RuntimeStartupClaim::Start
        );
        assert_eq!(state, RuntimeStartupState::Starting);
        assert_eq!(
            claim_runtime_startup(&mut state),
            RuntimeStartupClaim::Reject
        );

        state = RuntimeStartupState::Started;
        assert_eq!(
            claim_runtime_startup(&mut state),
            RuntimeStartupClaim::AlreadyStarted
        );
    }

    #[test]
    fn failed_post_specialize_initialization_is_not_restarted() {
        let mut state = RuntimeStartupState::Failed;
        assert_eq!(
            claim_runtime_startup(&mut state),
            RuntimeStartupClaim::Reject
        );
    }
}
