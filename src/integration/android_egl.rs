use std::cell::RefCell;
use std::ffi::c_void;

#[cfg(target_os = "android")]
const EGL_DRAW: i32 = 0x3059;
#[cfg(target_os = "android")]
const EGL_READ: i32 = 0x305A;
#[cfg(target_os = "android")]
const EGL_WIDTH: i32 = 0x3057;
#[cfg(target_os = "android")]
const EGL_HEIGHT: i32 = 0x3056;
#[cfg(target_os = "android")]
const EGL_SUCCESS: u32 = 0x3000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct EglDimensions {
    pub(crate) width: i32,
    pub(crate) height: i32,
}

impl EglDimensions {
    pub(crate) fn new(width: i32, height: i32) -> Option<Self> {
        (width > 0 && height > 0).then_some(Self { width, height })
    }
}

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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum EglDimensionError {
    QueryFailed {
        width: Option<u32>,
        height: Option<u32>,
    },
    InvalidDimensions,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CachedDimensions {
    display: *mut c_void,
    surface: *mut c_void,
    dimensions: EglDimensions,
}

#[derive(Default)]
struct SurfaceDimensionCache {
    dimensions: Option<CachedDimensions>,
    last_query_error: Option<EglDimensionError>,
}

impl SurfaceDimensionCache {
    fn resolve(
        &mut self,
        snapshot: EglSnapshot,
        queried: Result<EglDimensions, EglDimensionError>,
        fallback: Option<EglDimensions>,
    ) -> Option<EglDimensions> {
        if !snapshot.is_render_ready() {
            *self = Self::default();
            return None;
        }

        let same_surface = self.dimensions.is_some_and(|cached| {
            cached.display == snapshot.display && cached.surface == snapshot.draw_surface
        });
        if !same_surface {
            self.dimensions = None;
            self.last_query_error = None;
        }

        let queried = match queried {
            Ok(dimensions) => {
                self.last_query_error = None;
                Some(dimensions)
            }
            Err(error) => {
                if self.last_query_error != Some(error) {
                    match error {
                        EglDimensionError::QueryFailed { width, height } => {
                            log::error!(
                                "eglQuerySurface failed (EGL_WIDTH error: {width:?}, EGL_HEIGHT error: {height:?})"
                            );
                        }
                        EglDimensionError::InvalidDimensions => {
                            log::error!("eglQuerySurface returned invalid dimensions");
                        }
                    }
                }
                self.last_query_error = Some(error);
                None
            }
        };
        let dimensions = queried
            .or_else(|| {
                fallback.filter(|size| EglDimensions::new(size.width, size.height).is_some())
            })
            .or_else(|| self.dimensions.map(|cached| cached.dimensions));
        if let Some(dimensions) = dimensions {
            self.dimensions = Some(CachedDimensions {
                display: snapshot.display,
                surface: snapshot.draw_surface,
                dimensions,
            });
        }
        dimensions
    }
}

thread_local! {
    static SURFACE_DIMENSIONS: RefCell<SurfaceDimensionCache> =
        RefCell::new(SurfaceDimensionCache::default());
}

pub(crate) fn invalidate_surface_dimensions() {
    SURFACE_DIMENSIONS.with(|cache| *cache.borrow_mut() = SurfaceDimensionCache::default());
}

pub(crate) fn resolve_surface_dimensions(
    snapshot: EglSnapshot,
    fallback: Option<EglDimensions>,
) -> Option<EglDimensions> {
    let queried = query_surface_dimensions(snapshot);
    SURFACE_DIMENSIONS.with(|cache| cache.borrow_mut().resolve(snapshot, queried, fallback))
}

fn query_surface_dimensions(snapshot: EglSnapshot) -> Result<EglDimensions, EglDimensionError> {
    if !snapshot.is_render_ready() {
        return Err(EglDimensionError::InvalidDimensions);
    }

    #[cfg(target_os = "android")]
    unsafe {
        let mut width = 0;
        let mut height = 0;
        clear_previous_egl_error();
        let width_ok = eglQuerySurface(
            snapshot.display,
            snapshot.draw_surface,
            EGL_WIDTH,
            &mut width,
        );
        let width_error = if width_ok == 0 {
            Some(eglGetError())
        } else {
            None
        };
        clear_previous_egl_error();
        let height_ok = eglQuerySurface(
            snapshot.display,
            snapshot.draw_surface,
            EGL_HEIGHT,
            &mut height,
        );
        let height_error = if height_ok == 0 {
            Some(eglGetError())
        } else {
            None
        };
        if width_error.is_some() || height_error.is_some() {
            return Err(EglDimensionError::QueryFailed {
                width: width_error,
                height: height_error,
            });
        }
        return EglDimensions::new(width, height).ok_or(EglDimensionError::InvalidDimensions);
    }

    #[cfg(not(target_os = "android"))]
    {
        Err(EglDimensionError::QueryFailed {
            width: None,
            height: None,
        })
    }
}

#[cfg(target_os = "android")]
unsafe fn clear_previous_egl_error() {
    let error = eglGetError();
    if error != EGL_SUCCESS {
        log::debug!("Pre-existing EGL error before surface query: {error:#x}");
    }
}

#[cfg(target_os = "android")]
#[link(name = "EGL")]
extern "C" {
    fn eglGetCurrentDisplay() -> *mut c_void;
    fn eglGetCurrentContext() -> *mut c_void;
    fn eglGetCurrentSurface(readdraw: i32) -> *mut c_void;
    fn eglQuerySurface(
        display: *mut c_void,
        surface: *mut c_void,
        attribute: i32,
        value: *mut i32,
    ) -> u32;
    fn eglGetError() -> u32;
}

#[cfg(test)]
mod tests {
    use super::{EglDimensions, EglSnapshot};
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

    #[test]
    fn dimension_cache_uses_fallback_and_retains_only_for_same_surface() {
        let first = EglSnapshot {
            display: handle(1),
            context: handle(2),
            draw_surface: handle(3),
            read_surface: handle(3),
        };
        let fallback = EglDimensions::new(1080, 1920);
        let mut cache = super::SurfaceDimensionCache::default();

        assert_eq!(
            cache.resolve(
                first,
                Err(super::EglDimensionError::QueryFailed {
                    width: Some(1),
                    height: None,
                }),
                fallback
            ),
            fallback
        );
        assert_eq!(
            cache.resolve(
                first,
                Err(super::EglDimensionError::QueryFailed {
                    width: Some(1),
                    height: None,
                }),
                None
            ),
            fallback
        );

        let replacement = EglSnapshot {
            draw_surface: handle(4),
            read_surface: handle(4),
            ..first
        };
        assert_eq!(
            cache.resolve(
                replacement,
                Err(super::EglDimensionError::QueryFailed {
                    width: Some(1),
                    height: None,
                }),
                None
            ),
            None
        );
    }

    #[test]
    fn invalid_surface_clears_cached_dimensions() {
        let valid = EglSnapshot {
            display: handle(1),
            context: handle(2),
            draw_surface: handle(3),
            read_surface: handle(3),
        };
        let dimensions = EglDimensions::new(1080, 1920);
        let mut cache = super::SurfaceDimensionCache::default();
        assert_eq!(
            cache.resolve(valid, Ok(dimensions.unwrap()), None),
            dimensions
        );
        assert_eq!(
            cache.resolve(
                EglSnapshot::default(),
                Err(super::EglDimensionError::QueryFailed {
                    width: Some(1),
                    height: None,
                }),
                None
            ),
            None
        );
        assert_eq!(
            cache.resolve(
                valid,
                Err(super::EglDimensionError::QueryFailed {
                    width: Some(1),
                    height: None,
                }),
                None
            ),
            None
        );
    }

    #[test]
    fn zero_or_negative_dimensions_are_rejected() {
        assert_eq!(super::EglDimensions::new(0, 100), None);
        assert_eq!(super::EglDimensions::new(100, -1), None);
    }

    #[test]
    fn queried_dimensions_take_precedence_over_window_fallback() {
        let platform = EglSnapshot {
            display: handle(1),
            context: handle(2),
            draw_surface: handle(3),
            read_surface: handle(3),
        };
        let queried = EglDimensions::new(1440, 2560);
        let fallback = EglDimensions::new(1080, 1920);
        let mut cache = super::SurfaceDimensionCache::default();

        assert_eq!(
            cache.resolve(platform, Ok(queried.unwrap()), fallback),
            queried
        );
    }
}
