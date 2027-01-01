use super::{context, ffi, font::FontError};
use std::ffi::{CString, NulError};
use std::marker::PhantomData;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UiError {
    InteriorNul,
    InvalidInputBuffer,
    InvalidArgument,
    NativeFailure,
    ContextOwned,
    ContextUnavailable,
    FrameNotActive,
    Font(FontError),
}

impl std::fmt::Display for UiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for UiError {}

pub(crate) fn c_string(value: &str) -> Result<CString, UiError> {
    CString::new(value).map_err(|_: NulError| UiError::InteriorNul)
}

pub(crate) fn require_active_frame() -> Result<(), UiError> {
    if let Some(error) = frame_access_error(context::is_active(), super::frame::is_frame_active()) {
        return Err(error);
    }
    Ok(())
}

pub(crate) fn require_legacy_frame() -> Result<(), UiError> {
    if context::is_owned() {
        return Err(UiError::ContextOwned);
    }
    require_active_frame()
}

fn frame_access_error(context_active: bool, frame_active: bool) -> Option<UiError> {
    if !context_active {
        Some(UiError::ContextUnavailable)
    } else if !frame_active {
        Some(UiError::FrameNotActive)
    } else {
        None
    }
}

pub struct Ui<'frame> {
    generation: u64,
    _frame: PhantomData<&'frame mut ()>,
    _thread_bound: PhantomData<Rc<()>>,
}

impl<'frame> Ui<'frame> {
    pub(crate) fn new(generation: u64, _frame: &'frame mut ()) -> Self {
        Self {
            generation,
            _frame: PhantomData,
            _thread_bound: PhantomData,
        }
    }

    pub(crate) fn ensure_active(&self) -> Result<(), UiError> {
        if !context::is_generation_active(self.generation) {
            return Err(UiError::ContextUnavailable);
        }
        require_active_frame()
    }

    pub(crate) fn delta_time(&mut self) -> Result<f32, UiError> {
        self.ensure_active()?;
        Ok(unsafe { ffi::ImGui_GetDeltaTime() })
    }

    pub(crate) fn set_cursor_position(&mut self, x: f32, y: f32) -> Result<(), UiError> {
        self.ensure_active()?;
        if !x.is_finite() || !y.is_finite() {
            return Err(UiError::InvalidArgument);
        }
        if !unsafe { ffi::ImGui_SetCursorPos(x, y) } {
            return Err(UiError::NativeFailure);
        }
        Ok(())
    }

    pub(crate) fn cursor_screen_position(&mut self) -> Result<[f32; 2], UiError> {
        self.ensure_active()?;
        let mut x = 0.0;
        let mut y = 0.0;
        if !unsafe { ffi::ImGui_GetCursorScreenPos(&mut x, &mut y) } {
            return Err(UiError::NativeFailure);
        }
        Ok([x, y])
    }

    pub(crate) fn invisible_button(
        &mut self,
        label: &str,
        width: f32,
        height: f32,
    ) -> Result<bool, UiError> {
        self.ensure_active()?;
        if !width.is_finite() || !height.is_finite() || width < 0.0 || height < 0.0 {
            return Err(UiError::InvalidArgument);
        }
        let label = c_string(label)?;
        Ok(unsafe { ffi::ImGui_InvisibleButton(label.as_ptr(), width, height) })
    }

    pub(crate) fn item_hovered(&mut self) -> Result<bool, UiError> {
        self.ensure_active()?;
        Ok(unsafe { ffi::ImGui_IsItemHovered() })
    }

    pub(crate) fn item_active(&mut self) -> Result<bool, UiError> {
        self.ensure_active()?;
        Ok(unsafe { ffi::ImGui_IsItemActive() })
    }

    /// Returns whether Dear ImGui currently requests text input from the platform.
    pub fn wants_text_input(&mut self) -> Result<bool, UiError> {
        self.ensure_active()?;
        Ok(unsafe { ffi::ImGui_WantsTextInput() })
    }

    pub(crate) fn mouse_dragging(&mut self, button: i32) -> Result<bool, UiError> {
        self.ensure_active()?;
        if !(0..3).contains(&button) {
            return Err(UiError::InvalidArgument);
        }
        Ok(unsafe { ffi::ImGui_IsMouseDragging(button) })
    }

    pub(crate) fn mouse_released(&mut self, button: i32) -> Result<bool, UiError> {
        self.ensure_active()?;
        if !(0..3).contains(&button) {
            return Err(UiError::InvalidArgument);
        }
        Ok(unsafe { ffi::ImGui_IsMouseReleased(button) })
    }

    pub(crate) fn mouse_delta(&mut self) -> Result<[f32; 2], UiError> {
        self.ensure_active()?;
        let mut x = 0.0;
        let mut y = 0.0;
        if !unsafe { ffi::ImGui_GetMouseDelta(&mut x, &mut y) } {
            return Err(UiError::NativeFailure);
        }
        Ok([x, y])
    }

    pub(crate) fn calc_text_size(&mut self, text: &str) -> Result<[f32; 2], UiError> {
        self.ensure_active()?;
        let text = c_string(text)?;
        let mut width = 0.0;
        let mut height = 0.0;
        if !unsafe { ffi::ImGui_CalcTextSize(text.as_ptr(), &mut width, &mut height) } {
            return Err(UiError::NativeFailure);
        }
        Ok([width, height])
    }

    pub(crate) fn draw_rect_filled(
        &mut self,
        min: [f32; 2],
        max: [f32; 2],
        color: [f32; 4],
        rounding: f32,
    ) -> Result<(), UiError> {
        self.ensure_active()?;
        if min
            .iter()
            .chain(max.iter())
            .chain(color.iter())
            .any(|v| !v.is_finite())
            || !rounding.is_finite()
            || rounding < 0.0
        {
            return Err(UiError::InvalidArgument);
        }
        if !unsafe {
            ffi::ImGui_DrawRectFilled(
                min[0], min[1], max[0], max[1], color[0], color[1], color[2], color[3], rounding,
            )
        } {
            return Err(UiError::NativeFailure);
        }
        Ok(())
    }

    pub(crate) fn draw_text_at(
        &mut self,
        x: f32,
        y: f32,
        color: [f32; 4],
        text: &str,
    ) -> Result<(), UiError> {
        self.ensure_active()?;
        if !x.is_finite() || !y.is_finite() || color.iter().any(|component| !component.is_finite())
        {
            return Err(UiError::InvalidArgument);
        }
        let text = c_string(text)?;
        if !unsafe {
            ffi::ImGui_DrawTextAt(x, y, color[0], color[1], color[2], color[3], text.as_ptr())
        } {
            return Err(UiError::NativeFailure);
        }
        Ok(())
    }

    pub(crate) fn draw_logo_at(
        &mut self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        alpha: f32,
    ) -> Result<(), UiError> {
        self.ensure_active()?;
        if ![x, y, width, height, alpha]
            .iter()
            .all(|value| value.is_finite())
            || width <= 0.0
            || height <= 0.0
            || !(0.0..=1.0).contains(&alpha)
        {
            return Err(UiError::InvalidArgument);
        }
        if !unsafe { ffi::ImGui_DrawLogoAt(x, y, width, height, alpha) } {
            return Err(UiError::NativeFailure);
        }
        Ok(())
    }

    pub fn set_texture_rgba(
        &mut self,
        pixels: &[u8],
        width: i32,
        height: i32,
    ) -> Result<(), UiError> {
        self.ensure_active()?;
        if width <= 0 || height <= 0 {
            return Err(UiError::InvalidArgument);
        }
        let expected = (width as usize)
            .checked_mul(height as usize)
            .and_then(|count| count.checked_mul(4))
            .ok_or(UiError::InvalidArgument)?;
        if pixels.len() != expected {
            return Err(UiError::InvalidArgument);
        }
        if !unsafe { ffi::ImGui_SetTextureRGBA(pixels.as_ptr(), pixels.len(), width, height) } {
            return Err(UiError::NativeFailure);
        }
        Ok(())
    }

    pub fn draw_texture_at(
        &mut self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        alpha: f32,
    ) -> Result<(), UiError> {
        self.ensure_active()?;
        if ![x, y, width, height, alpha]
            .iter()
            .all(|value| value.is_finite())
            || width <= 0.0
            || height <= 0.0
            || !(0.0..=1.0).contains(&alpha)
        {
            return Err(UiError::InvalidArgument);
        }
        if !unsafe { ffi::ImGui_DrawTextureAt(x, y, width, height, alpha) } {
            return Err(UiError::NativeFailure);
        }
        Ok(())
    }

    pub(crate) fn style_color(&mut self, index: i32) -> Result<[f32; 4], UiError> {
        self.ensure_active()?;
        let mut color = [0.0; 4];
        if !unsafe {
            ffi::ImGui_GetStyleColor(
                index,
                &mut color[0],
                &mut color[1],
                &mut color[2],
                &mut color[3],
            )
        } {
            return Err(UiError::InvalidArgument);
        }
        Ok(color)
    }

    pub(crate) fn set_mouse_cursor(&mut self, cursor: i32) -> Result<(), UiError> {
        self.ensure_active()?;
        if !unsafe { ffi::ImGui_SetMouseCursor(cursor) } {
            return Err(UiError::InvalidArgument);
        }
        Ok(())
    }

    pub(crate) fn with_window_font_scale<R>(
        &mut self,
        scale: f32,
        draw: impl FnOnce(&mut Self) -> Result<R, UiError>,
    ) -> Result<R, UiError> {
        self.ensure_active()?;
        if !scale.is_finite() || scale <= 0.0 {
            return Err(UiError::InvalidArgument);
        }
        if !unsafe { ffi::ImGui_SetWindowFontScale(scale) } {
            return Err(UiError::NativeFailure);
        }
        let guard = WindowFontScaleGuard;
        let result = draw(self);
        drop(guard);
        result
    }
}

struct WindowFontScaleGuard;

impl Drop for WindowFontScaleGuard {
    fn drop(&mut self) {
        unsafe {
            ffi::ImGui_SetWindowFontScale(1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{c_string, frame_access_error, UiError};

    #[test]
    fn c_string_rejects_interior_nul_without_panicking() {
        assert_eq!(c_string("valid").unwrap().to_bytes(), b"valid");
        assert_eq!(c_string("invalid\0text"), Err(UiError::InteriorNul));
    }

    #[test]
    fn frame_access_requires_context_and_frame() {
        assert_eq!(
            frame_access_error(false, false),
            Some(UiError::ContextUnavailable)
        );
        assert_eq!(
            frame_access_error(true, false),
            Some(UiError::FrameNotActive)
        );
        assert_eq!(frame_access_error(true, true), None);
    }
}
