use super::{
    ffi, frame,
    ui::{require_legacy_frame, Ui, UiError},
};

#[deprecated(note = "use Ui::with_style_color to balance the style stack")]
pub fn push_style_color(index: i32, r: f32, g: f32, b: f32, a: f32) {
    if !legacy_frame_active() {
        return;
    }
    if [r, g, b, a].iter().any(|component| !component.is_finite()) {
        log::warn!("Unable to push ImGui style color: components must be finite");
        return;
    }
    unsafe { ffi::ImGui_PushStyleColor(index, r, g, b, a) }
}

#[deprecated(note = "use Ui::with_style_color to balance the style stack")]
pub fn pop_style_color(count: i32) {
    if !legacy_frame_active() || count <= 0 {
        return;
    }
    unsafe { ffi::ImGui_PopStyleColor(count) }
}

#[deprecated(note = "use Ui::with_style_var to balance the style stack")]
pub fn push_style_var(index: i32, value: f32) {
    if !legacy_frame_active() || !value.is_finite() {
        return;
    }
    unsafe { ffi::ImGui_PushStyleVar(index, value) }
}

#[deprecated(note = "use Ui::with_style_var to balance the style stack")]
pub fn pop_style_var(count: i32) {
    if !legacy_frame_active() || count <= 0 {
        return;
    }
    unsafe { ffi::ImGui_PopStyleVar(count) }
}

#[deprecated(note = "use Ui::with_item_width to balance the item-width stack")]
pub fn push_item_width(width: f32) {
    if !legacy_frame_active() || !width.is_finite() {
        return;
    }
    unsafe { ffi::ImGui_PushItemWidth(width) }
}

#[deprecated(note = "use Ui::with_item_width to balance the item-width stack")]
pub fn pop_item_width() {
    if !legacy_frame_active() {
        return;
    }
    unsafe { ffi::ImGui_PopItemWidth() }
}

fn legacy_frame_active() -> bool {
    if let Err(error) = require_legacy_frame() {
        log::warn!("Unable to access ImGui style stack: {error}");
        false
    } else {
        true
    }
}

struct StyleColorGuard;

impl Drop for StyleColorGuard {
    fn drop(&mut self) {
        unsafe { ffi::ImGui_PopStyleColor(1) }
    }
}

struct StyleVarGuard;

impl Drop for StyleVarGuard {
    fn drop(&mut self) {
        unsafe { ffi::ImGui_PopStyleVar(1) }
    }
}

struct DisabledGuard;

impl Drop for DisabledGuard {
    fn drop(&mut self) {
        unsafe { ffi::ImGui_EndDisabled() }
    }
}

struct ItemWidthGuard;

impl Drop for ItemWidthGuard {
    fn drop(&mut self) {
        unsafe { ffi::ImGui_PopItemWidth() }
    }
}

impl Ui<'_> {
    pub fn with_style_color<R>(
        &mut self,
        index: i32,
        color: [f32; 4],
        draw: impl FnOnce(&mut Self) -> Result<R, UiError>,
    ) -> Result<R, UiError> {
        self.ensure_active()?;
        if color.iter().any(|component| !component.is_finite()) {
            return Err(UiError::InvalidArgument);
        }
        unsafe { ffi::ImGui_PushStyleColor(index, color[0], color[1], color[2], color[3]) };
        let guard = StyleColorGuard;
        let result = draw(self);
        drop(guard);
        result
    }

    pub fn with_style_var<R>(
        &mut self,
        index: i32,
        value: f32,
        draw: impl FnOnce(&mut Self) -> Result<R, UiError>,
    ) -> Result<R, UiError> {
        self.ensure_active()?;
        if !value.is_finite() {
            return Err(UiError::InvalidArgument);
        }
        unsafe { ffi::ImGui_PushStyleVar(index, value) };
        let guard = StyleVarGuard;
        let result = draw(self);
        drop(guard);
        result
    }

    pub(crate) fn with_style_var_vec2<R>(
        &mut self,
        index: i32,
        value: [f32; 2],
        draw: impl FnOnce(&mut Self) -> Result<R, UiError>,
    ) -> Result<R, UiError> {
        self.ensure_active()?;
        if value.iter().any(|component| !component.is_finite()) {
            return Err(UiError::InvalidArgument);
        }
        unsafe { ffi::ImGui_PushStyleVarVec2(index, value[0], value[1]) };
        let guard = StyleVarGuard;
        let result = draw(self);
        drop(guard);
        result
    }

    pub(crate) fn with_disabled<R>(
        &mut self,
        disabled: bool,
        draw: impl FnOnce(&mut Self) -> Result<R, UiError>,
    ) -> Result<R, UiError> {
        self.ensure_active()?;
        unsafe { ffi::ImGui_BeginDisabled(disabled) };
        let guard = DisabledGuard;
        let result = draw(self);
        drop(guard);
        result
    }

    pub fn with_item_width<R>(
        &mut self,
        width: f32,
        draw: impl FnOnce(&mut Self) -> Result<R, UiError>,
    ) -> Result<R, UiError> {
        self.ensure_active()?;
        if !width.is_finite() {
            return Err(UiError::InvalidArgument);
        }
        unsafe { ffi::ImGui_PushItemWidth(width) };
        let guard = ItemWidthGuard;
        let result = draw(self);
        drop(guard);
        result
    }
}

pub(crate) fn scale_all_sizes(scale: f32) -> bool {
    if !scale.is_finite() || scale <= 0.0 || frame::is_frame_active() {
        return false;
    }
    unsafe { ffi::ImGui_StyleScaleAllSizes(scale) }
}
