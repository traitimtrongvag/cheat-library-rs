//! Owns frame sequencing and frame-scoped state. Queued input is drained before
//! `NewFrame`, while Unity's capture decision is published after `Render`.
use super::{context, ffi, ui::Ui, UiError};
use crate::includes::tools::obfuscation::obfstr;
use std::sync::atomic::{AtomicBool, Ordering};

static FRAME_ACTIVE: AtomicBool = AtomicBool::new(false);
static TEXT_INPUT_REQUESTED: AtomicBool = AtomicBool::new(false);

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
    TEXT_INPUT_REQUESTED.store(false, Ordering::Release);
    super::platform::android::clear_committed_text();
    super::platform::android::clear_pending_android_key_events();
    super::platform::android::clear_unity_input_capture();
}

pub fn wants_text_input() -> bool {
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
    TEXT_INPUT_REQUESTED.store(unsafe { ffi::ImGui_WantsTextInput() }, Ordering::Release);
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
    use super::{frame_start_error, ImGuiFrameError};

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
}
