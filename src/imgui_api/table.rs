use super::{
    ffi,
    ui::{c_string, require_legacy_frame, Ui, UiError},
};

#[deprecated(note = "use Ui::table to guarantee a matching EndTable call")]
#[allow(deprecated)]
pub fn begin_table(str_id: &str, columns: i32, flags: i32) -> bool {
    match try_begin_table(str_id, columns, flags) {
        Ok(open) => open,
        Err(_) => false,
    }
}

#[deprecated(note = "use Ui::table to guarantee a matching EndTable call")]
pub fn try_begin_table(str_id: &str, columns: i32, flags: i32) -> Result<bool, UiError> {
    require_legacy_frame()?;
    if columns <= 0 {
        return Err(UiError::InvalidArgument);
    }
    let str_id = c_string(str_id)?;
    Ok(unsafe { ffi::ImGui_BeginTable(str_id.as_ptr(), columns, flags) })
}

#[deprecated(note = "use Ui::table to guarantee a matching EndTable call")]
pub fn end_table() {
    if require_legacy_frame().is_err() {
        return;
    }
    unsafe { ffi::ImGui_EndTable() }
}

#[deprecated(note = "use Ui::table and Ui::table_next_column")]
pub fn table_next_column() {
    if require_legacy_frame().is_err() {
        return;
    }
    unsafe { ffi::ImGui_TableNextColumn() }
}

struct EndTable;

impl Drop for EndTable {
    fn drop(&mut self) {
        unsafe { ffi::ImGui_EndTable() }
    }
}

impl Ui<'_> {
    pub fn table<R>(
        &mut self,
        str_id: &str,
        columns: i32,
        flags: i32,
        draw: impl FnOnce(&mut Self) -> Result<R, UiError>,
    ) -> Result<Option<R>, UiError> {
        self.ensure_active()?;
        if columns <= 0 {
            return Err(UiError::InvalidArgument);
        }
        let str_id = c_string(str_id)?;
        if !unsafe { ffi::ImGui_BeginTable(str_id.as_ptr(), columns, flags) } {
            return Ok(None);
        }
        let guard = EndTable;
        let result = draw(self).map(Some);
        drop(guard);
        result
    }

    pub fn table_next_column(&mut self) -> Result<(), UiError> {
        self.ensure_active()?;
        unsafe { ffi::ImGui_TableNextColumn() };
        Ok(())
    }
}
