use super::ffi;

#[repr(i32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Theme {
    Dark = 0,
    Light = 1,
    Classic = 2,
    TemplateCyan = 3,
}

pub fn apply_theme(theme: Theme) -> bool {
    if !super::context::is_active() || super::frame::is_frame_active() {
        log::warn!("Unable to apply ImGui theme outside an initialized, idle context");
        return false;
    }
    unsafe { ffi::ImGui_ApplyTheme(theme as i32) }
}
