//! Owns frame sequencing and frame-scoped state. Queued input is drained before
//! `NewFrame`, while Unity's capture decision is published after `Render`.
use super::{context, ffi, ui::Ui, UiError};
use crate::includes::tools::obfuscation::obfstr;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

static FRAME_ACTIVE: AtomicBool = AtomicBool::new(false);
static TEXT_INPUT_REQUESTED: AtomicBool = AtomicBool::new(false);
static TEXT_INPUT_CALLBACK: Mutex<TextInputCallbackState> =
    Mutex::new(TextInputCallbackState::new());

struct TextInputCallbackState {
    callback: Option<extern "C" fn(bool)>,
    pending: VecDeque<bool>,
    dispatching: bool,
}

impl TextInputCallbackState {
    const fn new() -> Self {
        Self {
            callback: None,
            pending: VecDeque::new(),
            dispatching: false,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ImGuiFrameError {
    InvalidDisplaySize,
    RendererNotReady,
    PlatformNotReady,
    FrameNotReady,
    NoActiveFrame,
    ContextUnavailable,
    ContextOwned,
    FrameAlreadyActive,
    RenderFailed,
    Ui(UiError),
}

impl std::fmt::Display for ImGuiFrameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for ImGuiFrameError {}

pub(crate) fn is_frame_active() -> bool {
    FRAME_ACTIVE.load(Ordering::Relaxed)
}

pub(crate) fn reset_frame_state() {
    FRAME_ACTIVE.store(false, Ordering::Relaxed);
    update_text_input_request(false);
    super::platform::android::clear_committed_text();
    super::platform::android::clear_pending_android_key_events();
    super::platform::android::clear_unity_input_capture();
}

pub fn wants_text_input() -> bool {
    TEXT_INPUT_REQUESTED.load(Ordering::Acquire)
}

pub(crate) fn clear_text_input_request() {
    update_text_input_request(false);
}

pub(crate) fn set_text_input_callback(callback: Option<extern "C" fn(bool)>) -> bool {
    let mut state = TEXT_INPUT_CALLBACK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    state.callback = callback;
    state.pending.clear();
    TEXT_INPUT_REQUESTED.load(Ordering::Acquire)
}

#[deprecated(note = "use Context::frame for an owned, frame-scoped UI")]
#[allow(deprecated)]
pub fn imgui_new_frame(width: i32, height: i32) {
    if let Err(error) = try_imgui_new_frame(width, height) {
        log::error!("{}: {}", obfstr!("Unable to begin ImGui frame"), error);
    }
}

#[deprecated(note = "use Context::frame for an owned, frame-scoped UI")]
pub fn try_imgui_new_frame(width: i32, height: i32) -> Result<(), ImGuiFrameError> {
    if context::is_owned() {
        return Err(ImGuiFrameError::ContextOwned);
    }
    begin_frame(width, height)
}

fn begin_frame(width: i32, height: i32) -> Result<(), ImGuiFrameError> {
    if width <= 0 || height <= 0 {
        return Err(ImGuiFrameError::InvalidDisplaySize);
    }
    if let Some(error) = frame_start_error(context::is_active(), is_frame_active()) {
        return Err(error);
    }
    if !unsafe { ffi::ImGui_OpenGL3NewFrame() } {
        return Err(ImGuiFrameError::RendererNotReady);
    }
    if !unsafe { ffi::ImGui_AndroidNewFrame(width, height) } {
        return Err(ImGuiFrameError::PlatformNotReady);
    }
    if let Err(error) = super::platform::android::drain_android_key_events() {
        log::error!(
            "{}: {}",
            obfstr!("Unable to deliver queued Android key events to ImGui"),
            error
        );
    }
    if let Err(error) = super::platform::android::drain_committed_text() {
        log::error!(
            "{}: {}",
            obfstr!("Unable to deliver committed Android text to ImGui"),
            error
        );
    }
    if !unsafe { ffi::ImGui_NewFrame() } {
        return Err(ImGuiFrameError::FrameNotReady);
    }
    FRAME_ACTIVE.store(true, Ordering::Relaxed);
    Ok(())
}

#[deprecated(note = "use Context::frame for an owned, frame-scoped UI")]
#[allow(deprecated)]
pub fn imgui_render() {
    if let Err(error) = try_imgui_render() {
        log::error!("{}: {}", obfstr!("Unable to render ImGui frame"), error);
    }
}

#[deprecated(note = "use Context::frame for an owned, frame-scoped UI")]
pub fn try_imgui_render() -> Result<(), ImGuiFrameError> {
    if context::is_owned() {
        return Err(ImGuiFrameError::ContextOwned);
    }
    render_frame()
}

fn render_frame() -> Result<(), ImGuiFrameError> {
    if !context::is_active() {
        return Err(ImGuiFrameError::ContextUnavailable);
    }
    if !is_frame_active() {
        return Err(ImGuiFrameError::NoActiveFrame);
    }
    if !unsafe { ffi::ImGui_Render() } {
        return Err(ImGuiFrameError::RenderFailed);
    }
    publish_text_input_request();
    super::platform::android::publish_unity_input_capture();
    FRAME_ACTIVE.store(false, Ordering::Relaxed);
    if !unsafe { ffi::ImGui_RenderDrawData() } {
        return Err(ImGuiFrameError::RenderFailed);
    }
    Ok(())
}

fn publish_text_input_request() {
    update_text_input_request(unsafe { ffi::ImGui_WantsTextInput() });
}

fn update_text_input_request(requested: bool) {
    if TEXT_INPUT_REQUESTED.load(Ordering::Acquire) == requested {
        return;
    }

    let should_dispatch = {
        let mut state = TEXT_INPUT_CALLBACK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if TEXT_INPUT_REQUESTED.load(Ordering::Relaxed) == requested {
            return;
        }
        TEXT_INPUT_REQUESTED.store(requested, Ordering::Release);
        if state.callback.is_some() {
            state.pending.push_back(requested);
        }
        if !state.dispatching && !state.pending.is_empty() {
            state.dispatching = true;
            true
        } else {
            false
        }
    };
    if should_dispatch {
        drain_text_input_callbacks();
    }
}

fn drain_text_input_callbacks() {
    // Serialize callback delivery without holding the state lock.
    loop {
        let pending = {
            let mut state = TEXT_INPUT_CALLBACK
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            match state.pending.pop_front() {
                Some(requested) => state.callback.map(|callback| (callback, requested)),
                None => {
                    state.dispatching = false;
                    return;
                }
            }
        };
        if let Some((callback, requested)) = pending {
            callback(requested);
        }
    }
}

struct FrameGuard {
    generation: u64,
    active: bool,
}

impl FrameGuard {
    fn begin(generation: u64, width: i32, height: i32) -> Result<Self, ImGuiFrameError> {
        if !context::is_generation_active(generation) {
            return Err(ImGuiFrameError::ContextUnavailable);
        }
        begin_frame(width, height)?;
        Ok(Self {
            generation,
            active: true,
        })
    }

    fn render(mut self) -> Result<(), ImGuiFrameError> {
        let result = render_frame();
        self.active = is_frame_active();
        result
    }
}

fn frame_start_error(context_active: bool, frame_active: bool) -> Option<ImGuiFrameError> {
    if !context_active {
        Some(ImGuiFrameError::ContextUnavailable)
    } else if frame_active {
        Some(ImGuiFrameError::FrameAlreadyActive)
    } else {
        None
    }
}

impl Drop for FrameGuard {
    fn drop(&mut self) {
        if self.active && context::is_generation_active(self.generation) && is_frame_active() {
            unsafe {
                ffi::ImGui_EndFrame();
            }
            FRAME_ACTIVE.store(false, Ordering::Relaxed);
        }
    }
}

pub(crate) fn with_frame<R>(
    generation: u64,
    width: i32,
    height: i32,
    draw: impl FnOnce(&mut Ui<'_>) -> Result<R, UiError>,
) -> Result<R, ImGuiFrameError> {
    let guard = FrameGuard::begin(generation, width, height)?;
    let mut frame_marker = ();
    let draw_result = {
        let mut ui = Ui::new(generation, &mut frame_marker);
        draw(&mut ui)
    };
    guard.render()?;
    draw_result.map_err(ImGuiFrameError::Ui)
}

#[cfg(test)]
mod tests {
    use super::{
        frame_start_error, set_text_input_callback, update_text_input_request, wants_text_input,
        ImGuiFrameError,
    };
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::mpsc;
    use std::sync::{Barrier, Condvar, Mutex};
    use std::time::Duration;

    static TEST_LOCK: Mutex<()> = Mutex::new(());
    static CALLBACK_COUNT: AtomicUsize = AtomicUsize::new(0);
    static CALLBACK_STATE: AtomicBool = AtomicBool::new(false);
    static ORDERING_CALLBACK_STATE: Mutex<OrderingCallbackState> =
        Mutex::new(OrderingCallbackState::new());
    static ORDERING_CALLBACK_CONDVAR: Condvar = Condvar::new();

    struct OrderingCallbackState {
        events: Vec<bool>,
        first_callback_entered: bool,
        release_first_callback: bool,
    }

    impl OrderingCallbackState {
        const fn new() -> Self {
            Self {
                events: Vec::new(),
                first_callback_entered: false,
                release_first_callback: false,
            }
        }
    }

    extern "C" fn record_text_input_request(requested: bool) {
        CALLBACK_STATE.store(requested, Ordering::Relaxed);
        CALLBACK_COUNT.fetch_add(1, Ordering::Relaxed);
    }

    extern "C" fn block_first_text_input_request(requested: bool) {
        let mut state = ORDERING_CALLBACK_STATE.lock().unwrap();
        state.events.push(requested);
        if state.events.len() == 1 {
            state.first_callback_entered = true;
            ORDERING_CALLBACK_CONDVAR.notify_all();
            while !state.release_first_callback {
                state = ORDERING_CALLBACK_CONDVAR.wait(state).unwrap();
            }
        }
    }

    #[test]
    fn frame_start_requires_a_context_and_no_existing_frame() {
        assert_eq!(
            frame_start_error(false, false),
            Some(ImGuiFrameError::ContextUnavailable)
        );
        assert_eq!(
            frame_start_error(true, true),
            Some(ImGuiFrameError::FrameAlreadyActive)
        );
        assert_eq!(frame_start_error(true, false), None);
    }

    #[test]
    fn text_input_callback_runs_only_on_transitions() {
        let _test_lock = TEST_LOCK.lock().unwrap();
        update_text_input_request(false);
        CALLBACK_COUNT.store(0, Ordering::Relaxed);
        assert!(!set_text_input_callback(Some(record_text_input_request)));

        update_text_input_request(true);
        update_text_input_request(true);
        assert!(set_text_input_callback(Some(record_text_input_request)));
        super::clear_text_input_request();

        assert_eq!(CALLBACK_COUNT.load(Ordering::Relaxed), 2);
        assert!(!CALLBACK_STATE.load(Ordering::Relaxed));
        set_text_input_callback(None);
    }

    #[test]
    fn concurrent_text_input_callbacks_are_delivered_in_transition_order() {
        let _test_lock = TEST_LOCK.lock().unwrap();
        update_text_input_request(false);
        {
            let mut state = ORDERING_CALLBACK_STATE.lock().unwrap();
            state.events.clear();
            state.first_callback_entered = false;
            state.release_first_callback = false;
        }
        assert!(!set_text_input_callback(Some(
            block_first_text_input_request
        )));

        let first = std::thread::spawn(|| update_text_input_request(true));
        {
            let mut state = ORDERING_CALLBACK_STATE.lock().unwrap();
            while !state.first_callback_entered {
                state = ORDERING_CALLBACK_CONDVAR.wait(state).unwrap();
            }
        }

        let (finished_sender, finished_receiver) = mpsc::channel();
        let second = std::thread::spawn(move || {
            update_text_input_request(false);
            let _ = finished_sender.send(());
        });
        let second_finished = finished_receiver
            .recv_timeout(Duration::from_secs(2))
            .is_ok();
        let events_while_first_is_blocked = ORDERING_CALLBACK_STATE.lock().unwrap().events.clone();

        {
            let mut state = ORDERING_CALLBACK_STATE.lock().unwrap();
            state.release_first_callback = true;
            ORDERING_CALLBACK_CONDVAR.notify_all();
        }
        first.join().unwrap();
        second.join().unwrap();

        assert!(second_finished);
        assert_eq!(events_while_first_is_blocked, [true]);
        assert_eq!(
            ORDERING_CALLBACK_STATE.lock().unwrap().events,
            [true, false]
        );
        set_text_input_callback(None);
    }

    #[test]
    fn callback_registration_races_without_losing_initial_state_or_transition() {
        let _test_lock = TEST_LOCK.lock().unwrap();
        set_text_input_callback(None);
        update_text_input_request(false);
        CALLBACK_COUNT.store(0, Ordering::Relaxed);

        let barrier = std::sync::Arc::new(Barrier::new(3));
        let register_barrier = barrier.clone();
        let register = std::thread::spawn(move || {
            register_barrier.wait();
            set_text_input_callback(Some(record_text_input_request))
        });
        let transition_barrier = barrier.clone();
        let transition = std::thread::spawn(move || {
            transition_barrier.wait();
            update_text_input_request(true);
        });
        barrier.wait();

        let initial_state = register.join().unwrap();
        transition.join().unwrap();
        let callback_count = CALLBACK_COUNT.load(Ordering::Relaxed);

        assert_eq!(initial_state, callback_count == 0);
        assert!(wants_text_input());
        set_text_input_callback(None);
        update_text_input_request(false);
    }
}
