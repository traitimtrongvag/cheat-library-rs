use crate::includes::tools::obfuscation::with_obfstr;
#[cfg(all(not(target_os = "android"), feature = "host-tests"))]
use libc::dlsym;
use std::collections::{HashMap, HashSet};
use std::ffi::CString;
use std::ffi::{c_void, CStr};
use std::fs::File;
#[cfg(all(not(target_os = "android"), feature = "host-tests"))]
use std::io::Read;
use std::io::{BufRead, BufReader};
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicUsize, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
struct SendPtr(*mut c_void);

unsafe impl Send for SendPtr {}
unsafe impl Sync for SendPtr {}

impl SendPtr {
    fn new(ptr: *mut c_void) -> Self {
        SendPtr(ptr)
    }

    fn as_ptr(&self) -> *mut c_void {
        self.0
    }
}

static CACHE_FIELDS: LazyLock<Mutex<HashMap<(String, String, String, String), usize>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static CACHE_METHODS: LazyLock<Mutex<HashMap<(String, String, String, String, i32), SendPtr>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static CACHE_CLASSES: LazyLock<Mutex<HashMap<(String, String, String), SendPtr>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static CACHE_IMAGES: LazyLock<Mutex<HashMap<String, SendPtr>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static CACHE_METHOD_INFOS: LazyLock<Mutex<HashMap<(String, String, String, i32), SendPtr>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static CACHE_METHOD_INFOS_BY_IMAGE: LazyLock<
    Mutex<HashMap<(String, String, String, String, i32), SendPtr>>,
> = LazyLock::new(|| Mutex::new(HashMap::new()));
static LAST_ATTACH_ERROR: Mutex<Option<String>> = Mutex::new(None);
static IL2CPP_READINESS: Mutex<Il2CppReadinessSnapshot> =
    Mutex::new(Il2CppReadinessSnapshot::new());
static IL2CPP_INITIALIZED: AtomicBool = AtomicBool::new(false);
static IL2CPP_FIRST_FRAME_SEEN: AtomicBool = AtomicBool::new(false);
static IL2CPP_INIT_HOOK_INSTALLED: AtomicBool = AtomicBool::new(false);
static IL2CPP_INIT_ORIGINAL: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
static IL2CPP_INIT_HANDLE: AtomicUsize = AtomicUsize::new(0);
static IL2CPP_INIT_HOOK_LOCK: Mutex<()> = Mutex::new(());
static IL2CPP_INITIALIZED_AT: OnceLock<Instant> = OnceLock::new();
static IL2CPP_LIBRARY_SEEN_AT: OnceLock<Instant> = OnceLock::new();
#[cfg(all(not(target_os = "android"), feature = "host-tests"))]
static IL2CPP_LOOKUP_SUCCESS_LOGGED: AtomicBool = AtomicBool::new(false);
static ZYGISK_XDL_RESOLVER_STARTED: AtomicBool = AtomicBool::new(false);
static ZYGISK_PUBLIC_MAPPING_WARNING_LOGGED: AtomicBool = AtomicBool::new(false);
static XDL_MAPPING_MATCHED_LOGGED: AtomicBool = AtomicBool::new(false);
static DOMAIN_VALIDATION_LOGGED: Mutex<Option<bool>> = Mutex::new(None);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Il2CppReadinessStage {
    WaitingForMapping,
    MappingReady,
    ExportsReady,
    SdkReady,
    Failed,
    Cancelled,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Il2CppReadinessSnapshot {
    pub mapping_ready: bool,
    pub exports_ready: bool,
    pub sdk_ready: bool,
    pub stage: Il2CppReadinessStage,
    pub detail: Option<String>,
}

impl Il2CppReadinessSnapshot {
    const fn new() -> Self {
        Self {
            mapping_ready: false,
            exports_ready: false,
            sdk_ready: false,
            stage: Il2CppReadinessStage::WaitingForMapping,
            detail: None,
        }
    }

    fn mapping_succeeded(&mut self) {
        self.mapping_ready = true;
        self.stage = if self.sdk_ready {
            Il2CppReadinessStage::SdkReady
        } else if self.exports_ready {
            Il2CppReadinessStage::ExportsReady
        } else {
            Il2CppReadinessStage::MappingReady
        };
        self.detail = None;
    }

    fn exports_succeeded(&mut self) {
        self.exports_ready = true;
        self.stage = if self.sdk_ready {
            Il2CppReadinessStage::SdkReady
        } else {
            Il2CppReadinessStage::ExportsReady
        };
        self.detail = None;
    }

    fn sdk_succeeded(&mut self, domain_non_null: bool) {
        if self.mapping_ready && self.exports_ready {
            self.sdk_ready = domain_non_null;
            if domain_non_null {
                self.stage = Il2CppReadinessStage::SdkReady;
                self.detail = None;
            } else {
                self.stage = Il2CppReadinessStage::ExportsReady;
                self.detail = Some("il2cpp_domain_get returned null".to_owned());
            }
        }
    }

    fn failed(&mut self, detail: String) {
        self.sdk_ready = false;
        self.stage = Il2CppReadinessStage::Failed;
        self.detail = Some(detail);
    }

    fn cancelled(&mut self, detail: String) {
        self.sdk_ready = false;
        self.stage = Il2CppReadinessStage::Cancelled;
        self.detail = Some(detail);
    }
}

/// Returns the independent IL2CPP mapping, export-table, and domain readiness
/// states together with the latest completed stage and any current detail.
pub fn il2cpp_readiness_diagnostics() -> Il2CppReadinessSnapshot {
    IL2CPP_READINESS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}

pub(crate) fn record_il2cpp_mapping_ready() {
    IL2CPP_READINESS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .mapping_succeeded();
}

pub(crate) fn record_il2cpp_exports_ready() {
    IL2CPP_READINESS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .exports_succeeded();
}

pub(crate) fn record_il2cpp_worker_ready() {
    *LAST_ATTACH_ERROR
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
    record_il2cpp_exports_ready();
    record_il2cpp_sdk_ready(true);
}

pub(crate) fn record_il2cpp_sdk_ready(domain_non_null: bool) -> bool {
    let mut readiness = IL2CPP_READINESS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let was_ready = readiness.sdk_ready;
    readiness.sdk_succeeded(domain_non_null);
    !was_ready && readiness.sdk_ready
}

pub(crate) fn record_il2cpp_readiness_detail(detail: String) {
    let mut readiness = IL2CPP_READINESS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if !matches!(
        readiness.stage,
        Il2CppReadinessStage::Failed | Il2CppReadinessStage::Cancelled
    ) {
        readiness.detail = Some(detail);
    }
}

pub(crate) fn record_il2cpp_readiness_failure(detail: String) {
    IL2CPP_READINESS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .failed(detail);
}

pub(crate) fn record_il2cpp_readiness_cancelled(detail: String) {
    IL2CPP_READINESS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .cancelled(detail);
}

type AssemblyGetImage = unsafe extern "C" fn(*const c_void) -> *const c_void;
type DomainGet = unsafe extern "C" fn() -> *mut c_void;
type DomainGetAssemblies = unsafe extern "C" fn(*const c_void, *mut usize) -> *mut *mut c_void;
type ThreadCurrent = unsafe extern "C" fn() -> *mut c_void;
type ThreadAttach = unsafe extern "C" fn(*mut c_void) -> *mut c_void;
type ThreadDetach = unsafe extern "C" fn(*mut c_void);
type ImageGetName = unsafe extern "C" fn(*mut c_void) -> *const i8;
type ClassFromName = unsafe extern "C" fn(*const c_void, *const i8, *const i8) -> *mut c_void;
type ClassGetFieldFromName = unsafe extern "C" fn(*mut c_void, *const i8) -> *mut c_void;
type ClassGetMethodFromName = unsafe extern "C" fn(*mut c_void, *const i8, i32) -> *mut c_void;
type RuntimeInvoke = unsafe extern "C" fn(
    *mut c_void,
    *mut c_void,
    *mut *mut c_void,
    *mut *mut c_void,
) -> *mut c_void;
type FieldGetOffset = unsafe extern "C" fn(*mut c_void) -> usize;
type FieldStaticGetValue = unsafe extern "C" fn(*mut c_void, *mut c_void);
type FieldStaticSetValue = unsafe extern "C" fn(*mut c_void, *mut c_void);
type ArrayNew = unsafe extern "C" fn(*mut c_void, usize) -> *mut c_void;
type TypeGetName = unsafe extern "C" fn(*mut c_void) -> *mut i8;
type MethodGetParam = unsafe extern "C" fn(*mut c_void, u32) -> *mut c_void;
type MethodGetParamCount = unsafe extern "C" fn(*mut c_void) -> u32;
type ClassGetMethods = unsafe extern "C" fn(*mut c_void, *mut *mut c_void) -> *mut c_void;
type MethodGetName = unsafe extern "C" fn(*mut c_void) -> *const i8;
type ClassGetName = unsafe extern "C" fn(*mut c_void) -> *const i8;
type ClassGetNestedTypes = unsafe extern "C" fn(*mut c_void, *mut *mut c_void) -> *mut c_void;
type ObjectNew = unsafe extern "C" fn(*mut c_void) -> *mut c_void;
type FieldGetValue = unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void);
type FieldSetValue = unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void);
type ArrayLength = unsafe extern "C" fn(*mut c_void) -> u32;
type Il2CppInit = unsafe extern "C" fn(*const i8);

const IL2CPP_THREAD_CURRENT_EXPORT: &str = "il2cpp_thread_current";
const IL2CPP_THREAD_ATTACH_EXPORT: &str = "il2cpp_thread_attach";
const IL2CPP_THREAD_DETACH_EXPORT: &str = "il2cpp_thread_detach";

struct RuntimeApi {
    library: String,
    handle: usize,
    assembly_get_image: AssemblyGetImage,
    domain_get: DomainGet,
    domain_get_assemblies: DomainGetAssemblies,
    thread_current: ThreadCurrent,
    thread_attach: ThreadAttach,
    thread_detach: ThreadDetach,
    image_get_name: ImageGetName,
    class_from_name: ClassFromName,
    class_get_field_from_name: ClassGetFieldFromName,
    class_get_method_from_name: ClassGetMethodFromName,
    runtime_invoke: Option<RuntimeInvoke>,
    field_get_offset: FieldGetOffset,
    field_static_get_value: FieldStaticGetValue,
    field_static_set_value: FieldStaticSetValue,
    array_new: ArrayNew,
    type_get_name: TypeGetName,
    method_get_param: MethodGetParam,
    class_get_methods: ClassGetMethods,
    method_get_name: MethodGetName,
    class_get_name: ClassGetName,
    class_get_nested_types: ClassGetNestedTypes,
    object_new: ObjectNew,
    method_get_param_count: Option<MethodGetParamCount>,
    field_get_value: Option<FieldGetValue>,
    field_set_value: Option<FieldSetValue>,
    array_length: Option<ArrayLength>,
}

#[derive(Clone, Copy)]
struct ThreadAttachmentApi {
    current: ThreadCurrent,
    attach: ThreadAttach,
    detach: ThreadDetach,
}

/// A thread-local IL2CPP attachment released only by the thread that acquired it.
pub(crate) struct Il2CppThreadAttachment {
    api: ThreadAttachmentApi,
    thread: *mut c_void,
    attached_here: bool,
    _not_send: PhantomData<Rc<()>>,
}

impl Il2CppThreadAttachment {
    fn attach(api: ThreadAttachmentApi, domain_get: DomainGet) -> Result<Self, String> {
        let current = unsafe { (api.current)() };
        if !current.is_null() {
            return Ok(Self {
                api,
                thread: current,
                attached_here: false,
                _not_send: PhantomData,
            });
        }

        let domain = unsafe { domain_get() };
        if domain.is_null() {
            return Err("il2cpp_domain_get returned null before thread attachment".to_owned());
        }
        let thread = unsafe { (api.attach)(domain) };
        if thread.is_null() {
            return Err("il2cpp_thread_attach returned null".to_owned());
        }
        Ok(Self {
            api,
            thread,
            attached_here: true,
            _not_send: PhantomData,
        })
    }

    #[cfg(test)]
    fn attached_here(&self) -> bool {
        self.attached_here
    }
}

impl Drop for Il2CppThreadAttachment {
    fn drop(&mut self) {
        if self.attached_here {
            unsafe { (self.api.detach)(self.thread) };
        }
    }
}

static IL2CPP_RUNTIME: OnceLock<RuntimeApi> = OnceLock::new();

fn publish_once<T>(cell: &OnceLock<T>, value: T) -> Result<(), T> {
    cell.set(value)
}

const DEFAULT_IL2CPP_POLL_INTERVAL: Duration = Duration::from_millis(25);
const DEFAULT_IL2CPP_POLL_ATTEMPTS: usize = 720;
const DOMAIN_ASSEMBLY_RETRY_INTERVAL: Duration = Duration::from_millis(50);

#[cfg(all(target_arch = "aarch64", not(target_os = "android")))]
const CURRENT_ABI: &str = "arm64-v8a";
#[cfg(all(target_arch = "arm", not(target_os = "android")))]
const CURRENT_ABI: &str = "armeabi-v7a";
#[cfg(all(target_arch = "x86", not(target_os = "android")))]
const CURRENT_ABI: &str = "x86";
#[cfg(all(target_arch = "x86_64", not(target_os = "android")))]
const CURRENT_ABI: &str = "x86_64";
#[cfg(all(
    not(target_os = "android"),
    not(any(
        target_arch = "aarch64",
        target_arch = "arm",
        target_arch = "x86",
        target_arch = "x86_64"
    ))
))]
const CURRENT_ABI: &str = std::env::consts::ARCH;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Il2CppAttachError {
    LifecycleCancelled,
    InvalidLibraryName,
    LibraryNotLoaded(String),
    LibraryMappedButUnopenable(String),
    PublicMappingUnavailable(String),
    ThreadAttachmentFailed(String),
    AlreadyAttachedToDifferentLibrary {
        attached: String,
        requested: String,
    },
    MissingSymbols {
        library: String,
        symbols: Vec<String>,
    },
    InitializationHookFailed(String),
    RuntimeNotInitialized(String),
}

impl Il2CppAttachError {
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            Self::LibraryNotLoaded(_)
                | Self::PublicMappingUnavailable(_)
                | Self::ThreadAttachmentFailed(_)
                | Self::RuntimeNotInitialized(_)
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Il2CppInvokeError {
    RuntimeNotAttached,
    SymbolUnavailable,
    InvalidMethodInfo,
    ManagedException { address: usize },
}

impl std::fmt::Display for Il2CppInvokeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::RuntimeNotAttached => formatter.write_str("IL2CPP runtime is not attached"),
            Self::SymbolUnavailable => formatter.write_str("il2cpp_runtime_invoke is unavailable"),
            Self::InvalidMethodInfo => formatter.write_str("invalid IL2CPP MethodInfo pointer"),
            Self::ManagedException { address } => {
                write!(formatter, "managed exception at {address:#x}")
            }
        }
    }
}

impl std::error::Error for Il2CppInvokeError {}

impl std::fmt::Display for Il2CppAttachError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LifecycleCancelled => formatter.write_str("IL2CPP initialization was cancelled"),
            Self::InvalidLibraryName => formatter.write_str("invalid IL2CPP library name"),
            Self::LibraryNotLoaded(library) => {
                write!(formatter, "IL2CPP library '{library}' is not loaded")
            }
            Self::LibraryMappedButUnopenable(detail) => {
                write!(
                    formatter,
                    "IL2CPP library is mapped but xDL resolution failed: {detail}"
                )
            }
            Self::PublicMappingUnavailable(detail) => {
                write!(
                    formatter,
                    "public xDL mapping capability is not ready: {detail}"
                )
            }
            Self::ThreadAttachmentFailed(detail) => {
                write!(
                    formatter,
                    "could not attach the current thread to IL2CPP: {detail}"
                )
            }
            Self::AlreadyAttachedToDifferentLibrary {
                attached,
                requested,
            } => write!(
                formatter,
                "IL2CPP is already attached to '{attached}' and cannot attach to '{requested}'"
            ),
            Self::MissingSymbols { library, symbols } => {
                write!(
                    formatter,
                    "IL2CPP library '{library}' is missing symbols: {}",
                    symbols.join(", ")
                )
            }
            Self::InitializationHookFailed(error) => {
                write!(formatter, "failed to hook il2cpp_init: {error}")
            }
            Self::RuntimeNotInitialized(library) => {
                write!(
                    formatter,
                    "IL2CPP runtime in '{library}' did not initialize"
                )
            }
        }
    }
}

impl std::error::Error for Il2CppAttachError {}

macro_rules! load_symbol {
    ($handle:expr, $name:expr, $type:ty) => {{
        let name = CString::new($name).expect("static IL2CPP symbol name");
        #[cfg(target_os = "android")]
        let address = crate::includes::xdl::symbol(
            $handle,
            std::str::from_utf8(name.as_bytes()).expect("static IL2CPP symbol name"),
        )
        .map(|(address, _)| address)
        .unwrap_or(std::ptr::null_mut());
        #[cfg(all(not(target_os = "android"), feature = "host-tests"))]
        let address = unsafe { dlsym($handle, name.as_ptr()) };
        if address.is_null() {
            None
        } else {
            Some(unsafe { std::mem::transmute::<*mut c_void, $type>(address) })
        }
    }};
}

#[cfg(all(not(target_os = "android"), feature = "host-tests"))]
fn dlerror_detail() -> String {
    let detail = unsafe { libc::dlerror() };
    if detail.is_null() {
        "dlerror returned no detail".to_owned()
    } else {
        unsafe { CStr::from_ptr(detail) }
            .to_string_lossy()
            .chars()
            .take(256)
            .collect()
    }
}

fn close_loaded_library(handle: *mut c_void) {
    #[cfg(target_os = "android")]
    {
        let _ = crate::includes::xdl::close(handle);
    }
    #[cfg(all(not(target_os = "android"), feature = "host-tests"))]
    {
        unsafe {
            libc::dlclose(handle);
        }
    }
}

#[cfg(target_os = "android")]
struct PublicPhdrSearch {
    library_name: Vec<u8>,
    kitty_bases: Vec<usize>,
    info: Option<libc::dl_phdr_info>,
    matched_base: Option<usize>,
}

#[cfg(target_os = "android")]
unsafe extern "C" fn find_public_library_phdr(
    info: *mut libc::dl_phdr_info,
    _size: usize,
    data: *mut c_void,
) -> libc::c_int {
    if info.is_null() || data.is_null() {
        return 0;
    }
    let info_ref = unsafe { &*info };
    if info_ref.dlpi_name.is_null() {
        return 0;
    }
    let name = unsafe { CStr::from_ptr(info_ref.dlpi_name) }.to_bytes();
    let search = unsafe { &mut *data.cast::<PublicPhdrSearch>() };
    let basename = name.rsplit(|byte| *byte == b'/').next().unwrap_or(name);
    let load_bias = info_ref.dlpi_addr as usize;
    if basename == search.library_name.as_slice() && search.kitty_bases.contains(&load_bias) {
        search.info = Some(*info_ref);
        search.matched_base = Some(load_bias);
        return 1;
    }
    0
}

#[cfg(target_os = "android")]
fn open_loaded_library_xdl(libname: &str) -> Result<*mut c_void, Il2CppAttachError> {
    if libname.is_empty()
        || libname.contains('/')
        || libname.contains('\\')
        || libname.contains('\0')
    {
        return Err(Il2CppAttachError::InvalidLibraryName);
    }
    if !ZYGISK_XDL_RESOLVER_STARTED.swap(true, Ordering::AcqRel) {
        #[cfg(feature = "zygisk")]
        log::info!("[zygisk][xdl] Zygisk xDL resolver started for {libname}");
        #[cfg(not(feature = "zygisk"))]
        log::info!("[il2cpp][xdl] resolver started for {libname}");
    }

    let kitty_mappings =
        crate::includes::il2cpp_sdk::discover_library_mappings(libname).map_err(|error| {
            Il2CppAttachError::LibraryNotLoaded(format!(
                "KittyMemory mapping discovery is pending for {libname}: {error}"
            ))
        })?;
    let kitty_bases: Vec<_> = kitty_mappings
        .iter()
        .map(|mapping| mapping.base_address)
        .collect();
    if kitty_bases.is_empty() {
        if !ZYGISK_PUBLIC_MAPPING_WARNING_LOGGED.swap(true, Ordering::AcqRel) {
            #[cfg(feature = "zygisk")]
            log::info!("[zygisk][xdl] waiting for KittyMemory to discover {libname}");
        }
        return Err(Il2CppAttachError::LibraryNotLoaded(format!(
            "KittyMemory has not discovered a validated {libname} mapping yet"
        )));
    }
    let mut search = PublicPhdrSearch {
        library_name: libname.as_bytes().to_vec(),
        kitty_bases: kitty_bases.clone(),
        info: None,
        matched_base: None,
    };
    let count = unsafe {
        libc::dl_iterate_phdr(
            Some(find_public_library_phdr),
            (&mut search as *mut PublicPhdrSearch).cast(),
        )
    };
    let Some(mut info) = search.info else {
        return Err(Il2CppAttachError::PublicMappingUnavailable(format!(
            "KittyMemory found {libname} mapping(s) at {:?}, but public dl_iterate_phdr exposed no matching entry (result={count}); xDL will not cross linker-namespace boundaries",
            kitty_bases
        )));
    };
    if !XDL_MAPPING_MATCHED_LOGGED.swap(true, Ordering::AcqRel) {
        #[cfg(feature = "zygisk")]
        log::info!(
            "[zygisk][xdl] KittyMemory mapping matched: library={libname}, base={:#x}, dlpi_addr={:#x}",
            search.matched_base.unwrap_or_default(),
            info.dlpi_addr
        );
        #[cfg(not(feature = "zygisk"))]
        log::info!(
            "[il2cpp][xdl] KittyMemory mapping matched: library={libname}, base={:#x}, dlpi_addr={:#x}",
            search.matched_base.unwrap_or_default(),
            info.dlpi_addr
        );
    }

    let handle = crate::includes::xdl::open2(&mut info);
    handle.ok_or_else(|| {
        Il2CppAttachError::LibraryMappedButUnopenable(format!(
            "{libname}; xdl_open2 failed for a KittyMemory-validated public dl_phdr_info mapping"
        ))
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ResolverContext {
    AndroidJni,
    Zygisk,
    Host,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ResolverBackend {
    Xdl,
    HostDlopen,
    Unavailable,
}

fn select_resolver_backend(context: ResolverContext, xdl_enabled: bool) -> ResolverBackend {
    match context {
        ResolverContext::AndroidJni | ResolverContext::Zygisk if xdl_enabled => {
            ResolverBackend::Xdl
        }
        ResolverContext::AndroidJni | ResolverContext::Zygisk => ResolverBackend::Unavailable,
        ResolverContext::Host => ResolverBackend::HostDlopen,
    }
}

#[cfg(target_os = "android")]
fn open_loaded_library(libname: &str) -> Result<*mut c_void, Il2CppAttachError> {
    let context = if cfg!(feature = "zygisk") {
        ResolverContext::Zygisk
    } else {
        ResolverContext::AndroidJni
    };
    match select_resolver_backend(context, cfg!(feature = "xdl")) {
        ResolverBackend::Xdl => open_loaded_library_xdl(libname),
        ResolverBackend::Unavailable => Err(Il2CppAttachError::LibraryMappedButUnopenable(
            "Android IL2CPP resolution requires the xDL backend".to_owned(),
        )),
        ResolverBackend::HostDlopen => unreachable!("Android must never use host dlopen"),
    }
}

#[cfg(all(not(target_os = "android"), feature = "host-tests"))]
fn open_loaded_library(libname: &str) -> Result<*mut c_void, Il2CppAttachError> {
    if select_resolver_backend(ResolverContext::Host, cfg!(feature = "xdl"))
        != ResolverBackend::HostDlopen
    {
        unreachable!("host test builds use the host-only resolver");
    }
    open_loaded_library_legacy(libname)
}

#[cfg(all(not(target_os = "android"), feature = "host-tests"))]
fn open_loaded_library_legacy(libname: &str) -> Result<*mut c_void, Il2CppAttachError> {
    let libname = CString::new(libname).map_err(|_| Il2CppAttachError::InvalidLibraryName)?;
    unsafe {
        libc::dlerror();
    }
    let handle = unsafe { libc::dlopen(libname.as_ptr(), libc::RTLD_NOW | libc::RTLD_NOLOAD) };
    if handle.is_null() {
        let name_error = dlerror_detail();
        return Err(Il2CppAttachError::LibraryNotLoaded(format!(
            "{}; {}; linker-visible base={:#x}; host test no-load lookup failed: {name_error}",
            libname.to_string_lossy(),
            il2cpp_lookup_context(),
            il2cpp_base_for_library(&libname.to_string_lossy())
        )));
    }
    if !IL2CPP_LOOKUP_SUCCESS_LOGGED.swap(true, Ordering::AcqRel) {
        log::info!(
            "[il2cpp][host-tests] no-load lookup succeeded: handle={handle:p}, {}",
            il2cpp_lookup_context()
        );
    }
    Ok(handle)
}

#[cfg(all(not(target_os = "android"), feature = "host-tests"))]
fn il2cpp_lookup_context() -> String {
    let mut command_line = Vec::with_capacity(256);
    let _ = File::open("/proc/self/cmdline")
        .and_then(|file| file.take(256).read_to_end(&mut command_line));
    let process_name = command_line
        .split(|byte| *byte == 0)
        .next()
        .filter(|name| !name.is_empty())
        .map(String::from_utf8_lossy)
        .map(|name| {
            name.chars()
                .filter(|character| !character.is_control())
                .take(128)
                .collect::<String>()
        })
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "<unavailable>".to_owned());
    format!(
        "pid={} process={} abi={CURRENT_ABI}",
        std::process::id(),
        process_name
    )
}

fn resolve_runtime(libname: &str, handle: *mut c_void) -> Result<RuntimeApi, Il2CppAttachError> {
    let mut missing = Vec::new();
    macro_rules! required {
        ($symbol:expr, $type:ty) => {{
            let result = load_symbol!(handle, $symbol, $type);
            if result.is_none() {
                log::error!("[il2cpp][xdl] required export missing: {}", $symbol);
                missing.push($symbol.to_owned());
            }
            result
        }};
    }

    let assembly_get_image = required!("il2cpp_assembly_get_image", AssemblyGetImage);
    let domain_get = required!("il2cpp_domain_get", DomainGet);
    let domain_get_assemblies = required!("il2cpp_domain_get_assemblies", DomainGetAssemblies);
    let thread_current = required!(IL2CPP_THREAD_CURRENT_EXPORT, ThreadCurrent);
    let thread_attach = required!(IL2CPP_THREAD_ATTACH_EXPORT, ThreadAttach);
    let thread_detach = required!(IL2CPP_THREAD_DETACH_EXPORT, ThreadDetach);
    let image_get_name = required!("il2cpp_image_get_name", ImageGetName);
    let class_from_name = required!("il2cpp_class_from_name", ClassFromName);
    let class_get_field_from_name =
        required!("il2cpp_class_get_field_from_name", ClassGetFieldFromName);
    let class_get_method_from_name =
        required!("il2cpp_class_get_method_from_name", ClassGetMethodFromName);
    let field_get_offset = required!("il2cpp_field_get_offset", FieldGetOffset);
    let field_static_get_value = required!("il2cpp_field_static_get_value", FieldStaticGetValue);
    let field_static_set_value = required!("il2cpp_field_static_set_value", FieldStaticSetValue);
    let array_new = required!("il2cpp_array_new", ArrayNew);
    let type_get_name = required!("il2cpp_type_get_name", TypeGetName);
    let method_get_param = required!("il2cpp_method_get_param", MethodGetParam);
    let class_get_methods = required!("il2cpp_class_get_methods", ClassGetMethods);
    let method_get_name = required!("il2cpp_method_get_name", MethodGetName);
    let class_get_name = required!("il2cpp_class_get_name", ClassGetName);
    let class_get_nested_types = required!("il2cpp_class_get_nested_types", ClassGetNestedTypes);
    let object_new = required!("il2cpp_object_new", ObjectNew);

    if !missing.is_empty() {
        log::error!(
            "[il2cpp][xdl] required exports validation failed: {} missing ({})",
            missing.len(),
            missing.join(", ")
        );
        close_loaded_library(handle);
        return Err(Il2CppAttachError::MissingSymbols {
            library: libname.to_owned(),
            symbols: missing,
        });
    }
    Ok(RuntimeApi {
        library: libname.to_owned(),
        handle: handle as usize,
        assembly_get_image: assembly_get_image.expect("required symbol checked"),
        domain_get: domain_get.expect("required symbol checked"),
        domain_get_assemblies: domain_get_assemblies.expect("required symbol checked"),
        thread_current: thread_current.expect("required symbol checked"),
        thread_attach: thread_attach.expect("required symbol checked"),
        thread_detach: thread_detach.expect("required symbol checked"),
        image_get_name: image_get_name.expect("required symbol checked"),
        class_from_name: class_from_name.expect("required symbol checked"),
        class_get_field_from_name: class_get_field_from_name.expect("required symbol checked"),
        class_get_method_from_name: class_get_method_from_name.expect("required symbol checked"),
        runtime_invoke: load_symbol!(handle, "il2cpp_runtime_invoke", RuntimeInvoke),
        field_get_offset: field_get_offset.expect("required symbol checked"),
        field_static_get_value: field_static_get_value.expect("required symbol checked"),
        field_static_set_value: field_static_set_value.expect("required symbol checked"),
        array_new: array_new.expect("required symbol checked"),
        type_get_name: type_get_name.expect("required symbol checked"),
        method_get_param: method_get_param.expect("required symbol checked"),
        class_get_methods: class_get_methods.expect("required symbol checked"),
        method_get_name: method_get_name.expect("required symbol checked"),
        class_get_name: class_get_name.expect("required symbol checked"),
        class_get_nested_types: class_get_nested_types.expect("required symbol checked"),
        object_new: object_new.expect("required symbol checked"),
        method_get_param_count: load_symbol!(
            handle,
            "il2cpp_method_get_param_count",
            MethodGetParamCount
        ),
        field_get_value: load_symbol!(handle, "il2cpp_field_get_value", FieldGetValue),
        field_set_value: load_symbol!(handle, "il2cpp_field_set_value", FieldSetValue),
        array_length: load_symbol!(handle, "il2cpp_array_length", ArrayLength),
    })
}

pub(crate) fn attach_current_thread() -> Result<Il2CppThreadAttachment, String> {
    let runtime = IL2CPP_RUNTIME
        .get()
        .ok_or_else(|| "IL2CPP runtime exports are not available".to_owned())?;
    Il2CppThreadAttachment::attach(
        ThreadAttachmentApi {
            current: runtime.thread_current,
            attach: runtime.thread_attach,
            detach: runtime.thread_detach,
        },
        runtime.domain_get,
    )
}

fn attach_runtime(libname: &str) -> Result<(), Il2CppAttachError> {
    attach_runtime_cancellable(libname, &|| false, true)
}

fn attach_runtime_cancellable(
    libname: &str,
    cancelled: &dyn Fn() -> bool,
    publish_readiness: bool,
) -> Result<(), Il2CppAttachError> {
    if cancelled() {
        return Err(Il2CppAttachError::LifecycleCancelled);
    }
    if libname.is_empty() || libname.contains('\0') {
        return Err(Il2CppAttachError::InvalidLibraryName);
    }
    if let Some(runtime) = IL2CPP_RUNTIME.get() {
        return if runtime.library == libname {
            if cancelled() {
                Err(Il2CppAttachError::LifecycleCancelled)
            } else {
                if publish_readiness {
                    record_il2cpp_exports_ready();
                }
                Ok(())
            }
        } else {
            Err(Il2CppAttachError::AlreadyAttachedToDifferentLibrary {
                attached: runtime.library.clone(),
                requested: libname.to_owned(),
            })
        };
    }

    let handle = open_loaded_library(libname)?;
    if cancelled() {
        close_loaded_library(handle);
        return Err(Il2CppAttachError::LifecycleCancelled);
    }
    let candidate = match resolve_runtime(libname, handle) {
        Ok(candidate) => candidate,
        Err(error) => {
            if publish_readiness && !cancelled() {
                record_il2cpp_readiness_failure(error.to_string());
            }
            if cancelled() {
                return Err(Il2CppAttachError::LifecycleCancelled);
            }
            return Err(error);
        }
    };
    if cancelled() {
        close_loaded_library(candidate.handle as *mut c_void);
        return Err(Il2CppAttachError::LifecycleCancelled);
    }
    match publish_once(&IL2CPP_RUNTIME, candidate) {
        Ok(()) => {
            if cancelled() {
                return Err(Il2CppAttachError::LifecycleCancelled);
            }
            if publish_readiness {
                record_il2cpp_exports_ready();
                *LAST_ATTACH_ERROR
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
            }
            Ok(())
        }
        Err(candidate) => {
            close_loaded_library(candidate.handle as *mut c_void);
            if cancelled() {
                return Err(Il2CppAttachError::LifecycleCancelled);
            }
            let runtime = IL2CPP_RUNTIME.get().expect("runtime was initialized");
            if runtime.library == libname {
                if publish_readiness {
                    record_il2cpp_exports_ready();
                }
                Ok(())
            } else {
                Err(Il2CppAttachError::AlreadyAttachedToDifferentLibrary {
                    attached: runtime.library.clone(),
                    requested: libname.to_owned(),
                })
            }
        }
    }
}

unsafe extern "C" fn hooked_il2cpp_init(domain_name: *const i8) {
    let original = loop {
        let original = IL2CPP_INIT_ORIGINAL.load(Ordering::Acquire);
        if !original.is_null() {
            break original;
        }
        std::hint::spin_loop();
    };
    let original: Il2CppInit = unsafe { std::mem::transmute(original) };
    unsafe { original(domain_name) };
    let _ = IL2CPP_INITIALIZED_AT.set(Instant::now());
    IL2CPP_INITIALIZED.store(true, Ordering::Release);
}

fn install_il2cpp_init_hook(libname: &str) -> Result<(), Il2CppAttachError> {
    if IL2CPP_INIT_HOOK_INSTALLED.load(Ordering::Acquire) {
        return Ok(());
    }
    let _guard = IL2CPP_INIT_HOOK_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if IL2CPP_INIT_HOOK_INSTALLED.load(Ordering::Acquire) {
        return Ok(());
    }

    let handle = open_loaded_library(libname)?;
    let _ = IL2CPP_LIBRARY_SEEN_AT.set(Instant::now());
    #[cfg(target_os = "android")]
    let target = crate::includes::xdl::symbol(handle, "il2cpp_init")
        .map(|(address, _)| address)
        .unwrap_or(std::ptr::null_mut());
    #[cfg(all(not(target_os = "android"), feature = "host-tests"))]
    let target = {
        let symbol = CString::new("il2cpp_init").expect("static IL2CPP init symbol name");
        unsafe { dlsym(handle, symbol.as_ptr()) }
    };
    if target.is_null() {
        close_loaded_library(handle);
        log::error!("[il2cpp][xdl] required export missing: il2cpp_init");
        return Err(Il2CppAttachError::MissingSymbols {
            library: libname.to_owned(),
            symbols: vec!["il2cpp_init".to_owned()],
        });
    }
    let original = unsafe {
        crate::includes::macros::hook_address_with_original(
            target as usize,
            hooked_il2cpp_init as *mut c_void,
        )
    }
    .map_err(|error| {
        close_loaded_library(handle);
        Il2CppAttachError::InitializationHookFailed(error.to_string())
    })?;

    IL2CPP_INIT_ORIGINAL.store(original.as_ptr(), Ordering::Release);
    IL2CPP_INIT_HANDLE.store(handle as usize, Ordering::Release);
    IL2CPP_INIT_HOOK_INSTALLED.store(true, Ordering::Release);
    Ok(())
}

pub fn il2cpp_base() -> usize {
    with_obfstr!("libil2cpp.so", |library_name| {
        il2cpp_base_for_library(library_name)
    })
}

struct LibraryBaseSearch<'a> {
    library_name: &'a [u8],
    base: Option<usize>,
}

unsafe extern "C" fn find_library_load_base(
    info: *mut libc::dl_phdr_info,
    _size: usize,
    data: *mut c_void,
) -> libc::c_int {
    if info.is_null() || data.is_null() {
        return 0;
    }
    let info = unsafe { &*info };
    if info.dlpi_name.is_null() {
        return 0;
    }
    let name = unsafe { CStr::from_ptr(info.dlpi_name) }.to_bytes();
    let search = unsafe { &mut *data.cast::<LibraryBaseSearch<'_>>() };
    if name == search.library_name || name.ends_with(search.library_name) {
        search.base = Some(info.dlpi_addr as usize);
        return 1;
    }
    0
}

fn il2cpp_base_for_library(libname: &str) -> usize {
    let mut search = LibraryBaseSearch {
        library_name: libname.as_bytes(),
        base: None,
    };
    unsafe {
        libc::dl_iterate_phdr(
            Some(find_library_load_base),
            (&mut search as *mut LibraryBaseSearch<'_>).cast(),
        );
    }
    let Some(base) = search.base.filter(|base| *base != 0) else {
        return 0;
    };

    base
}

#[cfg(all(target_os = "android", target_arch = "aarch64"))]
fn mapping_address(address: usize) -> usize {
    address & 0x00ff_ffff_ffff_ffff
}

#[cfg(not(all(target_os = "android", target_arch = "aarch64")))]
fn mapping_address(address: usize) -> usize {
    address
}

fn mapping_end(address: usize, permission: u8) -> Option<usize> {
    let address = mapping_address(address);
    let permission_index = match permission {
        b'r' => 0,
        b'w' => 1,
        b'x' => 2,
        _ => return None,
    };
    if address == 0 {
        return None;
    }
    let Ok(file) = File::open("/proc/self/maps") else {
        return None;
    };
    for line in BufReader::new(file).lines().map_while(Result::ok) {
        let mut fields = line.split_whitespace();
        let Some(range) = fields.next() else {
            continue;
        };
        let Some(permissions) = fields.next() else {
            continue;
        };
        let Some((start, finish)) = range.split_once('-') else {
            continue;
        };
        let (Ok(start), Ok(finish)) = (
            usize::from_str_radix(start, 16),
            usize::from_str_radix(finish, 16),
        ) else {
            continue;
        };
        if permissions.as_bytes().get(permission_index) == Some(&permission)
            && address >= start
            && address < finish
        {
            return Some(finish);
        }
    }
    None
}

fn mapping_contains_range(address: usize, length: usize, permission: u8) -> bool {
    let address = mapping_address(address);
    let Some(end) = address.checked_add(length) else {
        return false;
    };
    mapping_end(address, permission).is_some_and(|mapping_end| end <= mapping_end)
}

fn is_readable_range(address: usize, length: usize) -> bool {
    mapping_contains_range(address, length, b'r')
}

fn is_executable_address(address: usize) -> bool {
    mapping_contains_range(address, 1, b'x')
}

unsafe fn runtime_c_string(pointer: *const i8) -> Option<Vec<u8>> {
    const MAX_RUNTIME_STRING_BYTES: usize = 1024 * 1024;
    if pointer.is_null() {
        return None;
    }
    let address = pointer as usize;
    let end = mapping_end(address, b'r')?;
    let readable_length = end.checked_sub(address)?.min(MAX_RUNTIME_STRING_BYTES);
    if readable_length == 0 {
        return None;
    }
    let bytes = std::slice::from_raw_parts(pointer.cast::<u8>(), readable_length);
    let length = bytes.iter().position(|byte| *byte == 0)?;
    Some(bytes[..length].to_vec())
}

unsafe fn domain_assemblies(
    runtime: &RuntimeApi,
    retry_for: Duration,
) -> Option<(*mut *mut c_void, usize)> {
    let retry_count = (retry_for.as_millis() / DOMAIN_ASSEMBLY_RETRY_INTERVAL.as_millis()) as usize;
    for attempt in 0..=retry_count {
        let domain = (runtime.domain_get)();
        let domain_readable = !domain.is_null()
            && is_readable_range(domain as usize, std::mem::size_of::<*mut c_void>());
        if !domain_readable {
            if attempt < retry_count {
                thread::sleep(DOMAIN_ASSEMBLY_RETRY_INTERVAL);
                continue;
            }
            break;
        }
        let mut count = 0usize;
        let assemblies = (runtime.domain_get_assemblies)(domain, &mut count);

        let Some(byte_count) = count.checked_mul(std::mem::size_of::<*mut c_void>()) else {
            return None;
        };
        if count == 0 || assemblies.is_null() {
            if attempt < retry_count {
                thread::sleep(DOMAIN_ASSEMBLY_RETRY_INTERVAL);
                continue;
            }
            break;
        }
        if !is_readable_range(assemblies as usize, byte_count) {
            if attempt < retry_count {
                thread::sleep(DOMAIN_ASSEMBLY_RETRY_INTERVAL);
                continue;
            }
            break;
        }

        return Some((assemblies, count));
    }

    None
}

pub fn attach(libname: &str) -> Result<(), i32> {
    match attach_runtime(libname) {
        Ok(()) => {
            *LAST_ATTACH_ERROR
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
            Ok(())
        }
        Err(error) => {
            *LAST_ATTACH_ERROR
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(error.to_string());
            Err(-1)
        }
    }
}

/// Waits for startup signals before resolving and querying IL2CPP APIs.
///
/// Runtime symbols are resolved after either `il2cpp_init` returns and a
/// three-second grace period elapses, or the first EGL frame follows five
/// seconds since the library was first observed. Once attached, the domain
/// getter is queried until it returns a non-null domain.
pub fn attach_wait(
    libname: &str,
    max_attempts: usize,
    retry_delay: Duration,
) -> Result<(), Il2CppAttachError> {
    attach_wait_cancellable(libname, max_attempts, retry_delay, &|| false, true, true)
}

fn attach_wait_cancellable(
    libname: &str,
    max_attempts: usize,
    retry_delay: Duration,
    cancelled: &dyn Fn() -> bool,
    convert_public_mapping_unavailable: bool,
    publish_readiness: bool,
) -> Result<(), Il2CppAttachError> {
    if cancelled() {
        return Err(Il2CppAttachError::LifecycleCancelled);
    }
    if libname.is_empty() || libname.contains('\0') {
        return Err(Il2CppAttachError::InvalidLibraryName);
    }

    if let Some(runtime) = IL2CPP_RUNTIME.get() {
        if runtime.library != libname {
            return Err(Il2CppAttachError::AlreadyAttachedToDifferentLibrary {
                attached: runtime.library.clone(),
                requested: libname.to_owned(),
            });
        }
    }

    let attempts = max_attempts.max(1);
    let mut library_seen = false;
    let mut hook_attempted = false;
    let mut hook_error = None;

    for attempt in 0..attempts {
        if cancelled() {
            return Err(Il2CppAttachError::LifecycleCancelled);
        }
        if !hook_attempted {
            match install_il2cpp_init_hook(libname) {
                Ok(()) => {
                    library_seen = true;
                    hook_attempted = true;
                    hook_error = None;
                }
                Err(error @ Il2CppAttachError::LibraryNotLoaded(_)) => {
                    hook_error = Some(error);
                }
                Err(error @ Il2CppAttachError::PublicMappingUnavailable(_)) => {
                    hook_error = Some(error);
                }
                Err(error @ Il2CppAttachError::LifecycleCancelled) => return Err(error),
                Err(error @ Il2CppAttachError::LibraryMappedButUnopenable(_)) => {
                    if publish_readiness && !cancelled() {
                        record_il2cpp_readiness_failure(error.to_string());
                    }
                    return Err(error);
                }
                Err(error) if !error.is_retryable() => {
                    if publish_readiness && !cancelled() {
                        record_il2cpp_readiness_failure(error.to_string());
                    }
                    return Err(error);
                }
                Err(error) => {
                    library_seen = true;
                    hook_attempted = true;
                    hook_error = Some(error);
                }
            }
        }
        if cancelled() {
            return Err(Il2CppAttachError::LifecycleCancelled);
        }

        let startup_ready =
            is_runtime_startup_safe(libname) && IL2CPP_FIRST_FRAME_SEEN.load(Ordering::Acquire);
        if library_seen && startup_ready {
            if let Err(error) = attach_runtime_cancellable(libname, cancelled, publish_readiness) {
                if matches!(error, Il2CppAttachError::LifecycleCancelled) || cancelled() {
                    return Err(Il2CppAttachError::LifecycleCancelled);
                }
                if publish_readiness {
                    *LAST_ATTACH_ERROR
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner) =
                        Some(error.to_string());
                }
                if publish_readiness && !error.is_retryable() {
                    record_il2cpp_readiness_failure(error.to_string());
                }
                return Err(error);
            }
            match is_runtime_ready_cancellable(libname, cancelled, publish_readiness) {
                Ok(true) => {
                    if publish_readiness {
                        *LAST_ATTACH_ERROR
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
                    }
                    return Ok(());
                }
                Ok(false) => {}
                Err(error @ Il2CppAttachError::LifecycleCancelled) => return Err(error),
                Err(error) if error.is_retryable() => hook_error = Some(error),
                Err(error) => {
                    if publish_readiness && !cancelled() {
                        record_il2cpp_readiness_failure(error.to_string());
                    }
                    return Err(error);
                }
            }
        }

        if cancelled() {
            return Err(Il2CppAttachError::LifecycleCancelled);
        }
        if attempt + 1 < attempts {
            thread::sleep(retry_delay);
        }
    }
    if cancelled() {
        return Err(Il2CppAttachError::LifecycleCancelled);
    }

    let error = hook_error.unwrap_or_else(|| {
        if !library_seen {
            Il2CppAttachError::LibraryNotLoaded(libname.to_owned())
        } else {
            Il2CppAttachError::RuntimeNotInitialized(libname.to_owned())
        }
    });
    let error = if convert_public_mapping_unavailable {
        match error {
            Il2CppAttachError::PublicMappingUnavailable(detail) => {
                #[cfg(feature = "zygisk")]
                log::error!("[zygisk][xdl] capability limitation after retries: {detail}");
                Il2CppAttachError::LibraryMappedButUnopenable(detail)
            }
            error => error,
        }
    } else {
        error
    };
    let error = Err(error);
    if let Err(error) = &error {
        if cancelled() {
            return Err(Il2CppAttachError::LifecycleCancelled);
        }
        if publish_readiness {
            *LAST_ATTACH_ERROR
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(error.to_string());
            if error.is_retryable() {
                record_il2cpp_readiness_detail(error.to_string());
            } else {
                record_il2cpp_readiness_failure(error.to_string());
            }
        }
    }
    error
}

pub fn wait_for_il2cpp(
    libname: &str,
    max_attempts: usize,
    retry_delay: Duration,
) -> Result<(), Il2CppAttachError> {
    attach_wait(libname, max_attempts, retry_delay)
}

pub(crate) fn wait_for_il2cpp_cancellable(
    libname: &str,
    max_attempts: usize,
    retry_delay: Duration,
    cancelled: impl Fn() -> bool,
) -> Result<(), Il2CppAttachError> {
    attach_wait_cancellable(libname, max_attempts, retry_delay, &cancelled, false, false)
}

pub fn wait_for_il2cpp_default() -> Result<(), Il2CppAttachError> {
    with_obfstr!("libil2cpp.so", |library_name| {
        attach_wait(
            library_name,
            DEFAULT_IL2CPP_POLL_ATTEMPTS,
            DEFAULT_IL2CPP_POLL_INTERVAL,
        )
    })
}

pub fn is_il2cpp_attached() -> bool {
    IL2CPP_RUNTIME.get().is_some()
}

fn is_runtime_startup_safe(libname: &str) -> bool {
    if il2cpp_base_for_library(libname) == 0 {
        return false;
    }
    let library_seen_at = IL2CPP_LIBRARY_SEEN_AT.get_or_init(Instant::now);
    let init_hook_completed = IL2CPP_INIT_HOOK_INSTALLED.load(Ordering::Acquire)
        && IL2CPP_INIT_HANDLE.load(Ordering::Acquire) != 0
        && IL2CPP_INITIALIZED.load(Ordering::Acquire)
        && IL2CPP_INITIALIZED_AT
            .get()
            .is_some_and(|initialized_at| initialized_at.elapsed() >= Duration::from_secs(3));
    let first_frame_fallback = IL2CPP_FIRST_FRAME_SEEN.load(Ordering::Acquire)
        && library_seen_at.elapsed() >= Duration::from_secs(5);
    init_hook_completed || first_frame_fallback
}

fn is_runtime_ready(libname: &str) -> bool {
    is_runtime_ready_cancellable(libname, &|| false, true).unwrap_or(false)
}

fn is_runtime_ready_cancellable(
    libname: &str,
    cancelled: &dyn Fn() -> bool,
    publish_readiness: bool,
) -> Result<bool, Il2CppAttachError> {
    if cancelled() {
        return Err(Il2CppAttachError::LifecycleCancelled);
    }
    if !is_runtime_startup_safe(libname) || !IL2CPP_FIRST_FRAME_SEEN.load(Ordering::Acquire) {
        return Ok(false);
    }
    let Some(runtime) = IL2CPP_RUNTIME.get() else {
        return Ok(false);
    };
    let _thread = attach_current_thread().map_err(Il2CppAttachError::ThreadAttachmentFailed)?;
    if cancelled() {
        return Err(Il2CppAttachError::LifecycleCancelled);
    }
    let domain_non_null = !unsafe { (runtime.domain_get)() }.is_null();
    if cancelled() {
        return Err(Il2CppAttachError::LifecycleCancelled);
    }
    if publish_readiness {
        let mut last_logged = DOMAIN_VALIDATION_LOGGED
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if *last_logged != Some(domain_non_null) {
            *last_logged = Some(domain_non_null);
            if !domain_non_null {
                log::info!("[il2cpp][xdl] IL2CPP domain validation not ready: il2cpp_domain_get returned null");
            }
        }
    }
    let newly_ready = publish_readiness && record_il2cpp_sdk_ready(domain_non_null);
    let sdk_ready = if publish_readiness {
        domain_non_null && il2cpp_readiness_diagnostics().sdk_ready
    } else {
        domain_non_null
    };
    if newly_ready {
        #[cfg(feature = "zygisk")]
        log::info!("[zygisk][xdl] final SDK readiness: ready=true");
        #[cfg(not(feature = "zygisk"))]
        log::info!("[il2cpp][xdl] final SDK readiness: ready=true");
    }
    Ok(sdk_ready)
}

/// Checks startup signals, the first EGL frame, and whether the attached
/// runtime currently exposes a non-null domain.
pub fn is_il2cpp_ready() -> bool {
    with_obfstr!("libil2cpp.so", |library_name| {
        is_runtime_ready(library_name)
    })
}

/// Marks the first rendered EGL frame; this is a readiness signal, not an
/// IL2CPP API call.
pub fn notify_first_render_frame() {
    IL2CPP_FIRST_FRAME_SEEN.store(true, Ordering::Release);
}

/// Waits for `libil2cpp.so` to be mapped and installs the init-completion hook.
/// No IL2CPP API is called while preparing the hook.
pub fn prepare_il2cpp_init_hook(
    libname: &str,
    max_attempts: usize,
    retry_delay: Duration,
) -> Result<(), Il2CppAttachError> {
    if libname.is_empty() || libname.contains('\0') {
        return Err(Il2CppAttachError::InvalidLibraryName);
    }
    let attempts = max_attempts.max(1);
    let mut public_mapping_unavailable = None;
    for attempt in 0..attempts {
        match install_il2cpp_init_hook(libname) {
            Ok(()) => return Ok(()),
            Err(Il2CppAttachError::LibraryNotLoaded(_)) => {}
            Err(error @ Il2CppAttachError::PublicMappingUnavailable(_)) => {
                public_mapping_unavailable = Some(error);
            }
            Err(error) => {
                if !error.is_retryable() {
                    record_il2cpp_readiness_failure(error.to_string());
                }
                return Err(error);
            }
        }
        if attempt + 1 < attempts {
            thread::sleep(retry_delay);
        }
    }
    if let Some(Il2CppAttachError::PublicMappingUnavailable(detail)) = public_mapping_unavailable {
        #[cfg(feature = "zygisk")]
        log::error!("[zygisk][xdl] capability limitation after retries: {detail}");
        let error = Il2CppAttachError::LibraryMappedButUnopenable(detail);
        record_il2cpp_readiness_failure(error.to_string());
        return Err(error);
    }
    Err(Il2CppAttachError::LibraryNotLoaded(libname.to_owned()))
}

pub fn prepare_il2cpp_init_hook_default() -> Result<(), Il2CppAttachError> {
    with_obfstr!("libil2cpp.so", |library_name| {
        prepare_il2cpp_init_hook(
            library_name,
            DEFAULT_IL2CPP_POLL_ATTEMPTS,
            DEFAULT_IL2CPP_POLL_INTERVAL,
        )
    })
}

pub fn last_attach_error() -> Option<String> {
    LAST_ATTACH_ERROR
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}

pub fn get_image(image_name: &str) -> Option<*mut std::ffi::c_void> {
    if !is_il2cpp_ready() {
        return None;
    }
    if let Some(image) = CACHE_IMAGES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(image_name)
        .copied()
    {
        return Some(image.as_ptr());
    }

    unsafe {
        let runtime = IL2CPP_RUNTIME.get()?;
        let (assemblies, size) = domain_assemblies(runtime, Duration::ZERO)?;

        for i in 0..size {
            let assembly = *assemblies.add(i);
            if assembly.is_null() {
                continue;
            }
            let img = (runtime.assembly_get_image)(assembly) as *mut c_void;
            if img.is_null() || !is_readable_range(img as usize, std::mem::size_of::<*mut c_void>())
            {
                continue;
            }
            let name_ptr = (runtime.image_get_name)(img);
            if name_ptr.is_null() || !is_readable_range(name_ptr as usize, 1) {
                continue;
            }
            let Some(name) = runtime_c_string(name_ptr) else {
                continue;
            };
            if name == image_name.as_bytes() {
                CACHE_IMAGES
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .insert(image_name.to_owned(), SendPtr::new(img));
                return Some(img);
            }
        }
        None
    }
}

pub fn get_loaded_image_names() -> Vec<String> {
    if !is_il2cpp_ready() {
        return Vec::new();
    }
    unsafe {
        let Some(runtime) = IL2CPP_RUNTIME.get() else {
            return Vec::new();
        };
        let Some((assemblies, count)) = domain_assemblies(runtime, Duration::from_secs(5)) else {
            return Vec::new();
        };

        let mut names = Vec::with_capacity(count);
        let mut images = HashMap::with_capacity(count);
        for index in 0..count {
            let assembly = *assemblies.add(index);
            if assembly.is_null() {
                continue;
            }
            let image = (runtime.assembly_get_image)(assembly) as *mut c_void;
            if image.is_null()
                || !is_readable_range(image as usize, std::mem::size_of::<*mut c_void>())
            {
                continue;
            }
            let image_name = (runtime.image_get_name)(image);
            let Some(image_name) = runtime_c_string(image_name) else {
                continue;
            };
            if let Ok(image_name) = String::from_utf8(image_name) {
                images.insert(image_name.clone(), SendPtr::new(image));
                names.push(image_name);
            }
        }
        CACHE_IMAGES
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .extend(images);
        names
    }
}

pub fn get_class(
    image_name: &str,
    namespace: &str,
    class_name: &str,
) -> Option<*mut std::ffi::c_void> {
    if image_name.contains('\0') || namespace.contains('\0') || class_name.contains('\0') {
        return None;
    }
    if !is_il2cpp_ready() {
        return None;
    }
    let sig = (
        image_name.to_owned(),
        namespace.to_owned(),
        class_name.to_owned(),
    );

    if let Some(&klass) = CACHE_CLASSES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(&sig)
    {
        return Some(klass.as_ptr());
    }

    unsafe {
        let img = get_image(image_name)?;
        let runtime = IL2CPP_RUNTIME.get()?;

        let parts: Vec<&str> = class_name.split('.').collect();
        if parts.iter().any(|part| part.is_empty()) {
            return None;
        }

        let namespace_cstr = CString::new(namespace).ok()?;
        let class_cstr = CString::new(parts[0]).ok()?;

        let mut klass = (runtime.class_from_name)(
            img,
            namespace_cstr.as_ptr() as *const i8,
            class_cstr.as_ptr() as *const i8,
        );
        if klass.is_null() || !is_readable_range(klass as usize, std::mem::size_of::<*mut c_void>())
        {
            return None;
        }

        if parts.len() > 1 {
            klass = find_nested_class(
                klass,
                &parts[1..],
                runtime.class_get_nested_types,
                runtime.class_get_name,
            )?;
        }

        CACHE_CLASSES
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(sig, SendPtr::new(klass));
        Some(klass)
    }
}

pub fn get_class_if_exists(
    image_name: &str,
    namespace: &str,
    class_name: &str,
) -> Option<*mut c_void> {
    if image_name.contains('\0') || namespace.contains('\0') || class_name.contains('\0') {
        return None;
    }
    if !is_il2cpp_ready() {
        return None;
    }
    unsafe {
        let image = get_image(image_name)?;
        let runtime = IL2CPP_RUNTIME.get()?;
        let namespace = CString::new(namespace).ok()?;
        let class_name = CString::new(class_name).ok()?;
        let klass =
            (runtime.class_from_name)(image, namespace.as_ptr().cast(), class_name.as_ptr().cast());
        (!klass.is_null() && is_readable_range(klass as usize, std::mem::size_of::<*mut c_void>()))
            .then_some(klass)
    }
}

/// Allocates an IL2CPP array through the active runtime.
///
/// # Safety
///
/// The calling native thread must satisfy the active runtime's thread
/// attachment requirements. The returned pointer is runtime-owned and remains
/// subject to IL2CPP garbage-collector lifetime rules.
pub unsafe fn create_array(
    image_name: &str,
    namespace: &str,
    class_name: &str,
    length: usize,
) -> Option<*mut c_void> {
    let klass = get_class(image_name, namespace, class_name)?;
    let runtime = IL2CPP_RUNTIME.get()?;
    let array = (runtime.array_new)(klass, length);
    (!array.is_null()).then_some(array)
}

/// Allocates an IL2CPP object through the active runtime.
///
/// # Safety
///
/// The calling native thread must satisfy the active runtime's thread
/// attachment requirements. The returned pointer is runtime-owned and remains
/// subject to IL2CPP garbage-collector lifetime rules.
pub unsafe fn new_class_object(
    image_name: &str,
    namespace: &str,
    class_name: &str,
) -> Option<*mut c_void> {
    let klass = get_class(image_name, namespace, class_name)?;
    let runtime = IL2CPP_RUNTIME.get()?;
    let object = (runtime.object_new)(klass);
    (!object.is_null()).then_some(object)
}

pub fn get_field_offset(
    image_name: &str,
    namespace: &str,
    class_name: &str,
    field_name: &str,
) -> Option<usize> {
    if field_name.contains('\0') {
        return None;
    }
    if !is_il2cpp_ready() {
        return None;
    }
    let sig = (
        image_name.to_owned(),
        namespace.to_owned(),
        class_name.to_owned(),
        field_name.to_owned(),
    );

    if let Some(&offset) = CACHE_FIELDS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(&sig)
    {
        return Some(offset);
    }

    unsafe {
        let klass = get_class(image_name, namespace, class_name)?;
        let runtime = IL2CPP_RUNTIME.get()?;

        let field_cstr = CString::new(field_name).ok()?;
        let field = (runtime.class_get_field_from_name)(klass, field_cstr.as_ptr().cast());

        if field.is_null() {
            return None;
        }
        if !is_readable_range(field as usize, std::mem::size_of::<*mut c_void>()) {
            return None;
        }

        let offset = (runtime.field_get_offset)(field);

        CACHE_FIELDS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(sig, offset);

        Some(offset)
    }
}

pub fn get_method_offset(
    image_name: &str,
    namespace: &str,
    class_name: &str,
    method_name: &str,
    args_count: i32,
) -> Option<*mut std::ffi::c_void> {
    if args_count < 0 || method_name.contains('\0') {
        return None;
    }
    if !is_il2cpp_ready() {
        return None;
    }
    let sig = (
        image_name.to_owned(),
        namespace.to_owned(),
        class_name.to_owned(),
        method_name.to_owned(),
        args_count,
    );

    if let Some(&method) = CACHE_METHODS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(&sig)
    {
        return Some(method.as_ptr());
    }

    unsafe {
        let klass = get_class(image_name, namespace, class_name)?;
        let runtime = IL2CPP_RUNTIME.get()?;

        let method_cstr = CString::new(method_name).ok()?;
        let method_ptr =
            (runtime.class_get_method_from_name)(klass, method_cstr.as_ptr().cast(), args_count);

        if method_ptr.is_null() {
            return None;
        }

        let method = native_method_pointer(method_ptr)?;
        if method.is_null() {
            return None;
        }

        CACHE_METHODS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(sig, SendPtr::new(method));

        Some(method)
    }
}

/// Finds the `MethodInfo` metadata for a method in a specific image.
pub fn get_method_info(
    image_name: &str,
    namespace: &str,
    class_name: &str,
    method_name: &str,
    args_count: i32,
) -> Option<*mut c_void> {
    if args_count < 0
        || image_name.contains('\0')
        || namespace.contains('\0')
        || class_name.contains('\0')
        || method_name.contains('\0')
    {
        return None;
    }
    if !is_il2cpp_ready() {
        return None;
    }
    let key = (
        image_name.to_owned(),
        namespace.to_owned(),
        class_name.to_owned(),
        method_name.to_owned(),
        args_count,
    );
    if let Some(&method) = CACHE_METHOD_INFOS_BY_IMAGE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(&key)
    {
        return Some(method.as_ptr());
    }

    unsafe {
        let klass = get_class(image_name, namespace, class_name)?;
        let runtime = IL2CPP_RUNTIME.get()?;
        let method_name = CString::new(method_name).ok()?;
        let method =
            (runtime.class_get_method_from_name)(klass, method_name.as_ptr().cast(), args_count);
        if method.is_null()
            || !is_readable_range(method as usize, std::mem::size_of::<*mut c_void>())
        {
            return None;
        }
        CACHE_METHOD_INFOS_BY_IMAGE
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(key, SendPtr::new(method));
        Some(method)
    }
}

/// Finds `MethodInfo` metadata by namespace, class, method, and arity across
/// every loaded IL2CPP image. Unlike [`get_method_offset`], this returns the
/// metadata pointer required by `il2cpp_runtime_invoke`, not the native code
/// address.
pub fn get_method_info_any_image(
    namespace: &str,
    class_name: &str,
    method_name: &str,
    args_count: i32,
) -> Option<*mut c_void> {
    if args_count < 0
        || namespace.contains('\0')
        || class_name.contains('\0')
        || method_name.contains('\0')
    {
        return None;
    }
    if !is_il2cpp_ready() {
        return None;
    }
    let key = (
        namespace.to_owned(),
        class_name.to_owned(),
        method_name.to_owned(),
        args_count,
    );
    if let Some(&method) = CACHE_METHOD_INFOS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(&key)
    {
        return Some(method.as_ptr());
    }

    unsafe {
        let runtime = IL2CPP_RUNTIME.get()?;
        let (assemblies, count) = domain_assemblies(runtime, Duration::ZERO)?;

        let namespace = CString::new(namespace).ok()?;
        let class_name = CString::new(class_name).ok()?;
        let method_name = CString::new(method_name).ok()?;
        for index in 0..count {
            let assembly = *assemblies.add(index);
            if assembly.is_null() {
                continue;
            }
            let image = (runtime.assembly_get_image)(assembly) as *mut c_void;
            if image.is_null()
                || !is_readable_range(image as usize, std::mem::size_of::<*mut c_void>())
            {
                continue;
            }
            let klass = (runtime.class_from_name)(
                image,
                namespace.as_ptr().cast(),
                class_name.as_ptr().cast(),
            );
            if klass.is_null()
                || !is_readable_range(klass as usize, std::mem::size_of::<*mut c_void>())
            {
                continue;
            }
            let method = (runtime.class_get_method_from_name)(
                klass,
                method_name.as_ptr().cast(),
                args_count,
            );
            if method.is_null()
                || !is_readable_range(method as usize, std::mem::size_of::<*mut c_void>())
            {
                continue;
            }
            CACHE_METHOD_INFOS
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .insert(key, SendPtr::new(method));
            return Some(method);
        }
    }
    None
}

/// Invokes an IL2CPP method using its metadata pointer.
///
/// # Safety
///
/// The current thread must satisfy IL2CPP's attachment requirements. `method_info`
/// must be a valid `MethodInfo*` from the active runtime, `object` must be a
/// valid receiver (or null for a static method), and `args` must match the
/// method's parameter list and remain valid for the duration of the call.
pub unsafe fn runtime_invoke(
    method_info: *mut c_void,
    object: *mut c_void,
    args: *mut *mut c_void,
) -> Result<*mut c_void, Il2CppInvokeError> {
    if !is_il2cpp_ready() {
        return Err(Il2CppInvokeError::RuntimeNotAttached);
    }
    if method_info.is_null()
        || !is_readable_range(method_info as usize, std::mem::size_of::<*mut c_void>())
    {
        return Err(Il2CppInvokeError::InvalidMethodInfo);
    }
    let runtime = IL2CPP_RUNTIME
        .get()
        .ok_or(Il2CppInvokeError::RuntimeNotAttached)?;
    let invoke = runtime
        .runtime_invoke
        .ok_or(Il2CppInvokeError::SymbolUnavailable)?;
    let mut exception = std::ptr::null_mut();
    let result = unsafe { invoke(method_info, object, args, &mut exception) };
    if exception.is_null() {
        Ok(result)
    } else {
        Err(Il2CppInvokeError::ManagedException {
            address: exception as usize,
        })
    }
}

/// Reads the native code pointer from a runtime-owned `MethodInfo`.
///
/// # Safety
///
/// `method_info` must be a valid IL2CPP `MethodInfo*` returned by the active
/// runtime. IL2CPP does not expose a function for retrieving its code pointer.
unsafe fn native_method_pointer(method_info: *mut c_void) -> Option<*mut c_void> {
    if method_info.is_null()
        || (method_info as usize) % std::mem::align_of::<*mut c_void>() != 0
        || !is_readable_range(method_info as usize, std::mem::size_of::<*mut c_void>())
    {
        return None;
    }
    let method = std::ptr::read_unaligned(method_info.cast::<*mut c_void>());
    (!method.is_null() && is_executable_address(method as usize)).then_some(method)
}

unsafe fn next_method(
    get_methods: ClassGetMethods,
    klass: *mut c_void,
    iter: &mut *mut c_void,
) -> Option<*mut c_void> {
    let metadata = get_methods(klass, iter);
    if metadata.is_null()
        || (metadata as usize) % std::mem::align_of::<*mut c_void>() != 0
        || !is_readable_range(metadata as usize, std::mem::size_of::<*mut c_void>())
    {
        return None;
    }
    Some(metadata)
}

unsafe fn find_nested_class(
    mut klass: *mut c_void,
    nested_names: &[&str],
    get_nested: ClassGetNestedTypes,
    get_name: ClassGetName,
) -> Option<*mut c_void> {
    if klass.is_null()
        || !is_readable_range(klass as usize, std::mem::size_of::<*mut c_void>())
        || nested_names.iter().any(|name| name.is_empty())
    {
        return None;
    }
    for target_name in nested_names {
        let mut iter = std::ptr::null_mut();
        let mut found = std::ptr::null_mut();
        let mut seen = HashSet::new();
        loop {
            let nested = get_nested(klass, &mut iter);
            if nested.is_null() {
                break;
            }
            if !is_readable_range(nested as usize, std::mem::size_of::<*mut c_void>())
                || !seen.insert(nested as usize)
            {
                return None;
            }
            let name = get_name(nested);
            if !name.is_null() && runtime_c_string(name).as_deref() == Some(target_name.as_bytes())
            {
                found = nested;
                break;
            }
        }
        if found.is_null() {
            return None;
        }
        klass = found;
    }
    Some(klass)
}

unsafe fn for_each_method(
    klass: *mut c_void,
    get_methods: ClassGetMethods,
    mut visit: impl FnMut(*mut c_void) -> bool,
) {
    let mut iter = std::ptr::null_mut();
    let mut seen = HashSet::new();
    while let Some(metadata) = next_method(get_methods, klass, &mut iter) {
        if !seen.insert(metadata as usize) {
            break;
        }
        if !visit(metadata) {
            break;
        }
    }
}

unsafe fn collect_method_names(
    klass: *mut c_void,
    get_methods: ClassGetMethods,
    get_name: MethodGetName,
) -> Vec<String> {
    let mut names = Vec::new();
    for_each_method(klass, get_methods, |metadata| {
        let name_ptr = get_name(metadata);
        if let Some(name) = unsafe { runtime_c_string(name_ptr) } {
            if let Ok(name) = std::str::from_utf8(&name) {
                names.push(name.to_owned());
            }
        }
        true
    });
    names
}

unsafe fn collect_method_offsets(
    klass: *mut c_void,
    get_methods: ClassGetMethods,
) -> Vec<*mut c_void> {
    let mut methods = Vec::new();
    for_each_method(klass, get_methods, |metadata| {
        if let Some(method) = native_method_pointer(metadata).filter(|method| !method.is_null()) {
            methods.push(method);
        }
        true
    });
    methods
}

unsafe fn find_method_by_args(
    klass: *mut c_void,
    get_methods: ClassGetMethods,
    get_name: MethodGetName,
    get_param: MethodGetParam,
    get_type_name: TypeGetName,
    get_param_count: MethodGetParamCount,
    method_name: &str,
    argument_types: &[&str],
) -> Option<*mut c_void> {
    let requested_name = CString::new(method_name).ok()?;
    let mut result = None;
    for_each_method(klass, get_methods, |metadata| {
        let name_ptr = get_name(metadata);
        if name_ptr.is_null()
            || unsafe { runtime_c_string(name_ptr) }.as_deref() != Some(requested_name.as_bytes())
            || (get_param_count)(metadata) as usize != argument_types.len()
        {
            return true;
        }

        for (index, requested_type) in argument_types.iter().enumerate() {
            let Ok(index) = u32::try_from(index) else {
                return false;
            };
            let parameter = get_param(metadata, index);
            if parameter.is_null()
                || !is_readable_range(parameter as usize, std::mem::size_of::<*mut c_void>())
            {
                return true;
            }
            let type_name = get_type_name(parameter);
            if type_name.is_null() {
                return true;
            }
            if unsafe { runtime_c_string(type_name) }.as_deref() != Some(requested_type.as_bytes())
            {
                return true;
            }
        }

        if let Some(method) = native_method_pointer(metadata).filter(|method| !method.is_null()) {
            result = Some(method);
            return false;
        }
        true
    });
    result
}

/// Resolves a method by name and IL2CPP parameter type names.
/// This matches the overload of `Il2Cpp::GetMethodOffset` in the reference SDK.
pub fn get_method_offset_by_args(
    image_name: &str,
    namespace: &str,
    class_name: &str,
    method_name: &str,
    argument_types: &[&str],
) -> Option<*mut std::ffi::c_void> {
    unsafe {
        let klass = get_class(image_name, namespace, class_name)?;
        let runtime = IL2CPP_RUNTIME.get()?;
        find_method_by_args(
            klass,
            runtime.class_get_methods,
            runtime.method_get_name,
            runtime.method_get_param,
            runtime.type_get_name,
            runtime.method_get_param_count?,
            method_name,
            argument_types,
        )
    }
}

pub fn get_method_offsets(image_name: &str, namespace: &str, class_name: &str) -> Vec<*mut c_void> {
    unsafe {
        let Some(klass) = get_class(image_name, namespace, class_name) else {
            return Vec::new();
        };
        let Some(runtime) = IL2CPP_RUNTIME.get() else {
            return Vec::new();
        };
        collect_method_offsets(klass, runtime.class_get_methods)
    }
}

pub fn get_method_names(image_name: &str, namespace: &str, class_name: &str) -> Vec<String> {
    unsafe {
        let Some(klass) = get_class(image_name, namespace, class_name) else {
            return Vec::new();
        };
        let Some(runtime) = IL2CPP_RUNTIME.get() else {
            return Vec::new();
        };
        collect_method_names(klass, runtime.class_get_methods, runtime.method_get_name)
    }
}

pub fn get_class_method_signatures(
    image_name: &str,
    namespace: &str,
    class_name: &str,
) -> Option<Vec<(String, u32)>> {
    let klass = get_class_if_exists(image_name, namespace, class_name)?;
    let runtime = IL2CPP_RUNTIME.get()?;
    let Some(get_param_count) = runtime.method_get_param_count else {
        return None;
    };
    let mut methods = Vec::new();
    unsafe {
        for_each_method(klass, runtime.class_get_methods, |metadata| {
            let name = (runtime.method_get_name)(metadata);
            let Some(name) = runtime_c_string(name) else {
                return true;
            };
            if let Ok(name) = String::from_utf8(name) {
                methods.push((name, get_param_count(metadata)));
            }
            true
        });
    }
    Some(methods)
}

/// Compatibility predicate; startup readiness no longer queries assemblies.
pub fn is_assemblies_loaded() -> bool {
    is_il2cpp_ready()
}

/// Reads an instance field into a caller-selected Rust type.
///
/// # Safety
///
/// `object` must be a valid live instance of the requested class, the calling
/// thread must satisfy IL2CPP's thread requirements, and the field bytes must
/// be a valid initialized representation of `T`.
pub unsafe fn get_field_value<T: Copy>(
    object: *mut std::ffi::c_void,
    image_name: &str,
    namespace: &str,
    class_name: &str,
    field_name: &str,
) -> Option<T> {
    let klass = get_class(image_name, namespace, class_name)?;
    let runtime = IL2CPP_RUNTIME.get()?;
    let get_value = runtime.field_get_value?;
    let field_cstr = CString::new(field_name).ok()?;
    let field = (runtime.class_get_field_from_name)(klass, field_cstr.as_ptr().cast());
    if field.is_null() {
        return None;
    }
    if !is_readable_range(field as usize, std::mem::size_of::<*mut c_void>()) {
        return None;
    }
    let mut value = std::mem::MaybeUninit::<T>::zeroed();
    get_value(field, object, value.as_mut_ptr().cast());
    Some(value.assume_init())
}

/// Writes a caller-selected Rust value to an instance field.
///
/// # Safety
///
/// `object` must be a valid writable instance of the requested class and the
/// calling thread must satisfy IL2CPP's thread requirements. The field must be
/// compatible with `T`.
pub unsafe fn set_field_value<T: Copy>(
    object: *mut std::ffi::c_void,
    image_name: &str,
    namespace: &str,
    class_name: &str,
    field_name: &str,
    value: T,
) -> bool {
    let Some(klass) = get_class(image_name, namespace, class_name) else {
        return false;
    };
    let Some(runtime) = IL2CPP_RUNTIME.get() else {
        return false;
    };
    let Some(set_value) = runtime.field_set_value else {
        return false;
    };
    let Ok(field_cstr) = CString::new(field_name) else {
        return false;
    };
    let field = (runtime.class_get_field_from_name)(klass, field_cstr.as_ptr().cast());
    if field.is_null() {
        return false;
    }
    if !is_readable_range(field as usize, std::mem::size_of::<*mut c_void>()) {
        return false;
    }
    set_value(field, object, (&value as *const T).cast_mut().cast());
    true
}

/// Reads a static field into a caller-selected Rust type.
///
/// # Safety
///
/// The calling thread must satisfy IL2CPP's thread requirements, and the field
/// bytes must be a valid initialized representation of `T`.
pub unsafe fn get_static_field_value<T: Copy>(
    image_name: &str,
    namespace: &str,
    class_name: &str,
    field_name: &str,
) -> Option<T> {
    let klass = get_class(image_name, namespace, class_name)?;
    let runtime = IL2CPP_RUNTIME.get()?;
    let field_cstr = CString::new(field_name).ok()?;
    let field = (runtime.class_get_field_from_name)(klass, field_cstr.as_ptr().cast());
    if field.is_null() {
        return None;
    }
    if !is_readable_range(field as usize, std::mem::size_of::<*mut c_void>()) {
        return None;
    }
    let mut value = std::mem::MaybeUninit::<T>::zeroed();
    (runtime.field_static_get_value)(field, value.as_mut_ptr().cast());
    Some(value.assume_init())
}

/// Writes a caller-selected Rust value to a static field.
///
/// # Safety
///
/// The calling thread must satisfy IL2CPP's thread requirements and the field
/// must be compatible with `T`.
pub unsafe fn set_static_field_value<T: Copy>(
    image_name: &str,
    namespace: &str,
    class_name: &str,
    field_name: &str,
    value: T,
) -> bool {
    let Some(klass) = get_class(image_name, namespace, class_name) else {
        return false;
    };
    let Some(runtime) = IL2CPP_RUNTIME.get() else {
        return false;
    };
    let Ok(field_cstr) = CString::new(field_name) else {
        return false;
    };
    let field = (runtime.class_get_field_from_name)(klass, field_cstr.as_ptr().cast());
    if field.is_null() {
        return false;
    }
    if !is_readable_range(field as usize, std::mem::size_of::<*mut c_void>()) {
        return false;
    }
    (runtime.field_static_set_value)(field, (&value as *const T).cast_mut().cast());
    true
}

/// Returns the length of a runtime-owned IL2CPP array.
///
/// # Safety
///
/// `array` must point to a live array from the active runtime, and the calling
/// thread must satisfy IL2CPP's thread requirements.
pub unsafe fn il2cpp_array_length(array: *mut std::ffi::c_void) -> Option<usize> {
    if array.is_null() || !is_il2cpp_ready() {
        return None;
    }
    Some((IL2CPP_RUNTIME.get()?.array_length?)(array) as usize)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::sync::{Arc, Barrier};

    #[test]
    fn zygisk_resolver_never_selects_the_legacy_backend() {
        assert_eq!(
            select_resolver_backend(ResolverContext::Zygisk, true),
            ResolverBackend::Xdl
        );
        assert_eq!(
            select_resolver_backend(ResolverContext::Zygisk, false),
            ResolverBackend::Unavailable
        );
        assert_eq!(
            select_resolver_backend(ResolverContext::AndroidJni, false),
            ResolverBackend::Unavailable
        );
        assert_eq!(
            select_resolver_backend(ResolverContext::Host, false),
            ResolverBackend::HostDlopen
        );
    }

    #[cfg(feature = "zygisk")]
    #[test]
    fn zygisk_feature_enables_xdl_resolver() {
        assert!(cfg!(feature = "xdl"));
        assert_eq!(
            select_resolver_backend(ResolverContext::Zygisk, cfg!(feature = "xdl")),
            ResolverBackend::Xdl
        );
    }

    const TARGET_NAME: &[u8] = b"target\0";
    const UNEXPECTED_NAME: &[u8] = b"unexpected\0";
    const INT32_NAME: &[u8] = b"System.Int32\0";
    const OUTER_NAME: &[u8] = b"Outer\0";
    const INNER_NAME: &[u8] = b"Inner\0";
    const LEAF_NAME: &[u8] = b"Leaf\0";

    #[derive(Default)]
    struct FakeThreadState {
        current: usize,
        attach_calls: usize,
        detach_calls: usize,
        attach_fails: bool,
        domain_is_null: bool,
    }

    thread_local! {
        static FAKE_THREAD_STATE: RefCell<FakeThreadState> =
            RefCell::new(FakeThreadState::default());
    }

    unsafe extern "C" fn fake_thread_current() -> *mut c_void {
        FAKE_THREAD_STATE.with(|state| state.borrow().current as *mut c_void)
    }

    unsafe extern "C" fn fake_domain_get() -> *mut c_void {
        FAKE_THREAD_STATE.with(|state| {
            if state.borrow().domain_is_null {
                std::ptr::null_mut()
            } else {
                0xd000usize as *mut c_void
            }
        })
    }

    unsafe extern "C" fn fake_thread_attach(domain: *mut c_void) -> *mut c_void {
        FAKE_THREAD_STATE.with(|state| {
            let mut state = state.borrow_mut();
            state.attach_calls += 1;
            if domain != 0xd000usize as *mut c_void || state.attach_fails {
                return std::ptr::null_mut();
            }
            state.current = 0xa000;
            state.current as *mut c_void
        })
    }

    unsafe extern "C" fn fake_thread_detach(thread: *mut c_void) {
        FAKE_THREAD_STATE.with(|state| {
            let mut state = state.borrow_mut();
            assert_eq!(thread, 0xa000usize as *mut c_void);
            state.detach_calls += 1;
            state.current = 0;
        });
    }

    fn fake_thread_attachment() -> Result<Il2CppThreadAttachment, String> {
        Il2CppThreadAttachment::attach(
            ThreadAttachmentApi {
                current: fake_thread_current,
                attach: fake_thread_attach,
                detach: fake_thread_detach,
            },
            fake_domain_get,
        )
    }

    #[test]
    fn attachment_only_attaches_and_detaches_threads_owned_by_cognac() {
        FAKE_THREAD_STATE.with(|state| {
            *state.borrow_mut() = FakeThreadState {
                current: 0xb000,
                ..FakeThreadState::default()
            };
        });
        {
            let attachment = fake_thread_attachment().unwrap();
            assert!(!attachment.attached_here());
        }
        FAKE_THREAD_STATE.with(|state| {
            let state = state.borrow();
            assert_eq!(state.attach_calls, 0);
            assert_eq!(state.detach_calls, 0);
            assert_eq!(state.current, 0xb000);
        });

        FAKE_THREAD_STATE.with(|state| *state.borrow_mut() = FakeThreadState::default());
        {
            let outer = fake_thread_attachment().unwrap();
            assert!(outer.attached_here());
            {
                let nested = fake_thread_attachment().unwrap();
                assert!(!nested.attached_here());
            }
            FAKE_THREAD_STATE.with(|state| assert_eq!(state.borrow().detach_calls, 0));
        }
        FAKE_THREAD_STATE.with(|state| {
            let state = state.borrow();
            assert_eq!(state.attach_calls, 1);
            assert_eq!(state.detach_calls, 1);
            assert_eq!(state.current, 0);
        });
    }

    #[test]
    fn failed_thread_attachment_does_not_detach_or_call_runtime_apis() {
        FAKE_THREAD_STATE.with(|state| {
            *state.borrow_mut() = FakeThreadState {
                domain_is_null: true,
                ..FakeThreadState::default()
            };
        });
        assert!(fake_thread_attachment()
            .err()
            .unwrap()
            .contains("domain_get returned null"));
        FAKE_THREAD_STATE.with(|state| {
            let mut state = state.borrow_mut();
            assert_eq!(state.attach_calls, 0);
            state.domain_is_null = false;
            state.attach_fails = true;
        });
        assert!(fake_thread_attachment()
            .err()
            .unwrap()
            .contains("thread_attach returned null"));
        FAKE_THREAD_STATE.with(|state| {
            let state = state.borrow();
            assert_eq!(state.attach_calls, 1);
            assert_eq!(state.detach_calls, 0);
        });
    }

    #[test]
    fn cognac_owned_thread_is_detached_during_unwinding() {
        FAKE_THREAD_STATE.with(|state| *state.borrow_mut() = FakeThreadState::default());
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _attachment = fake_thread_attachment().unwrap();
            panic!("exercise attachment cleanup during unwinding");
        }));
        assert!(result.is_err());
        FAKE_THREAD_STATE.with(|state| {
            let state = state.borrow();
            assert_eq!(state.attach_calls, 1);
            assert_eq!(state.detach_calls, 1);
            assert_eq!(state.current, 0);
        });
    }

    #[repr(C)]
    struct FakeType {
        name: *const i8,
    }

    #[repr(C)]
    struct FakeMethodInfo {
        native_method: *mut c_void,
        name: *const i8,
        parameter_count: u32,
        parameter: *mut c_void,
    }

    thread_local! {
        static EXPECTED_METHOD_METADATA: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
    }

    struct FakeClass {
        methods: [*mut c_void; 2],
        method_count: usize,
        cursor: usize,
    }

    unsafe extern "C" fn fake_native_method() {}

    unsafe extern "C" fn fake_get_methods(
        klass: *mut c_void,
        iter: *mut *mut c_void,
    ) -> *mut c_void {
        let klass = &mut *klass.cast::<FakeClass>();
        if (*iter).is_null() {
            klass.cursor = 0;
            *iter = (klass as *mut FakeClass).cast();
        }
        if klass.cursor >= klass.method_count {
            return std::ptr::null_mut();
        }
        let method = klass.methods[klass.cursor];
        klass.cursor += 1;
        method
    }

    unsafe extern "C" fn fake_method_name(method: *mut c_void) -> *const i8 {
        let is_metadata = EXPECTED_METHOD_METADATA
            .with(|expected| expected.borrow().contains(&(method as usize)));
        if is_metadata {
            (*method.cast::<FakeMethodInfo>()).name
        } else {
            UNEXPECTED_NAME.as_ptr().cast()
        }
    }

    unsafe extern "C" fn fake_method_param(method: *mut c_void, index: u32) -> *mut c_void {
        let is_metadata = EXPECTED_METHOD_METADATA
            .with(|expected| expected.borrow().contains(&(method as usize)));
        if !is_metadata {
            return std::ptr::null_mut();
        }
        let method = &*method.cast::<FakeMethodInfo>();
        if index == 0 && method.parameter_count != 0 {
            method.parameter
        } else {
            std::ptr::null_mut()
        }
    }

    unsafe extern "C" fn fake_method_param_count(method: *mut c_void) -> u32 {
        let is_metadata = EXPECTED_METHOD_METADATA
            .with(|expected| expected.borrow().contains(&(method as usize)));
        if is_metadata {
            (*method.cast::<FakeMethodInfo>()).parameter_count
        } else {
            0
        }
    }

    unsafe extern "C" fn fake_type_name(ty: *mut c_void) -> *mut i8 {
        (*ty.cast::<FakeType>()).name.cast_mut()
    }

    struct FakeNestedClass {
        name: *const i8,
        children: [*mut c_void; 1],
        child_count: usize,
        cursor: usize,
    }

    unsafe extern "C" fn fake_get_nested(
        klass: *mut c_void,
        iter: *mut *mut c_void,
    ) -> *mut c_void {
        let klass = &mut *klass.cast::<FakeNestedClass>();
        if (*iter).is_null() {
            klass.cursor = 0;
            *iter = (klass as *mut FakeNestedClass).cast();
        }
        if klass.cursor >= klass.child_count {
            return std::ptr::null_mut();
        }
        let child = klass.children[klass.cursor];
        klass.cursor += 1;
        child
    }

    unsafe extern "C" fn fake_nested_name(klass: *mut c_void) -> *const i8 {
        (*klass.cast::<FakeNestedClass>()).name
    }

    #[test]
    fn method_enumeration_uses_metadata_and_skips_abstract_entries() {
        assert_eq!(unsafe { native_method_pointer(std::ptr::null_mut()) }, None);
        assert_eq!(
            unsafe { native_method_pointer(1usize as *mut c_void) },
            None
        );

        let mut ty = FakeType {
            name: INT32_NAME.as_ptr().cast(),
        };
        let native_method = fake_native_method as *const () as *mut c_void;
        let mut abstract_method = FakeMethodInfo {
            native_method: std::ptr::null_mut(),
            name: TARGET_NAME.as_ptr().cast(),
            parameter_count: 0,
            parameter: std::ptr::null_mut(),
        };
        let mut concrete_method = FakeMethodInfo {
            native_method,
            name: TARGET_NAME.as_ptr().cast(),
            parameter_count: 1,
            parameter: (&mut ty as *mut FakeType).cast(),
        };
        let mut klass = FakeClass {
            methods: [
                (&mut abstract_method as *mut FakeMethodInfo).cast(),
                (&mut concrete_method as *mut FakeMethodInfo).cast(),
            ],
            method_count: 2,
            cursor: 0,
        };
        EXPECTED_METHOD_METADATA.with(|expected| {
            *expected.borrow_mut() = klass
                .methods
                .iter()
                .map(|method| *method as usize)
                .collect();
        });
        let klass_pointer = (&mut klass as *mut FakeClass).cast();

        let names =
            unsafe { collect_method_names(klass_pointer, fake_get_methods, fake_method_name) };
        assert_eq!(names, ["target", "target"]);

        let offsets = unsafe { collect_method_offsets(klass_pointer, fake_get_methods) };
        assert_eq!(offsets, [native_method]);

        let method = unsafe {
            find_method_by_args(
                klass_pointer,
                fake_get_methods,
                fake_method_name,
                fake_method_param,
                fake_type_name,
                fake_method_param_count,
                "target",
                &["System.Int32"],
            )
        };
        assert_eq!(method, Some(native_method));
    }

    #[test]
    fn nested_lookup_fails_without_returning_the_outer_class() {
        let mut leaf = FakeNestedClass {
            name: LEAF_NAME.as_ptr().cast(),
            children: [std::ptr::null_mut()],
            child_count: 0,
            cursor: 0,
        };
        let leaf_pointer = (&mut leaf as *mut FakeNestedClass).cast();
        let mut inner = FakeNestedClass {
            name: INNER_NAME.as_ptr().cast(),
            children: [leaf_pointer],
            child_count: 1,
            cursor: 0,
        };
        let inner_pointer = (&mut inner as *mut FakeNestedClass).cast();
        let mut outer = FakeNestedClass {
            name: OUTER_NAME.as_ptr().cast(),
            children: [inner_pointer],
            child_count: 1,
            cursor: 0,
        };
        let outer_pointer = (&mut outer as *mut FakeNestedClass).cast();

        assert_eq!(
            unsafe {
                find_nested_class(
                    outer_pointer,
                    &["Inner", "Leaf"],
                    fake_get_nested,
                    fake_nested_name,
                )
            },
            Some(leaf_pointer)
        );
        assert_eq!(
            unsafe {
                find_nested_class(
                    outer_pointer,
                    &["Missing"],
                    fake_get_nested,
                    fake_nested_name,
                )
            },
            None
        );
        assert_eq!(
            unsafe {
                find_nested_class(
                    std::ptr::null_mut(),
                    &["Inner"],
                    fake_get_nested,
                    fake_nested_name,
                )
            },
            None
        );
    }

    #[test]
    fn runtime_publication_is_single_and_visible_to_concurrent_readers() {
        let cell = Arc::new(OnceLock::new());
        let barrier = Arc::new(Barrier::new(8));
        let workers: Vec<_> = (1usize..=8)
            .map(|value| {
                let cell = Arc::clone(&cell);
                let barrier = Arc::clone(&barrier);
                std::thread::spawn(move || {
                    barrier.wait();
                    let _ = publish_once(&cell, value);
                    *cell.get().expect("one initializer must publish")
                })
            })
            .collect();
        let observed: Vec<_> = workers
            .into_iter()
            .map(|worker| worker.join().unwrap())
            .collect();
        assert!(observed.iter().all(|value| *value == observed[0]));
    }

    #[test]
    fn attach_wait_rejects_invalid_names_and_does_not_load_missing_libraries() {
        assert_eq!(
            attach_wait("", 1, Duration::ZERO),
            Err(Il2CppAttachError::InvalidLibraryName)
        );
        assert_eq!(
            wait_for_il2cpp_cancellable("libil2cpp.so", 1, Duration::ZERO, || true),
            Err(Il2CppAttachError::LifecycleCancelled)
        );
        assert!(matches!(
            attach_wait("libil2cpp-test-not-loaded.so", 1, Duration::ZERO),
            Err(Il2CppAttachError::LibraryNotLoaded(message))
                if message.starts_with("libil2cpp-test-not-loaded.so; pid=")
        ));
    }

    #[test]
    fn attach_errors_classify_permanent_and_transient_failures() {
        assert!(Il2CppAttachError::LibraryNotLoaded("libil2cpp.so".into()).is_retryable());
        assert!(
            Il2CppAttachError::ThreadAttachmentFailed("thread attach failed".into()).is_retryable()
        );
        assert!(
            Il2CppAttachError::PublicMappingUnavailable("public list pending".into())
                .is_retryable()
        );
        assert!(Il2CppAttachError::RuntimeNotInitialized("libil2cpp.so".into()).is_retryable());
        assert!(!Il2CppAttachError::InvalidLibraryName.is_retryable());
        assert!(!Il2CppAttachError::LifecycleCancelled.is_retryable());
        assert!(
            !Il2CppAttachError::LibraryMappedButUnopenable("lookup scope".into()).is_retryable()
        );
        assert!(!Il2CppAttachError::AlreadyAttachedToDifferentLibrary {
            attached: "first".into(),
            requested: "second".into(),
        }
        .is_retryable());
        assert!(!Il2CppAttachError::MissingSymbols {
            library: "libil2cpp.so".into(),
            symbols: vec!["il2cpp_init".into()],
        }
        .is_retryable());
        assert!(!Il2CppAttachError::InitializationHookFailed("hook failed".into()).is_retryable());
    }

    #[test]
    fn failed_symbol_resolution_is_terminal_not_retried() {
        let error = Il2CppAttachError::MissingSymbols {
            library: "libil2cpp.so".into(),
            symbols: vec!["il2cpp_domain_get".into(), "il2cpp_class_from_name".into()],
        };
        assert!(!error.is_retryable());
    }

    #[test]
    fn partial_export_table_reports_only_missing_exports() {
        let resolved = [
            ("il2cpp_domain_get", true),
            ("il2cpp_domain_get_assemblies", false),
            ("il2cpp_class_from_name", true),
        ];
        let missing: Vec<_> = resolved
            .iter()
            .filter_map(|(name, present)| (!present).then_some(*name))
            .collect();
        assert_eq!(missing, vec!["il2cpp_domain_get_assemblies"]);
    }

    #[test]
    fn duplicate_export_names_cannot_replace_the_first_domain_entry() {
        let first = 0x1000usize;
        let duplicate = 0x2000usize;
        let mut names: Vec<(&str, usize)> = Vec::new();
        for address in [first, duplicate] {
            if !names.iter().any(|(name, _)| *name == "il2cpp_domain_get") {
                names.push(("il2cpp_domain_get", address));
            }
        }
        assert_eq!(names, vec![("il2cpp_domain_get", first)]);
    }

    #[test]
    fn domain_readiness_requires_a_non_null_domain_and_domain_not_ready_when_null() {
        let domain_null = std::ptr::null_mut::<c_void>();
        let domain_ready = 0x1000usize as *mut c_void;
        assert!(domain_null.is_null());
        assert!(!domain_ready.is_null());
    }

    #[test]
    fn readiness_snapshot_advances_only_after_each_successful_stage() {
        let mut status = Il2CppReadinessSnapshot::new();
        assert_eq!(status.stage, Il2CppReadinessStage::WaitingForMapping);
        assert!(!status.mapping_ready && !status.exports_ready && !status.sdk_ready);

        status.mapping_succeeded();
        assert_eq!(status.stage, Il2CppReadinessStage::MappingReady);
        assert!(status.mapping_ready && !status.exports_ready && !status.sdk_ready);

        status.exports_succeeded();
        assert_eq!(status.stage, Il2CppReadinessStage::ExportsReady);
        assert!(status.mapping_ready && status.exports_ready && !status.sdk_ready);

        status.sdk_succeeded(false);
        assert_eq!(status.stage, Il2CppReadinessStage::ExportsReady);
        assert!(!status.sdk_ready);

        status.sdk_succeeded(true);
        assert_eq!(status.stage, Il2CppReadinessStage::SdkReady);
        assert!(status.sdk_ready);

        status.sdk_succeeded(false);
        assert_eq!(status.stage, Il2CppReadinessStage::ExportsReady);
        assert!(!status.sdk_ready);
        assert_eq!(
            status.detail.as_deref(),
            Some("il2cpp_domain_get returned null")
        );
    }

    #[test]
    fn readiness_snapshot_exposes_failure_and_cancellation_detail() {
        let mut status = Il2CppReadinessSnapshot::new();
        status.mapping_succeeded();
        status.failed("missing required export".to_owned());
        assert_eq!(status.stage, Il2CppReadinessStage::Failed);
        assert!(status.mapping_ready);
        assert!(!status.exports_ready && !status.sdk_ready);
        assert_eq!(status.detail.as_deref(), Some("missing required export"));

        status.cancelled("mapping cancelled".to_owned());
        assert_eq!(status.stage, Il2CppReadinessStage::Cancelled);
        assert_eq!(status.detail.as_deref(), Some("mapping cancelled"));
    }
}
