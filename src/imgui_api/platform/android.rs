//! Adapts host and Unity input for ImGui: key/text events are buffered from host
//! threads, touch gestures are validated on the render thread, and Unity's
//! mouse-capture decision is published as an atomic snapshot.
use super::super::{context, ffi};
use std::collections::VecDeque;
use std::ffi::{c_void, CString};
use std::marker::PhantomData;
use std::ptr::NonNull;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

const MAX_PENDING_COMMITTED_TEXT_BYTES: usize = 64 * 1024;
const MAX_PENDING_ANDROID_KEY_EVENTS: usize = 256;
static PENDING_COMMITTED_TEXT: Mutex<String> = Mutex::new(String::new());
static PENDING_ANDROID_KEY_EVENTS: Mutex<VecDeque<AndroidKeyEvent>> = Mutex::new(VecDeque::new());
static UNITY_INPUT_WANTS_CAPTURE_MOUSE: AtomicBool = AtomicBool::new(false);
static FIRST_NATIVE_TOUCH_REJECTED_LOGGED: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AndroidInputError {
    NullEvent,
    ContextUnavailable,
    FrameActive,
    NativeFailure,
    InvalidPointerId,
    InvalidCoordinates,
    InvalidTouchEvent,
    ActivePointerMissing,
    InvalidText,
    TextQueueFull,
    InvalidKeyEvent,
    InputQueueFull,
}

impl std::fmt::Display for AndroidInputError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for AndroidInputError {}

/// A pointer location in display pixels, with Android's top-left origin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TouchPoint {
    pub pointer_id: i32,
    pub x: f32,
    pub y: f32,
}

impl TouchPoint {
    pub const fn new(pointer_id: i32, x: f32, y: f32) -> Self {
        Self { pointer_id, x, y }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum TouchEvent<'a> {
    Down(TouchPoint),
    PointerDown(TouchPoint),
    /// Positions for the current pointer set; order is not used to identify pointers.
    Move(&'a [TouchPoint]),
    Up {
        pointer: TouchPoint,
        /// Remaining pointers, excluding the pointer that was lifted.
        remaining: &'a [TouchPoint],
    },
    PointerUp {
        pointer: TouchPoint,
        /// Remaining pointers, excluding the pointer that was lifted.
        remaining: &'a [TouchPoint],
    },
    Cancel,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(i32)]
enum NativeTouchAction {
    Move = 0,
    Down = 1,
    Up = 2,
    Cancel = 3,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct TouchState {
    active_pointer: Option<TouchPoint>,
}

impl TouchState {
    pub(crate) fn reset(&mut self) {
        self.active_pointer = None;
    }
}

#[derive(Clone, Copy, Debug)]
struct TouchPlan {
    action: Option<NativeTouchAction>,
    position: Option<(f32, f32)>,
    next_pointer: Option<TouchPoint>,
    error: Option<AndroidInputError>,
}

pub struct AndroidInputEvent<'event> {
    raw: NonNull<c_void>,
    _event_lifetime: PhantomData<&'event c_void>,
    _thread_bound: PhantomData<Rc<()>>,
}

#[derive(Clone, Copy)]
struct AndroidKeyEvent {
    key_code: i32,
    scan_code: i32,
    action: i32,
    meta_state: i32,
}

impl<'event> AndroidInputEvent<'event> {
    /// Wraps a borrowed Android NDK `AInputEvent` without exposing its type to the UI API.
    ///
    /// # Safety
    /// `raw` must point to a valid `AInputEvent` and remain valid for `'event`.
    pub unsafe fn from_raw(raw: *mut c_void) -> Result<Self, AndroidInputError> {
        let raw = NonNull::new(raw).ok_or(AndroidInputError::NullEvent)?;
        Ok(Self {
            raw,
            _event_lifetime: PhantomData,
            _thread_bound: PhantomData,
        })
    }
}

/// Forwards one borrowed NDK keyboard, mouse, or stylus event to the backend.
///
/// On an owner-based `Context`, finger/unknown-tool touch events are filtered
/// by the backend and should instead be normalized into [`TouchEvent`] and
/// passed to [`crate::imgui_api::Context::process_touch_event`]. Call this on
/// the ImGui render thread, outside an active ImGui frame.
pub fn handle_input_event(event: AndroidInputEvent<'_>) -> Result<bool, AndroidInputError> {
    if let Some(error) =
        input_state_error(context::is_active(), super::super::frame::is_frame_active())
    {
        return Err(error);
    }
    let result = unsafe { ffi::ImGui_AndroidHandleInputEvent(event.raw.as_ptr()) };
    decode_backend_result(result)
}

pub(crate) fn is_android_key_code_supported(key_code: i32) -> bool {
    unsafe { ffi::ImGui_AndroidIsKeyCodeSupported(key_code) }
}

pub(crate) fn queue_android_key_event(
    key_code: i32,
    scan_code: i32,
    action: i32,
    meta_state: i32,
) -> Result<(), AndroidInputError> {
    if key_code < 0 || !matches!(action, 0 | 1) {
        return Err(AndroidInputError::InvalidKeyEvent);
    }
    if !context::is_active() {
        return Err(AndroidInputError::ContextUnavailable);
    }

    let mut pending = PENDING_ANDROID_KEY_EVENTS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if !context::is_active() {
        return Err(AndroidInputError::ContextUnavailable);
    }
    if pending.len() >= MAX_PENDING_ANDROID_KEY_EVENTS {
        return Err(AndroidInputError::InputQueueFull);
    }
    pending.push_back(AndroidKeyEvent {
        key_code,
        scan_code,
        action,
        meta_state,
    });
    Ok(())
}

pub(crate) fn publish_unity_input_capture() {
    UNITY_INPUT_WANTS_CAPTURE_MOUSE.store(
        unsafe { ffi::ImGui_AndroidUnityInputWantsCaptureMouse() },
        Ordering::Release,
    );
}

pub(crate) fn unity_input_wants_capture_mouse() -> bool {
    UNITY_INPUT_WANTS_CAPTURE_MOUSE.load(Ordering::Acquire)
}

pub(crate) fn clear_unity_input_capture() {
    UNITY_INPUT_WANTS_CAPTURE_MOUSE.store(false, Ordering::Release);
}

pub(crate) fn drain_android_key_events() -> Result<(), AndroidInputError> {
    if let Some(error) =
        input_state_error(context::is_active(), super::super::frame::is_frame_active())
    {
        return Err(error);
    }

    let events: Vec<_> = PENDING_ANDROID_KEY_EVENTS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .drain(..)
        .collect();
    for event in events {
        if !unsafe {
            ffi::ImGui_AndroidQueueKeyEvent(
                event.key_code,
                event.scan_code,
                event.action,
                event.meta_state,
            )
        } {
            return Err(AndroidInputError::NativeFailure);
        }
    }
    Ok(())
}

pub(crate) fn clear_pending_android_key_events() {
    PENDING_ANDROID_KEY_EVENTS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clear();
}

/// Queues UTF-8 text committed by the host IME for delivery before the next
/// ImGui frame. Requires an active context but may be called from a non-render
/// thread. NDK key events should still be forwarded separately with
/// [`handle_input_event`].
pub fn queue_committed_text(text: &str) -> Result<(), AndroidInputError> {
    if !context::is_active() {
        return Err(AndroidInputError::ContextUnavailable);
    }
    if text.contains('\0') {
        return Err(AndroidInputError::InvalidText);
    }
    if text.is_empty() {
        return Ok(());
    }

    let mut pending = PENDING_COMMITTED_TEXT
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if !context::is_active() {
        return Err(AndroidInputError::ContextUnavailable);
    }
    if pending.len().saturating_add(text.len()) > MAX_PENDING_COMMITTED_TEXT_BYTES {
        return Err(AndroidInputError::TextQueueFull);
    }
    pending.push_str(text);
    Ok(())
}

pub(crate) fn clear_committed_text() {
    PENDING_COMMITTED_TEXT
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clear();
}

pub(crate) fn queue_committed_text_utf16(text: &[u16]) -> Result<(), AndroidInputError> {
    let text = String::from_utf16(text).map_err(|_| AndroidInputError::InvalidText)?;
    queue_committed_text(&text)
}

pub(crate) fn drain_committed_text() -> Result<(), AndroidInputError> {
    if let Some(error) =
        input_state_error(context::is_active(), super::super::frame::is_frame_active())
    {
        return Err(error);
    }

    let mut pending = PENDING_COMMITTED_TEXT
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if pending.is_empty() {
        return Ok(());
    }
    let c_text = CString::new(pending.as_str()).map_err(|_| AndroidInputError::InvalidText)?;
    if !unsafe { ffi::ImGui_AndroidQueueCommittedText(c_text.as_ptr()) } {
        return Err(AndroidInputError::NativeFailure);
    }
    pending.clear();
    Ok(())
}

pub(crate) fn process_touch_event(
    generation: u64,
    state: &mut TouchState,
    event: TouchEvent<'_>,
) -> Result<(), AndroidInputError> {
    if !context::is_generation_active(generation) {
        state.reset();
        return Err(AndroidInputError::ContextUnavailable);
    }
    if super::super::frame::is_frame_active() {
        return Err(AndroidInputError::FrameActive);
    }

    let plan = plan_touch_event(state.active_pointer, event);
    if let Some(action) = plan.action {
        let (x, y) = plan.position.unwrap_or((0.0, 0.0));
        let accepted = unsafe { ffi::ImGui_AndroidQueueTouchEvent(action as i32, x, y) };
        if !accepted {
            if !FIRST_NATIVE_TOUCH_REJECTED_LOGGED.swap(true, Ordering::AcqRel) {
                log::error!(
                    "[imgui-input] native touch queue rejected action={action:?}; context and frame checks passed, so inspect Android backend initialization and Rust touch mode"
                );
            }
            return Err(AndroidInputError::NativeFailure);
        }
    }
    state.active_pointer = plan.next_pointer;
    if let Some(error) = plan.error {
        Err(error)
    } else {
        Ok(())
    }
}

fn plan_touch_event(active: Option<TouchPoint>, event: TouchEvent<'_>) -> TouchPlan {
    let ignored = |next_pointer| TouchPlan {
        action: None,
        position: None,
        next_pointer,
        error: None,
    };
    let emit = |action, point: Option<TouchPoint>, next_pointer, error| TouchPlan {
        action: Some(action),
        position: point.map(|point| (point.x, point.y)),
        next_pointer,
        error,
    };
    let cancel = |error| TouchPlan {
        action: Some(NativeTouchAction::Cancel),
        position: None,
        next_pointer: None,
        error: Some(error),
    };

    match event {
        TouchEvent::Down(point) => {
            if let Err(error) = validate_touch_point(point) {
                return TouchPlan {
                    action: None,
                    position: None,
                    next_pointer: active,
                    error: Some(error),
                };
            }
            match active {
                None => emit(NativeTouchAction::Down, Some(point), Some(point), None),
                Some(current) if current.pointer_id == point.pointer_id => {
                    emit(NativeTouchAction::Move, Some(point), Some(point), None)
                }
                Some(_) => ignored(active),
            }
        }
        TouchEvent::PointerDown(point) => {
            if let Err(error) = validate_touch_point(point) {
                return TouchPlan {
                    action: None,
                    position: None,
                    next_pointer: active,
                    error: Some(error),
                };
            }
            match active {
                None => ignored(None),
                Some(current) if current.pointer_id == point.pointer_id => {
                    cancel(AndroidInputError::InvalidTouchEvent)
                }
                Some(_) => ignored(active),
            }
        }
        TouchEvent::Move(points) => {
            let Some(current) = active else {
                return ignored(None);
            };
            match find_pointer(points, current.pointer_id) {
                Ok(Some(point)) => emit(NativeTouchAction::Move, Some(point), Some(point), None),
                Ok(None) => cancel(AndroidInputError::ActivePointerMissing),
                Err(error) => cancel(error),
            }
        }
        TouchEvent::Up { pointer, remaining } => {
            let Some(current) = active else {
                return if pointer.pointer_id < 0 {
                    TouchPlan {
                        action: None,
                        position: None,
                        next_pointer: None,
                        error: Some(AndroidInputError::InvalidPointerId),
                    }
                } else {
                    ignored(None)
                };
            };
            if let Err(error) = validate_touch_point(pointer) {
                return cancel(error);
            }
            if pointer.pointer_id != current.pointer_id || !remaining.is_empty() {
                return cancel(AndroidInputError::InvalidTouchEvent);
            }
            emit(NativeTouchAction::Up, Some(pointer), None, None)
        }
        TouchEvent::PointerUp { pointer, remaining } => {
            let Some(current) = active else {
                return if pointer.pointer_id < 0 {
                    TouchPlan {
                        action: None,
                        position: None,
                        next_pointer: None,
                        error: Some(AndroidInputError::InvalidPointerId),
                    }
                } else {
                    ignored(None)
                };
            };
            if let Err(error) = validate_touch_point(pointer) {
                return cancel(error);
            }
            match first_remaining_pointer(remaining, pointer.pointer_id) {
                Ok(Some(replacement)) if pointer.pointer_id == current.pointer_id => emit(
                    NativeTouchAction::Move,
                    Some(replacement),
                    Some(replacement),
                    None,
                ),
                Ok(Some(_)) => match find_pointer(remaining, current.pointer_id) {
                    Ok(Some(point)) => {
                        emit(NativeTouchAction::Move, Some(point), Some(point), None)
                    }
                    Ok(None) => cancel(AndroidInputError::ActivePointerMissing),
                    Err(error) => cancel(error),
                },
                Ok(None) => cancel(AndroidInputError::InvalidTouchEvent),
                Err(error) => cancel(error),
            }
        }
        TouchEvent::Cancel => match active {
            Some(_) => emit(NativeTouchAction::Cancel, None, None, None),
            None => ignored(None),
        },
    }
}

pub(crate) fn validate_touch_point(point: TouchPoint) -> Result<(), AndroidInputError> {
    if point.pointer_id < 0 {
        Err(AndroidInputError::InvalidPointerId)
    } else if !point.x.is_finite() || !point.y.is_finite() {
        Err(AndroidInputError::InvalidCoordinates)
    } else {
        Ok(())
    }
}

fn find_pointer(
    pointers: &[TouchPoint],
    pointer_id: i32,
) -> Result<Option<TouchPoint>, AndroidInputError> {
    let mut matching = pointers
        .iter()
        .copied()
        .filter(|point| point.pointer_id == pointer_id);
    let Some(point) = matching.next() else {
        return Ok(None);
    };
    if matching.next().is_some() {
        return Err(AndroidInputError::InvalidTouchEvent);
    }
    validate_touch_point(point)?;
    Ok(Some(point))
}

fn first_remaining_pointer(
    pointers: &[TouchPoint],
    excluded_id: i32,
) -> Result<Option<TouchPoint>, AndroidInputError> {
    let mut replacement = None;
    for (index, point) in pointers.iter().copied().enumerate() {
        validate_touch_point(point)?;
        if point.pointer_id == excluded_id
            || pointers[..index]
                .iter()
                .any(|previous| previous.pointer_id == point.pointer_id)
        {
            return Err(AndroidInputError::InvalidTouchEvent);
        }
        if replacement.is_none() {
            replacement = Some(point);
        }
    }
    Ok(replacement)
}

fn input_state_error(context_active: bool, frame_active: bool) -> Option<AndroidInputError> {
    if !context_active {
        Some(AndroidInputError::ContextUnavailable)
    } else if frame_active {
        Some(AndroidInputError::FrameActive)
    } else {
        None
    }
}

fn decode_backend_result(result: i32) -> Result<bool, AndroidInputError> {
    if result < 0 {
        Err(AndroidInputError::NativeFailure)
    } else {
        Ok(result != 0)
    }
}

#[cfg(test)]
mod tests {
    use super::TouchState;
    use super::{
        decode_backend_result, input_state_error, plan_touch_event, AndroidInputError,
        AndroidInputEvent, NativeTouchAction, TouchEvent, TouchPoint,
    };
    use std::ptr;

    fn apply(state: &mut TouchState, event: TouchEvent<'_>) -> super::TouchPlan {
        let plan = plan_touch_event(state.active_pointer, event);
        state.active_pointer = plan.next_pointer;
        plan
    }

    #[test]
    fn rejects_null_event_handles() {
        let event = unsafe { AndroidInputEvent::from_raw(ptr::null_mut()) };
        assert!(matches!(event, Err(AndroidInputError::NullEvent)));
    }

    #[test]
    fn maps_backend_results_without_hiding_failures() {
        assert_eq!(decode_backend_result(0), Ok(false));
        assert_eq!(decode_backend_result(1), Ok(true));
        assert_eq!(
            decode_backend_result(-1),
            Err(AndroidInputError::NativeFailure)
        );
    }

    #[test]
    fn input_is_rejected_without_context_or_during_a_frame() {
        assert_eq!(
            input_state_error(false, false),
            Some(AndroidInputError::ContextUnavailable)
        );
        assert_eq!(
            input_state_error(true, true),
            Some(AndroidInputError::FrameActive)
        );
        assert_eq!(input_state_error(true, false), None);
    }

    #[test]
    fn tracks_down_move_and_up_for_the_active_pointer() {
        let mut state = TouchState::default();
        let down = TouchPoint::new(4, 10.0, 20.0);
        let plan = apply(&mut state, TouchEvent::Down(down));
        assert_eq!(plan.action, Some(NativeTouchAction::Down));
        assert_eq!(state.active_pointer.map(|point| point.pointer_id), Some(4));

        let movement = [TouchPoint::new(2, 1.0, 2.0), TouchPoint::new(4, 30.0, 40.0)];
        let plan = apply(&mut state, TouchEvent::Move(&movement));
        assert_eq!(plan.action, Some(NativeTouchAction::Move));
        assert_eq!(plan.position, Some((30.0, 40.0)));

        let plan = apply(
            &mut state,
            TouchEvent::Up {
                pointer: TouchPoint::new(4, 35.0, 45.0),
                remaining: &[],
            },
        );
        assert_eq!(plan.action, Some(NativeTouchAction::Up));
        assert_eq!(plan.position, Some((35.0, 45.0)));
        assert!(state.active_pointer.is_none());
    }

    #[test]
    fn transfers_primary_pointer_without_releasing_mouse_button() {
        let mut state = TouchState {
            active_pointer: Some(TouchPoint::new(1, 4.0, 5.0)),
        };
        let plan = apply(
            &mut state,
            TouchEvent::PointerDown(TouchPoint::new(2, 8.0, 9.0)),
        );
        assert_eq!(plan.action, None);
        assert_eq!(state.active_pointer.map(|point| point.pointer_id), Some(1));

        let remaining = [TouchPoint::new(2, 12.0, 13.0)];
        let plan = apply(
            &mut state,
            TouchEvent::PointerUp {
                pointer: TouchPoint::new(1, 6.0, 7.0),
                remaining: &remaining,
            },
        );
        assert_eq!(plan.action, Some(NativeTouchAction::Move));
        assert_eq!(plan.position, Some((12.0, 13.0)));
        assert_eq!(state.active_pointer.map(|point| point.pointer_id), Some(2));
    }

    #[test]
    fn pointer_down_without_an_initial_down_does_not_start_a_gesture() {
        let mut state = TouchState::default();
        let plan = apply(
            &mut state,
            TouchEvent::PointerDown(TouchPoint::new(2, 8.0, 9.0)),
        );
        assert_eq!(plan.action, None);
        assert!(state.active_pointer.is_none());
    }

    #[test]
    fn secondary_pointer_up_keeps_the_primary_pressed() {
        let mut state = TouchState {
            active_pointer: Some(TouchPoint::new(1, 4.0, 5.0)),
        };
        let remaining = [TouchPoint::new(1, 10.0, 11.0)];
        let plan = apply(
            &mut state,
            TouchEvent::PointerUp {
                pointer: TouchPoint::new(2, 8.0, 9.0),
                remaining: &remaining,
            },
        );
        assert_eq!(plan.action, Some(NativeTouchAction::Move));
        assert_eq!(plan.next_pointer.map(|point| point.pointer_id), Some(1));
    }

    #[test]
    fn cancellation_and_missing_active_pointer_release_state() {
        let mut state = TouchState {
            active_pointer: Some(TouchPoint::new(1, 4.0, 5.0)),
        };
        let plan = apply(&mut state, TouchEvent::Cancel);
        assert_eq!(plan.action, Some(NativeTouchAction::Cancel));
        assert!(state.active_pointer.is_none());

        state.active_pointer = Some(TouchPoint::new(1, 4.0, 5.0));
        let plan = apply(&mut state, TouchEvent::Move(&[]));
        assert_eq!(plan.action, Some(NativeTouchAction::Cancel));
        assert_eq!(plan.error, Some(AndroidInputError::ActivePointerMissing));
        assert!(state.active_pointer.is_none());
    }

    #[test]
    fn invalid_coordinates_never_leave_the_pointer_pressed() {
        let mut state = TouchState {
            active_pointer: Some(TouchPoint::new(1, 4.0, 5.0)),
        };
        let movement = [TouchPoint::new(1, f32::NAN, 9.0)];
        let plan = apply(&mut state, TouchEvent::Move(&movement));
        assert_eq!(plan.action, Some(NativeTouchAction::Cancel));
        assert_eq!(plan.error, Some(AndroidInputError::InvalidCoordinates));
        assert!(state.active_pointer.is_none());
    }

    #[test]
    fn duplicate_remaining_pointer_ids_cancel_the_active_touch() {
        let mut state = TouchState {
            active_pointer: Some(TouchPoint::new(1, 4.0, 5.0)),
        };
        let remaining = [TouchPoint::new(2, 8.0, 9.0), TouchPoint::new(2, 10.0, 11.0)];
        let plan = apply(
            &mut state,
            TouchEvent::PointerUp {
                pointer: TouchPoint::new(1, 6.0, 7.0),
                remaining: &remaining,
            },
        );
        assert_eq!(plan.action, Some(NativeTouchAction::Cancel));
        assert_eq!(plan.error, Some(AndroidInputError::InvalidTouchEvent));
        assert!(state.active_pointer.is_none());
    }

    #[test]
    fn pointer_up_without_remaining_contacts_cancels_the_active_touch() {
        let mut state = TouchState {
            active_pointer: Some(TouchPoint::new(1, 4.0, 5.0)),
        };
        let plan = apply(
            &mut state,
            TouchEvent::PointerUp {
                pointer: TouchPoint::new(1, 6.0, 7.0),
                remaining: &[],
            },
        );
        assert_eq!(plan.action, Some(NativeTouchAction::Cancel));
        assert_eq!(plan.error, Some(AndroidInputError::InvalidTouchEvent));
        assert!(state.active_pointer.is_none());
    }
}
