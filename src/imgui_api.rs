#![allow(non_snake_case, dead_code, deprecated)]

mod assets;
mod context;
mod ffi;
pub mod font;
pub mod frame;
pub mod icons;
pub mod layout;
pub mod platform;
pub mod popup;
pub mod style;
pub mod table;
pub mod tabs;
pub mod theme;
mod ui;
pub mod widgets;
pub mod window;

pub use context::{setup_imgui, shutdown_imgui, try_setup_imgui, Context, ImGuiInitError};
pub use font::{
    add_font_awesome_7_solid, add_font_from_memory, add_noto_mono_font, pop_font, push_font,
    rebuild_font_atlas, register_default_fonts, set_font_global_scale, try_pop_font, FontError,
    FontId,
};
pub use frame::{
    imgui_new_frame, imgui_render, try_imgui_new_frame, try_imgui_render, wants_text_input,
    ImGuiFrameError,
};
pub use layout::{
    columns, next_column, same_line, same_line_at, separator, set_column_offset, spacing,
    try_columns, try_set_column_offset,
};
pub use platform::android::{queue_committed_text, AndroidInputError, TouchEvent, TouchPoint};
pub use popup::{begin_popup_modal, end_popup, open_popup, try_begin_popup_modal, try_open_popup};
pub use style::{
    pop_item_width, pop_style_color, pop_style_var, push_item_width, push_style_color,
    push_style_var,
};
pub use table::{begin_table, end_table, table_next_column, try_begin_table};
pub use theme::{apply_theme, Theme};
pub use ui::{Ui, UiError};
pub use widgets::{
    button, button_size, checkbox, get_framerate, input_text, slider_float, slider_int, text,
    try_button, try_button_size, try_checkbox, try_input_text, try_slider_float, try_slider_int,
    try_text,
};
pub use window::{
    begin_child, begin_window, end_child, end_window, try_begin_child, try_begin_window,
    WindowCondition, WINDOW_ALWAYS_AUTO_RESIZE, WINDOW_NO_BACKGROUND, WINDOW_NO_MOVE,
    WINDOW_NO_RESIZE, WINDOW_NO_TITLE_BAR,
};

pub(crate) fn disable_ini_persistence() -> bool {
    unsafe { ffi::ImGui_SetIniFilenameEnabled(false) }
}

pub(crate) fn initialize_logo_texture() -> bool {
    const WIDTH: i32 = 370;
    const HEIGHT: i32 = 376;
    let pixels = include_bytes!("imgui_api/assets/logo.rgba");
    unsafe {
        ffi::ImGui_SetLogoTextureRGBA(
            pixels.as_ptr(),
            pixels.len(),
            WIDTH,
            HEIGHT,
        )
    }
}

pub(crate) fn unity_input_wants_capture_mouse() -> bool {
    unsafe { ffi::ImGui_AndroidUnityInputWantsCaptureMouse() }
}

pub(crate) fn begin_unity_touch() -> bool {
    unsafe { ffi::ImGui_AndroidUnityInputBeginTouch() }
}

pub(crate) fn process_unity_touch(phase: i32, x: f32, unity_y: f32) -> bool {
    unsafe { ffi::ImGui_AndroidUnityInputTouchEvent(phase, x, unity_y) }
}
