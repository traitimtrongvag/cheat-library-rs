use super::{
    ffi,
    ui::{c_string, Ui, UiError},
};

struct EndTabBar;

impl Drop for EndTabBar {
    fn drop(&mut self) {
        unsafe { ffi::ImGui_EndTabBar() }
    }
}

struct EndTabItem;

impl Drop for EndTabItem {
    fn drop(&mut self) {
        unsafe { ffi::ImGui_EndTabItem() }
    }
}

impl Ui<'_> {
    pub fn tab_bar<R>(
        &mut self,
        id: &str,
        flags: i32,
        draw: impl FnOnce(&mut Self) -> Result<R, UiError>,
    ) -> Result<Option<R>, UiError> {
        self.ensure_active()?;
        let id = c_string(id)?;
        if !unsafe { ffi::ImGui_BeginTabBar(id.as_ptr(), flags) } {
            return Ok(None);
        }
        let guard = EndTabBar;
        let result = draw(self).map(Some);
        drop(guard);
        result
    }

    pub fn tab_item<R>(
        &mut self,
        label: &str,
        p_open: Option<&mut bool>,
        flags: i32,
        draw: impl FnOnce(&mut Self) -> Result<R, UiError>,
    ) -> Result<Option<R>, UiError> {
        self.ensure_active()?;
        let label = c_string(label)?;
        if !unsafe {
            ffi::ImGui_BeginTabItem(
                label.as_ptr(),
                p_open.map_or(std::ptr::null_mut(), |open| open),
                flags,
            )
        } {
            return Ok(None);
        }
        let guard = EndTabItem;
        let result = draw(self).map(Some);
        drop(guard);
        result
    }
}
