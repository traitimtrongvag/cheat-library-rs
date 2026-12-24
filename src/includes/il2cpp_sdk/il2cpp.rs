use libc::dlsym;
use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::ffi::CString;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::sync::{LazyLock, Mutex, OnceLock};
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

static CACHE_FIELDS: LazyLock<Mutex<HashMap<(String, String, String, String), usize>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static CACHE_METHODS: LazyLock<Mutex<HashMap<(String, String, String, String, i32), SendPtr>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static CACHE_CLASSES: LazyLock<Mutex<HashMap<(String, String, String), SendPtr>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static LAST_ATTACH_ERROR: Mutex<Option<String>> = Mutex::new(None);

type AssemblyGetImage = unsafe extern "C" fn(*const c_void) -> *const c_void;
type DomainGet = unsafe extern "C" fn() -> *mut c_void;
type DomainGetAssemblies = unsafe extern "C" fn(*const c_void, *mut usize) -> *mut *mut c_void;
type ImageGetName = unsafe extern "C" fn(*mut c_void) -> *const i8;
type ClassFromName = unsafe extern "C" fn(*const c_void, *const i8, *const i8) -> *mut c_void;
type ClassGetFieldFromName = unsafe extern "C" fn(*mut c_void, *const i8) -> *mut c_void;
type ClassGetMethodFromName = unsafe extern "C" fn(*mut c_void, *const i8, i32) -> *mut c_void;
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

struct RuntimeApi {
    library: String,
    handle: usize,
    assembly_get_image: AssemblyGetImage,
    domain_get: DomainGet,
    domain_get_assemblies: DomainGetAssemblies,
    image_get_name: ImageGetName,
    class_from_name: ClassFromName,
    class_get_field_from_name: ClassGetFieldFromName,
    class_get_method_from_name: ClassGetMethodFromName,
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

static IL2CPP_RUNTIME: OnceLock<RuntimeApi> = OnceLock::new();

fn publish_once<T>(cell: &OnceLock<T>, value: T) -> Result<(), T> {
    cell.set(value)
}

pub const DEFAULT_IL2CPP_LIBRARY: &str = "libil2cpp.so";

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Il2CppAttachError {
    InvalidLibraryName,
    LibraryNotLoaded(String),
    AlreadyAttachedToDifferentLibrary {
        attached: String,
        requested: String,
    },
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
    ($handle:expr, $name:literal, $type:ty) => {{
        let name = CString::new($name).expect("static IL2CPP symbol name");
        let address = unsafe { dlsym($handle, name.as_ptr()) };
        if address.is_null() {
            None
        } else {
            Some(unsafe { std::mem::transmute::<*mut c_void, $type>(address) })
        }
    }};
}

fn open_loaded_library(libname: &str) -> Result<*mut c_void, Il2CppAttachError> {
    let libname = CString::new(libname).map_err(|_| Il2CppAttachError::InvalidLibraryName)?;
    let handle = unsafe { libc::dlopen(libname.as_ptr(), libc::RTLD_NOW | libc::RTLD_NOLOAD) };
    if handle.is_null() {
        Err(Il2CppAttachError::LibraryNotLoaded(
            libname.to_string_lossy().into_owned(),
        ))
    } else {
        Ok(handle)
    }
}

fn resolve_runtime(libname: &str, handle: *mut c_void) -> Result<RuntimeApi, Il2CppAttachError> {
    let mut missing = Vec::new();
    macro_rules! required {
        ($symbol:literal, $type:ty) => {{
            let result = load_symbol!(handle, $symbol, $type);
            if result.is_none() {
                missing.push($symbol.to_owned());
            }
            result
        }};
    }

    let assembly_get_image = required!("il2cpp_assembly_get_image", AssemblyGetImage);
    let domain_get = required!("il2cpp_domain_get", DomainGet);
    let domain_get_assemblies = required!("il2cpp_domain_get_assemblies", DomainGetAssemblies);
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
        unsafe {
            libc::dlclose(handle);
        }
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
        image_get_name: image_get_name.expect("required symbol checked"),
        class_from_name: class_from_name.expect("required symbol checked"),
        class_get_field_from_name: class_get_field_from_name.expect("required symbol checked"),
        class_get_method_from_name: class_get_method_from_name.expect("required symbol checked"),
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

fn attach_runtime(libname: &str) -> Result<(), Il2CppAttachError> {
    if libname.is_empty() || libname.contains('\0') {
        return Err(Il2CppAttachError::InvalidLibraryName);
    }
    if let Some(runtime) = IL2CPP_RUNTIME.get() {
        return if runtime.library == libname {
            Ok(())
        } else {
            Err(Il2CppAttachError::AlreadyAttachedToDifferentLibrary {
                attached: runtime.library.clone(),
                requested: libname.to_owned(),
            })
        };
    }

    let handle = open_loaded_library(libname)?;
    let candidate = resolve_runtime(libname, handle)?;
    match publish_once(&IL2CPP_RUNTIME, candidate) {
        Ok(()) => {
            *LAST_ATTACH_ERROR
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
            Ok(())
        }
        Err(candidate) => {
            unsafe {
                libc::dlclose(candidate.handle as *mut c_void);
            }
            let runtime = IL2CPP_RUNTIME.get().expect("runtime was initialized");
            if runtime.library == libname {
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

pub fn il2cpp_base() -> usize {
    il2cpp_base_for_library(DEFAULT_IL2CPP_LIBRARY)
}

fn il2cpp_base_for_library(libname: &str) -> usize {
    if let Ok(file) = File::open("/proc/self/maps") {
        let reader = BufReader::new(file);
        for line in reader.lines().flatten() {
            if line.contains(libname) {
                if let Some(addr_str) = line.split('-').next() {
                    if let Ok(addr) = usize::from_str_radix(addr_str, 16) {
                        return addr;
                    }
                }
            }
        }
    }
    0
}

fn mapping_end(address: usize, permission: u8) -> Option<usize> {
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

/// Port of the reference `Il2Cpp::Attach` behavior with an explicit runtime wait.
///
/// The call is intended for a native background thread. It retries while
/// `libil2cpp.so` is not loaded, resolves all required symbols once, and only
/// reports success after the IL2CPP domain exposes assemblies. A successfully
/// opened loader handle is retained for the process lifetime so published
/// function pointers remain valid. The library is inspected with `RTLD_NOLOAD`;
/// this function does not cause IL2CPP to be loaded.
pub fn attach_wait(
    libname: &str,
    max_attempts: usize,
    retry_delay: Duration,
) -> Result<(), Il2CppAttachError> {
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
        if is_assemblies_loaded() {
            return Ok(());
        }
    }

    let attempts = max_attempts.max(1);
    let mut library_seen = false;

    for attempt in 0..attempts {
        if let Some(runtime) = IL2CPP_RUNTIME.get() {
            if runtime.library != libname {
                return Err(Il2CppAttachError::AlreadyAttachedToDifferentLibrary {
                    attached: runtime.library.clone(),
                    requested: libname.to_owned(),
                });
            }
            library_seen = true;
        } else {
            match attach_runtime(libname) {
                Ok(()) => library_seen = true,
                Err(Il2CppAttachError::LibraryNotLoaded(_)) => {}
                Err(error) => {
                    *LAST_ATTACH_ERROR
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner) =
                        Some(error.to_string());
                    return Err(error);
                }
            }
        }

        if library_seen && is_assemblies_loaded() {
            *LAST_ATTACH_ERROR
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
            return Ok(());
        }

        if attempt + 1 < attempts {
            thread::sleep(retry_delay);
        }
    }

    let error = if !library_seen {
        Err(Il2CppAttachError::LibraryNotLoaded(libname.to_owned()))
    } else {
        Err(Il2CppAttachError::RuntimeNotInitialized(libname.to_owned()))
    };
    if let Err(error) = &error {
        *LAST_ATTACH_ERROR
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(error.to_string());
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

pub fn wait_for_il2cpp_default() -> Result<(), Il2CppAttachError> {
    attach_wait(DEFAULT_IL2CPP_LIBRARY, 10, Duration::from_secs(2))
}

pub fn is_il2cpp_attached() -> bool {
    IL2CPP_RUNTIME.get().is_some()
}

pub fn last_attach_error() -> Option<String> {
    LAST_ATTACH_ERROR
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}

pub fn get_image(image_name: &str) -> Option<*mut std::ffi::c_void> {
    unsafe {
        let runtime = IL2CPP_RUNTIME.get()?;

        let domain = (runtime.domain_get)();
        if domain.is_null()
            || !is_readable_range(domain as usize, std::mem::size_of::<*mut c_void>())
        {
            return None;
        }
        let mut size = 0usize;
        let assemblies = (runtime.domain_get_assemblies)(domain, &mut size);
        if assemblies.is_null() || size == 0 {
            return None;
        }
        let bytes = size.checked_mul(std::mem::size_of::<*mut c_void>())?;
        if !is_readable_range(assemblies as usize, bytes) {
            return None;
        }

        for i in 0..size {
            let assembly = *assemblies.add(i);
            if assembly.is_null()
                || !is_readable_range(assembly as usize, std::mem::size_of::<*mut c_void>())
            {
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
                return Some(img);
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
    if image_name.contains('\0') || namespace.contains('\0') || class_name.contains('\0') {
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
    if array.is_null() {
        None
    } else {
        Some(array)
    }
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
    if field_name.contains('\0') {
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
            if type_name.is_null()
                || unsafe { runtime_c_string(type_name) }.as_deref()
                    != Some(requested_type.as_bytes())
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

pub fn is_assemblies_loaded() -> bool {
    unsafe {
        let Some(runtime) = IL2CPP_RUNTIME.get() else {
            return false;
        };
        let domain = (runtime.domain_get)();
        if domain.is_null()
            || !is_readable_range(domain as usize, std::mem::size_of::<*mut c_void>())
        {
            return false;
        }
        let mut size = 0usize;
        let assemblies = (runtime.domain_get_assemblies)(domain, &mut size);
        if size == 0 || assemblies.is_null() {
            return false;
        }
        let Some(bytes) = size.checked_mul(std::mem::size_of::<*mut c_void>()) else {
            return false;
        };
        is_readable_range(assemblies as usize, bytes)
    }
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
    if array.is_null() {
        return None;
    }
    Some((IL2CPP_RUNTIME.get()?.array_length?)(array) as usize)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::sync::{Arc, Barrier};

    const TARGET_NAME: &[u8] = b"target\0";
    const UNEXPECTED_NAME: &[u8] = b"unexpected\0";
    const INT32_NAME: &[u8] = b"System.Int32\0";
    const OUTER_NAME: &[u8] = b"Outer\0";
    const INNER_NAME: &[u8] = b"Inner\0";
    const LEAF_NAME: &[u8] = b"Leaf\0";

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
            attach_wait("libil2cpp-test-not-loaded.so", 1, Duration::ZERO),
            Err(Il2CppAttachError::LibraryNotLoaded(
                "libil2cpp-test-not-loaded.so".to_owned()
            ))
        );
    }
}
