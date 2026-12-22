use super::platform::android::{self, AndroidInputError, TouchEvent, TouchState};
use super::{ffi, frame, ui::Ui, ImGuiFrameError, UiError};
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

static CONTEXT_ACTIVE: AtomicBool = AtomicBool::new(false);
static CONTEXT_OWNED: AtomicBool = AtomicBool::new(false);
static CONTEXT_GENERATION: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImGuiInitError {
    ContextCreationFailed,
    ContextAlreadyActive,
    ContextAlreadyOwned,
    ThemeApplicationFailed,
    RendererInitializationFailed,
    OverlayFontInitializationFailed,
    StyleInitializationFailed,
    PlatformInitializationFailed,
}

impl std::fmt::Display for ImGuiInitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for ImGuiInitError {}

pub struct Context {
    generation: u64,
    owns_context: bool,
    touch_state: TouchState,
    _thread_bound: PhantomData<Rc<()>>,
}

impl Context {
    /// Creates an ImGui renderer on the calling thread.
    ///
    /// An EGL display, context, and draw surface must already be current.
    pub fn new(width: i32, height: i32) -> Result<Self, ImGuiInitError> {
        Self::acquire()?;
        if is_active() {
            CONTEXT_OWNED.store(false, Ordering::Relaxed);
            return Err(ImGuiInitError::ContextAlreadyActive);
        }
        match initialize_context(width, height, true) {
            Ok(()) => Ok(Self {
                generation: context_generation(),
                owns_context: true,
                touch_state: TouchState::default(),
                _thread_bound: PhantomData,
            }),
            Err(error) => {
                CONTEXT_OWNED.store(false, Ordering::Relaxed);
                Err(error)
            }
        }
    }

    fn acquire() -> Result<(), ImGuiInitError> {
        CONTEXT_OWNED
            .compare_exchange(false, true, Ordering::Relaxed, Ordering::Relaxed)
            .map(|_| ())
            .map_err(|_| ImGuiInitError::ContextAlreadyOwned)
    }

    pub fn frame<R>(
        &mut self,
        width: i32,
        height: i32,
        draw: impl FnOnce(&mut Ui<'_>) -> Result<R, UiError>,
    ) -> Result<R, ImGuiFrameError> {
        if !self.owns_context || !is_generation_active(self.generation) {
            return Err(ImGuiFrameError::ContextUnavailable);
        }
        frame::with_frame(self.generation, width, height, draw)
    }

    /// Processes normalized touch events on this context's render thread.
    ///
    /// Touch coordinates must use the same pixel space and top-left origin as
    /// the ImGui display. The native integration queues events for processing
    /// before a frame.
    /// A secondary pointer may become the primary pointer when the current
    /// pointer is lifted; cancellation and invalid pointer transitions release
    /// the ImGui mouse button.
    pub fn process_touch_event(&mut self, event: TouchEvent<'_>) -> Result<(), AndroidInputError> {
        if !self.owns_context {
            self.touch_state.reset();
            return Err(AndroidInputError::ContextUnavailable);
        }
        android::process_touch_event(self.generation, &mut self.touch_state, event)
    }

    pub fn shutdown(mut self) {
        self.shutdown_inner();
    }

    pub(crate) fn abandon(mut self) {
        if self.owns_context {
            if self.generation == context_generation() {
                reset_state();
                unsafe { ffi::ImGui_AbandonContext() }
                CONTEXT_ACTIVE.store(false, Ordering::Relaxed);
                CONTEXT_GENERATION.fetch_add(1, Ordering::Relaxed);
            }
            self.touch_state.reset();
            self.owns_context = false;
            CONTEXT_OWNED.store(false, Ordering::Relaxed);
        }
    }

    pub(crate) fn is_current(&self) -> bool {
        self.owns_context && is_generation_active(self.generation)
    }

    fn shutdown_inner(&mut self) {
        if self.owns_context {
            if self.generation == context_generation() {
                shutdown_native();
            }
            self.touch_state.reset();
            self.owns_context = false;
            CONTEXT_OWNED.store(false, Ordering::Relaxed);
        }
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        self.shutdown_inner();
    }
}

#[deprecated(note = "use Context::new for owned context lifecycle")]
#[allow(deprecated)]
pub fn setup_imgui(width: i32, height: i32) {
    if let Err(error) = try_setup_imgui(width, height) {
        log::error!("Failed to initialize ImGui: {error}");
    }
}

#[deprecated(note = "use Context::new for owned context lifecycle")]
pub fn try_setup_imgui(width: i32, height: i32) -> Result<(), ImGuiInitError> {
    if CONTEXT_OWNED.load(Ordering::Relaxed) {
        return Err(ImGuiInitError::ContextAlreadyOwned);
    }
    if is_active() {
        return Err(ImGuiInitError::ContextAlreadyActive);
    }
    initialize_context(width, height, false)
}

fn initialize_context(
    _width: i32,
    _height: i32,
    use_rust_touch_input: bool,
) -> Result<(), ImGuiInitError> {
    reset_state();
    if !unsafe { ffi::ImGui_CreateContext() } {
        CONTEXT_ACTIVE.store(false, Ordering::Relaxed);
        CONTEXT_GENERATION.fetch_add(1, Ordering::Relaxed);
        return Err(ImGuiInitError::ContextCreationFailed);
    }
    CONTEXT_ACTIVE.store(true, Ordering::Relaxed);
    CONTEXT_GENERATION.fetch_add(1, Ordering::Relaxed);

    if use_rust_touch_input && !unsafe { ffi::ImGui_AndroidSetRustTouchInput(true) } {
        shutdown_native();
        return Err(ImGuiInitError::PlatformInitializationFailed);
    }

    if !unsafe { ffi::ImGui_InitOpenGL3(b"#version 300 es\0".as_ptr().cast()) } {
        shutdown_native();
        return Err(ImGuiInitError::RendererInitializationFailed);
    }

    log::info!("ImGui context and renderer initialized");
    Ok(())
}

pub(crate) fn is_active() -> bool {
    CONTEXT_ACTIVE.load(Ordering::Relaxed)
}

pub(crate) fn is_owned() -> bool {
    CONTEXT_OWNED.load(Ordering::Relaxed)
}

pub(crate) fn context_generation() -> u64 {
    CONTEXT_GENERATION.load(Ordering::Relaxed)
}

pub(crate) fn is_generation_active(generation: u64) -> bool {
    is_active() && generation == context_generation()
}

#[deprecated(note = "use Context::shutdown or drop the owning Context")]
pub fn shutdown_imgui() {
    if CONTEXT_OWNED.load(Ordering::Relaxed) {
        log::warn!("Use Context::shutdown or drop the Context to shut down ImGui");
        return;
    }
    shutdown_native();
}

fn reset_state() {
    frame::reset_frame_state();
}

fn shutdown_native() {
    reset_state();
    unsafe { ffi::ImGui_Shutdown() }
    CONTEXT_ACTIVE.store(false, Ordering::Relaxed);
    CONTEXT_GENERATION.fetch_add(1, Ordering::Relaxed);
}
