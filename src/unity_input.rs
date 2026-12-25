use crate::includes::il2cpp_sdk as sdk;
use std::ffi::c_void;
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};

const INPUT_NAMESPACE: &str = "UnityEngine";
const INPUT_CLASS: &str = "Input";
const INPUT_SYSTEM_NAMESPACE: &str = "UnityEngine.InputSystem";

static INITIALIZED: AtomicBool = AtomicBool::new(false);
static ORIGINAL_GET_TOUCH_COUNT: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static ORIGINAL_GET_MOUSE_BUTTON: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static GET_TOUCH_METHOD: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static GET_TOUCH_METHOD_INFO: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());

type GetTouchCountFn = unsafe extern "C" fn() -> i32;
type GetMouseButtonFn = unsafe extern "C" fn(i32) -> bool;
type GetTouchFn = unsafe extern "C" fn(i32, *mut c_void) -> UnityTouch;

#[repr(C)]
#[derive(Clone, Copy)]
struct UnityTouch {
    _finger_id: i32,
    position: [f32; 2],
    _raw_position: [f32; 2],
    _position_delta: [f32; 2],
    _time_delta: f32,
    _tap_count: i32,
    phase: i32,
    _touch_type: i32,
    _pressure: f32,
    _maximum_possible_pressure: f32,
    _radius: f32,
    _radius_variance: f32,
    _altitude_angle: f32,
    _azimuth_angle: f32,
}

pub(crate) fn initialize() {
    if !crate::includes::il2cpp_sdk::is_il2cpp_ready() || INITIALIZED.swap(true, Ordering::AcqRel) {
        return;
    }

    let Some(input_image) = find_input_image() else {
        return;
    };
    let touch_count = resolve_method(&input_image, "get_touchCount", 0);
    let mouse_button = resolve_method(&input_image, "GetMouseButton", 1);
    let get_touch = resolve_method(&input_image, "GetTouch", 1);
    let get_touch_info = crate::includes::il2cpp_sdk::get_method_info(
        &input_image,
        INPUT_NAMESPACE,
        INPUT_CLASS,
        "GetTouch",
        1,
    );

    if let Some(address) = mouse_button {
        install_hook(
            "GetMouseButton",
            address,
            hooked_get_mouse_button as *const () as *mut c_void,
            &ORIGINAL_GET_MOUSE_BUTTON,
        );
    }

    if let (Some(count_address), Some(touch_address), Some(touch_info)) =
        (touch_count, get_touch, get_touch_info)
    {
        GET_TOUCH_METHOD.store(touch_address, Ordering::Release);
        GET_TOUCH_METHOD_INFO.store(touch_info, Ordering::Release);
        install_hook(
            "get_touchCount",
            count_address,
            hooked_get_touch_count as *const () as *mut c_void,
            &ORIGINAL_GET_TOUCH_COUNT,
        );
    } else {
        log::warn!(
            "[unity-input] get_touchCount hook skipped because its method or GetTouch metadata \
             could not be resolved by name; no RVA fallback is configured"
        );
    }
}

fn find_input_image() -> Option<String> {
    let images = sdk::get_loaded_image_names();
    if images.is_empty() {
        log::warn!("[unity-input] no IL2CPP images were available for input API discovery");
        return None;
    }
    for image in &images {
        log::info!("[unity-input] loaded IL2CPP image: {image}");
    }

    let mut input_classes = Vec::new();
    for image in &images {
        if sdk::get_class_if_exists(image, INPUT_NAMESPACE, INPUT_CLASS).is_none() {
            continue;
        }
        log::info!("[unity-input] found {INPUT_NAMESPACE}.{INPUT_CLASS} in {image}");
        let methods = sdk::get_class_method_signatures(image, INPUT_NAMESPACE, INPUT_CLASS)
            .unwrap_or_default();
        for (name, argument_count) in &methods {
            log::info!(
                "[unity-input] {image} {INPUT_NAMESPACE}.{INPUT_CLASS}::{name} args={argument_count}"
            );
        }
        let has_expected_methods = [
            ("get_touchCount", 0),
            ("GetMouseButton", 1),
            ("GetTouch", 1),
        ]
        .iter()
        .all(|(expected_name, expected_count)| {
            methods.iter().any(|(name, argument_count)| {
                name == expected_name && argument_count == expected_count
            })
        });
        input_classes.push((image.clone(), has_expected_methods));
    }

    if !input_classes.is_empty() {
        input_classes.sort_by_key(|(image, exact_signatures)| {
            (
                !exact_signatures,
                image != "UnityEngine.InputLegacyModule.dll",
            )
        });
        let (image, _) = input_classes.remove(0);
        log::info!("[unity-input] using legacy Unity input class from image {image}");
        return Some(image);
    }

    let mut input_system_classes = Vec::new();
    for image in &images {
        for class_name in ["InputSystem", "Touchscreen"] {
            if sdk::get_class_if_exists(image, INPUT_SYSTEM_NAMESPACE, class_name).is_none() {
                continue;
            }
            log::info!("[unity-input] found {INPUT_SYSTEM_NAMESPACE}.{class_name} in {image}");
            input_system_classes.push(format!("{INPUT_SYSTEM_NAMESPACE}.{class_name}"));
            if let Some(methods) =
                sdk::get_class_method_signatures(image, INPUT_SYSTEM_NAMESPACE, class_name)
            {
                for (name, argument_count) in methods {
                    log::info!(
                        "[unity-input] {image} {INPUT_SYSTEM_NAMESPACE}.{class_name}::{name} args={argument_count}"
                    );
                }
            }
        }
    }
    if input_system_classes.is_empty() {
        log::warn!(
            "[unity-input] UnityEngine.Input was not found; no UnityEngine.InputSystem classes \
             were found in loaded images"
        );
    } else {
        log::warn!(
            "[unity-input] UnityEngine.Input was not found; new Input System classes detected: {}",
            input_system_classes.join(", ")
        );
    }
    None
}

fn resolve_method(image_name: &str, name: &str, argument_count: i32) -> Option<*mut c_void> {
    match crate::includes::il2cpp_sdk::get_method_offset(
        image_name,
        INPUT_NAMESPACE,
        INPUT_CLASS,
        name,
        argument_count,
    ) {
        Some(address) => {
            log::info!(
                "[unity-input] resolved {image_name}!UnityEngine.Input.{name}/{argument_count} at {address:?}"
            );
            Some(address)
        }
        None => {
            log::warn!(
                "[unity-input] could not resolve {image_name}!UnityEngine.Input.{name}/{argument_count} \
                 by name"
            );
            None
        }
    }
}

fn install_hook(
    name: &str,
    address: *mut c_void,
    replacement: *mut c_void,
    original: &'static AtomicPtr<c_void>,
) {
    match unsafe {
        crate::includes::macros::hook_address_with_original(address as usize, replacement)
    } {
        Ok(original_function) => {
            original.store(original_function.as_ptr(), Ordering::Release);
            log::info!("[unity-input] installed UnityEngine.Input.{name} hook at {address:?}");
        }
        Err(error) => {
            log::warn!("[unity-input] failed to install UnityEngine.Input.{name} hook: {error}");
        }
    }
}

unsafe extern "C" fn hooked_get_touch_count() -> i32 {
    let original = ORIGINAL_GET_TOUCH_COUNT.load(Ordering::Acquire);
    if original.is_null() {
        log::error!("[unity-input] get_touchCount original function is unavailable");
        return 0;
    }
    let original: GetTouchCountFn = unsafe { std::mem::transmute(original) };
    let count = unsafe { original() };
    if count <= 0 {
        return count;
    }

    crate::imgui_api::begin_unity_touch();
    let touch_method = GET_TOUCH_METHOD.load(Ordering::Acquire);
    let touch_method_info = GET_TOUCH_METHOD_INFO.load(Ordering::Acquire);
    if touch_method.is_null() || touch_method_info.is_null() {
        log::error!("[unity-input] GetTouch method is unavailable");
        return count;
    }
    let get_touch: GetTouchFn = unsafe { std::mem::transmute(touch_method) };
    let touch = unsafe { get_touch(0, touch_method_info) };
    if crate::imgui_api::process_unity_touch(touch.phase, touch.position[0], touch.position[1]) {
        0
    } else {
        count
    }
}

unsafe extern "C" fn hooked_get_mouse_button(button: i32) -> bool {
    let original = ORIGINAL_GET_MOUSE_BUTTON.load(Ordering::Acquire);
    if original.is_null() {
        log::error!("[unity-input] GetMouseButton original function is unavailable");
        return false;
    }
    if crate::imgui_api::unity_input_wants_capture_mouse() {
        return false;
    }
    let original: GetMouseButtonFn = unsafe { std::mem::transmute(original) };
    unsafe { original(button) }
}
