use std::ffi::c_void;

#[cfg(target_os = "android")]
const EGL_DRAW: i32 = 0x3059;
#[cfg(target_os = "android")]
const EGL_READ: i32 = 0x305A;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct EglSnapshot {
    pub(crate) display: *mut c_void,
    pub(crate) context: *mut c_void,
    pub(crate) draw_surface: *mut c_void,
    pub(crate) read_surface: *mut c_void,
}

impl EglSnapshot {
    pub(crate) fn current() -> Self {
        #[cfg(target_os = "android")]
        unsafe {
            Self {
                display: eglGetCurrentDisplay(),
                context: eglGetCurrentContext(),
                draw_surface: eglGetCurrentSurface(EGL_DRAW),
                read_surface: eglGetCurrentSurface(EGL_READ),
            }
        }

        #[cfg(not(target_os = "android"))]
        {
            Self::default()
        }
    }

    pub(crate) fn is_render_ready(self) -> bool {
        !self.display.is_null() && !self.context.is_null() && !self.draw_surface.is_null()
    }

    pub(crate) fn matches_swap_buffers(self, display: *mut c_void, surface: *mut c_void) -> bool {
        self.display == display && self.draw_surface == surface
    }

    pub(crate) fn same_context(self, other: Self) -> bool {
        !self.context.is_null() && self.display == other.display && self.context == other.context
    }

    pub(crate) fn surfaces_changed(self, other: Self) -> bool {
        self.draw_surface != other.draw_surface || self.read_surface != other.read_surface
    }
}

impl Default for EglSnapshot {
    fn default() -> Self {
        Self {
            display: std::ptr::null_mut(),
            context: std::ptr::null_mut(),
            draw_surface: std::ptr::null_mut(),
            read_surface: std::ptr::null_mut(),
        }
    }
}

#[cfg(target_os = "android")]
#[link(name = "EGL")]
extern "C" {
    fn eglGetCurrentDisplay() -> *mut c_void;
    fn eglGetCurrentContext() -> *mut c_void;
    fn eglGetCurrentSurface(readdraw: i32) -> *mut c_void;
}

#[cfg(test)]
mod tests {
    use super::EglSnapshot;
    use std::ffi::c_void;

    fn handle(value: usize) -> *mut c_void {
        value as *mut c_void
    }

    #[test]
    fn render_requires_display_context_and_draw_surface() {
        assert!(!EglSnapshot::default().is_render_ready());
        assert!(EglSnapshot {
            display: handle(1),
            context: handle(2),
            draw_surface: handle(3),
            read_surface: handle(3),
        }
        .is_render_ready());
    }

    #[test]
    fn context_identity_ignores_surface_changes() {
        let first = EglSnapshot {
            display: handle(1),
            context: handle(2),
            draw_surface: handle(3),
            read_surface: handle(3),
        };
        let next_surface = EglSnapshot {
            draw_surface: handle(4),
            ..first
        };
        let next_context = EglSnapshot {
            context: handle(5),
            ..first
        };

        assert!(first.same_context(next_surface));
        assert!(first.surfaces_changed(next_surface));
        assert!(!first.same_context(next_context));
    }
}
