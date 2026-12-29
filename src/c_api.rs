//! Exports the library's C ABI for lifecycle, rendering, UI, and host input.
//! Borrowed Android events are validated and copied into queues rather than
//! retained past the call that receives them.
#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
use crate::hooks;
#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
use crate::imgui_api::platform::android::TouchEvent;
use crate::imgui_api::platform::android::TouchPoint;
#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
use crate::includes::tools::obfuscation::obfstr;
use std::ffi::c_char;
#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
use std::ffi::c_void;
use std::slice;

const MAX_ACTIVE_POINTERS: usize = 32;
const MAX_COMMITTED_TEXT_UTF16_UNITS: usize = 64 * 1024;

#[cfg(target_os = "android")]
const AINPUT_EVENT_TYPE_KEY: i32 = 1;
#[cfg(target_os = "android")]
const AINPUT_EVENT_TYPE_MOTION: i32 = 2;
#[cfg(target_os = "android")]
const AMOTION_EVENT_ACTION_MASK: i32 = 0xff;
#[cfg(target_os = "android")]
const AMOTION_EVENT_ACTION_POINTER_INDEX_MASK: i32 = 0xff00;
#[cfg(target_os = "android")]
const AMOTION_EVENT_ACTION_POINTER_INDEX_SHIFT: u32 = 8;
#[cfg(target_os = "android")]
const AMOTION_EVENT_TOOL_TYPE_UNKNOWN: i32 = 0;
#[cfg(target_os = "android")]
const AMOTION_EVENT_TOOL_TYPE_FINGER: i32 = 1;

#[cfg(target_os = "android")]
#[link(name = "android")]
extern "C" {
    fn AInputEvent_getType(event: *const c_void) -> i32;
    fn AKeyEvent_getKeyCode(event: *const c_void) -> i32;
    fn AKeyEvent_getScanCode(event: *const c_void) -> i32;
    fn AKeyEvent_getAction(event: *const c_void) -> i32;
    fn AKeyEvent_getMetaState(event: *const c_void) -> i32;
    fn AMotionEvent_getAction(event: *const c_void) -> i32;
    fn AMotionEvent_getPointerCount(event: *const c_void) -> i32;
    fn AMotionEvent_getPointerId(event: *const c_void, pointer_index: usize) -> i32;
    fn AMotionEvent_getToolType(event: *const c_void, pointer_index: usize) -> i32;
    fn AMotionEvent_getX(event: *const c_void, pointer_index: usize) -> f32;
    fn AMotionEvent_getY(event: *const c_void, pointer_index: usize) -> f32;
}

pub const STATUS_OK: i32 = 0;
pub const STATUS_TOUCH_CAPTURED: i32 = 1;
pub const STATUS_TOUCH_PASSTHROUGH: i32 = 2;
pub const STATUS_INPUT_HANDLED: i32 = 3;
pub const STATUS_INPUT_IGNORED: i32 = 4;
pub const ERROR_INVALID_ARGUMENT: i32 = -1;
pub const ERROR_INITIALIZATION_FAILED: i32 = -2;
pub const ERROR_RENDER_UNAVAILABLE: i32 = -3;
pub const ERROR_OPERATION_FAILED: i32 = -4;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CAbiTouchPoint {
    pub pointer_id: i32,
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AndroidTouchAction {
    Down,
    PointerDown,
    Move,
    Up,
    PointerUp,
    Cancel,
}

#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
#[no_mangle]
pub extern "C" fn cognac_initialize() -> i32 {
    if hooks::initialize() {
        STATUS_OK
    } else {
        log::error!(
            "{}",
            obfstr!("Generic native library initialization failed")
        );
        ERROR_INITIALIZATION_FAILED
    }
}

#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
#[no_mangle]
pub extern "C" fn cognac_shutdown() -> i32 {
    if hooks::shutdown() {
        STATUS_OK
    } else {
        ERROR_OPERATION_FAILED
    }
}

#[cfg_attr(
    not(all(feature = "host-tests", not(target_os = "android"))),
    no_mangle
)]
pub extern "C" fn cognac_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
}

#[cfg_attr(
    not(all(feature = "host-tests", not(target_os = "android"))),
    no_mangle
)]
pub extern "C" fn cognac_save_menu_config(volume_shortcut: bool, hide_icon: bool) -> i32 {
    let config = crate::config::MenuConfig {
        volume_shortcut,
        hide_icon,
        examples: [false; 10],
    };
    match crate::config::save_menu_config(&config) {
        Ok(()) => STATUS_OK,
        Err(_) => ERROR_OPERATION_FAILED,
    }
}

#[cfg_attr(
    not(all(feature = "host-tests", not(target_os = "android"))),
    no_mangle
)]
pub extern "C" fn cognac_load_menu_config(volume_shortcut: *mut bool, hide_icon: *mut bool) -> i32 {
    if volume_shortcut.is_null() || hide_icon.is_null() {
        return ERROR_INVALID_ARGUMENT;
    }
    match crate::config::load_menu_config() {
        Ok(config) => unsafe {
            *volume_shortcut = config.volume_shortcut;
            *hide_icon = config.hide_icon;
            STATUS_OK
        },
        Err(_) => ERROR_OPERATION_FAILED,
    }
}

#[cfg_attr(
    not(all(feature = "host-tests", not(target_os = "android"))),
    no_mangle
)]
pub extern "C" fn cognac_delete_menu_config() -> i32 {
    match crate::config::delete_menu_config() {
        Ok(()) => STATUS_OK,
        Err(_) => ERROR_OPERATION_FAILED,
    }
}

#[cfg_attr(
    not(all(feature = "host-tests", not(target_os = "android"))),
    no_mangle
)]
pub extern "C" fn cognac_open_url(url: *const c_char) -> i32 {
    if url.is_null() {
        return ERROR_INVALID_ARGUMENT;
    }
    let url = match unsafe { std::ffi::CStr::from_ptr(url) }.to_str() {
        Ok(url) => url,
        Err(_) => return ERROR_INVALID_ARGUMENT,
    };
    match crate::includes::open_url(url) {
        Ok(()) => STATUS_OK,
        Err(_) => ERROR_OPERATION_FAILED,
    }
}

#[cfg(feature = "substrate")]
#[cfg_attr(
    not(all(feature = "host-tests", not(target_os = "android"))),
    no_mangle
)]
pub extern "C" fn cognac_substrate_available() -> i32 {
    i32::from(crate::includes::substrate::available())
}

#[cfg(feature = "substrate")]
#[cfg_attr(
    not(all(feature = "host-tests", not(target_os = "android"))),
    no_mangle
)]
pub unsafe extern "C" fn cognac_substrate_hook(
    target: *mut std::ffi::c_void,
    replacement: *mut std::ffi::c_void,
    original: *mut *mut std::ffi::c_void,
) -> i32 {
    if target.is_null() || replacement.is_null() || original.is_null() {
        return ERROR_INVALID_ARGUMENT;
    }
    match crate::includes::substrate::hook_function(target, replacement) {
        Some(function) => {
            unsafe {
                *original = function;
            }
            STATUS_OK
        }
        None => ERROR_OPERATION_FAILED,
    }
}

#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
#[no_mangle]
pub extern "C" fn cognac_initialize_imgui_overlay(density: f32) -> i32 {
    if hooks::initialize_render(density) {
        STATUS_OK
    } else {
        ERROR_RENDER_UNAVAILABLE
    }
}

#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
#[no_mangle]
pub extern "C" fn cognac_render_imgui_overlay(width: i32, height: i32) -> i32 {
    if width <= 0 || height <= 0 {
        return ERROR_INVALID_ARGUMENT;
    }
    if hooks::render(width, height) {
        STATUS_OK
    } else {
        ERROR_RENDER_UNAVAILABLE
    }
}

#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
#[no_mangle]
pub extern "C" fn cognac_shutdown_imgui_overlay() -> i32 {
    if hooks::shutdown_render() {
        STATUS_OK
    } else {
        ERROR_OPERATION_FAILED
    }
}

/// Returns the most recently published ImGui text-input request.
#[cfg_attr(
    not(all(feature = "host-tests", not(target_os = "android"))),
    no_mangle
)]
pub extern "C" fn cognac_wants_text_input() -> i32 {
    i32::from(crate::imgui_api::frame::wants_text_input())
}

/// Registers a callback for ImGui text-input visibility transitions.
///
/// Callbacks run serially on whichever thread drains pending transitions; this
/// may be a frame, EGL-hook, or lifecycle caller. Android hosts must enqueue UI
/// work and reread `wants_text_input()` on the UI thread before applying
/// visibility changes. Callbacks must return promptly and must not unwind
/// across the C ABI. Returns the initial requested visibility; apply it on the
/// UI thread before processing queued UI updates. Keep callback code loaded
/// while registered or potentially in flight.
#[cfg_attr(
    not(all(feature = "host-tests", not(target_os = "android"))),
    no_mangle
)]
pub extern "C" fn cognac_set_soft_keyboard_visibility_callback(
    callback: Option<extern "C" fn(bool)>,
) -> i32 {
    i32::from(crate::imgui_api::frame::set_text_input_callback(callback))
}

/// Copies a borrowed Android NDK key or touch event into the render-thread
/// input queue. It is safe to call synchronously from Android's input thread;
/// events are delivered to ImGui before the next `NewFrame`.
///
/// # Safety
/// `event` must point to a valid `AInputEvent` that remains valid for this call.
#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
#[no_mangle]
pub unsafe extern "C" fn cognac_handle_android_input_event(event: *mut c_void) -> i32 {
    if event.is_null() {
        return ERROR_INVALID_ARGUMENT;
    }
    if !hooks::input_is_ready() {
        return STATUS_INPUT_IGNORED;
    }
    #[cfg(target_os = "android")]
    {
        unsafe { queue_native_android_input_event(event) }
    }
    #[cfg(not(target_os = "android"))]
    {
        STATUS_INPUT_IGNORED
    }
}

#[cfg(target_os = "android")]
unsafe fn queue_native_android_input_event(event: *mut c_void) -> i32 {
    match unsafe { AInputEvent_getType(event) } {
        AINPUT_EVENT_TYPE_KEY => {
            let key_code = unsafe { AKeyEvent_getKeyCode(event) };
            if !crate::imgui_api::platform::android::is_android_key_code_supported(key_code) {
                return STATUS_INPUT_IGNORED;
            }
            let scan_code = unsafe { AKeyEvent_getScanCode(event) };
            let action = unsafe { AKeyEvent_getAction(event) };
            let meta_state = unsafe { AKeyEvent_getMetaState(event) };
            match crate::imgui_api::platform::android::queue_android_key_event(
                key_code, scan_code, action, meta_state,
            ) {
                Ok(()) => STATUS_INPUT_HANDLED,
                Err(crate::imgui_api::AndroidInputError::ContextUnavailable) => {
                    STATUS_INPUT_IGNORED
                }
                Err(_) => ERROR_OPERATION_FAILED,
            }
        }
        AINPUT_EVENT_TYPE_MOTION => unsafe { queue_native_motion_event(event) },
        _ => STATUS_INPUT_IGNORED,
    }
}

#[cfg(target_os = "android")]
unsafe fn queue_native_motion_event(event: *mut c_void) -> i32 {
    let packed_action = unsafe { AMotionEvent_getAction(event) };
    let action = packed_action & AMOTION_EVENT_ACTION_MASK;
    if action == 3 {
        return unsafe { cognac_touch_event(action, 0, 0.0, 0.0, std::ptr::null(), 0) };
    }
    if !matches!(action, 0 | 1 | 2 | 5 | 6) {
        return STATUS_INPUT_IGNORED;
    }

    let pointer_count = unsafe { AMotionEvent_getPointerCount(event) };
    let pointer_index = ((packed_action & AMOTION_EVENT_ACTION_POINTER_INDEX_MASK)
        >> AMOTION_EVENT_ACTION_POINTER_INDEX_SHIFT) as usize;
    if pointer_count <= 0
        || pointer_count as usize > MAX_ACTIVE_POINTERS
        || pointer_index >= pointer_count as usize
    {
        return ERROR_INVALID_ARGUMENT;
    }
    let tool_type = unsafe { AMotionEvent_getToolType(event, pointer_index) };
    if !matches!(
        tool_type,
        AMOTION_EVENT_TOOL_TYPE_UNKNOWN | AMOTION_EVENT_TOOL_TYPE_FINGER
    ) {
        return STATUS_INPUT_IGNORED;
    }

    let mut pointers = Vec::with_capacity(pointer_count as usize);
    for index in 0..pointer_count as usize {
        pointers.push(CAbiTouchPoint {
            pointer_id: unsafe { AMotionEvent_getPointerId(event, index) },
            x: unsafe { AMotionEvent_getX(event, index) },
            y: unsafe { AMotionEvent_getY(event, index) },
        });
    }
    let pointer = pointers[pointer_index];
    let (pointer_array, array_len) = if matches!(action, 2 | 6) {
        (pointers.as_ptr(), pointers.len())
    } else {
        (std::ptr::null(), 0)
    };
    unsafe {
        cognac_touch_event(
            action,
            pointer.pointer_id,
            pointer.x,
            pointer.y,
            pointer_array,
            array_len,
        )
    }
}

/// For Move, `pointers` contains every active pointer. For PointerUp, it
/// contains every pointer in the MotionEvent, including the lifted pointer.
///
/// # Safety
/// If `pointer_count` is nonzero, `pointers` must reference that many readable
/// `CAbiTouchPoint` values for the duration of this call.
#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
#[no_mangle]
pub unsafe extern "C" fn cognac_touch_event(
    action: i32,
    pointer_id: i32,
    x: f32,
    y: f32,
    pointers: *const CAbiTouchPoint,
    pointer_count: usize,
) -> i32 {
    let Some(action) = decode_android_touch_action(action) else {
        queue_touch_cancellation();
        return ERROR_INVALID_ARGUMENT;
    };

    match action {
        AndroidTouchAction::Down => {
            dispatch_touch_event(TouchEvent::Down(TouchPoint::new(pointer_id, x, y)))
        }
        AndroidTouchAction::PointerDown => {
            dispatch_touch_event(TouchEvent::PointerDown(TouchPoint::new(pointer_id, x, y)))
        }
        AndroidTouchAction::Move => {
            let points = match unsafe { read_touch_points(pointers, pointer_count) } {
                Ok(points) => points,
                Err(_) => {
                    queue_touch_cancellation();
                    return ERROR_INVALID_ARGUMENT;
                }
            };
            dispatch_touch_event(TouchEvent::Move(&points))
        }
        AndroidTouchAction::Up => dispatch_touch_event(TouchEvent::Up {
            pointer: TouchPoint::new(pointer_id, x, y),
            remaining: &[],
        }),
        AndroidTouchAction::PointerUp => {
            let points = match unsafe { read_touch_points(pointers, pointer_count) } {
                Ok(points) => points,
                Err(_) => {
                    queue_touch_cancellation();
                    return ERROR_INVALID_ARGUMENT;
                }
            };
            let remaining = match without_lifted_pointer(points, pointer_id) {
                Ok(remaining) => remaining,
                Err(_) => {
                    queue_touch_cancellation();
                    return ERROR_INVALID_ARGUMENT;
                }
            };
            dispatch_touch_event(TouchEvent::PointerUp {
                pointer: TouchPoint::new(pointer_id, x, y),
                remaining: &remaining,
            })
        }
        AndroidTouchAction::Cancel => dispatch_touch_event(TouchEvent::Cancel),
    }
}

/// Queues committed UTF-16 text from an Android IME for the next ImGui frame.
///
/// # Safety
/// If `length` is nonzero, `text` must point to `length` readable UTF-16 code
/// units for the duration of this call.
#[cfg_attr(
    not(all(feature = "host-tests", not(target_os = "android"))),
    no_mangle
)]
pub unsafe extern "C" fn cognac_queue_committed_text_utf16(text: *const u16, length: usize) -> i32 {
    if length > MAX_COMMITTED_TEXT_UTF16_UNITS {
        return ERROR_INVALID_ARGUMENT;
    }
    let text = if length == 0 {
        &[]
    } else {
        if text.is_null() {
            return ERROR_INVALID_ARGUMENT;
        }
        unsafe { slice::from_raw_parts(text, length) }
    };
    match crate::imgui_api::platform::android::queue_committed_text_utf16(text) {
        Ok(()) => STATUS_OK,
        Err(crate::imgui_api::AndroidInputError::InvalidText) => ERROR_INVALID_ARGUMENT,
        Err(_) => ERROR_OPERATION_FAILED,
    }
}

#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
fn dispatch_touch_event(event: TouchEvent<'_>) -> i32 {
    match hooks::queue_touch_event(event) {
        Ok(true) => STATUS_TOUCH_CAPTURED,
        Ok(false) => STATUS_TOUCH_PASSTHROUGH,
        Err(_) => ERROR_OPERATION_FAILED,
    }
}

#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
fn queue_touch_cancellation() {
    if let Err(error) = hooks::queue_touch_event(TouchEvent::Cancel) {
        log::error!(
            "{}: {}",
            obfstr!("Unable to cancel C ABI touch stream"),
            error
        );
    }
}

unsafe fn read_touch_points(
    pointers: *const CAbiTouchPoint,
    pointer_count: usize,
) -> Result<Vec<TouchPoint>, &'static str> {
    if pointer_count > MAX_ACTIVE_POINTERS {
        return Err("pointer count exceeds 32");
    }
    if pointer_count == 0 {
        return Ok(Vec::new());
    }
    if pointers.is_null() {
        return Err("pointer array is null");
    }

    let pointers = unsafe { slice::from_raw_parts(pointers, pointer_count) };
    Ok(pointers
        .iter()
        .map(|point| TouchPoint::new(point.pointer_id, point.x, point.y))
        .collect())
}

fn decode_android_touch_action(action: i32) -> Option<AndroidTouchAction> {
    match action & 0xff {
        0 => Some(AndroidTouchAction::Down),
        5 => Some(AndroidTouchAction::PointerDown),
        1 => Some(AndroidTouchAction::Up),
        6 => Some(AndroidTouchAction::PointerUp),
        2 => Some(AndroidTouchAction::Move),
        3 => Some(AndroidTouchAction::Cancel),
        _ => None,
    }
}

fn without_lifted_pointer(
    points: Vec<TouchPoint>,
    lifted_pointer_id: i32,
) -> Result<Vec<TouchPoint>, &'static str> {
    let mut lifted_pointer_seen = false;
    let mut remaining = Vec::with_capacity(points.len());
    for point in points {
        if point.pointer_id == lifted_pointer_id {
            if lifted_pointer_seen {
                return Err("lifted pointer ID appears more than once");
            }
            lifted_pointer_seen = true;
        } else {
            remaining.push(point);
        }
    }
    if !lifted_pointer_seen {
        return Err("lifted pointer ID is missing from the pointer list");
    }
    Ok(remaining)
}

#[cfg(test)]
mod tests {
    use super::{decode_android_touch_action, without_lifted_pointer, AndroidTouchAction};
    use crate::imgui_api::platform::android::TouchPoint;

    #[test]
    fn decodes_masked_android_pointer_actions() {
        assert_eq!(
            decode_android_touch_action(0x105),
            Some(AndroidTouchAction::PointerDown)
        );
        assert_eq!(
            decode_android_touch_action(0x206),
            Some(AndroidTouchAction::PointerUp)
        );
        assert_eq!(
            decode_android_touch_action(0),
            Some(AndroidTouchAction::Down)
        );
        assert_eq!(decode_android_touch_action(1), Some(AndroidTouchAction::Up));
        assert_eq!(
            decode_android_touch_action(2),
            Some(AndroidTouchAction::Move)
        );
        assert_eq!(
            decode_android_touch_action(3),
            Some(AndroidTouchAction::Cancel)
        );
        assert_eq!(decode_android_touch_action(4), None);
    }

    #[test]
    fn removes_lifted_pointer_from_motion_event_pointer_list() {
        let remaining = without_lifted_pointer(
            vec![TouchPoint::new(8, 1.0, 2.0), TouchPoint::new(4, 3.0, 4.0)],
            4,
        )
        .unwrap();
        assert_eq!(remaining, [TouchPoint::new(8, 1.0, 2.0)]);
    }

    #[test]
    fn rejects_duplicate_lifted_pointer_ids() {
        assert!(without_lifted_pointer(
            vec![TouchPoint::new(4, 1.0, 2.0), TouchPoint::new(4, 3.0, 4.0),],
            4,
        )
        .is_err());
    }
}
