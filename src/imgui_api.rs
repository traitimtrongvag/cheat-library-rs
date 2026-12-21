#![allow(non_snake_case, dead_code)]

mod ffi;
mod assets;
pub mod icons;

use self::ffi::*;
use std::fmt;
use std::ffi::CString;
use std::os::raw::{c_char, c_float, c_int};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FontId(i32, u64);

static CONTEXT_GENERATION: AtomicU64 = AtomicU64::new(0);
static FRAME_ACTIVE: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FontError {
    InvalidFontData,
    InvalidPixelSize,
    InvalidScale,
    InvalidGlyphRanges,
    NativeFailure,
    AtlasRebuildFailed,
    InvalidFontId,
    ContextUnavailable,
    FrameNotActive,
    FontStackUnderflow,
}

impl fmt::Display for FontError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for FontError {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImGuiInitError {
    ContextCreationFailed,
    ThemeApplicationFailed,
    RendererInitializationFailed,
}

impl fmt::Display for ImGuiInitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for ImGuiInitError {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImGuiFrameError {
    InvalidDisplaySize,
    RendererNotReady,
    PlatformNotReady,
    FrameNotReady,
    NoActiveFrame,
    RenderFailed,
}

impl fmt::Display for ImGuiFrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for ImGuiFrameError {}

#[repr(i32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Theme {
    Dark = 0,
    Light = 1,
    Classic = 2,
    TemplateCyan = 3,
}

pub fn apply_theme(theme: Theme) -> bool {
    unsafe { ImGui_ApplyTheme(theme as i32) }
}

pub fn add_font_from_memory(
    data: &[u8],
    pixel_size: f32,
    merge: bool,
    glyph_ranges: &[(u16, u16)],
) -> Result<FontId, FontError> {
    if data.len() <= 100 || data.len() > i32::MAX as usize {
        return Err(FontError::InvalidFontData);
    }
    if !pixel_size.is_finite() || pixel_size <= 0.0 {
        return Err(FontError::InvalidPixelSize);
    }
    if glyph_ranges.len() > u16::MAX as usize || glyph_ranges.iter().any(|&(first, last)| {
        first == 0 || first > last || last == u16::MAX ||
        (first <= 0xDFFF && last >= 0xD800)
    }) || glyph_ranges.len() > (isize::MAX as usize / (2 * std::mem::size_of::<u16>())) {
        return Err(FontError::InvalidGlyphRanges);
    }
    if glyph_ranges.windows(2).any(|ranges| ranges[0].1 >= ranges[1].0) {
        return Err(FontError::InvalidGlyphRanges);
    }

    let mut range_data = Vec::with_capacity(glyph_ranges.len() * 2);
    for &(first, last) in glyph_ranges {
        range_data.extend_from_slice(&[first, last]);
    }
    let ranges_ptr = if range_data.is_empty() {
        std::ptr::null()
    } else {
        range_data.as_ptr()
    };

    let font_id = unsafe {
        ImGui_FontAddFromMemoryTTF(
            data.as_ptr(),
            data.len(),
            pixel_size,
            merge,
            ranges_ptr,
            glyph_ranges.len(),
        )
    };
    if font_id < 0 {
        return Err(FontError::NativeFailure);
    }
    Ok(FontId(font_id, CONTEXT_GENERATION.load(Ordering::Relaxed)))
}

pub fn add_noto_mono_font(pixel_size: f32, merge: bool) -> Result<FontId, FontError> {
    if !pixel_size.is_finite() || pixel_size <= 0.0 {
        return Err(FontError::InvalidPixelSize);
    }
    let font_id = unsafe { ImGui_FontAddNotoMono(pixel_size, merge) };
    if font_id < 0 {
        return Err(FontError::NativeFailure);
    }
    Ok(FontId(font_id, CONTEXT_GENERATION.load(Ordering::Relaxed)))
}

pub fn add_font_awesome_7_solid(
    pixel_size: f32,
    merge: bool,
) -> Result<FontId, FontError> {
    add_font_from_memory(
        assets::FA7_SOLID,
        pixel_size,
        merge,
        icons::fa7::SOLID_GLYPH_RANGES,
    )
}

pub fn set_font_global_scale(scale: f32) -> Result<(), FontError> {
    if !scale.is_finite() || scale <= 0.0 {
        return Err(FontError::InvalidScale);
    }
    if unsafe { ImGui_FontSetGlobalScale(scale) } {
        Ok(())
    } else {
        Err(FontError::NativeFailure)
    }
}

pub fn rebuild_font_atlas() -> Result<(), FontError> {
    if unsafe { ImGui_FontAtlasRebuild() } {
        Ok(())
    } else {
        Err(FontError::AtlasRebuildFailed)
    }
}

pub fn push_font(font: FontId) -> Result<(), FontError> {
    if font.1 != CONTEXT_GENERATION.load(Ordering::Relaxed) {
        return Err(FontError::ContextUnavailable);
    }
    if !FRAME_ACTIVE.load(Ordering::Relaxed) {
        return Err(FontError::FrameNotActive);
    }
    if unsafe { ImGui_FontPush(font.0) } {
        Ok(())
    } else {
        Err(FontError::InvalidFontId)
    }
}

pub fn pop_font() {
    if let Err(error) = try_pop_font() {
        log::warn!("Unable to pop ImGui font: {error}");
    }
}

pub fn try_pop_font() -> Result<(), FontError> {
    if !FRAME_ACTIVE.load(Ordering::Relaxed) {
        return Err(FontError::FrameNotActive);
    }
    if unsafe { ImGui_FontPop() } {
        Ok(())
    } else {
        Err(FontError::FontStackUnderflow)
    }
}

pub fn shutdown_imgui() {
    FRAME_ACTIVE.store(false, Ordering::Relaxed);
    unsafe { ImGui_Shutdown() }
    CONTEXT_GENERATION.fetch_add(1, Ordering::Relaxed);
}

pub const WINDOW_NO_TITLE_BAR: i32 = 1 << 0;
pub const WINDOW_NO_RESIZE: i32 = 1 << 1;
pub const WINDOW_NO_MOVE: i32 = 1 << 2;
pub const WINDOW_NO_BACKGROUND: i32 = 1 << 9;
pub const WINDOW_ALWAYS_AUTO_RESIZE: i32 = 1 << 6;

pub fn setup_imgui(width: i32, height: i32) {
    if let Err(error) = try_setup_imgui(width, height) {
        log::error!("Failed to initialize ImGui: {error}");
    }
}

pub fn try_setup_imgui(width: i32, height: i32) -> Result<(), ImGuiInitError> {
    FRAME_ACTIVE.store(false, Ordering::Relaxed);
    if !unsafe { ImGui_CreateContext() } {
        CONTEXT_GENERATION.fetch_add(1, Ordering::Relaxed);
        return Err(ImGuiInitError::ContextCreationFailed);
    }
    CONTEXT_GENERATION.fetch_add(1, Ordering::Relaxed);

    if !apply_theme(Theme::TemplateCyan) {
        shutdown_imgui();
        return Err(ImGuiInitError::ThemeApplicationFailed);
    }

    let glsl_version = CString::new("#version 300 es").expect("GLSL version has no NUL");
    if !unsafe { ImGui_InitOpenGL3(glsl_version.as_ptr()) } {
        shutdown_imgui();
        return Err(ImGuiInitError::RendererInitializationFailed);
    }

    log::info!("ImGui setup complete at {}x{}", width, height);
    Ok(())
}

pub fn register_default_fonts() -> Result<(FontId, FontId), FontError> {
    let base_font = add_noto_mono_font(18.0, false)?;
    let icon_font = add_font_awesome_7_solid(18.0, true)?;
    rebuild_font_atlas()?;
    Ok((base_font, icon_font))
}

pub fn imgui_new_frame(width: i32, height: i32) {
    if let Err(error) = try_imgui_new_frame(width, height) {
        log::error!("Unable to begin ImGui frame: {error}");
    }
}

pub fn try_imgui_new_frame(width: i32, height: i32) -> Result<(), ImGuiFrameError> {
    if width <= 0 || height <= 0 {
        return Err(ImGuiFrameError::InvalidDisplaySize);
    }
    if !unsafe { ImGui_OpenGL3NewFrame() } {
        return Err(ImGuiFrameError::RendererNotReady);
    }
    if !unsafe { ImGui_AndroidNewFrame(width, height) } {
        return Err(ImGuiFrameError::PlatformNotReady);
    }
    if !unsafe { ImGui_NewFrame() } {
        return Err(ImGuiFrameError::FrameNotReady);
    }
    FRAME_ACTIVE.store(true, Ordering::Relaxed);
    Ok(())
}

pub fn imgui_render() {
    if let Err(error) = try_imgui_render() {
        log::error!("Unable to render ImGui frame: {error}");
    }
}

pub fn try_imgui_render() -> Result<(), ImGuiFrameError> {
    if !FRAME_ACTIVE.load(Ordering::Relaxed) {
        return Err(ImGuiFrameError::NoActiveFrame);
    }
    if !unsafe { ImGui_Render() } {
        return Err(ImGuiFrameError::RenderFailed);
    }
    FRAME_ACTIVE.store(false, Ordering::Relaxed);
    if !unsafe { ImGui_RenderDrawData() } {
        return Err(ImGuiFrameError::RenderFailed);
    }
    Ok(())
}

pub fn text(s: &str) {
    let c_str = CString::new(s).unwrap();
    unsafe { ImGui_Text(c_str.as_ptr()) }
}

pub fn button(label: &str) -> bool {
    let c_str = CString::new(label).unwrap();
    unsafe { ImGui_Button(c_str.as_ptr(), 0.0, 0.0) }
}

pub fn button_size(label: &str, width: f32, height: f32) -> bool {
    let c_str = CString::new(label).unwrap();
    unsafe { ImGui_Button(c_str.as_ptr(), width, height) }
}

pub fn checkbox(label: &str, v: &mut bool) -> bool {
    let c_str = CString::new(label).unwrap();
    unsafe { ImGui_Checkbox(c_str.as_ptr(), v as *mut bool) }
}

pub fn slider_int(label: &str, v: &mut i32, min: i32, max: i32) -> bool {
    let c_str = CString::new(label).unwrap();
    unsafe { ImGui_SliderInt(c_str.as_ptr(), v as *mut c_int, min, max) }
}

pub fn slider_float(label: &str, v: &mut f32, min: f32, max: f32) -> bool {
    let c_str = CString::new(label).unwrap();
    unsafe { ImGui_SliderFloat(c_str.as_ptr(), v as *mut c_float, min, max) }
}

pub fn separator() {
    unsafe { ImGui_Separator() }
}

pub fn same_line() {
    unsafe { ImGui_SameLine() }
}

pub fn spacing() {
    unsafe { ImGui_Spacing() }
}

pub fn begin_window(name: &str, p_open: Option<&mut bool>, flags: i32) -> bool {
    let c_str = CString::new(name).unwrap();
    unsafe {
        match p_open {
            Some(p) => ImGui_Begin(c_str.as_ptr(), p as *mut bool, flags),
            None => ImGui_Begin(c_str.as_ptr(), std::ptr::null_mut(), flags),
        }
    }
}

pub fn end_window() {
    unsafe { ImGui_End() }
}

pub fn begin_child(str_id: &str, width: f32, height: f32, border: bool, flags: i32) -> bool {
    let c_str = CString::new(str_id).unwrap();
    unsafe { ImGui_BeginChild(c_str.as_ptr(), width, height, border, flags) }
}

pub fn end_child() {
    unsafe { ImGui_EndChild() }
}

pub fn open_popup(str_id: &str) {
    let c_str = CString::new(str_id).unwrap();
    unsafe { ImGui_OpenPopup(c_str.as_ptr()) }
}

pub fn begin_popup_modal(name: &str, p_open: Option<&mut bool>, flags: i32) -> bool {
    let c_str = CString::new(name).unwrap();
    unsafe {
        match p_open {
            Some(p) => ImGui_BeginPopupModal(c_str.as_ptr(), p as *mut bool, flags),
            None => ImGui_BeginPopupModal(c_str.as_ptr(), std::ptr::null_mut(), flags),
        }
    }
}

pub fn end_popup() {
    unsafe { ImGui_EndPopup() }
}

pub fn push_style_color(idx: i32, r: f32, g: f32, b: f32, a: f32) {
    unsafe { ImGui_PushStyleColor(idx, r, g, b, a) }
}

pub fn pop_style_color(count: i32) {
    unsafe { ImGui_PopStyleColor(count) }
}

pub fn push_style_var(idx: i32, val: f32) {
    unsafe { ImGui_PushStyleVar(idx, val) }
}

pub fn pop_style_var(count: i32) {
    unsafe { ImGui_PopStyleVar(count) }
}

pub fn push_item_width(width: f32) {
    unsafe { ImGui_PushItemWidth(width) }
}

pub fn pop_item_width() {
    unsafe { ImGui_PopItemWidth() }
}

pub fn input_text(label: &str, buf: &mut [u8], flags: i32) -> bool {
    let c_str = CString::new(label).unwrap();
    unsafe {
        ImGui_InputText(
            c_str.as_ptr(),
            buf.as_mut_ptr() as *mut c_char,
            buf.len(),
            flags,
        )
    }
}

pub fn columns(count: i32, id: Option<&str>, border: bool) {
    let c_str = id.map(|s| CString::new(s).unwrap());
    unsafe {
        ImGui_Columns(
            count,
            c_str.as_ref().map_or(std::ptr::null(), |s| s.as_ptr()),
            border,
        )
    }
}

pub fn next_column() {
    unsafe { ImGui_NextColumn() }
}

pub fn set_column_offset(column_index: i32, offset: f32) {
    unsafe { ImGui_SetColumnOffset(column_index, offset) }
}

pub fn begin_table(str_id: &str, column: i32, flags: i32) -> bool {
    let c_str = CString::new(str_id).unwrap();
    unsafe { ImGui_BeginTable(c_str.as_ptr(), column, flags) }
}

pub fn end_table() {
    unsafe { ImGui_EndTable() }
}

pub fn table_next_column() {
    unsafe { ImGui_TableNextColumn() }
}

pub fn get_framerate() -> f32 {
    unsafe { ImGui_GetFramerate() }
}