use super::{
    ffi,
    ui::{c_string, require_active_frame, Ui, UiError},
};
use std::os::raw::{c_char, c_float, c_int};

fn require_frame() -> Result<(), UiError> {
    require_active_frame()
}

fn valid_input_buffer(buffer: &[u8]) -> bool {
    !buffer.is_empty() && buffer.contains(&0)
}

pub fn try_text(value: &str) -> Result<(), UiError> {
    require_frame()?;
    let value = c_string(value)?;
    unsafe { ffi::ImGui_Text(value.as_ptr()) };
    Ok(())
}

pub fn text(value: &str) {
    if let Err(error) = try_text(value) {
        log::warn!("Unable to draw ImGui text: {error}");
    }
}

pub fn try_button(label: &str) -> Result<bool, UiError> {
    try_button_size(label, 0.0, 0.0)
}

pub fn button(label: &str) -> bool {
    legacy_widget("button", try_button(label))
}

pub fn try_button_size(label: &str, width: f32, height: f32) -> Result<bool, UiError> {
    require_frame()?;
    if !width.is_finite() || !height.is_finite() || width < 0.0 || height < 0.0 {
        return Err(UiError::InvalidArgument);
    }
    let label = c_string(label)?;
    Ok(unsafe { ffi::ImGui_Button(label.as_ptr(), width, height) })
}

pub fn button_size(label: &str, width: f32, height: f32) -> bool {
    legacy_widget("button", try_button_size(label, width, height))
}

pub fn try_checkbox(label: &str, value: &mut bool) -> Result<bool, UiError> {
    require_frame()?;
    let label = c_string(label)?;
    Ok(unsafe { ffi::ImGui_Checkbox(label.as_ptr(), value) })
}

pub fn checkbox(label: &str, value: &mut bool) -> bool {
    legacy_widget("checkbox", try_checkbox(label, value))
}

pub fn try_slider_int(label: &str, value: &mut i32, min: i32, max: i32) -> Result<bool, UiError> {
    require_frame()?;
    if min > max {
        return Err(UiError::InvalidArgument);
    }
    let label = c_string(label)?;
    Ok(unsafe { ffi::ImGui_SliderInt(label.as_ptr(), value as *mut c_int, min, max) })
}

pub fn slider_int(label: &str, value: &mut i32, min: i32, max: i32) -> bool {
    legacy_widget("integer slider", try_slider_int(label, value, min, max))
}

pub fn try_slider_float(label: &str, value: &mut f32, min: f32, max: f32) -> Result<bool, UiError> {
    require_frame()?;
    if !min.is_finite() || !max.is_finite() || min > max {
        return Err(UiError::InvalidArgument);
    }
    let label = c_string(label)?;
    Ok(unsafe { ffi::ImGui_SliderFloat(label.as_ptr(), value as *mut c_float, min, max) })
}

pub fn slider_float(label: &str, value: &mut f32, min: f32, max: f32) -> bool {
    legacy_widget("float slider", try_slider_float(label, value, min, max))
}

pub fn try_input_text(label: &str, buffer: &mut [u8], flags: i32) -> Result<bool, UiError> {
    require_frame()?;
    if !valid_input_buffer(buffer) {
        return Err(UiError::InvalidInputBuffer);
    }
    let label = c_string(label)?;
    Ok(unsafe {
        ffi::ImGui_InputText(
            label.as_ptr(),
            buffer.as_mut_ptr() as *mut c_char,
            buffer.len(),
            flags,
        )
    })
}

pub fn input_text(label: &str, buffer: &mut [u8], flags: i32) -> bool {
    legacy_widget("input text", try_input_text(label, buffer, flags))
}

pub fn get_framerate() -> f32 {
    if let Err(error) = require_frame() {
        log::warn!("Unable to read ImGui framerate: {error}");
        return 0.0;
    }
    unsafe { ffi::ImGui_GetFramerate() }
}

fn legacy_widget(name: &str, result: Result<bool, UiError>) -> bool {
    match result {
        Ok(changed) => changed,
        Err(error) => {
            log::warn!("Unable to draw ImGui {name}: {error}");
            false
        }
    }
}

impl Ui<'_> {
    pub fn text(&mut self, value: &str) -> Result<(), UiError> {
        self.ensure_active()?;
        let value = c_string(value)?;
        unsafe { ffi::ImGui_Text(value.as_ptr()) };
        Ok(())
    }

    pub fn button(&mut self, label: &str) -> Result<bool, UiError> {
        self.button_size(label, 0.0, 0.0)
    }

    pub fn button_size(&mut self, label: &str, width: f32, height: f32) -> Result<bool, UiError> {
        self.ensure_active()?;
        if !width.is_finite() || !height.is_finite() || width < 0.0 || height < 0.0 {
            return Err(UiError::InvalidArgument);
        }
        let label = c_string(label)?;
        Ok(unsafe { ffi::ImGui_Button(label.as_ptr(), width, height) })
    }

    pub fn checkbox(&mut self, label: &str, value: &mut bool) -> Result<bool, UiError> {
        self.ensure_active()?;
        let label = c_string(label)?;
        Ok(unsafe { ffi::ImGui_Checkbox(label.as_ptr(), value) })
    }

    pub fn slider_int(
        &mut self,
        label: &str,
        value: &mut i32,
        min: i32,
        max: i32,
    ) -> Result<bool, UiError> {
        self.ensure_active()?;
        if min > max {
            return Err(UiError::InvalidArgument);
        }
        let label = c_string(label)?;
        Ok(unsafe { ffi::ImGui_SliderInt(label.as_ptr(), value, min, max) })
    }

    pub fn slider_float(
        &mut self,
        label: &str,
        value: &mut f32,
        min: f32,
        max: f32,
    ) -> Result<bool, UiError> {
        self.ensure_active()?;
        if !min.is_finite() || !max.is_finite() || min > max {
            return Err(UiError::InvalidArgument);
        }
        let label = c_string(label)?;
        Ok(unsafe { ffi::ImGui_SliderFloat(label.as_ptr(), value, min, max) })
    }

    pub fn input_text(
        &mut self,
        label: &str,
        buffer: &mut [u8],
        flags: i32,
    ) -> Result<bool, UiError> {
        self.ensure_active()?;
        if !valid_input_buffer(buffer) {
            return Err(UiError::InvalidInputBuffer);
        }

        let label = c_string(label)?;
        Ok(unsafe {
            ffi::ImGui_InputText(
                label.as_ptr(),
                buffer.as_mut_ptr() as *mut c_char,
                buffer.len(),
                flags,
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::valid_input_buffer;

    #[test]
    fn input_buffer_must_have_nul_terminator_capacity() {
        assert!(!valid_input_buffer(&[]));
        assert!(!valid_input_buffer(b"no terminator"));
        assert!(valid_input_buffer(b"\0"));
        assert!(valid_input_buffer(b"text\0"));
    }
}
