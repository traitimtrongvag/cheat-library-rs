use super::{
    ffi,
    ui::{c_string, require_legacy_frame, Ui, UiError},
};

pub const WINDOW_NO_TITLE_BAR: i32 = 1 << 0;
pub const WINDOW_NO_RESIZE: i32 = 1 << 1;
pub const WINDOW_NO_MOVE: i32 = 1 << 2;
pub const WINDOW_NO_BACKGROUND: i32 = 1 << 7;
pub const WINDOW_ALWAYS_AUTO_RESIZE: i32 = 1 << 6;
pub const WINDOW_NO_SCROLLBAR: i32 = 1 << 3;
pub const WINDOW_NO_SCROLL_WITH_MOUSE: i32 = 1 << 4;

#[repr(i32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WindowCondition {
    Always = 1,
    Once = 2,
    FirstUseEver = 4,
    Appearing = 8,
}

#[deprecated(note = "use Ui::window to guarantee a matching End call")]
#[allow(deprecated)]
pub fn begin_window(name: &str, p_open: Option<&mut bool>, flags: i32) -> bool {
    match try_begin_window(name, p_open, flags) {
        Ok(visible) => visible,
        Err(_) => false,
    }
}

#[deprecated(note = "use Ui::window to guarantee a matching End call")]
pub fn try_begin_window(
    name: &str,
    p_open: Option<&mut bool>,
    flags: i32,
) -> Result<bool, UiError> {
    require_legacy_frame()?;
    let name = c_string(name)?;
    Ok(unsafe {
        ffi::ImGui_Begin(
            name.as_ptr(),
            p_open.map_or(std::ptr::null_mut(), |open| open),
            flags,
        )
    })
}

#[deprecated(note = "use Ui::window to guarantee a matching End call")]
pub fn end_window() {
    if !legacy_frame_active() {
        return;
    }
    unsafe { ffi::ImGui_End() }
}

#[deprecated(note = "use Ui::child to guarantee a matching EndChild call")]
#[allow(deprecated)]
pub fn begin_child(str_id: &str, width: f32, height: f32, border: bool, flags: i32) -> bool {
    match try_begin_child(str_id, width, height, border, flags) {
        Ok(visible) => visible,
        Err(_) => false,
    }
}

#[deprecated(note = "use Ui::child to guarantee a matching EndChild call")]
pub fn try_begin_child(
    str_id: &str,
    width: f32,
    height: f32,
    border: bool,
    flags: i32,
) -> Result<bool, UiError> {
    require_legacy_frame()?;
    if !width.is_finite() || !height.is_finite() || width < 0.0 || height < 0.0 {
        return Err(UiError::InvalidArgument);
    }
    let str_id = c_string(str_id)?;
    Ok(unsafe { ffi::ImGui_BeginChild(str_id.as_ptr(), width, height, border, flags) })
}

#[deprecated(note = "use Ui::child to guarantee a matching EndChild call")]
pub fn end_child() {
    if !legacy_frame_active() {
        return;
    }
    unsafe { ffi::ImGui_EndChild() }
}

fn legacy_frame_active() -> bool {
    if require_legacy_frame().is_err() {
        false
    } else {
        true
    }
}

struct EndWindow;

impl Drop for EndWindow {
    fn drop(&mut self) {
        unsafe { ffi::ImGui_End() }
    }
}

struct EndChild;

impl Drop for EndChild {
    fn drop(&mut self) {
        unsafe { ffi::ImGui_EndChild() }
    }
}

impl Ui<'_> {
    pub(crate) fn current_window_bounds(&mut self) -> Result<[f32; 4], UiError> {
        self.ensure_active()?;
        let mut x = 0.0;
        let mut y = 0.0;
        let mut width = 0.0;
        let mut height = 0.0;
        if !unsafe { ffi::ImGui_GetCurrentWindowBounds(&mut x, &mut y, &mut width, &mut height) } {
            return Err(UiError::NativeFailure);
        }
        Ok([x, y, width, height])
    }

    pub fn window<R>(
        &mut self,
        name: &str,
        flags: i32,
        draw: impl FnOnce(&mut Self) -> Result<R, UiError>,
    ) -> Result<Option<R>, UiError> {
        self.window_with_open(name, None, flags, draw)
    }

    pub fn window_with_open<R>(
        &mut self,
        name: &str,
        p_open: Option<&mut bool>,
        flags: i32,
        draw: impl FnOnce(&mut Self) -> Result<R, UiError>,
    ) -> Result<Option<R>, UiError> {
        self.ensure_active()?;
        let name = c_string(name)?;
        let visible = unsafe {
            ffi::ImGui_Begin(
                name.as_ptr(),
                p_open.map_or(std::ptr::null_mut(), |open| open),
                flags,
            )
        };
        let guard = EndWindow;
        let result = if visible {
            draw(self).map(Some)
        } else {
            Ok(None)
        };
        drop(guard);
        result
    }

    pub fn child<R>(
        &mut self,
        str_id: &str,
        width: f32,
        height: f32,
        border: bool,
        flags: i32,
        draw: impl FnOnce(&mut Self) -> Result<R, UiError>,
    ) -> Result<Option<R>, UiError> {
        self.ensure_active()?;
        if !width.is_finite() || !height.is_finite() || width < 0.0 || height < 0.0 {
            return Err(UiError::InvalidArgument);
        }
        let str_id = c_string(str_id)?;
        let visible =
            unsafe { ffi::ImGui_BeginChild(str_id.as_ptr(), width, height, border, flags) };
        let guard = EndChild;
        let result = if visible {
            draw(self).map(Some)
        } else {
            Ok(None)
        };
        drop(guard);
        result
    }

    pub fn set_next_position(
        &mut self,
        x: f32,
        y: f32,
        condition: WindowCondition,
    ) -> Result<(), UiError> {
        self.ensure_active()?;
        if !x.is_finite() || !y.is_finite() {
            return Err(UiError::InvalidArgument);
        }
        if !unsafe { ffi::ImGui_SetNextWindowPos(x, y, condition as i32) } {
            return Err(UiError::NativeFailure);
        }
        Ok(())
    }

    pub(crate) fn set_next_position_pivot(
        &mut self,
        x: f32,
        y: f32,
        condition: WindowCondition,
        pivot_x: f32,
        pivot_y: f32,
    ) -> Result<(), UiError> {
        self.ensure_active()?;
        if ![x, y, pivot_x, pivot_y].iter().all(|value| value.is_finite()) {
            return Err(UiError::InvalidArgument);
        }
        if !unsafe {
            ffi::ImGui_SetNextWindowPosPivot(
                x, y, condition as i32, pivot_x, pivot_y,
            )
        } {
            return Err(UiError::NativeFailure);
        }
        Ok(())
    }

    pub fn set_next_size(
        &mut self,
        width: f32,
        height: f32,
        condition: WindowCondition,
    ) -> Result<(), UiError> {
        self.ensure_active()?;
        if !width.is_finite() || !height.is_finite() || width < 0.0 || height < 0.0 {
            return Err(UiError::InvalidArgument);
        }
        if !unsafe { ffi::ImGui_SetNextWindowSize(width, height, condition as i32) } {
            return Err(UiError::NativeFailure);
        }
        Ok(())
    }

    pub(crate) fn set_current_window_position(
        &mut self,
        x: f32,
        y: f32,
    ) -> Result<(), UiError> {
        self.ensure_active()?;
        if !x.is_finite() || !y.is_finite() {
            return Err(UiError::InvalidArgument);
        }
        if !unsafe { ffi::ImGui_SetCurrentWindowPos(x, y) } {
            return Err(UiError::NativeFailure);
        }
        Ok(())
    }

    pub(crate) fn set_next_size_constraints(
        &mut self,
        min_width: f32,
        min_height: f32,
        max_width: f32,
        max_height: f32,
    ) -> Result<(), UiError> {
        self.ensure_active()?;
        if !min_width.is_finite()
            || !min_height.is_finite()
            || !max_width.is_finite()
            || !max_height.is_finite()
            || min_width < 0.0
            || min_height < 0.0
            || max_width < min_width
            || max_height < min_height
        {
            return Err(UiError::InvalidArgument);
        }
        if !unsafe {
            ffi::ImGui_SetNextWindowSizeConstraints(min_width, min_height, max_width, max_height)
        } {
            return Err(UiError::NativeFailure);
        }
        Ok(())
    }

    pub fn set_next_background_alpha(&mut self, alpha: f32) -> Result<(), UiError> {
        self.ensure_active()?;
        if !alpha.is_finite() || !(0.0..=1.0).contains(&alpha) {
            return Err(UiError::InvalidArgument);
        }
        if !unsafe { ffi::ImGui_SetNextWindowBgAlpha(alpha) } {
            return Err(UiError::NativeFailure);
        }
        Ok(())
    }
}
