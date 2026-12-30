use super::{
    assets, ffi, icons,
    ui::{Ui, UiError},
};
use std::fmt;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FontId(pub(crate) i32, pub(crate) u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FontError {
    InvalidFontData,
    InvalidPixelSize,
    InvalidScale,
    InvalidGlyphRanges,
    NativeFailure,
    AtlasRebuildFailed,
    InvalidFontId,
    ContextOwned,
    ContextUnavailable,
    FrameNotActive,
    FrameActive,
    FontStackUnderflow,
}

impl fmt::Display for FontError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for FontError {}

pub fn add_font_from_memory(
    data: &[u8],
    pixel_size: f32,
    merge: bool,
    glyph_ranges: &[(u16, u16)],
) -> Result<FontId, FontError> {
    require_atlas_mutable()?;
    if data.len() <= 100 || data.len() > i32::MAX as usize {
        return Err(FontError::InvalidFontData);
    }
    if !pixel_size.is_finite() || pixel_size <= 0.0 {
        return Err(FontError::InvalidPixelSize);
    }
    if glyph_ranges.len() > u16::MAX as usize
        || glyph_ranges.iter().any(|&(first, last)| {
            first == 0 || first > last || last == u16::MAX || (first <= 0xDFFF && last >= 0xD800)
        })
        || glyph_ranges.len() > isize::MAX as usize / (2 * std::mem::size_of::<u16>())
        || glyph_ranges
            .windows(2)
            .any(|ranges| ranges[0].1 >= ranges[1].0)
    {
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
        ffi::ImGui_FontAddFromMemoryTTF(
            data.as_ptr(),
            data.len(),
            pixel_size,
            merge,
            ranges_ptr,
            glyph_ranges.len(),
        )
    };
    make_font_id(font_id)
}

pub fn add_noto_mono_font(pixel_size: f32, merge: bool) -> Result<FontId, FontError> {
    require_atlas_mutable()?;
    if !pixel_size.is_finite() || pixel_size <= 0.0 {
        return Err(FontError::InvalidPixelSize);
    }
    make_font_id(unsafe { ffi::ImGui_FontAddNotoMono(pixel_size, merge) })
}

pub fn add_font_awesome_7_solid(pixel_size: f32, merge: bool) -> Result<FontId, FontError> {
    add_font_from_memory(
        assets::FA7_SOLID,
        pixel_size,
        merge,
        icons::fa7::SOLID_GLYPH_RANGES,
    )
}

pub fn add_font_awesome_7_brands(pixel_size: f32, merge: bool) -> Result<FontId, FontError> {
    add_font_from_memory(
        assets::FA7_BRANDS,
        pixel_size,
        merge,
        icons::fa7::BRANDS_GLYPH_RANGES,
    )
}

fn make_font_id(id: i32) -> Result<FontId, FontError> {
    if id < 0 {
        Err(FontError::NativeFailure)
    } else {
        Ok(FontId(id, super::context::context_generation()))
    }
}

pub fn set_font_global_scale(scale: f32) -> Result<(), FontError> {
    require_atlas_mutable()?;
    if !scale.is_finite() || scale <= 0.0 {
        return Err(FontError::InvalidScale);
    }
    if unsafe { ffi::ImGui_FontSetGlobalScale(scale) } {
        Ok(())
    } else {
        Err(FontError::NativeFailure)
    }
}

pub fn rebuild_font_atlas() -> Result<(), FontError> {
    require_atlas_mutable()?;
    if unsafe { ffi::ImGui_FontAtlasRebuild() } {
        Ok(())
    } else {
        Err(FontError::AtlasRebuildFailed)
    }
}

#[deprecated(note = "use Ui::with_font to balance the font stack")]
pub fn push_font(font: FontId) -> Result<(), FontError> {
    if super::context::is_owned() {
        return Err(FontError::ContextOwned);
    }
    push_font_inner(font)
}

fn push_font_inner(font: FontId) -> Result<(), FontError> {
    if font.1 != super::context::context_generation() || !super::context::is_active() {
        return Err(FontError::ContextUnavailable);
    }
    if !super::frame::is_frame_active() {
        return Err(FontError::FrameNotActive);
    }
    if unsafe { ffi::ImGui_FontPush(font.0) } {
        Ok(())
    } else {
        Err(FontError::InvalidFontId)
    }
}

#[deprecated(note = "use Ui::with_font to balance the font stack")]
pub fn pop_font() {
    let _ = pop_font_inner();
}

#[deprecated(note = "use Ui::with_font to balance the font stack")]
pub fn try_pop_font() -> Result<(), FontError> {
    if super::context::is_owned() {
        return Err(FontError::ContextOwned);
    }
    pop_font_inner()
}

fn pop_font_inner() -> Result<(), FontError> {
    if !super::context::is_active() {
        return Err(FontError::ContextUnavailable);
    }
    if !super::frame::is_frame_active() {
        return Err(FontError::FrameNotActive);
    }
    if unsafe { ffi::ImGui_FontPop() } {
        Ok(())
    } else {
        Err(FontError::FontStackUnderflow)
    }
}

pub fn register_default_fonts() -> Result<(FontId, FontId), FontError> {
    let base_font = add_noto_mono_font(28.0, false)?;
    let icon_font = add_font_awesome_7_solid(28.0, true)?;
    rebuild_font_atlas()?;
    Ok((base_font, icon_font))
}

fn require_atlas_mutable() -> Result<(), FontError> {
    if !super::context::is_active() {
        return Err(FontError::ContextUnavailable);
    }
    if super::frame::is_frame_active() {
        return Err(FontError::FrameActive);
    }
    Ok(())
}

struct FontPopGuard;

impl Drop for FontPopGuard {
    fn drop(&mut self) {
        let _ = pop_font_inner();
    }
}

impl Ui<'_> {
    pub fn with_font<R>(
        &mut self,
        font: FontId,
        draw: impl FnOnce(&mut Self) -> Result<R, UiError>,
    ) -> Result<R, UiError> {
        self.ensure_active()?;
        push_font_inner(font).map_err(UiError::Font)?;
        let guard = FontPopGuard;
        let result = draw(self);
        drop(guard);
        result
    }
}
