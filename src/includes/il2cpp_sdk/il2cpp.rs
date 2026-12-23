use libc::dlsym;
use std::collections::HashMap;
use std::ffi::c_void;
use std::ffi::{CStr, CString};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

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

static CACHE_FIELDS: Mutex<Option<HashMap<String, usize>>> = Mutex::new(None);
static CACHE_METHODS: Mutex<Option<HashMap<String, SendPtr>>> = Mutex::new(None);
static CACHE_CLASSES: Mutex<Option<HashMap<String, SendPtr>>> = Mutex::new(None);
static ATTACH_LOCK: Mutex<()> = Mutex::new(());
static IS_ATTACHED: AtomicBool = AtomicBool::new(false);
static LAST_ATTACH_ERROR: Mutex<Option<String>> = Mutex::new(None);

static mut IL2CPP_LIB_BASE: usize = 0;

static mut IL2CPP_ASSEMBLY_GET_IMAGE: Option<
    unsafe extern "C" fn(*const std::ffi::c_void) -> *const std::ffi::c_void,
> = None;
static mut IL2CPP_DOMAIN_GET: Option<unsafe extern "C" fn() -> *mut std::ffi::c_void> = None;
static mut IL2CPP_DOMAIN_GET_ASSEMBLIES: Option<
    unsafe extern "C" fn(*const std::ffi::c_void, *mut usize) -> *mut *mut std::ffi::c_void,
> = None;
static mut IL2CPP_IMAGE_GET_NAME: Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> *const i8> =
    None;
static mut IL2CPP_CLASS_FROM_NAME: Option<
    unsafe extern "C" fn(*const std::ffi::c_void, *const i8, *const i8) -> *mut std::ffi::c_void,
> = None;
static mut IL2CPP_CLASS_GET_FIELD_FROM_NAME: Option<
    unsafe extern "C" fn(*mut std::ffi::c_void, *const i8) -> *mut std::ffi::c_void,
> = None;
static mut IL2CPP_CLASS_GET_METHOD_FROM_NAME: Option<
    unsafe extern "C" fn(*mut std::ffi::c_void, *const i8, i32) -> *mut std::ffi::c_void,
> = None;
static mut IL2CPP_FIELD_GET_OFFSET: Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> usize> =
    None;
static mut IL2CPP_FIELD_STATIC_GET_VALUE: Option<
    unsafe extern "C" fn(*mut std::ffi::c_void, *mut std::ffi::c_void),
> = None;
static mut IL2CPP_FIELD_STATIC_SET_VALUE: Option<
    unsafe extern "C" fn(*mut std::ffi::c_void, *mut std::ffi::c_void),
> = None;
static mut IL2CPP_ARRAY_NEW: Option<
    unsafe extern "C" fn(*mut std::ffi::c_void, usize) -> *mut std::ffi::c_void,
> = None;
static mut IL2CPP_TYPE_GET_NAME: Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> *mut i8> =
    None;
static mut IL2CPP_METHOD_GET_PARAM: Option<
    unsafe extern "C" fn(*mut std::ffi::c_void, u32) -> *mut std::ffi::c_void,
> = None;
static mut IL2CPP_CLASS_GET_METHODS: Option<
    unsafe extern "C" fn(
        *mut std::ffi::c_void,
        *mut *mut std::ffi::c_void,
    ) -> *mut std::ffi::c_void,
> = None;
static mut IL2CPP_METHOD_GET_NAME: Option<
    unsafe extern "C" fn(*mut std::ffi::c_void) -> *const i8,
> = None;
static mut IL2CPP_CLASS_GET_NAME: Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> *const i8> =
    None;
static mut IL2CPP_CLASS_GET_NESTED_TYPES: Option<
    unsafe extern "C" fn(
        *mut std::ffi::c_void,
        *mut *mut std::ffi::c_void,
    ) -> *mut std::ffi::c_void,
> = None;
static mut IL2CPP_OBJECT_NEW: Option<
    unsafe extern "C" fn(*mut std::ffi::c_void) -> *mut std::ffi::c_void,
> = None;
static mut IL2CPP_FIELD_GET_VALUE: Option<
    unsafe extern "C" fn(*mut std::ffi::c_void, *mut std::ffi::c_void, *mut std::ffi::c_void),
> = None;
static mut IL2CPP_FIELD_SET_VALUE: Option<
    unsafe extern "C" fn(*mut std::ffi::c_void, *mut std::ffi::c_void, *mut std::ffi::c_void),
> = None;
static mut IL2CPP_ARRAY_LENGTH: Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> u32> = None;

pub const DEFAULT_IL2CPP_LIBRARY: &str = "libil2cpp.so";

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Il2CppAttachError {
    InvalidLibraryName,
    LibraryNotLoaded(String),
    MissingSymbols {
        library: String,
        symbols: Vec<String>,
    },
    RuntimeNotInitialized(String),
}

impl std::fmt::Display for Il2CppAttachError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidLibraryName => formatter.write_str("invalid IL2CPP library name"),
            Self::LibraryNotLoaded(library) => {
                write!(formatter, "IL2CPP library '{library}' is not loaded")
            }
            Self::MissingSymbols { library, symbols } => {
                write!(
                    formatter,
                    "IL2CPP library '{library}' is missing symbols: {}",
                    symbols.join(", ")
                )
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

fn get_export_function(lib: &str, name: &str) -> Option<*mut std::ffi::c_void> {
    unsafe {
        let lib_cstr = CString::new(lib).ok()?;
        let name_cstr = CString::new(name).ok()?;

        let handle = libc::dlopen(lib_cstr.as_ptr(), libc::RTLD_NOW);
        if handle.is_null() {
            return None;
        }

        let func = dlsym(handle, name_cstr.as_ptr());
        if func.is_null() {
            None
        } else {
            Some(func)
        }
    }
}

pub fn il2cpp_base() -> usize {
    il2cpp_base_for_library(DEFAULT_IL2CPP_LIBRARY)
}

fn il2cpp_base_for_library(libname: &str) -> usize {
    unsafe {
        if IL2CPP_LIB_BASE != 0 {
            return IL2CPP_LIB_BASE;
        }

        if let Ok(file) = File::open("/proc/self/maps") {
            let reader = BufReader::new(file);
            for line in reader.lines().flatten() {
                if line.contains(libname) {
                    if let Some(addr_str) = line.split('-').next() {
                        if let Ok(addr) = usize::from_str_radix(addr_str, 16) {
                            IL2CPP_LIB_BASE = addr;
                            return addr;
                        }
                    }
                }
            }
        }
        0
    }
}

pub fn attach(libname: &str) -> Result<(), i32> {
    unsafe {
        let _guard = ATTACH_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        IS_ATTACHED.store(false, Ordering::Release);
        *CACHE_FIELDS.lock().unwrap() = Some(HashMap::new());
        *CACHE_METHODS.lock().unwrap() = Some(HashMap::new());
        *CACHE_CLASSES.lock().unwrap() = Some(HashMap::new());

        IL2CPP_ASSEMBLY_GET_IMAGE = None;
        IL2CPP_DOMAIN_GET = None;
        IL2CPP_DOMAIN_GET_ASSEMBLIES = None;
        IL2CPP_IMAGE_GET_NAME = None;
        IL2CPP_CLASS_FROM_NAME = None;
        IL2CPP_CLASS_GET_FIELD_FROM_NAME = None;
        IL2CPP_CLASS_GET_METHOD_FROM_NAME = None;
        IL2CPP_FIELD_GET_OFFSET = None;
        IL2CPP_FIELD_STATIC_GET_VALUE = None;
        IL2CPP_FIELD_STATIC_SET_VALUE = None;
        IL2CPP_ARRAY_NEW = None;
        IL2CPP_TYPE_GET_NAME = None;
        IL2CPP_METHOD_GET_PARAM = None;
        IL2CPP_CLASS_GET_METHODS = None;
        IL2CPP_METHOD_GET_NAME = None;
        IL2CPP_CLASS_GET_NAME = None;
        IL2CPP_CLASS_GET_NESTED_TYPES = None;
        IL2CPP_OBJECT_NEW = None;
        IL2CPP_FIELD_GET_VALUE = None;
        IL2CPP_FIELD_SET_VALUE = None;
        IL2CPP_ARRAY_LENGTH = None;

        IL2CPP_ASSEMBLY_GET_IMAGE = get_export_function(libname, "il2cpp_assembly_get_image")
            .map(|f| std::mem::transmute(f));
        IL2CPP_DOMAIN_GET =
            get_export_function(libname, "il2cpp_domain_get").map(|f| std::mem::transmute(f));
        IL2CPP_DOMAIN_GET_ASSEMBLIES = get_export_function(libname, "il2cpp_domain_get_assemblies")
            .map(|f| std::mem::transmute(f));
        IL2CPP_IMAGE_GET_NAME =
            get_export_function(libname, "il2cpp_image_get_name").map(|f| std::mem::transmute(f));
        IL2CPP_CLASS_FROM_NAME =
            get_export_function(libname, "il2cpp_class_from_name").map(|f| std::mem::transmute(f));
        IL2CPP_CLASS_GET_FIELD_FROM_NAME =
            get_export_function(libname, "il2cpp_class_get_field_from_name")
                .map(|f| std::mem::transmute(f));
        IL2CPP_CLASS_GET_METHOD_FROM_NAME =
            get_export_function(libname, "il2cpp_class_get_method_from_name")
                .map(|f| std::mem::transmute(f));
        IL2CPP_FIELD_GET_OFFSET =
            get_export_function(libname, "il2cpp_field_get_offset").map(|f| std::mem::transmute(f));
        IL2CPP_FIELD_STATIC_GET_VALUE =
            get_export_function(libname, "il2cpp_field_static_get_value")
                .map(|f| std::mem::transmute(f));
        IL2CPP_FIELD_STATIC_SET_VALUE =
            get_export_function(libname, "il2cpp_field_static_set_value")
                .map(|f| std::mem::transmute(f));
        IL2CPP_ARRAY_NEW =
            get_export_function(libname, "il2cpp_array_new").map(|f| std::mem::transmute(f));
        IL2CPP_TYPE_GET_NAME =
            get_export_function(libname, "il2cpp_type_get_name").map(|f| std::mem::transmute(f));
        IL2CPP_METHOD_GET_PARAM =
            get_export_function(libname, "il2cpp_method_get_param").map(|f| std::mem::transmute(f));
        IL2CPP_CLASS_GET_METHODS = get_export_function(libname, "il2cpp_class_get_methods")
            .map(|f| std::mem::transmute(f));
        IL2CPP_METHOD_GET_NAME =
            get_export_function(libname, "il2cpp_method_get_name").map(|f| std::mem::transmute(f));
        IL2CPP_CLASS_GET_NAME =
            get_export_function(libname, "il2cpp_class_get_name").map(|f| std::mem::transmute(f));
        IL2CPP_CLASS_GET_NESTED_TYPES =
            get_export_function(libname, "il2cpp_class_get_nested_types")
                .map(|f| std::mem::transmute(f));
        IL2CPP_OBJECT_NEW =
            get_export_function(libname, "il2cpp_object_new").map(|f| std::mem::transmute(f));
        IL2CPP_FIELD_GET_VALUE =
            get_export_function(libname, "il2cpp_field_get_value").map(|f| std::mem::transmute(f));
        IL2CPP_FIELD_SET_VALUE =
            get_export_function(libname, "il2cpp_field_set_value").map(|f| std::mem::transmute(f));
        IL2CPP_ARRAY_LENGTH =
            get_export_function(libname, "il2cpp_array_length").map(|f| std::mem::transmute(f));

        const REQUIRED_SYMBOLS: &[&str] = &[
            "il2cpp_assembly_get_image",
            "il2cpp_domain_get",
            "il2cpp_domain_get_assemblies",
            "il2cpp_image_get_name",
            "il2cpp_class_from_name",
            "il2cpp_class_get_field_from_name",
            "il2cpp_class_get_method_from_name",
            "il2cpp_field_get_offset",
            "il2cpp_field_static_get_value",
            "il2cpp_field_static_set_value",
            "il2cpp_array_new",
            "il2cpp_type_get_name",
            "il2cpp_method_get_param",
            "il2cpp_class_get_methods",
            "il2cpp_method_get_name",
            "il2cpp_class_get_name",
            "il2cpp_class_get_nested_types",
            "il2cpp_object_new",
        ];

        let missing: Vec<String> = REQUIRED_SYMBOLS
            .iter()
            .filter(|symbol| get_export_function(libname, symbol).is_none())
            .map(|symbol| (*symbol).to_owned())
            .collect();

        if !missing.is_empty() {
            let message = format!(
                "IL2CPP library '{libname}' is missing symbols: {}",
                missing.join(", ")
            );
            *LAST_ATTACH_ERROR
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(message);
            IL2CPP_LIB_BASE = 0;
            return Err(-1);
        }

        IL2CPP_LIB_BASE = 0;
        IS_ATTACHED.store(true, Ordering::Release);
        *LAST_ATTACH_ERROR
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        Ok(())
    }
}

/// Port of the reference `Il2Cpp::Attach` behavior with an explicit runtime wait.
///
/// The call is intended for a native background thread. It retries while
/// `libil2cpp.so` is not mapped, resolves all symbols used by the Rust SDK,
/// and only reports success after the IL2CPP domain exposes assemblies.
pub fn attach_wait(
    libname: &str,
    max_attempts: usize,
    retry_delay: Duration,
) -> Result<(), Il2CppAttachError> {
    if libname.is_empty() || libname.contains('\0') {
        return Err(Il2CppAttachError::InvalidLibraryName);
    }

    if is_il2cpp_attached() && is_assemblies_loaded() {
        return Ok(());
    }

    let attempts = max_attempts.max(1);
    let mut library_seen = false;

    for attempt in 0..attempts {
        if il2cpp_base_for_library(libname) != 0 {
            library_seen = true;
        } else {
            let lib_cstr =
                CString::new(libname).map_err(|_| Il2CppAttachError::InvalidLibraryName)?;
            let handle = unsafe { libc::dlopen(lib_cstr.as_ptr(), libc::RTLD_NOW) };
            if !handle.is_null() {
                library_seen = true;
            }
        }

        if library_seen {
            if let Err(-1) = attach(libname) {
                let message = LAST_ATTACH_ERROR
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .clone()
                    .unwrap_or_else(|| format!("IL2CPP library '{libname}' could not be attached"));
                let missing = REQUIRED_SYMBOL_NAMES
                    .iter()
                    .filter(|symbol| get_export_function(libname, symbol).is_none())
                    .map(|symbol| (*symbol).to_owned())
                    .collect::<Vec<_>>();
                if !missing.is_empty() {
                    return Err(Il2CppAttachError::MissingSymbols {
                        library: libname.to_owned(),
                        symbols: missing,
                    });
                }
                return Err(Il2CppAttachError::RuntimeNotInitialized(message));
            }

            if is_assemblies_loaded() {
                return Ok(());
            }
        }

        if attempt + 1 < attempts {
            thread::sleep(retry_delay);
        }
    }

    if !library_seen {
        Err(Il2CppAttachError::LibraryNotLoaded(libname.to_owned()))
    } else {
        Err(Il2CppAttachError::RuntimeNotInitialized(libname.to_owned()))
    }
}

pub fn wait_for_il2cpp(
    libname: &str,
    max_attempts: usize,
    retry_delay: Duration,
) -> Result<(), Il2CppAttachError> {
    attach_wait(libname, max_attempts, retry_delay)
}

pub fn wait_for_il2cpp_default() -> Result<(), Il2CppAttachError> {
    attach_wait(DEFAULT_IL2CPP_LIBRARY, 10, Duration::from_secs(2))
}

pub fn is_il2cpp_attached() -> bool {
    IS_ATTACHED.load(Ordering::Acquire)
}

pub fn last_attach_error() -> Option<String> {
    LAST_ATTACH_ERROR
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}

const REQUIRED_SYMBOL_NAMES: &[&str] = &[
    "il2cpp_assembly_get_image",
    "il2cpp_domain_get",
    "il2cpp_domain_get_assemblies",
    "il2cpp_image_get_name",
    "il2cpp_class_from_name",
    "il2cpp_class_get_field_from_name",
    "il2cpp_class_get_method_from_name",
    "il2cpp_field_get_offset",
    "il2cpp_field_static_get_value",
    "il2cpp_field_static_set_value",
    "il2cpp_array_new",
    "il2cpp_type_get_name",
    "il2cpp_method_get_param",
    "il2cpp_class_get_methods",
    "il2cpp_method_get_name",
    "il2cpp_class_get_name",
    "il2cpp_class_get_nested_types",
    "il2cpp_object_new",
];

pub fn get_image(image_name: &str) -> Option<*mut std::ffi::c_void> {
    unsafe {
        let domain_get = IL2CPP_DOMAIN_GET?;
        let get_assemblies = IL2CPP_DOMAIN_GET_ASSEMBLIES?;
        let get_image_fn = IL2CPP_ASSEMBLY_GET_IMAGE?;
        let get_name = IL2CPP_IMAGE_GET_NAME?;

        let domain = domain_get();
        if domain.is_null() {
            return None;
        }
        let mut size = 0usize;
        let assemblies = get_assemblies(domain, &mut size);
        if assemblies.is_null() || size == 0 {
            return None;
        }

        for i in 0..size {
            let assembly = *assemblies.add(i);
            let img = get_image_fn(assembly) as *mut std::ffi::c_void;
            let name_ptr = get_name(img);
            if !name_ptr.is_null() {
                let name = CStr::from_ptr(name_ptr as *const std::ffi::c_char)
                    .to_str()
                    .ok()?;
                if name == image_name {
                    return Some(img);
                }
            }
        }
        None
    }
}

pub fn get_class(
    image_name: &str,
    namespace: &str,
    class_name: &str,
) -> Option<*mut std::ffi::c_void> {
    let sig = format!("{}{}{}", image_name, namespace, class_name);

    if let Some(cache) = CACHE_CLASSES.lock().unwrap().as_ref() {
        if let Some(&klass) = cache.get(&sig) {
            return Some(klass.as_ptr());
        }
    }

    unsafe {
        let img = get_image(image_name)?;
        let class_from_name = IL2CPP_CLASS_FROM_NAME?;

        let parts: Vec<&str> = class_name.split('.').collect();

        let namespace_cstr = CString::new(namespace).ok()?;
        let class_cstr = CString::new(parts[0]).ok()?;

        let mut klass = class_from_name(
            img,
            namespace_cstr.as_ptr() as *const i8,
            class_cstr.as_ptr() as *const i8,
        );

        if parts.len() > 1 {
            let get_nested = IL2CPP_CLASS_GET_NESTED_TYPES?;
            let get_name = IL2CPP_CLASS_GET_NAME?;
            if klass.is_null() {
                return None;
            }

            let mut iter = std::ptr::null_mut();
            let target_name = CString::new(parts[1]).ok()?;

            loop {
                let nested = get_nested(klass, &mut iter);
                if nested.is_null() {
                    break;
                }

                let name_ptr = get_name(nested);
                if !name_ptr.is_null() {
                    let name = CStr::from_ptr(name_ptr as *const std::ffi::c_char);
                    if name.to_bytes() == target_name.as_bytes() {
                        klass = nested;
                        break;
                    }
                }
            }
        }

        if !klass.is_null() {
            if let Some(cache) = CACHE_CLASSES.lock().unwrap().as_mut() {
                cache.insert(sig, SendPtr::new(klass));
            }
            Some(klass)
        } else {
            None
        }
    }
}

pub unsafe fn create_array(
    image_name: &str,
    namespace: &str,
    class_name: &str,
    length: usize,
) -> Option<*mut c_void> {
    let klass = get_class(image_name, namespace, class_name)?;
    let array_new = IL2CPP_ARRAY_NEW?;
    let array = array_new(klass, length);
    if array.is_null() {
        None
    } else {
        Some(array)
    }
}

pub unsafe fn new_class_object(
    image_name: &str,
    namespace: &str,
    class_name: &str,
) -> Option<*mut c_void> {
    let klass = get_class(image_name, namespace, class_name)?;
    let object_new = IL2CPP_OBJECT_NEW?;
    let object = object_new(klass);
    if object.is_null() {
        None
    } else {
        Some(object)
    }
}

pub fn get_field_offset(
    image_name: &str,
    namespace: &str,
    class_name: &str,
    field_name: &str,
) -> Option<usize> {
    let sig = format!("{}{}{}{}", image_name, namespace, class_name, field_name);

    if let Some(cache) = CACHE_FIELDS.lock().unwrap().as_ref() {
        if let Some(&offset) = cache.get(&sig) {
            return Some(offset);
        }
    }

    unsafe {
        let klass = get_class(image_name, namespace, class_name)?;
        let get_field = IL2CPP_CLASS_GET_FIELD_FROM_NAME?;
        let get_offset = IL2CPP_FIELD_GET_OFFSET?;

        let field_cstr = CString::new(field_name).ok()?;
        let field = get_field(klass, field_cstr.as_ptr() as *const i8);

        if field.is_null() {
            return None;
        }

        let offset = get_offset(field);

        if let Some(cache) = CACHE_FIELDS.lock().unwrap().as_mut() {
            cache.insert(sig, offset);
        }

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
    let sig = format!(
        "{}{}{}{}{}",
        image_name, namespace, class_name, method_name, args_count
    );

    if let Some(cache) = CACHE_METHODS.lock().unwrap().as_ref() {
        if let Some(&method) = cache.get(&sig) {
            return Some(method.as_ptr());
        }
    }

    unsafe {
        let klass = get_class(image_name, namespace, class_name)?;
        let get_method = IL2CPP_CLASS_GET_METHOD_FROM_NAME?;

        let method_cstr = CString::new(method_name).ok()?;
        let method_ptr = get_method(klass, method_cstr.as_ptr() as *const i8, args_count);

        if method_ptr.is_null() {
            return None;
        }

        let method = *(method_ptr as *const *mut std::ffi::c_void);

        if let Some(cache) = CACHE_METHODS.lock().unwrap().as_mut() {
            cache.insert(sig, SendPtr::new(method));
        }

        Some(method)
    }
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
        let get_methods = IL2CPP_CLASS_GET_METHODS?;
        let get_method_name = IL2CPP_METHOD_GET_NAME?;
        let get_param = IL2CPP_METHOD_GET_PARAM?;
        let get_type_name = IL2CPP_TYPE_GET_NAME?;

        let requested_name = CString::new(method_name).ok()?;
        let mut iter = std::ptr::null_mut();

        loop {
            let method_slot = get_methods(klass, &mut iter);
            if method_slot.is_null() {
                break;
            }
            let method = *method_slot.cast::<*mut c_void>();
            if method.is_null() {
                break;
            }

            let name_ptr = get_method_name(method);
            if name_ptr.is_null()
                || CStr::from_ptr(name_ptr as *const std::ffi::c_char).to_bytes()
                    != requested_name.as_bytes()
            {
                continue;
            }

            let mut matched = true;
            for (index, requested_type) in argument_types.iter().enumerate() {
                let parameter = get_param(method, index as u32);
                if parameter.is_null() {
                    matched = false;
                    break;
                }
                let type_name_ptr = get_type_name(parameter);
                if type_name_ptr.is_null() {
                    matched = false;
                    break;
                }
                let actual_type = CStr::from_ptr(type_name_ptr as *const std::ffi::c_char);
                if actual_type.to_bytes() != requested_type.as_bytes() {
                    matched = false;
                    break;
                }
            }

            if matched {
                return Some(method);
            }
        }
        None
    }
}

pub fn get_method_offsets(image_name: &str, namespace: &str, class_name: &str) -> Vec<*mut c_void> {
    unsafe {
        let Some(klass) = get_class(image_name, namespace, class_name) else {
            return Vec::new();
        };
        let Some(get_methods) = IL2CPP_CLASS_GET_METHODS else {
            return Vec::new();
        };
        let mut iter = std::ptr::null_mut();
        let mut methods = Vec::new();
        loop {
            let method_slot = get_methods(klass, &mut iter);
            if method_slot.is_null() {
                break;
            }
            let method = *method_slot.cast::<*mut c_void>();
            if method.is_null() {
                break;
            }
            methods.push(method);
        }
        methods
    }
}

pub fn get_method_names(image_name: &str, namespace: &str, class_name: &str) -> Vec<String> {
    unsafe {
        let Some(klass) = get_class(image_name, namespace, class_name) else {
            return Vec::new();
        };
        let Some(get_methods) = IL2CPP_CLASS_GET_METHODS else {
            return Vec::new();
        };
        let Some(get_name) = IL2CPP_METHOD_GET_NAME else {
            return Vec::new();
        };
        let mut iter = std::ptr::null_mut();
        let mut names = Vec::new();
        loop {
            let method_slot = get_methods(klass, &mut iter);
            if method_slot.is_null() {
                break;
            }
            let method = *method_slot.cast::<*mut c_void>();
            if method.is_null() {
                break;
            }
            let name_ptr = get_name(method);
            if !name_ptr.is_null() {
                if let Ok(name) = CStr::from_ptr(name_ptr as *const std::ffi::c_char).to_str() {
                    names.push(name.to_owned());
                }
            }
        }
        names
    }
}

pub fn is_assemblies_loaded() -> bool {
    unsafe {
        if let Some(domain_get) = IL2CPP_DOMAIN_GET {
            if let Some(get_assemblies) = IL2CPP_DOMAIN_GET_ASSEMBLIES {
                let domain = domain_get();
                if domain.is_null() {
                    return false;
                }
                let mut size = 0usize;
                let assemblies = get_assemblies(domain, &mut size);
                return size != 0 && !assemblies.is_null();
            }
        }
        false
    }
}

pub unsafe fn get_field_value<T: Copy>(
    object: *mut std::ffi::c_void,
    image_name: &str,
    namespace: &str,
    class_name: &str,
    field_name: &str,
) -> Option<T> {
    let klass = get_class(image_name, namespace, class_name)?;
    let get_field = IL2CPP_CLASS_GET_FIELD_FROM_NAME?;
    let field_cstr = CString::new(field_name).ok()?;
    let field = get_field(klass, field_cstr.as_ptr() as *const i8);
    if field.is_null() {
        return None;
    }
    let mut value = std::mem::MaybeUninit::<T>::zeroed();
    IL2CPP_FIELD_GET_VALUE?(field, object, value.as_mut_ptr().cast());
    Some(value.assume_init())
}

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
    let Some(get_field) = IL2CPP_CLASS_GET_FIELD_FROM_NAME else {
        return false;
    };
    let Ok(field_cstr) = CString::new(field_name) else {
        return false;
    };
    let field = get_field(klass, field_cstr.as_ptr() as *const i8);
    if field.is_null() {
        return false;
    }
    let Some(set_value) = IL2CPP_FIELD_SET_VALUE else {
        return false;
    };
    set_value(field, object, (&value as *const T).cast_mut().cast());
    true
}

pub unsafe fn get_static_field_value<T: Copy>(
    image_name: &str,
    namespace: &str,
    class_name: &str,
    field_name: &str,
) -> Option<T> {
    let klass = get_class(image_name, namespace, class_name)?;
    let get_field = IL2CPP_CLASS_GET_FIELD_FROM_NAME?;
    let field_cstr = CString::new(field_name).ok()?;
    let field = get_field(klass, field_cstr.as_ptr() as *const i8);
    if field.is_null() {
        return None;
    }
    let mut value = std::mem::MaybeUninit::<T>::zeroed();
    IL2CPP_FIELD_STATIC_GET_VALUE?(field, value.as_mut_ptr().cast());
    Some(value.assume_init())
}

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
    let Some(get_field) = IL2CPP_CLASS_GET_FIELD_FROM_NAME else {
        return false;
    };
    let Ok(field_cstr) = CString::new(field_name) else {
        return false;
    };
    let field = get_field(klass, field_cstr.as_ptr() as *const i8);
    if field.is_null() {
        return false;
    }
    let Some(set_value) = IL2CPP_FIELD_STATIC_SET_VALUE else {
        return false;
    };
    set_value(field, (&value as *const T).cast_mut().cast());
    true
}

pub unsafe fn il2cpp_array_length(array: *mut std::ffi::c_void) -> Option<usize> {
    if array.is_null() {
        return None;
    }
    Some(IL2CPP_ARRAY_LENGTH?(array) as usize)
}
