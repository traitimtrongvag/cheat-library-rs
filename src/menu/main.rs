use crate::imgui_api::{
    font::FontId, Ui, UiError, WindowCondition, WINDOW_ALWAYS_AUTO_RESIZE, WINDOW_NO_MOVE,
};
use crate::includes::tools::obfuscation::{obfstr, with_obfstr};
use crate::integration::TouchRect;
use std::cell::RefCell;

const IMGUI_TABLE_BORDERS_INNER_V: i32 = 1 << 9;
const POPUP_FLAGS: i32 = WINDOW_ALWAYS_AUTO_RESIZE | WINDOW_NO_MOVE;

#[derive(Clone, Copy)]
pub(super) struct Tab {
    pub(super) icon: char,
    pub(super) label: TabLabel,
}

#[derive(Clone, Copy)]
pub(super) enum TabLabel {
    Option1,
    Option2,
    Option3,
    Option4,
    Option5,
    Setting,
    About,
}

pub(super) const TABS: &[Tab] = &[
    Tab {
        icon: '\u{f0ad}',
        label: TabLabel::Option1,
    },
    Tab {
        icon: '\u{f578}',
        label: TabLabel::Option2,
    },
    Tab {
        icon: '\u{f6e3}',
        label: TabLabel::Option3,
    },
    Tab {
        icon: '\u{f188}',
        label: TabLabel::Option4,
    },
    Tab {
        icon: '\u{f06c}',
        label: TabLabel::Option5,
    },
    Tab {
        icon: '\u{f085}',
        label: TabLabel::Setting,
    },
    Tab {
        icon: '\u{f2bd}',
        label: TabLabel::About,
    },
];
pub(super) const TAB_COUNT: usize = TABS.len();

pub(super) fn with_tab_label<T>(label: TabLabel, callback: impl FnOnce(&str) -> T) -> T {
    match label {
        TabLabel::Option1 => with_obfstr!("Option 1", |text| callback(text)),
        TabLabel::Option2 => with_obfstr!("Option 2", |text| callback(text)),
        TabLabel::Option3 => with_obfstr!("Option 3", |text| callback(text)),
        TabLabel::Option4 => with_obfstr!("Option 4", |text| callback(text)),
        TabLabel::Option5 => with_obfstr!("Option 5", |text| callback(text)),
        TabLabel::Setting => with_obfstr!("Setting", |text| callback(text)),
        TabLabel::About => with_obfstr!("About", |text| callback(text)),
    }
}

struct MenuContentState {
    examples: [bool; 10],
    game_package_info: Option<Result<crate::includes::AndroidPackageInfo, String>>,
    volume_shortcut: bool,
    hide_icon: bool,
    profile_saved: bool,
    show_save_success: bool,
    show_delete_confirm: bool,
    show_delete_success: bool,
}

impl Default for MenuContentState {
    fn default() -> Self {
        Self {
            examples: [false; 10],
            game_package_info: None,
            volume_shortcut: true,
            hide_icon: false,
            profile_saved: false,
            show_save_success: false,
            show_delete_confirm: false,
            show_delete_success: false,
        }
    }
}

impl MenuContentState {
    fn apply_config(&mut self, config: crate::config::MenuConfig) {
        self.volume_shortcut = config.volume_shortcut;
        self.hide_icon = config.hide_icon;
        self.examples.copy_from_slice(&config.examples);
        self.profile_saved = config.examples.iter().any(|enabled| *enabled)
            || config.hide_icon
            || !config.volume_shortcut;
    }

    fn to_config(&self) -> crate::config::MenuConfig {
        crate::config::MenuConfig {
            volume_shortcut: self.volume_shortcut,
            hide_icon: self.hide_icon,
            examples: self.examples,
        }
    }
}

thread_local! {
    static CONTENT_STATE: RefCell<MenuContentState> = RefCell::new(MenuContentState::default());
    static CONFIG_LOADED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub(crate) fn render(
    ui: &mut Ui<'_>,
    width: i32,
    height: i32,
    _scale: f32,
    icon_font: FontId,
) -> Result<Option<TouchRect>, UiError> {
    super::core::render(ui, width, height, icon_font)
}

pub(super) fn initialize() {
    if !CONFIG_LOADED.with(|loaded| loaded.replace(true)) {
        if let Ok(config) = crate::config::load_menu_config() {
            CONTENT_STATE.with(|state| state.borrow_mut().apply_config(config));
        }
    }
}

pub(super) fn volume_shortcut() -> bool {
    CONTENT_STATE.with(|state| state.borrow().volume_shortcut)
}

pub(super) fn hide_icon() -> bool {
    CONTENT_STATE.with(|state| state.borrow().hide_icon)
}

pub(super) fn render_tab_contents(
    ui: &mut Ui<'_>,
    selected_tab: usize,
    menu_width: f32,
    display: [f32; 2],
) -> Result<(), UiError> {
    CONTENT_STATE.with(|state| {
        draw_tab_contents(
            ui,
            &mut state.borrow_mut(),
            selected_tab,
            menu_width,
            display,
        )
    })
}

fn draw_tab_contents(
    ui: &mut Ui<'_>,
    state: &mut MenuContentState,
    selected_tab: usize,
    menu_width: f32,
    display: [f32; 2],
) -> Result<(), UiError> {
    match selected_tab {
        1 => {
            let _ = ui.table(
                obfstr!("##split_table1"),
                2,
                IMGUI_TABLE_BORDERS_INNER_V,
                |ui| {
                    ui.table_next_column()?;
                    let _ = ui.checkbox(obfstr!("Example 1"), &mut state.examples[0])?;
                    ui.table_next_column()?;
                    let _ = ui.checkbox(obfstr!("Example 2"), &mut state.examples[1])?;
                    Ok(())
                },
            )?;
            Ok(())
        }
        2 => {
            let _ = ui.table(
                obfstr!("##split_table2"),
                2,
                IMGUI_TABLE_BORDERS_INNER_V,
                |ui| {
                    ui.table_next_column()?;
                    let _ = ui.checkbox(obfstr!("Example 3"), &mut state.examples[2])?;
                    ui.table_next_column()?;
                    let _ = ui.checkbox(obfstr!("Example 4"), &mut state.examples[3])?;
                    Ok(())
                },
            )?;
            Ok(())
        }
        3 => {
            let _ = ui.table(
                obfstr!("##split_table3"),
                2,
                IMGUI_TABLE_BORDERS_INNER_V,
                |ui| {
                    ui.table_next_column()?;
                    let _ = ui.checkbox(obfstr!("Example 5"), &mut state.examples[4])?;
                    ui.table_next_column()?;
                    let _ = ui.checkbox(obfstr!("Example 6"), &mut state.examples[5])?;
                    Ok(())
                },
            )?;
            Ok(())
        }
        4 => {
            let _ = ui.table(
                obfstr!("##split_table4"),
                2,
                IMGUI_TABLE_BORDERS_INNER_V,
                |ui| {
                    ui.table_next_column()?;
                    let _ = ui.checkbox(obfstr!("Example 7"), &mut state.examples[6])?;
                    ui.table_next_column()?;
                    let _ = ui.checkbox(obfstr!("Example 8"), &mut state.examples[7])?;
                    Ok(())
                },
            )?;
            Ok(())
        }
        5 => {
            let _ = ui.table(
                obfstr!("##split_table5"),
                2,
                IMGUI_TABLE_BORDERS_INNER_V,
                |ui| {
                    ui.table_next_column()?;
                    let _ = ui.checkbox(obfstr!("Example 9"), &mut state.examples[8])?;
                    ui.table_next_column()?;
                    let _ = ui.checkbox(obfstr!("Example 10"), &mut state.examples[9])?;
                    Ok(())
                },
            )?;
            Ok(())
        }
        6 => draw_settings(ui, state, menu_width, display),
        7 => {
            let package_info = state
                .game_package_info
                .get_or_insert_with(|| crate::helper::game_package_info());
            match package_info {
                Ok(info) => {
                    ui.text(&format!("{} {}", obfstr!("Package:"), info.package_name))?;
                    let version = info
                        .version_name
                        .as_deref()
                        .filter(|version| !version.is_empty())
                        .map(str::to_owned)
                        .unwrap_or_else(|| info.version_code.to_string());
                    ui.text(&format!("{} {}", obfstr!("Version:"), version))?;
                }
                Err(_) => ui.text(obfstr!("Game package information is unavailable"))?,
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn draw_settings(
    ui: &mut Ui<'_>,
    state: &mut MenuContentState,
    menu_width: f32,
    display: [f32; 2],
) -> Result<(), UiError> {
    if state.profile_saved {
        with_obfstr!("A saved menu already exists", |text| ui.text(text))?;
    } else {
        with_obfstr!("No menu is currently saved", |text| ui.text(text))?;
    }
    let button_width = (menu_width - 60.0).max(120.0);
    if ui.button_size(obfstr!("Save Menu"), button_width, 0.0)? {
        match crate::config::save_menu_config(&state.to_config()) {
            Ok(()) => {
                state.profile_saved = true;
                state.show_save_success = true;
            }
            Err(_) => {}
        }
    }
    ui.with_disabled(!state.profile_saved, |ui| {
        if ui.button_size(obfstr!("Delete Menu"), button_width, 0.0)? {
            state.show_delete_confirm = true;
        }
        Ok(())
    })?;

    let _ = ui.checkbox(
        obfstr!("Increase/decrease volume to open menu"),
        &mut state.volume_shortcut,
    )?;
    let _ = ui.checkbox(obfstr!("Hide Menu Icon"), &mut state.hide_icon)?;
    draw_settings_popups(ui, state, display)
}

fn draw_settings_popups(
    ui: &mut Ui<'_>,
    state: &mut MenuContentState,
    display: [f32; 2],
) -> Result<(), UiError> {
    if state.show_save_success {
        ui.open_popup(obfstr!("Success"))?;
        center_popup(ui, display)?;
        let _ = ui.popup_modal(obfstr!("Success"), None, POPUP_FLAGS, |ui| {
            centered_text(ui, obfstr!("Menu saved successfully!"))?;
            ui.spacing()?;
            if centered_button(ui, obfstr!("OK"), 120.0)? {
                state.show_save_success = false;
                ui.close_current_popup()?;
            }
            Ok(())
        })?;
    }
    if state.show_delete_confirm {
        ui.open_popup(obfstr!("Confirm"))?;
        center_popup(ui, display)?;
        let _ = ui.popup_modal(obfstr!("Confirm"), None, POPUP_FLAGS, |ui| {
            centered_text(
                ui,
                obfstr!("Are you sure you want to delete the current menu?"),
            )?;
            ui.spacing()?;
            let [_, _, window_width, _] = ui.current_window_bounds()?;
            let cursor = ui.cursor_screen_position()?;
            let local_y = cursor[1] - ui.current_window_bounds()?[1];
            let total_width = 264.0;
            ui.set_cursor_position((window_width - total_width) * 0.5, local_y)?;
            if ui.button_size(obfstr!("Yes"), 120.0, 0.0)? {
                match crate::config::delete_menu_config() {
                    Ok(()) => {
                        state.profile_saved = false;
                        state.examples = [false; 10];
                        state.volume_shortcut = true;
                        state.hide_icon = false;
                        state.show_delete_confirm = false;
                        state.show_delete_success = true;
                    }
                    Err(_) => {}
                }
                ui.close_current_popup()?;
            }
            ui.same_line()?;
            if ui.button_size(obfstr!("No"), 120.0, 0.0)? {
                state.show_delete_confirm = false;
                ui.close_current_popup()?;
            }
            Ok(())
        })?;
    }
    if state.show_delete_success {
        ui.open_popup(obfstr!("Deleted"))?;
        center_popup(ui, display)?;
        let _ = ui.popup_modal(obfstr!("Deleted"), None, POPUP_FLAGS, |ui| {
            centered_text(ui, obfstr!("Menu deleted successfully!"))?;
            ui.spacing()?;
            if centered_button(ui, obfstr!("OK"), 120.0)? {
                state.show_delete_success = false;
                ui.close_current_popup()?;
            }
            Ok(())
        })?;
    }
    Ok(())
}

fn center_popup(ui: &mut Ui<'_>, display: [f32; 2]) -> Result<(), UiError> {
    ui.set_next_position_pivot(
        display[0] * 0.5,
        display[1] * 0.5,
        WindowCondition::Always,
        0.5,
        0.5,
    )
}

fn centered_text(ui: &mut Ui<'_>, text: &str) -> Result<(), UiError> {
    let [_, _, width, _] = ui.current_window_bounds()?;
    let size = ui.calc_text_size(text)?;
    let cursor = ui.cursor_screen_position()?;
    let bounds = ui.current_window_bounds()?;
    ui.set_cursor_position((width - size[0]) * 0.5, cursor[1] - bounds[1])?;
    ui.text(text)
}

fn centered_button(ui: &mut Ui<'_>, label: &str, width: f32) -> Result<bool, UiError> {
    let bounds = ui.current_window_bounds()?;
    let cursor = ui.cursor_screen_position()?;
    ui.set_cursor_position((bounds[2] - width) * 0.5, cursor[1] - bounds[1])?;
    ui.button_size(label, width, 0.0)
}
