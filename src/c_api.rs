use crate::hooks;
use crate::imgui_api::platform::android::{TouchEvent, TouchPoint};
use std::ffi::c_char;
use std::slice;

const MAX_ACTIVE_POINTERS: usize = 32;
const MAX_COMMITTED_TEXT_UTF16_UNITS: usize = 64 * 1024;

pub const STATUS_OK: i32 = 0;
pub const STATUS_TOUCH_CAPTURED: i32 = 1;
pub const STATUS_TOUCH_PASSTHROUGH: i32 = 2;
pub const ERROR_INVALID_ARGUMENT: i32 = -1;
pub const ERROR_INITIALIZATION_FAILED: i32 = -2;
pub const ERROR_RENDER_UNAVAILABLE: i32 = -3;
pub const ERROR_OPERATION_FAILED: i32 = -4;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CheatLibraryRsTouchPoint {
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

#[no_mangle]
pub extern "C" fn cheat_library_rs_initialize() -> i32 {
    if hooks::initialize() {
        STATUS_OK
    } else {
        log::error!("Generic native library initialization failed");
        ERROR_INITIALIZATION_FAILED
    }
}

#[no_mangle]
pub extern "C" fn cheat_library_rs_shutdown() -> i32 {
    if hooks::shutdown() {
        STATUS_OK
    } else {
        ERROR_OPERATION_FAILED
    }
}

#[no_mangle]
pub extern "C" fn cheat_library_rs_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
}

#[no_mangle]
pub extern "C" fn cheat_library_rs_save_menu_config(volume_shortcut: bool, hide_icon: bool) -> i32 {
    let config = crate::config::MenuConfig {
        volume_shortcut,
        hide_icon,
        examples: [false; 10],
    };
    match crate::config::save_menu_config(&config) {
        Ok(()) => STATUS_OK,
        Err(error) => {
            log::warn!("Unable to save menu config through C ABI: {error}");
            ERROR_OPERATION_FAILED
        }
    }
}

#[no_mangle]
pub extern "C" fn cheat_library_rs_load_menu_config(
    volume_shortcut: *mut bool,
    hide_icon: *mut bool,
) -> i32 {
    if volume_shortcut.is_null() || hide_icon.is_null() {
        return ERROR_INVALID_ARGUMENT;
    }
    match crate::config::load_menu_config() {
        Ok(config) => unsafe {
            *volume_shortcut = config.volume_shortcut;
            *hide_icon = config.hide_icon;
            STATUS_OK
        },
        Err(error) => {
            log::warn!("Unable to load menu config through C ABI: {error}");
            ERROR_OPERATION_FAILED
        }
    }
}

#[no_mangle]
pub extern "C" fn cheat_library_rs_delete_menu_config() -> i32 {
    match crate::config::delete_menu_config() {
        Ok(()) => STATUS_OK,
        Err(error) => {
            log::warn!("Unable to delete menu config through C ABI: {error}");
            ERROR_OPERATION_FAILED
        }
    }
}

#[no_mangle]
pub extern "C" fn cheat_library_rs_open_url(url: *const c_char) -> i32 {
    if url.is_null() {
        return ERROR_INVALID_ARGUMENT;
    }
    let url = match unsafe { std::ffi::CStr::from_ptr(url) }.to_str() {
        Ok(url) => url,
        Err(_) => return ERROR_INVALID_ARGUMENT,
    };
    match crate::includes::open_url(url) {
        Ok(()) => STATUS_OK,
        Err(error) => {
            log::warn!("Unable to open URL through C ABI: {error}");
            ERROR_OPERATION_FAILED
        }
    }
}

#[cfg(feature = "substrate")]
#[no_mangle]
pub extern "C" fn cheat_library_rs_substrate_available() -> i32 {
    i32::from(crate::includes::substrate::available())
}

#[cfg(feature = "substrate")]
#[no_mangle]
pub unsafe extern "C" fn cheat_library_rs_substrate_hook(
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

#[no_mangle]
pub extern "C" fn cheat_library_rs_initialize_imgui_overlay(density: f32) -> i32 {
    if hooks::initialize_render(density) {
        STATUS_OK
    } else {
        ERROR_RENDER_UNAVAILABLE
    }
}

#[no_mangle]
pub extern "C" fn cheat_library_rs_render_imgui_overlay(width: i32, height: i32) -> i32 {
    if width <= 0 || height <= 0 {
        return ERROR_INVALID_ARGUMENT;
    }
    if hooks::render(width, height) {
        STATUS_OK
    } else {
        ERROR_RENDER_UNAVAILABLE
    }
}

#[no_mangle]
pub extern "C" fn cheat_library_rs_shutdown_imgui_overlay() -> i32 {
    if hooks::shutdown_render() {
        STATUS_OK
    } else {
        ERROR_OPERATION_FAILED
    }
}

/// Returns the most recently published ImGui text-input request.
#[no_mangle]
pub extern "C" fn cheat_library_rs_wants_text_input() -> i32 {
    i32::from(crate::imgui_api::frame::wants_text_input())
}

/// For Move, `pointers` contains every active pointer. For PointerUp, it
/// contains every pointer in the MotionEvent, including the lifted pointer.
///
/// # Safety
/// If `pointer_count` is nonzero, `pointers` must reference that many readable
/// `CheatLibraryRsTouchPoint` values for the duration of this call.
#[no_mangle]
pub unsafe extern "C" fn cheat_library_rs_touch_event(
    action: i32,
    pointer_id: i32,
    x: f32,
    y: f32,
    pointers: *const CheatLibraryRsTouchPoint,
    pointer_count: usize,
) -> i32 {
    let Some(action) = decode_android_touch_action(action) else {
        log::warn!("Rejecting unknown C ABI touch action: {action}");
        queue_touch_cancellation();
        return ERROR_INVALID_ARGUMENT;
    };

    match action {
        AndroidTouchAction::Down => dispatch_touch_event(TouchEvent::Down(TouchPoint::new(
            pointer_id, x, y,
        ))),
        AndroidTouchAction::PointerDown => dispatch_touch_event(TouchEvent::PointerDown(
            TouchPoint::new(pointer_id, x, y),
        )),
        AndroidTouchAction::Move => {
            let points = match unsafe { read_touch_points(pointers, pointer_count) } {
                Ok(points) => points,
                Err(error) => {
                    log::warn!("Rejecting malformed C ABI touch event: {error}");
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
                Err(error) => {
                    log::warn!("Rejecting malformed C ABI touch event: {error}");
                    queue_touch_cancellation();
                    return ERROR_INVALID_ARGUMENT;
                }
            };
            let remaining = match without_lifted_pointer(points, pointer_id) {
                Ok(remaining) => remaining,
                Err(error) => {
                    log::warn!("Rejecting malformed C ABI touch event: {error}");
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
#[no_mangle]
pub unsafe extern "C" fn cheat_library_rs_queue_committed_text_utf16(
    text: *const u16,
    length: usize,
) -> i32 {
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
        Err(crate::imgui_api::AndroidInputError::TextQueueFull) => {
            log::warn!("Committed Android text queue is full");
            ERROR_OPERATION_FAILED
        }
        Err(error) => {
            log::warn!("Unable to queue committed Android text: {error}");
            ERROR_OPERATION_FAILED
        }
    }
}

fn dispatch_touch_event(event: TouchEvent<'_>) -> i32 {
    match hooks::queue_touch_event(event) {
        Ok(true) => STATUS_TOUCH_CAPTURED,
        Ok(false) => STATUS_TOUCH_PASSTHROUGH,
        Err(error) => {
            log::warn!("C ABI touch event was not queued: {error}");
            ERROR_OPERATION_FAILED
        }
    }
}

fn queue_touch_cancellation() {
    if let Err(error) = hooks::queue_touch_event(TouchEvent::Cancel) {
        log::warn!("Unable to cancel C ABI touch stream: {error}");
    }
}

unsafe fn read_touch_points(
    pointers: *const CheatLibraryRsTouchPoint,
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
    use super::{
        decode_android_touch_action, without_lifted_pointer, AndroidTouchAction,
    };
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
