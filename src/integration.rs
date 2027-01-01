//! Registers native integrations and owns their render-thread lifecycle.
//! Touch events enter through a synchronized dispatcher, which tracks gesture
//! capture and forwards queued events only while the matching EGL context is active.
mod android_egl;

use crate::imgui_api::platform::android::{TouchEvent, TouchPoint};
use crate::includes::tools::obfuscation::obfstr;
pub(crate) use android_egl::{
    invalidate_surface_dimensions, resolve_surface_dimensions, EglDimensions, EglSnapshot,
};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::thread::{self, ThreadId};

pub(crate) trait NativeIntegration {
    // Implementations must roll back partial resources before returning an error.
    fn initialize_render(&mut self, platform: &EglSnapshot, density: f32) -> Result<(), String>;
    fn render(&mut self, width: i32, height: i32);
    fn process_touch_event(
        &mut self,
        _event: crate::imgui_api::platform::android::TouchEvent<'_>,
    ) -> Result<bool, String> {
        Ok(false)
    }
    fn shutdown_render(&mut self, gl_context_current: bool);
}

type IntegrationFactory = fn() -> Box<dyn NativeIntegration>;

struct Registration {
    id: &'static str,
    factory: IntegrationFactory,
}

struct IntegrationEntry {
    id: &'static str,
    integration: Box<dyn NativeIntegration>,
    initialized: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum IntegrationError {
    LibraryNotInitialized,
    PlatformUnavailable,
    SwapBuffersStateMismatch {
        swap_display: usize,
        swap_surface: usize,
        current_display: usize,
        current_surface: usize,
    },
    WrongThread,
    ReentrantLifecycleCall,
    RenderNotInitialized,
    TouchInputFailed {
        integration: &'static str,
        reason: String,
    },
    InitializationFailed {
        integration: &'static str,
        reason: String,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TouchRect {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

impl TouchRect {
    pub(crate) fn from_xywh(x: f32, y: f32, width: f32, height: f32) -> Option<Self> {
        let right = x + width;
        let bottom = y + height;
        if !x.is_finite()
            || !y.is_finite()
            || !width.is_finite()
            || !height.is_finite()
            || width <= 0.0
            || height <= 0.0
            || !right.is_finite()
            || !bottom.is_finite()
        {
            return None;
        }
        Some(Self {
            left: x,
            top: y,
            right,
            bottom,
        })
    }

    fn contains(self, point: TouchPoint) -> bool {
        point.x >= self.left
            && point.x <= self.right
            && point.y >= self.top
            && point.y <= self.bottom
    }
}

impl std::fmt::Display for IntegrationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

static LIBRARY_INITIALIZED: AtomicBool = AtomicBool::new(false);
static RENDER_INITIALIZED: AtomicBool = AtomicBool::new(false);
static REGISTRATION_SEALED: AtomicBool = AtomicBool::new(false);
static LAST_EGL_RENDER_ERROR: Mutex<Option<IntegrationError>> = Mutex::new(None);
static BUILTINS_REGISTERED: OnceLock<Result<(), &'static str>> = OnceLock::new();
static REGISTRATIONS: OnceLock<Mutex<Vec<Registration>>> = OnceLock::new();
static RENDER_THREAD: Mutex<Option<ThreadId>> = Mutex::new(None);
// Input callbacks can run off the EGL thread; drain this FIFO before each ImGui frame.
static TOUCH_DISPATCHER: OnceLock<Mutex<TouchDispatcher>> = OnceLock::new();
static INVALID_TOUCH_POINT_LOGGED: AtomicBool = AtomicBool::new(false);

const MAX_PENDING_TOUCH_EVENTS: usize = 256;
const MAX_ACTIVE_POINTERS: usize = 32;

thread_local! {
    static RUNTIME: RefCell<Option<IntegrationRuntime>> = const { RefCell::new(None) };
}

enum PendingTouchEvent {
    Down(TouchPoint),
    PointerDown(TouchPoint),
    Move(Vec<TouchPoint>),
    Up {
        pointer: TouchPoint,
        remaining: Vec<TouchPoint>,
    },
    PointerUp {
        pointer: TouchPoint,
        remaining: Vec<TouchPoint>,
    },
    Cancel,
}

enum GestureState {
    Idle,
    Captured {
        pointer_ids: Vec<i32>,
        forwarding: bool,
    },
    Passthrough {
        pointer_ids: Vec<i32>,
    },
}

struct TouchDispatcher {
    capture_rect: Option<TouchRect>,
    gesture: GestureState,
    pending: VecDeque<PendingTouchEvent>,
}

impl TouchDispatcher {
    fn new() -> Self {
        Self {
            capture_rect: None,
            gesture: GestureState::Idle,
            pending: VecDeque::new(),
        }
    }

    fn dispatch(&mut self, event: TouchEvent<'_>) -> bool {
        let event = PendingTouchEvent::from_event(event);
        let state = std::mem::replace(&mut self.gesture, GestureState::Idle);
        match state {
            GestureState::Idle => {
                let PendingTouchEvent::Down(point) = event else {
                    return false;
                };
                if let Err(error) = crate::imgui_api::platform::android::validate_touch_point(point)
                {
                    if !INVALID_TOUCH_POINT_LOGGED.swap(true, Ordering::AcqRel) {
                        log::warn!("[touch-dispatch] rejecting invalid Down point: {error}");
                    }
                    return false;
                }
                let capture_rect = self.capture_rect;
                if !capture_rect.is_some_and(|rect| rect.contains(point)) {
                    self.gesture = GestureState::Passthrough {
                        pointer_ids: vec![point.pointer_id],
                    };
                    return false;
                }

                let forwarding = self.enqueue(event);
                self.gesture = GestureState::Captured {
                    pointer_ids: vec![point.pointer_id],
                    forwarding,
                };
                true
            }
            GestureState::Captured {
                mut pointer_ids,
                mut forwarding,
            } => {
                if !update_pointer_ids(&mut pointer_ids, &event) {
                    if forwarding {
                        self.enqueue(PendingTouchEvent::Cancel);
                    }
                    return true;
                }
                let terminal = matches!(&event, PendingTouchEvent::Cancel)
                    || matches!(&event, PendingTouchEvent::Up { .. }) && pointer_ids.is_empty();
                if forwarding {
                    forwarding = self.enqueue(event);
                }
                if !terminal {
                    self.gesture = GestureState::Captured {
                        pointer_ids,
                        forwarding,
                    };
                }
                true
            }
            GestureState::Passthrough { mut pointer_ids } => {
                if update_pointer_ids(&mut pointer_ids, &event) && !pointer_ids.is_empty() {
                    self.gesture = GestureState::Passthrough { pointer_ids };
                }
                false
            }
        }
    }

    fn enqueue(&mut self, event: PendingTouchEvent) -> bool {
        if self.pending.len() >= MAX_PENDING_TOUCH_EVENTS {
            self.pending.clear();
            self.pending.push_back(PendingTouchEvent::Cancel);
            return false;
        }
        self.pending.push_back(event);
        true
    }
}

fn update_pointer_ids(pointer_ids: &mut Vec<i32>, event: &PendingTouchEvent) -> bool {
    match event {
        PendingTouchEvent::PointerDown(point) => {
            if crate::imgui_api::platform::android::validate_touch_point(*point).is_err()
                || pointer_ids.len() >= MAX_ACTIVE_POINTERS
                || pointer_ids.contains(&point.pointer_id)
            {
                return false;
            }
            pointer_ids.push(point.pointer_id);
            true
        }
        PendingTouchEvent::Down(_) => false,
        PendingTouchEvent::Move(points) => {
            valid_pointer_ids(points).is_some_and(|ids| same_pointer_ids(pointer_ids, &ids))
        }
        PendingTouchEvent::Up { pointer, remaining } => {
            if crate::imgui_api::platform::android::validate_touch_point(*pointer).is_err()
                || !pointer_ids.contains(&pointer.pointer_id)
                || pointer_ids.len() != 1
                || !remaining.is_empty()
            {
                return false;
            }
            pointer_ids.clear();
            true
        }
        PendingTouchEvent::PointerUp { pointer, remaining } => {
            if crate::imgui_api::platform::android::validate_touch_point(*pointer).is_err()
                || !pointer_ids.contains(&pointer.pointer_id)
            {
                return false;
            }
            let Some(remaining_ids) = valid_pointer_ids(remaining) else {
                return false;
            };
            if remaining_ids.is_empty() {
                return false;
            }
            let expected: Vec<_> = pointer_ids
                .iter()
                .copied()
                .filter(|id| *id != pointer.pointer_id)
                .collect();
            if !same_pointer_ids(&expected, &remaining_ids) {
                return false;
            }
            *pointer_ids = remaining_ids;
            true
        }
        PendingTouchEvent::Cancel => {
            pointer_ids.clear();
            true
        }
    }
}

fn valid_pointer_ids(points: &[TouchPoint]) -> Option<Vec<i32>> {
    if points.len() > MAX_ACTIVE_POINTERS {
        return None;
    }
    let mut pointer_ids = Vec::with_capacity(points.len());
    for point in points {
        if crate::imgui_api::platform::android::validate_touch_point(*point).is_err()
            || pointer_ids.contains(&point.pointer_id)
        {
            return None;
        }
        pointer_ids.push(point.pointer_id);
    }
    Some(pointer_ids)
}

fn same_pointer_ids(left: &[i32], right: &[i32]) -> bool {
    left.len() == right.len() && left.iter().all(|id| right.contains(id))
}

impl PendingTouchEvent {
    fn from_event(event: TouchEvent<'_>) -> Self {
        match event {
            TouchEvent::Down(point) => Self::Down(point),
            TouchEvent::PointerDown(point) => Self::PointerDown(point),
            TouchEvent::Move(points) => Self::Move(points.to_vec()),
            TouchEvent::Up { pointer, remaining } => Self::Up {
                pointer,
                remaining: remaining.to_vec(),
            },
            TouchEvent::PointerUp { pointer, remaining } => Self::PointerUp {
                pointer,
                remaining: remaining.to_vec(),
            },
            TouchEvent::Cancel => Self::Cancel,
        }
    }

    fn as_event(&self) -> TouchEvent<'_> {
        match self {
            Self::Down(point) => TouchEvent::Down(*point),
            Self::PointerDown(point) => TouchEvent::PointerDown(*point),
            Self::Move(points) => TouchEvent::Move(points),
            Self::Up { pointer, remaining } => TouchEvent::Up {
                pointer: *pointer,
                remaining,
            },
            Self::PointerUp { pointer, remaining } => TouchEvent::PointerUp {
                pointer: *pointer,
                remaining,
            },
            Self::Cancel => TouchEvent::Cancel,
        }
    }
}

pub(crate) fn library_initialize() -> Result<(), &'static str> {
    BUILTINS_REGISTERED
        .get_or_init(|| {
            register_integration("imgui-overlay", overlay_factory)?;
            REGISTRATION_SEALED.store(true, Ordering::Release);
            Ok(())
        })
        .as_ref()
        .map_err(|error| *error)?;

    let _ = LIBRARY_INITIALIZED.swap(true, Ordering::AcqRel);
    Ok(())
}

fn overlay_factory() -> Box<dyn NativeIntegration> {
    Box::new(crate::menu::overlay::OverlayIntegration::default())
}

pub(crate) fn register_integration(
    id: &'static str,
    factory: IntegrationFactory,
) -> Result<(), &'static str> {
    if REGISTRATION_SEALED.load(Ordering::Acquire) {
        return Err("integration registration is closed after library initialization");
    }

    let mut registrations = lock_registrations();
    insert_registration(&mut registrations, id, factory)
}

fn insert_registration(
    registrations: &mut Vec<Registration>,
    id: &'static str,
    factory: IntegrationFactory,
) -> Result<(), &'static str> {
    if registrations.iter().any(|entry| entry.id == id) {
        return Err("integration identifier is already registered");
    }
    registrations.push(Registration { id, factory });
    Ok(())
}

pub(crate) fn initialize_render(density: f32) -> bool {
    if let Err(error) = library_initialize() {
        log::error!(
            "{}: {}",
            obfstr!("Native integration registration failed"),
            error
        );
        return false;
    }
    match with_runtime(|runtime| runtime.initialize_render(density)).and_then(|result| result) {
        Ok(()) => true,
        Err(error) => {
            log::error!(
                "{}: {}",
                obfstr!("Native render initialization failed"),
                error
            );
            false
        }
    }
}

pub(crate) fn render(width: i32, height: i32) -> bool {
    if !LIBRARY_INITIALIZED.load(Ordering::Acquire) {
        return false;
    }

    if let Err(error) =
        with_runtime(|runtime| runtime.render(width, height)).and_then(|result| result)
    {
        if error != IntegrationError::RenderNotInitialized {
            log::error!("{}: {}", obfstr!("Native integration render failed"), error);
        }
        return false;
    }
    true
}

/// Initializes and renders only from the EGL swap thread after validating that
/// the current EGL state matches the swap being intercepted.
pub(crate) fn render_from_egl_swap_buffers(
    display: *mut c_void,
    surface: *mut c_void,
    width: i32,
    height: i32,
) -> bool {
    if !LIBRARY_INITIALIZED.load(Ordering::Acquire) {
        return false;
    }

    let result = with_runtime(|runtime| {
        runtime.render_from_egl_swap_buffers(display, surface, width, height)
    })
    .and_then(|result| result);
    match result {
        Ok(()) => {
            *LAST_EGL_RENDER_ERROR
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
            true
        }
        Err(error) => {
            let mut last_error = LAST_EGL_RENDER_ERROR
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let should_log = last_error.as_ref() != Some(&error);
            *last_error = Some(error.clone());
            drop(last_error);
            if should_log {
                log::error!(
                    "{}: {}",
                    obfstr!("EGL-hook ImGui initialization/render failed"),
                    error
                );
            }
            false
        }
    }
}

/// Queues a normalized touch event for processing on the render thread.
pub(crate) fn queue_touch_event(event: TouchEvent<'_>) -> Result<bool, String> {
    if !LIBRARY_INITIALIZED.load(Ordering::Acquire) {
        return Err(IntegrationError::LibraryNotInitialized.to_string());
    }
    let mut dispatcher = lock_touch_dispatcher();
    if !RENDER_INITIALIZED.load(Ordering::Acquire) {
        return Err(IntegrationError::RenderNotInitialized.to_string());
    }
    Ok(dispatcher.dispatch(event))
}

pub(crate) fn is_render_initialized() -> bool {
    RENDER_INITIALIZED.load(Ordering::Acquire)
}

pub(crate) fn set_touch_capture_rect(rect: Option<TouchRect>) {
    lock_touch_dispatcher().capture_rect = rect;
}

pub(crate) fn shutdown_render() -> bool {
    if let Err(error) = shutdown_runtime() {
        log::error!(
            "{}: {}",
            obfstr!("Native integration shutdown failed"),
            error
        );
        return false;
    }
    true
}

pub(crate) fn library_shutdown() -> Result<(), String> {
    if let Err(error) = shutdown_runtime() {
        log::error!("{}: {}", obfstr!("Native library shutdown failed"), error);
        return Err(error.to_string());
    }
    LIBRARY_INITIALIZED.store(false, Ordering::Release);
    clear_pending_touch_events();
    Ok(())
}

fn shutdown_runtime() -> Result<(), IntegrationError> {
    match current_render_thread() {
        Some(owner) if owner != thread::current().id() => {
            return Err(IntegrationError::WrongThread)
        }
        None => return Ok(()),
        _ => {}
    }

    with_runtime(|runtime| {
        runtime.shutdown();
    })?;
    Ok(())
}

fn with_runtime<R>(call: impl FnOnce(&mut IntegrationRuntime) -> R) -> Result<R, IntegrationError> {
    RUNTIME.with(|slot| {
        let mut slot = slot
            .try_borrow_mut()
            .map_err(|_| IntegrationError::ReentrantLifecycleCall)?;
        Ok(call(slot.get_or_insert_with(IntegrationRuntime::new)))
    })
}

fn lock_registrations() -> MutexGuard<'static, Vec<Registration>> {
    REGISTRATIONS
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_touch_dispatcher() -> MutexGuard<'static, TouchDispatcher> {
    TOUCH_DISPATCHER
        .get_or_init(|| Mutex::new(TouchDispatcher::new()))
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn clear_pending_touch_events() {
    RENDER_INITIALIZED.store(false, Ordering::Release);
    {
        let mut dispatcher = lock_touch_dispatcher();
        dispatcher.pending.clear();
        dispatcher.capture_rect = None;
        dispatcher.gesture = GestureState::Idle;
    }
    crate::unity_input::reset_touch_state();
}

fn current_render_thread() -> Option<ThreadId> {
    RENDER_THREAD
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}

fn claim_render_thread() -> Result<(), IntegrationError> {
    let current = thread::current().id();
    let mut owner = RENDER_THREAD
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    match owner.as_ref() {
        Some(owner) if *owner != current => Err(IntegrationError::WrongThread),
        Some(_) => Ok(()),
        None => {
            *owner = Some(current);
            Ok(())
        }
    }
}

fn release_render_thread() {
    let current = thread::current().id();
    let mut owner = RENDER_THREAD
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if owner.as_ref() == Some(&current) {
        *owner = None;
    }
}

struct IntegrationRuntime {
    integrations: Vec<IntegrationEntry>,
    platform: Option<EglSnapshot>,
    render_initialized: bool,
    density: f32,
}

impl IntegrationRuntime {
    fn new() -> Self {
        let factories: Vec<_> = lock_registrations()
            .iter()
            .map(|registration| (registration.id, registration.factory))
            .collect();
        let integrations = factories
            .into_iter()
            .map(|(id, factory)| IntegrationEntry {
                id,
                integration: factory(),
                initialized: false,
            })
            .collect();
        Self {
            integrations,
            platform: None,
            render_initialized: false,
            density: 1.0,
        }
    }

    fn initialize_render(&mut self, density: f32) -> Result<(), IntegrationError> {
        if !LIBRARY_INITIALIZED.load(Ordering::Acquire) {
            return Err(IntegrationError::LibraryNotInitialized);
        }
        let current = EglSnapshot::current();
        if !current.is_render_ready() {
            return Err(IntegrationError::PlatformUnavailable);
        }
        claim_render_thread()?;

        if self
            .platform
            .is_some_and(|previous| !previous.same_context(current))
        {
            self.shutdown_integrations(false);
            self.platform_shutdown();
        }
        self.platform_initialize(current)?;

        if self.render_initialized {
            return Ok(());
        }
        if let Err(error) = self.render_initialize(current, density) {
            self.platform_shutdown();
            release_render_thread();
            return Err(error);
        }
        Ok(())
    }

    fn platform_initialize(&mut self, current: EglSnapshot) -> Result<(), IntegrationError> {
        if !current.is_render_ready() {
            return Err(IntegrationError::PlatformUnavailable);
        }
        self.platform = Some(current);
        Ok(())
    }

    fn render_initialize(
        &mut self,
        platform: EglSnapshot,
        density: f32,
    ) -> Result<(), IntegrationError> {
        clear_pending_touch_events();
        let mut initialized = Vec::new();
        for index in 0..self.integrations.len() {
            let id = self.integrations[index].id;
            let result = {
                let entry = &mut self.integrations[index];
                entry.integration.initialize_render(&platform, density)
            };
            match result {
                Ok(()) => {
                    self.integrations[index].initialized = true;
                    initialized.push(index);
                }
                Err(reason) => {
                    for initialized_index in initialized.into_iter().rev() {
                        let initialized_entry = &mut self.integrations[initialized_index];
                        initialized_entry.integration.shutdown_render(true);
                        initialized_entry.initialized = false;
                    }
                    self.render_initialized = false;
                    return Err(IntegrationError::InitializationFailed {
                        integration: id,
                        reason,
                    });
                }
            }
        }
        self.density = density;
        self.render_initialized = true;
        RENDER_INITIALIZED.store(true, Ordering::Release);
        Ok(())
    }

    fn render(&mut self, width: i32, height: i32) -> Result<(), IntegrationError> {
        if !LIBRARY_INITIALIZED.load(Ordering::Acquire) {
            return Err(IntegrationError::LibraryNotInitialized);
        }
        let current = EglSnapshot::current();
        if !current.is_render_ready() {
            return Err(IntegrationError::PlatformUnavailable);
        }
        self.render_on_current_platform(width, height, current, false)
    }

    fn render_from_egl_swap_buffers(
        &mut self,
        display: *mut c_void,
        surface: *mut c_void,
        width: i32,
        height: i32,
    ) -> Result<(), IntegrationError> {
        let current = EglSnapshot::current();
        if !current.is_render_ready() {
            return Err(IntegrationError::PlatformUnavailable);
        }
        if !current.matches_swap_buffers(display, surface) {
            return Err(IntegrationError::SwapBuffersStateMismatch {
                swap_display: display as usize,
                swap_surface: surface as usize,
                current_display: current.display as usize,
                current_surface: current.draw_surface as usize,
            });
        }
        self.render_on_current_platform(width, height, current, true)
    }

    fn render_on_current_platform(
        &mut self,
        width: i32,
        height: i32,
        current: EglSnapshot,
        initialize_if_needed: bool,
    ) -> Result<(), IntegrationError> {
        claim_render_thread()?;

        match self.platform {
            Some(previous) if !previous.same_context(current) => {
                let recreate = self.render_initialized || initialize_if_needed;
                let density = self.density;
                self.shutdown_integrations(false);
                self.platform_shutdown();
                self.platform_initialize(current)?;
                if recreate {
                    self.render_initialize(current, density)?;
                }
            }
            Some(_) => self.platform_initialize(current)?,
            None if initialize_if_needed => {
                self.platform_initialize(current)?;
            }
            None => return Err(IntegrationError::RenderNotInitialized),
        }

        if !self.render_initialized {
            if !initialize_if_needed {
                return Err(IntegrationError::RenderNotInitialized);
            }
            self.render_initialize(current, self.density)?;
        }
        self.flush_touch_events();
        for entry in &mut self.integrations {
            if entry.initialized {
                entry.integration.render(width, height);
            }
        }
        Ok(())
    }

    fn flush_touch_events(&mut self) {
        let events: VecDeque<_> = lock_touch_dispatcher().pending.drain(..).collect();
        for event in events {
            if let Err(error) = self.process_touch_event(event.as_event()) {
                log::error!(
                    "{}: {}",
                    obfstr!("Touch event processing failed; recovering input state"),
                    error
                );
                let retry_cancellation = !matches!(event, PendingTouchEvent::Cancel);
                let mut dispatcher = lock_touch_dispatcher();
                dispatcher.pending.clear();
                if retry_cancellation {
                    dispatcher.pending.push_back(PendingTouchEvent::Cancel);
                }
                return;
            }
        }
    }

    fn process_touch_event(
        &mut self,
        event: crate::imgui_api::platform::android::TouchEvent<'_>,
    ) -> Result<bool, IntegrationError> {
        if !self.render_initialized {
            return Err(IntegrationError::RenderNotInitialized);
        }
        claim_render_thread()?;
        let current = EglSnapshot::current();
        if !current.is_render_ready() {
            return Err(IntegrationError::PlatformUnavailable);
        }
        let Some(platform) = self.platform else {
            return Err(IntegrationError::RenderNotInitialized);
        };
        if !platform.same_context(current) {
            return Err(IntegrationError::PlatformUnavailable);
        }
        self.platform_initialize(current)?;

        for entry in &mut self.integrations {
            if !entry.initialized {
                continue;
            }
            match entry.integration.process_touch_event(event) {
                Ok(true) => return Ok(true),
                Ok(false) => {}
                Err(reason) => {
                    return Err(IntegrationError::TouchInputFailed {
                        integration: entry.id,
                        reason,
                    });
                }
            }
        }
        Ok(false)
    }

    fn shutdown_integrations(&mut self, gl_context_current: bool) {
        clear_pending_touch_events();
        for entry in self.integrations.iter_mut().rev() {
            if entry.initialized {
                entry.integration.shutdown_render(gl_context_current);
                entry.initialized = false;
            }
        }
        self.render_initialized = false;
    }

    fn platform_shutdown(&mut self) {
        self.platform = None;
    }

    fn shutdown(&mut self) {
        let gl_context_current = self
            .platform
            .is_some_and(|platform| platform.same_context(EglSnapshot::current()));
        self.shutdown_integrations(gl_context_current);
        self.platform_shutdown();
        release_render_thread();
    }
}

impl Drop for IntegrationRuntime {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct RegistrationIntegration;

    impl NativeIntegration for RegistrationIntegration {
        fn initialize_render(&mut self, _: &EglSnapshot, _: f32) -> Result<(), String> {
            Ok(())
        }

        fn render(&mut self, _: i32, _: i32) {}

        fn shutdown_render(&mut self, _: bool) {}
    }

    #[test]
    fn registration_rejects_duplicate_ids() {
        fn factory() -> Box<dyn NativeIntegration> {
            Box::new(RegistrationIntegration)
        }

        let mut registrations = Vec::new();
        insert_registration(&mut registrations, "test-integration", factory).unwrap();
        assert_eq!(
            insert_registration(&mut registrations, "test-integration", factory),
            Err("integration identifier is already registered")
        );
    }

    #[test]
    fn pending_touch_events_own_pointer_snapshots() {
        let points = [TouchPoint::new(7, 12.0, 18.0)];
        let pending = PendingTouchEvent::from_event(TouchEvent::Move(&points));

        let TouchEvent::Move(queued_points) = pending.as_event() else {
            panic!("queued event changed type");
        };
        assert_eq!(queued_points, points);
    }

    #[test]
    fn outside_touches_pass_through_without_queueing() {
        let mut dispatcher = TouchDispatcher::new();
        dispatcher.capture_rect = TouchRect::from_xywh(10.0, 20.0, 100.0, 80.0);
        let outside = TouchPoint::new(4, 150.0, 40.0);

        assert!(!dispatcher.dispatch(TouchEvent::Down(outside)));
        assert!(!dispatcher.dispatch(TouchEvent::Move(&[outside])));
        assert!(!dispatcher.dispatch(TouchEvent::Up {
            pointer: outside,
            remaining: &[],
        }));
        assert!(dispatcher.pending.is_empty());
    }

    #[test]
    fn captured_touch_stays_consumed_after_leaving_menu_until_up() {
        let mut dispatcher = TouchDispatcher::new();
        dispatcher.capture_rect = TouchRect::from_xywh(10.0, 20.0, 100.0, 80.0);

        assert!(dispatcher.dispatch(TouchEvent::Down(TouchPoint::new(2, 20.0, 30.0))));
        assert!(dispatcher.dispatch(TouchEvent::Move(&[TouchPoint::new(2, 160.0, 120.0,)])));
        assert!(dispatcher.dispatch(TouchEvent::Up {
            pointer: TouchPoint::new(2, 160.0, 120.0),
            remaining: &[],
        }));
        assert!(!dispatcher.dispatch(TouchEvent::Down(TouchPoint::new(3, 160.0, 120.0,))));
    }

    #[test]
    fn captured_multitouch_and_cancel_keep_stream_ownership() {
        let mut dispatcher = TouchDispatcher::new();
        dispatcher.capture_rect = TouchRect::from_xywh(0.0, 0.0, 100.0, 100.0);
        assert!(dispatcher.dispatch(TouchEvent::Down(TouchPoint::new(1, 10.0, 10.0))));
        assert!(dispatcher.dispatch(TouchEvent::PointerDown(TouchPoint::new(7, 120.0, 120.0,))));
        assert!(dispatcher.dispatch(TouchEvent::PointerUp {
            pointer: TouchPoint::new(7, 120.0, 120.0),
            remaining: &[TouchPoint::new(1, 10.0, 10.0)],
        }));
        assert!(dispatcher.dispatch(TouchEvent::Cancel));
        assert!(!dispatcher.dispatch(TouchEvent::Move(&[])));
        assert!(matches!(
            dispatcher.pending.back(),
            Some(PendingTouchEvent::Cancel)
        ));
    }

    #[test]
    fn new_touch_can_be_captured_after_cancellation() {
        let mut dispatcher = TouchDispatcher::new();
        dispatcher.capture_rect = TouchRect::from_xywh(0.0, 0.0, 100.0, 100.0);
        let first = TouchPoint::new(1, 10.0, 10.0);
        let second = TouchPoint::new(7, 20.0, 20.0);

        assert!(dispatcher.dispatch(TouchEvent::Down(first)));
        assert!(dispatcher.dispatch(TouchEvent::Cancel));
        assert!(dispatcher.dispatch(TouchEvent::Down(second)));
        assert!(matches!(
            dispatcher.pending.back(),
            Some(PendingTouchEvent::Down(point)) if point.pointer_id == second.pointer_id
        ));
    }
}
