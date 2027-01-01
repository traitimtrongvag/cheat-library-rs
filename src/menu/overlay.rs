use crate::imgui_api::{
    font::{self, FontId},
    style, theme, Context, ImGuiInitError, Theme,
};
use crate::includes::tools::obfuscation::obfstr;

const MENU_FONT_SCALE: f32 = 2.0;
const MENU_WIDGET_SCALE: f32 = 3.0;

struct Overlay {
    context: Context,
    icon_font: FontId,
    scale: f32,
    last_render_error: Option<String>,
}

pub(crate) struct OverlayIntegration {
    overlay: Option<Overlay>,
}

impl Default for OverlayIntegration {
    fn default() -> Self {
        Self { overlay: None }
    }
}

impl Context {
    #[deprecated(note = "use Context::new and configure the application overlay separately")]
    pub fn new_overlay(density: f32) -> Result<Self, ImGuiInitError> {
        let context = Self::new(0, 0)?;
        if let Err(error) = configure_context(density) {
            drop(context);
            return Err(error);
        }
        Ok(context)
    }
}

pub(crate) fn configure_context(density: f32) -> Result<(FontId, f32), ImGuiInitError> {
    let scale = if density.is_finite() && density > 0.0 && density <= 4.0 {
        density
    } else {
        1.0
    };

    if !theme::apply_theme(Theme::Dark) {
        return Err(ImGuiInitError::ThemeApplicationFailed);
    }
    if !crate::imgui_api::disable_ini_persistence() {
        return Err(ImGuiInitError::StyleInitializationFailed);
    }
    font::set_font_global_scale(scale * MENU_FONT_SCALE)
        .map_err(|_| ImGuiInitError::StyleInitializationFailed)?;
    if !style::scale_all_sizes(scale * MENU_WIDGET_SCALE) {
        return Err(ImGuiInitError::StyleInitializationFailed);
    }

    let icon_font = font::add_font_awesome_7_solid(25.0 / scale, false)
        .map_err(|_| ImGuiInitError::OverlayFontInitializationFailed)?;
    font::rebuild_font_atlas().map_err(|_| ImGuiInitError::OverlayFontInitializationFailed)?;
    if !crate::imgui_api::initialize_logo_texture() {
        return Err(ImGuiInitError::RendererInitializationFailed);
    }
    Ok((icon_font, scale))
}

impl crate::integration::NativeIntegration for OverlayIntegration {
    fn initialize_render(
        &mut self,
        _platform: &crate::integration::EglSnapshot,
        density: f32,
    ) -> Result<(), String> {
        if self
            .overlay
            .as_ref()
            .is_some_and(|overlay| overlay.context.is_current())
        {
            return Ok(());
        }
        if let Some(overlay) = self.overlay.take() {
            overlay.context.abandon();
        }

        let context = Context::new(0, 0).map_err(|error| error.to_string())?;
        let (icon_font, scale) = configure_context(density).map_err(|error| error.to_string())?;
        self.overlay = Some(Overlay {
            context,
            icon_font,
            scale,
            last_render_error: None,
        });
        Ok(())
    }

    fn render(&mut self, width: i32, height: i32) {
        let Some(overlay) = self.overlay.as_mut() else {
            crate::integration::set_touch_capture_rect(None);
            return;
        };
        if !overlay.context.is_current() {
            crate::integration::set_touch_capture_rect(None);
            return;
        }
        match overlay.context.frame(width, height, |ui| {
            super::main::render(ui, width, height, overlay.scale, overlay.icon_font)
        }) {
            Ok(bounds) => {
                overlay.last_render_error = None;
                crate::integration::set_touch_capture_rect(bounds);
            }
            Err(error) => {
                crate::integration::set_touch_capture_rect(None);
                let error = error.to_string();
                if overlay.last_render_error.as_deref() != Some(error.as_str()) {
                    log::error!("{}: {}", obfstr!("Unable to render ImGui overlay"), error);
                    overlay.last_render_error = Some(error);
                }
            }
        }
    }

    fn process_touch_event(
        &mut self,
        event: crate::imgui_api::platform::android::TouchEvent<'_>,
    ) -> Result<bool, String> {
        let overlay = self
            .overlay
            .as_mut()
            .ok_or_else(|| "overlay is not initialized".to_owned())?;
        overlay
            .context
            .process_touch_event(event)
            .map(|()| true)
            .map_err(|error| error.to_string())
    }

    fn shutdown_render(&mut self, gl_context_current: bool) {
        if let Some(overlay) = self.overlay.take() {
            if gl_context_current {
                overlay.context.shutdown();
            } else {
                overlay.context.abandon();
            }
        }
    }
}
