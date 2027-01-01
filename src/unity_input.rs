//! Discovers legacy Unity input methods and installs only the needed hooks.
//! `get_touchCount` samples `GetTouch(0)` directly; touch phases and coordinates
//! become queued Android-style events, never direct ImGui calls on Unity's thread.
use crate::imgui_api::platform::android::{TouchEvent, TouchPoint};
use crate::includes::il2cpp_sdk as sdk;
use crate::includes::tools::obfuscation::obfstr;
use std::ffi::c_void;
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};
use std::sync::{Mutex, MutexGuard};

const INPUT_NAMESPACE: &str = "UnityEngine";
const INPUT_CLASS: &str = "Input";

const TOUCH_PHASE_BEGAN: i32 = 0;
const TOUCH_PHASE_MOVED: i32 = 1;
const TOUCH_PHASE_STATIONARY: i32 = 2;
const TOUCH_PHASE_ENDED: i32 = 3;
const TOUCH_PHASE_CANCELED: i32 = 4;

static ORIGINAL_GET_TOUCH_COUNT: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static ORIGINAL_GET_MOUSE_BUTTON: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static GET_TOUCH_METHOD: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static GET_TOUCH_METHOD_INFO: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static UNITY_INPUT_INITIALIZED: AtomicBool = AtomicBool::new(false);
static HOOK_INSTALL_LOCK: Mutex<()> = Mutex::new(());
static TOUCH_TRACKER: Mutex<UnityTouchTracker> = Mutex::new(UnityTouchTracker::new());
static INVALID_SURFACE_DIMENSIONS_LOGGED: AtomicBool = AtomicBool::new(false);

type GetTouchCountFn = unsafe extern "C" fn(*const c_void) -> i32;
type GetMouseButtonFn = unsafe extern "C" fn(i32, *const c_void) -> bool;
type GetTouchFn = unsafe extern "C" fn(i32, *const c_void) -> UnityTouch;

#[repr(C)]
#[derive(Clone, Copy)]
struct UnityTouch {
    finger_id: i32,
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

#[derive(Clone, Copy, Debug, PartialEq)]
enum UnityTouchEvent {
    Down(TouchPoint),
    Move(TouchPoint),
    Up(TouchPoint),
    Cancel,
    Replace(TouchPoint),
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct UnityTouchSample {
    phase: i32,
    point: TouchPoint,
}

struct UnityTouchTracker {
    active_finger: Option<i32>,
    last_sample: Option<UnityTouchSample>,
    last_captured: bool,
    draining: bool,
}

impl UnityTouchTracker {
    const fn new() -> Self {
        Self {
            active_finger: None,
            last_sample: None,
            last_captured: false,
            draining: false,
        }
    }

    fn process(&mut self, phase: i32, point: TouchPoint) -> Option<UnityTouchEvent> {
        if self.draining {
            return None;
        }

        let sample = UnityTouchSample { phase, point };
        if self.last_sample.is_some_and(|last| {
            last.phase == phase
                && last.point.pointer_id == point.pointer_id
                && (matches!(
                    phase,
                    TOUCH_PHASE_BEGAN | TOUCH_PHASE_ENDED | TOUCH_PHASE_CANCELED
                ) || last.point == point)
        }) {
            return None;
        }
        if self.active_finger.is_none() {
            self.last_captured = false;
        }

        if phase == TOUCH_PHASE_BEGAN {
            if self.active_finger == Some(point.pointer_id) {
                self.last_sample = Some(sample);
                return None;
            }
            if self.active_finger.is_some() {
                self.active_finger = Some(point.pointer_id);
                self.last_sample = Some(sample);
                return Some(UnityTouchEvent::Replace(point));
            }
            self.active_finger = Some(point.pointer_id);
            self.last_sample = Some(sample);
            return Some(UnityTouchEvent::Down(point));
        }

        self.last_sample = Some(sample);
        if self.active_finger != Some(point.pointer_id) {
            if self.active_finger.is_some() {
                self.active_finger = None;
                self.last_sample = None;
                self.draining = true;
                return Some(UnityTouchEvent::Cancel);
            }
            return None;
        }

        match phase {
            TOUCH_PHASE_MOVED | TOUCH_PHASE_STATIONARY => Some(UnityTouchEvent::Move(point)),
            TOUCH_PHASE_ENDED => {
                self.active_finger = None;
                Some(UnityTouchEvent::Up(point))
            }
            TOUCH_PHASE_CANCELED => {
                self.active_finger = None;
                Some(UnityTouchEvent::Cancel)
            }
            _ => {
                self.active_finger = None;
                self.last_sample = None;
                Some(UnityTouchEvent::Cancel)
            }
        }
    }

    fn cancel(&mut self) -> Option<UnityTouchEvent> {
        if self.draining {
            self.reset();
            return None;
        }
        if self.active_finger.take().is_some() {
            self.last_sample = None;
            Some(UnityTouchEvent::Cancel)
        } else {
            None
        }
    }

    fn reset(&mut self) {
        self.active_finger = None;
        self.last_sample = None;
        self.last_captured = false;
        self.draining = false;
    }
}

pub(crate) fn initialize() -> Result<(), String> {
    let _install_guard = HOOK_INSTALL_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if UNITY_INPUT_INITIALIZED.load(Ordering::Acquire) {
        return Ok(());
    }
    let _il2cpp_thread = sdk::attach_current_thread()?;
    if !sdk::is_il2cpp_ready() {
        return Err("IL2CPP runtime is not ready".to_owned());
    }

    let input_image = find_input_image().ok_or_else(|| {
        "UnityEngine.Input class was not found in loaded IL2CPP images".to_owned()
    })?;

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

    if let Some(address) =
        mouse_button.filter(|_| ORIGINAL_GET_MOUSE_BUTTON.load(Ordering::Acquire).is_null())
    {
        let _ = install_hook(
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
        if ORIGINAL_GET_TOUCH_COUNT.load(Ordering::Acquire).is_null() {
            install_hook(
                "get_touchCount",
                count_address,
                hooked_get_touch_count as *const () as *mut c_void,
                &ORIGINAL_GET_TOUCH_COUNT,
            )?;
        }
    } else {
        let mut missing = Vec::new();
        if touch_count.is_none() {
            missing.push("get_touchCount method");
        }
        if get_touch.is_none() {
            missing.push("GetTouch method");
        }
        if get_touch_info.is_none() {
            missing.push("GetTouch metadata");
        }
        return Err(format!(
            "required UnityEngine.Input members could not be resolved: {}",
            missing.join(", ")
        ));
    }

    UNITY_INPUT_INITIALIZED.store(true, Ordering::Release);
    Ok(())
}

fn find_input_image() -> Option<String> {
    let images = sdk::get_loaded_image_names();
    if images.is_empty() {
        log::warn!("[unity-input] no loaded IL2CPP images were available for class discovery");
        return None;
    }

    let mut input_classes = Vec::new();
    for image in &images {
        if sdk::get_class_if_exists(image, INPUT_NAMESPACE, INPUT_CLASS).is_none() {
            continue;
        }
        let Some(methods) = sdk::get_class_method_signatures(image, INPUT_NAMESPACE, INPUT_CLASS)
        else {
            log::warn!(
                "[unity-input] found {}.{} in {image}, but its method signatures are unavailable",
                INPUT_NAMESPACE,
                INPUT_CLASS
            );
            input_classes.push((image.clone(), false));
            continue;
        };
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
        return Some(image);
    }

    log::warn!(
        "[unity-input] class {}.{} was not found in {} loaded IL2CPP images",
        INPUT_NAMESPACE,
        INPUT_CLASS,
        images.len()
    );
    None
}

fn resolve_method(image_name: &str, name: &str, argument_count: i32) -> Option<*mut c_void> {
    crate::includes::il2cpp_sdk::get_method_offset(
        image_name,
        INPUT_NAMESPACE,
        INPUT_CLASS,
        name,
        argument_count,
    )
}

fn install_hook(
    name: &str,
    address: *mut c_void,
    replacement: *mut c_void,
    original: &'static AtomicPtr<c_void>,
) -> Result<(), String> {
    match unsafe {
        crate::includes::macros::hook_address_with_original(address as usize, replacement)
    } {
        Ok(original_function) => {
            original.store(original_function.as_ptr(), Ordering::Release);
            Ok(())
        }
        Err(error) => {
            let error = error.to_string();
            log::error!(
                "{} {}: {error}",
                obfstr!("[unity-input] failed to install UnityEngine.Input hook"),
                name
            );
            Err(format!("failed to install {name} hook: {error}"))
        }
    }
}

unsafe extern "C" fn hooked_get_touch_count(method_info: *const c_void) -> i32 {
    let original = load_original(&ORIGINAL_GET_TOUCH_COUNT);
    if original.is_null() {
        log::error!(
            "{}",
            obfstr!("[unity-input] get_touchCount original function is unavailable")
        );
        return 0;
    }
    let original: GetTouchCountFn = unsafe { std::mem::transmute(original) };
    let count = unsafe { original(method_info) };
    let height = crate::hooks::surface_height();
    let wants_capture = crate::imgui_api::unity_input_wants_capture_mouse();
    if count <= 0 {
        cancel_unity_touch();
        return if wants_capture { 0 } else { count };
    }

    let touch_method = GET_TOUCH_METHOD.load(Ordering::Acquire);
    let touch_method_info = GET_TOUCH_METHOD_INFO.load(Ordering::Acquire);
    if touch_method.is_null() || touch_method_info.is_null() {
        log::error!(
            "{}",
            obfstr!("[unity-input] GetTouch method or metadata is unavailable")
        );
        cancel_unity_touch();
        return if wants_capture { 0 } else { count };
    }
    let get_touch: GetTouchFn = unsafe { std::mem::transmute(touch_method) };
    let touch = unsafe { get_touch(0, touch_method_info) };
    if height <= 0 {
        if !INVALID_SURFACE_DIMENSIONS_LOGGED.swap(true, Ordering::AcqRel) {
            log::error!("[unity-input] dropping touch sample: invalid surface_height={height}");
        }
        cancel_unity_touch();
        return if wants_capture { 0 } else { count };
    }
    let point = TouchPoint::new(
        touch.finger_id,
        touch.position[0],
        height as f32 - touch.position[1],
    );
    let processed = process_unity_touch(touch.phase, point);
    if processed || wants_capture {
        0
    } else {
        count
    }
}

fn process_unity_touch(phase: i32, point: TouchPoint) -> bool {
    let mut tracker = lock_touch_tracker();
    let event = tracker.process(phase, point);
    let Some(event) = event else {
        return tracker.last_captured;
    };
    match queue_unity_touch_event(event) {
        Ok(captured) => {
            tracker.last_captured = captured;
            captured
        }
        Err(error) => {
            log::error!(
                "{}: {}",
                obfstr!("[unity-input] failed to queue touch event"),
                error
            );
            tracker.reset();
            false
        }
    }
}

fn cancel_unity_touch() {
    let mut tracker = lock_touch_tracker();
    let Some(event) = tracker.cancel() else {
        return;
    };
    match queue_unity_touch_event(event) {
        Ok(captured) => tracker.last_captured = captured,
        Err(error) => {
            log::error!(
                "{}: {}",
                obfstr!("[unity-input] failed to queue touch cancellation"),
                error
            );
            tracker.reset();
        }
    }
}

fn queue_unity_touch_event(event: UnityTouchEvent) -> Result<bool, String> {
    match event {
        UnityTouchEvent::Down(point) => crate::hooks::queue_touch_event(TouchEvent::Down(point)),
        UnityTouchEvent::Move(point) => {
            crate::hooks::queue_touch_event(TouchEvent::Move(std::slice::from_ref(&point)))
        }
        UnityTouchEvent::Up(point) => crate::hooks::queue_touch_event(TouchEvent::Up {
            pointer: point,
            remaining: &[],
        }),
        UnityTouchEvent::Cancel => crate::hooks::queue_touch_event(TouchEvent::Cancel),
        UnityTouchEvent::Replace(point) => {
            crate::hooks::queue_touch_event(TouchEvent::Cancel)?;
            crate::hooks::queue_touch_event(TouchEvent::Down(point))
        }
    }
}

fn lock_touch_tracker() -> MutexGuard<'static, UnityTouchTracker> {
    TOUCH_TRACKER
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

pub(crate) fn reset_touch_state() {
    lock_touch_tracker().reset();
}

unsafe extern "C" fn hooked_get_mouse_button(button: i32, method_info: *const c_void) -> bool {
    let original = load_original(&ORIGINAL_GET_MOUSE_BUTTON);
    if original.is_null() {
        log::error!(
            "{}",
            obfstr!("[unity-input] GetMouseButton original function is unavailable")
        );
        return false;
    }
    let captured = crate::imgui_api::unity_input_wants_capture_mouse();
    if captured {
        return false;
    }
    let original: GetMouseButtonFn = unsafe { std::mem::transmute(original) };
    unsafe { original(button, method_info) }
}

fn load_original(original: &AtomicPtr<c_void>) -> *mut c_void {
    let function = original.load(Ordering::Acquire);
    if !function.is_null() {
        return function;
    }
    let _install_guard = HOOK_INSTALL_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let function = original.load(Ordering::Acquire);
    function
}

#[cfg(test)]
mod tests {
    use super::{
        UnityTouchEvent, UnityTouchTracker, TOUCH_PHASE_BEGAN, TOUCH_PHASE_CANCELED,
        TOUCH_PHASE_ENDED, TOUCH_PHASE_MOVED, TOUCH_PHASE_STATIONARY,
    };
    use crate::imgui_api::platform::android::TouchPoint;

    #[test]
    fn repeated_began_is_deduplicated_and_drag_updates_are_forwarded() {
        let mut tracker = UnityTouchTracker::new();
        let down = TouchPoint::new(5, 10.0, 20.0);
        let moved = TouchPoint::new(5, 18.0, 24.0);

        assert_eq!(
            tracker.process(TOUCH_PHASE_BEGAN, down),
            Some(UnityTouchEvent::Down(down))
        );
        assert_eq!(tracker.process(TOUCH_PHASE_BEGAN, down), None);
        assert_eq!(
            tracker.process(TOUCH_PHASE_MOVED, moved),
            Some(UnityTouchEvent::Move(moved))
        );
        assert_eq!(
            tracker.process(TOUCH_PHASE_STATIONARY, moved),
            Some(UnityTouchEvent::Move(moved))
        );
        assert_eq!(
            tracker.process(TOUCH_PHASE_ENDED, moved),
            Some(UnityTouchEvent::Up(moved))
        );
        assert_eq!(tracker.process(TOUCH_PHASE_ENDED, moved), None);
    }

    #[test]
    fn canceled_touch_releases_capture_and_allows_next_touch() {
        let mut tracker = UnityTouchTracker::new();
        let first = TouchPoint::new(5, 10.0, 20.0);
        let second = TouchPoint::new(7, 30.0, 40.0);

        assert_eq!(
            tracker.process(TOUCH_PHASE_BEGAN, first),
            Some(UnityTouchEvent::Down(first))
        );
        assert_eq!(
            tracker.process(TOUCH_PHASE_CANCELED, first),
            Some(UnityTouchEvent::Cancel)
        );
        assert_eq!(
            tracker.process(TOUCH_PHASE_BEGAN, second),
            Some(UnityTouchEvent::Down(second))
        );
    }

    #[test]
    fn changed_finger_during_motion_drains_until_all_touches_end() {
        let first = TouchPoint::new(5, 10.0, 20.0);
        let second = TouchPoint::new(7, 11.0, 21.0);

        for phase in [TOUCH_PHASE_MOVED, TOUCH_PHASE_STATIONARY] {
            let mut tracker = UnityTouchTracker::new();
            assert_eq!(
                tracker.process(TOUCH_PHASE_BEGAN, first),
                Some(UnityTouchEvent::Down(first))
            );
            tracker.last_captured = true;

            assert_eq!(
                tracker.process(phase, second),
                Some(UnityTouchEvent::Cancel)
            );
            assert!(tracker.draining);
            assert!(tracker.last_captured);
            assert_eq!(tracker.process(TOUCH_PHASE_BEGAN, second), None);
            assert_eq!(tracker.process(TOUCH_PHASE_MOVED, second), None);
            assert!(tracker.last_captured);

            assert_eq!(tracker.cancel(), None);
            assert!(!tracker.draining);
            assert!(!tracker.last_captured);
            assert_eq!(
                tracker.process(TOUCH_PHASE_BEGAN, second),
                Some(UnityTouchEvent::Down(second))
            );
        }
    }
}
