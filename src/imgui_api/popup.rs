use super::{
    ffi,
    ui::{c_string, require_active_frame, require_legacy_frame, Ui, UiError},
};

pub fn open_popup(str_id: &str) {
    if let Err(error) = try_open_popup(str_id) {
        log::warn!("Unable to open ImGui popup: {error}");
    }
}

pub fn try_open_popup(str_id: &str) -> Result<(), UiError> {
    require_active_frame()?;
    let str_id = c_string(str_id)?;
    unsafe { ffi::ImGui_OpenPopup(str_id.as_ptr()) };
    Ok(())
}

#[deprecated(note = "use Ui::popup_modal to balance the popup scope")]
#[allow(deprecated)]
pub fn begin_popup_modal(name: &str, p_open: Option<&mut bool>, flags: i32) -> bool {
    match try_begin_popup_modal(name, p_open, flags) {
        Ok(open) => open,
        Err(error) => {
            log::warn!("Unable to begin ImGui popup: {error}");
            false
        }
    }
}

#[deprecated(note = "use Ui::popup_modal to balance the popup scope")]
pub fn try_begin_popup_modal(
    name: &str,
    p_open: Option<&mut bool>,
    flags: i32,
) -> Result<bool, UiError> {
    require_legacy_frame()?;
    let name = c_string(name)?;
    Ok(unsafe {
        ffi::ImGui_BeginPopupModal(
            name.as_ptr(),
            p_open.map_or(std::ptr::null_mut(), |open| open),
            flags,
        )
    })
}

#[deprecated(note = "use Ui::popup_modal to balance the popup scope")]
pub fn end_popup() {
    if let Err(error) = require_legacy_frame() {
        log::warn!("Unable to end ImGui popup: {error}");
        return;
    }
    unsafe { ffi::ImGui_EndPopup() }
}

struct EndPopup;

impl Drop for EndPopup {
    fn drop(&mut self) {
        unsafe { ffi::ImGui_EndPopup() }
    }
}

impl Ui<'_> {
    pub fn open_popup(&mut self, str_id: &str) -> Result<(), UiError> {
        self.ensure_active()?;
        let str_id = c_string(str_id)?;
        unsafe { ffi::ImGui_OpenPopup(str_id.as_ptr()) };
        Ok(())
    }

    pub fn popup_modal<R>(
        &mut self,
        name: &str,
        p_open: Option<&mut bool>,
        flags: i32,
        draw: impl FnOnce(&mut Self) -> Result<R, UiError>,
    ) -> Result<Option<R>, UiError> {
        self.ensure_active()?;
        let name = c_string(name)?;
        let open = unsafe {
            ffi::ImGui_BeginPopupModal(
                name.as_ptr(),
                p_open.map_or(std::ptr::null_mut(), |open| open),
                flags,
            )
        };
        if !open {
            return Ok(None);
        }
        let guard = EndPopup;
        let result = draw(self).map(Some);
        drop(guard);
        result
    }

    pub(crate) fn close_current_popup(&mut self) -> Result<(), UiError> {
        self.ensure_active()?;
        if !unsafe { ffi::ImGui_CloseCurrentPopup() } {
            return Err(UiError::NativeFailure);
        }
        Ok(())
    }
}
