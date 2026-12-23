use super::{
    ffi,
    ui::{c_string, require_active_frame, Ui, UiError},
};

pub fn separator() {
    if !legacy_frame_active() {
        return;
    }
    unsafe { ffi::ImGui_Separator() }
}

pub fn same_line() {
    if !legacy_frame_active() {
        return;
    }
    unsafe { ffi::ImGui_SameLine() }
}

pub fn same_line_at(offset_from_start_x: f32, spacing: f32) {
    if !legacy_frame_active() {
        return;
    }
    if !offset_from_start_x.is_finite() || !spacing.is_finite() {
        log::warn!("Unable to set ImGui same-line position: values must be finite");
        return;
    }
    unsafe { ffi::ImGui_SameLineAt(offset_from_start_x, spacing) }
}

pub fn spacing() {
    if !legacy_frame_active() {
        return;
    }
    unsafe { ffi::ImGui_Spacing() }
}

pub fn columns(count: i32, id: Option<&str>, border: bool) {
    if let Err(error) = try_columns(count, id, border) {
        log::warn!("Unable to set ImGui columns: {error}");
    }
}

pub fn try_columns(count: i32, id: Option<&str>, border: bool) -> Result<(), UiError> {
    require_frame()?;
    if count <= 0 {
        return Err(UiError::InvalidArgument);
    }
    let id = id.map(c_string).transpose()?;
    unsafe {
        ffi::ImGui_Columns(
            count,
            id.as_ref().map_or(std::ptr::null(), |value| value.as_ptr()),
            border,
        )
    };
    Ok(())
}

pub fn next_column() {
    if !legacy_frame_active() {
        return;
    }
    unsafe { ffi::ImGui_NextColumn() }
}

pub fn set_column_offset(column_index: i32, offset: f32) {
    if let Err(error) = try_set_column_offset(column_index, offset) {
        log::warn!("Unable to set ImGui column offset: {error}");
    }
}

pub fn try_set_column_offset(column_index: i32, offset: f32) -> Result<(), UiError> {
    require_frame()?;
    if column_index < 0 || !offset.is_finite() {
        return Err(UiError::InvalidArgument);
    }
    unsafe { ffi::ImGui_SetColumnOffset(column_index, offset) };
    Ok(())
}

fn require_frame() -> Result<(), UiError> {
    require_active_frame()
}

fn legacy_frame_active() -> bool {
    if let Err(error) = require_frame() {
        log::warn!("Unable to perform ImGui layout operation: {error}");
        false
    } else {
        true
    }
}

impl Ui<'_> {
    pub fn separator(&mut self) -> Result<(), UiError> {
        self.ensure_active()?;
        unsafe { ffi::ImGui_Separator() };
        Ok(())
    }

    pub fn same_line(&mut self) -> Result<(), UiError> {
        self.ensure_active()?;
        unsafe { ffi::ImGui_SameLine() };
        Ok(())
    }

    pub fn same_line_at(&mut self, offset_from_start_x: f32, spacing: f32) -> Result<(), UiError> {
        self.ensure_active()?;
        if !offset_from_start_x.is_finite() || !spacing.is_finite() {
            return Err(UiError::InvalidArgument);
        }
        unsafe { ffi::ImGui_SameLineAt(offset_from_start_x, spacing) };
        Ok(())
    }

    pub fn spacing(&mut self) -> Result<(), UiError> {
        self.ensure_active()?;
        unsafe { ffi::ImGui_Spacing() };
        Ok(())
    }

    pub fn columns(&mut self, count: i32, id: Option<&str>, border: bool) -> Result<(), UiError> {
        self.ensure_active()?;
        if count <= 0 {
            return Err(UiError::InvalidArgument);
        }
        let id = id.map(c_string).transpose()?;
        unsafe {
            ffi::ImGui_Columns(
                count,
                id.as_ref().map_or(std::ptr::null(), |value| value.as_ptr()),
                border,
            )
        };
        Ok(())
    }

    pub fn next_column(&mut self) -> Result<(), UiError> {
        self.ensure_active()?;
        unsafe { ffi::ImGui_NextColumn() };
        Ok(())
    }

    pub fn set_column_offset(&mut self, column_index: i32, offset: f32) -> Result<(), UiError> {
        self.ensure_active()?;
        if column_index < 0 || !offset.is_finite() {
            return Err(UiError::InvalidArgument);
        }
        unsafe { ffi::ImGui_SetColumnOffset(column_index, offset) };
        Ok(())
    }
}
