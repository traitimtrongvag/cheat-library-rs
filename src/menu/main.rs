use crate::imgui_api::{
    font::FontId, Ui, UiError, WindowCondition, WINDOW_ALWAYS_AUTO_RESIZE,
    WINDOW_NO_BACKGROUND, WINDOW_NO_MOVE, WINDOW_NO_RESIZE, WINDOW_NO_TITLE_BAR,
};
use crate::imgui_api::window::{WINDOW_NO_SCROLLBAR, WINDOW_NO_SCROLL_WITH_MOUSE};
use crate::includes::tools::obfuscation::{obfstr, with_obfstr};
use crate::integration::TouchRect;
use std::cell::RefCell;

const TAB_COUNT: usize = 7;
const TAB_GAP: f32 = 3.0;
const TAB_HEIGHT: f32 = 45.0;
const ANIMATION_SPEED: f32 = 2.4;
const IMGUI_TABLE_BORDERS_INNER_V: i32 = 1 << 9;
const IMGUI_COL_BUTTON: i32 = 21;
const IMGUI_COL_BUTTON_HOVERED: i32 = 22;
const IMGUI_COL_BUTTON_ACTIVE: i32 = 23;
const IMGUI_STYLE_ALPHA: i32 = 0;
const IMGUI_STYLE_FRAME_PADDING: i32 = 11;
const IMGUI_STYLE_FRAME_ROUNDING: i32 = 12;
const IMGUI_STYLE_ITEM_SPACING: i32 = 14;
const IMGUI_MOUSE_CURSOR_HAND: i32 = 7;
const TAB_WINDOW_FLAGS: i32 =
    WINDOW_NO_TITLE_BAR | WINDOW_NO_RESIZE | WINDOW_NO_SCROLLBAR | WINDOW_NO_SCROLL_WITH_MOUSE;
const ICON_WINDOW_FLAGS: i32 =
    WINDOW_NO_TITLE_BAR | WINDOW_ALWAYS_AUTO_RESIZE | WINDOW_NO_BACKGROUND | WINDOW_NO_SCROLLBAR;
const POPUP_FLAGS: i32 = WINDOW_ALWAYS_AUTO_RESIZE | WINDOW_NO_MOVE;

#[derive(Clone, Copy)]
struct Tab {
    icon: char,
    label: TabLabel,
}

#[derive(Clone, Copy)]
enum TabLabel {
    Option1,
    Option2,
    Option3,
    Option4,
    Option5,
    Setting,
    About,
}

const TABS: [Tab; TAB_COUNT] = [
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

fn with_tab_label<T>(label: TabLabel, callback: impl FnOnce(&str) -> T) -> T {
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

struct MenuState {
    menu_open: bool,
    menu_opening: bool,
    menu_closing: bool,
    animation_progress: f32,
    menu_position: [f32; 2],
    icon_position: [f32; 2],
    selected_tab: usize,
    tab_animation: [f32; TAB_COUNT],
    click_wave: [f32; TAB_COUNT],
    examples: [bool; 10],
    game_package_info: Option<Result<crate::includes::AndroidPackageInfo, String>>,
    volume_shortcut: bool,
    hide_icon: bool,
    profile_saved: bool,
    show_save_success: bool,
    show_delete_confirm: bool,
    show_delete_success: bool,
}

impl Default for MenuState {
    fn default() -> Self {
        Self {
            menu_open: false,
            menu_opening: false,
            menu_closing: false,
            animation_progress: 0.0,
            menu_position: [120.0, 50.0],
            icon_position: [50.0, 50.0],
            selected_tab: 1,
            tab_animation: [0.0; TAB_COUNT],
            click_wave: [0.0; TAB_COUNT],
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

impl MenuState {
    fn apply_config(config: crate::config::MenuConfig) {
        MENU_STATE.with(|state| {
            let mut state = state.borrow_mut();
            state.volume_shortcut = config.volume_shortcut;
            state.hide_icon = config.hide_icon;
            state.examples.copy_from_slice(&config.examples);
            state.profile_saved = config.examples.iter().any(|enabled| *enabled)
                || config.hide_icon
                || !config.volume_shortcut;
        });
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
    static MENU_STATE: RefCell<MenuState> = RefCell::new(MenuState::default());
}

pub(crate) fn render(
    ui: &mut Ui<'_>,
    width: i32,
    height: i32,
    _scale: f32,
    icon_font: FontId,
) -> Result<Option<TouchRect>, UiError> {
    thread_local! {
        static CONFIG_LOADED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    if !CONFIG_LOADED.with(|loaded| loaded.replace(true)) {
        match crate::config::load_menu_config() {
            Ok(config) => MenuState::apply_config(config),
            Err(_) => {}
        }
    }
    let delta_time = ui.delta_time()?.clamp(0.0, 0.1);
    MENU_STATE.with(|state| {
        let mut state = state.borrow_mut();
        if state.volume_shortcut {
            match crate::helper::media_volume_change() {
                Some(crate::helper::VolumeChange::Up) if !state.menu_open => open_menu(&mut state),
                Some(crate::helper::VolumeChange::Down) if state.menu_open => close_menu(&mut state),
                _ => {}
            }
        }
        advance_animation(&mut state, delta_time);
        let result = if state.menu_open || state.menu_closing || state.animation_progress > 0.0 {
            render_menu(ui, &mut state, width, height, icon_font)
        } else {
            render_icon(ui, &mut state)
        };
        result
    })
}

fn advance_animation(state: &mut MenuState, delta_time: f32) {
    if state.menu_open && !state.menu_opening && state.animation_progress == 0.0 {
        state.menu_opening = true;
        state.menu_closing = false;
    }
    if state.menu_opening {
        state.animation_progress =
            (state.animation_progress + delta_time * ANIMATION_SPEED).min(1.0);
        if state.animation_progress >= 1.0 {
            state.menu_animation_complete();
        }
    }
    if state.menu_closing {
        state.animation_progress =
            (state.animation_progress - delta_time * ANIMATION_SPEED).max(0.0);
    }
}

impl MenuState {
    fn menu_animation_complete(&mut self) {
        self.animation_progress = 1.0;
        self.menu_opening = false;
    }
}

fn render_menu(
    ui: &mut Ui<'_>,
    state: &mut MenuState,
    width: i32,
    height: i32,
    icon_font: FontId,
) -> Result<Option<TouchRect>, UiError> {
    let display = [width as f32, height as f32];
    let menu_size = clamp_menu_size(state, display);
    let eased = smooth_step(state.animation_progress);
    let animated_position = [
        state.icon_position[0] + (state.menu_position[0] - state.icon_position[0]) * eased,
        state.icon_position[1] + (state.menu_position[1] - state.icon_position[1]) * eased,
    ];

    ui.open_popup(obfstr!("##MenuMod"))?;
    ui.set_next_size(
        menu_size[0] * eased,
        menu_size[1] * eased,
        WindowCondition::Always,
    )?;
    ui.set_next_position(animated_position[0], animated_position[1], WindowCondition::Always)?;
    let bounds = ui.popup_modal(obfstr!("##MenuMod"), None, TAB_WINDOW_FLAGS, |ui| {
        if state.animation_progress > 0.2 {
            draw_menu_contents(ui, state, menu_size[0], icon_font, display)?;
        }
        let [x, y, width, height] = ui.current_window_bounds()?;
        if state.menu_closing && state.animation_progress <= 0.0 {
            ui.close_current_popup()?;
        }
        Ok(TouchRect::from_xywh(x, y, width, height))
    })?;
    if state.menu_closing && state.animation_progress <= 0.0 {
        state.menu_closing = false;
    }
    Ok(bounds.flatten())
}

fn draw_menu_contents(
    ui: &mut Ui<'_>,
    state: &mut MenuState,
    menu_width: f32,
    icon_font: FontId,
    display: [f32; 2],
) -> Result<(), UiError> {
    let [window_x, window_y, window_width, window_height] = ui.current_window_bounds()?;
    draw_header(ui, state, window_x, window_y, window_width)?;
    draw_tabs(ui, state, window_x, window_y, window_width, icon_font)?;

    let cursor = ui.cursor_screen_position()?;
    let current_y = cursor[1] - window_y;
    let child_height = (window_height - current_y - 20.0).max(100.0);
    let _ = ui.child(obfstr!("##TabContent"), 0.0, child_height, false, 0, |ui| {
        draw_tab_contents(ui, state, menu_width, display)
    })?;
    Ok(())
}

fn draw_header(
    ui: &mut Ui<'_>,
    state: &mut MenuState,
    window_x: f32,
    window_y: f32,
    window_width: f32,
) -> Result<(), UiError> {
    ui.set_cursor_position(54.0, 0.0)?;
    ui.invisible_button(
        obfstr!("##HeaderDrag"),
        (window_width - 54.0).max(1.0),
        50.0,
    )?;
    let hovered = ui.item_hovered()?;
    if hovered {
        ui.draw_rect_filled(
            [window_x, window_y],
            [window_x + window_width, window_y + 50.0],
            [1.0, 1.0, 1.0, 0.04],
            0.0,
        )?;
        ui.set_mouse_cursor(IMGUI_MOUSE_CURSOR_HAND)?;
    }
    if ui.item_active()? && ui.mouse_dragging(0)? {
        let delta = ui.mouse_delta()?;
        state.menu_position[0] += delta[0];
        state.menu_position[1] += delta[1];
        state.icon_position = [state.menu_position[0] - 70.0, state.menu_position[1]];
    }

    let author_text = with_obfstr!("Modded by ", |prefix| {
        with_obfstr!("Your Name", |author| format!("{prefix}{author}"))
    });
    let title_size = ui.calc_text_size(&author_text)?;
    ui.draw_text_at(
        window_x + (window_width - title_size[0]) * 0.5,
        window_y + 24.0,
        [1.0, 1.0, 1.0, 1.0],
        &author_text,
    )?;

    ui.set_cursor_position(40.0, 20.0)?;
    let close_clicked = ui.with_style_var_vec2(
        IMGUI_STYLE_ITEM_SPACING,
        [6.0, 6.0],
        |ui| {
            ui.with_style_var(IMGUI_STYLE_FRAME_ROUNDING, 300.0, |ui| {
                ui.with_style_color(IMGUI_COL_BUTTON, [1.0, 0.0, 0.0, 1.0], |ui| {
                    ui.with_style_color(
                        IMGUI_COL_BUTTON_HOVERED,
                        [0.8, 0.0, 0.0, 1.0],
                        |ui| {
                            ui.with_style_color(
                                IMGUI_COL_BUTTON_ACTIVE,
                                [0.6, 0.0, 0.0, 1.0],
                                |ui| ui.button_size(obfstr!("##CloseMenu"), 27.0, 27.0),
                            )
                        },
                    )
                })
            })
        },
    )?;
    if close_clicked {
        close_menu(state);
    }
    ui.spacing()?;
    ui.separator()?;
    Ok(())
}

fn draw_tabs(
    ui: &mut Ui<'_>,
    state: &mut MenuState,
    window_x: f32,
    window_y: f32,
    window_width: f32,
    icon_font: FontId,
) -> Result<(), UiError> {
    let available_width = window_width - 40.0;
    let button_width =
        ((available_width - TAB_GAP * (TAB_COUNT - 1) as f32) / TAB_COUNT as f32).max(1.0);
    let row_start = ui.cursor_screen_position()?;
    let start_x = row_start[0] - window_x;
    let start_y = row_start[1] - window_y;
    let normal = ui.style_color(IMGUI_COL_BUTTON)?;
    let hovered = ui.style_color(IMGUI_COL_BUTTON_HOVERED)?;
    let active = ui.style_color(IMGUI_COL_BUTTON_ACTIVE)?;
    let button_scale = 0.95 + smooth_step(state.animation_progress) * 0.05;
    let button_alpha = 0.3 + smooth_step(state.animation_progress) * 0.7;
    let text_scale = if button_width < 160.0 {
        (button_width / 160.0).max(0.65)
    } else {
        1.0
    };

    ui.with_style_var(IMGUI_STYLE_ALPHA, button_alpha, |ui| {
        ui.with_style_var_vec2(IMGUI_STYLE_FRAME_PADDING, [6.0, 8.0], |ui| {
            ui.with_window_font_scale(text_scale, |ui| {
                for (index, tab) in TABS.iter().enumerate() {
                    let is_active = state.selected_tab == index + 1;
                    if is_active {
                        state.tab_animation[index] =
                            (state.tab_animation[index] + ui.delta_time()? * 5.0).min(1.0);
                    } else {
                        state.tab_animation[index] =
                            (state.tab_animation[index] - ui.delta_time()? * 3.0).max(0.0);
                    }
                    state.click_wave[index] =
                        (state.click_wave[index] - ui.delta_time()? * 3.0).max(0.0);

                    let animation = ease_out_back(state.tab_animation[index]);
                    let active_scale = 1.0 + animation * 0.08;
                    let click_scale = 1.0 + state.click_wave[index] * 0.15;
                    let final_scale = button_scale * active_scale * click_scale;
                    let size = [button_width * final_scale, TAB_HEIGHT * final_scale];
                    let stagger = index as f32 * 0.05;
                    let adjusted = ((smooth_step(state.animation_progress) - stagger)
                        .max(0.0)
                        / (1.0 - stagger))
                    .min(1.0);
                    let slide = (1.0 - ease_out_back(adjusted)) * 30.0;
                    let lift = if is_active { -animation * 2.0 } else { 0.0 };
                    let cursor = [
                        start_x + index as f32 * (button_width + TAB_GAP),
                        start_y + slide + lift,
                    ];
                    ui.set_cursor_position(cursor[0], cursor[1])?;
                    let screen = ui.cursor_screen_position()?;

                    if animation > 0.01 {
                        let glow = animation * 6.0;
                        ui.draw_rect_filled(
                            [screen[0] - glow, screen[1] - glow],
                            [
                                screen[0] + size[0] + glow,
                                screen[1] + size[1] + glow,
                            ],
                            [active[0], active[1], active[2], animation * 0.2],
                            8.0,
                        )?;
                        if state.click_wave[index] > 0.0 {
                            ui.draw_rect_filled(
                                [screen[0] + 2.0, screen[1] + 2.0],
                                [screen[0] + size[0] - 2.0, screen[1] + size[1] - 2.0],
                                [1.0, 1.0, 1.0, state.click_wave[index] * 0.3],
                                6.0,
                            )?;
                        }
                    }

                    let current = if is_active {
                        lerp_color(hovered, active, animation)
                    } else {
                        normal
                    };
                    let clicked = ui.with_style_color(IMGUI_COL_BUTTON, current, |ui| {
                        ui.with_style_color(IMGUI_COL_BUTTON_HOVERED, hovered, |ui| {
                            ui.with_style_color(IMGUI_COL_BUTTON_ACTIVE, active, |ui| {
                                ui.button_size(
                                    &format!("{}{}", obfstr!("##Tab"), index),
                                    size[0],
                                    size[1],
                                )
                            })
                        })
                    })?;
                    if clicked {
                        state.selected_tab = index + 1;
                        state.click_wave[index] = 1.0;
                    }

                    let icon = tab.icon.to_string();
                    let icon_size = ui.with_font(icon_font, |ui| ui.calc_text_size(&icon))?;
                    with_tab_label(tab.label, |label| {
                        let label_size = ui.calc_text_size(label)?;
                        let total_width = icon_size[0] + 8.0 + label_size[0];
                        let text_x = screen[0] + (size[0] - total_width) * 0.5;
                        let icon_y = screen[1] + (size[1] - icon_size[1]) * 0.5;
                        ui.with_font(icon_font, |ui| {
                            ui.draw_text_at(text_x, icon_y, [1.0, 1.0, 1.0, 1.0], &icon)
                        })?;
                        ui.draw_text_at(
                            text_x + icon_size[0] + 8.0,
                            screen[1] + (size[1] - label_size[1]) * 0.5,
                            [1.0, 1.0, 1.0, 1.0],
                            label,
                        )
                    })?;
                }
                ui.set_cursor_position(
                    start_x,
                    start_y + TAB_HEIGHT * button_scale + 8.0,
                )
            })
        })
    })
}

fn draw_tab_contents(
    ui: &mut Ui<'_>,
    state: &mut MenuState,
    menu_width: f32,
    display: [f32; 2],
) -> Result<(), UiError> {
    match state.selected_tab {
        1 => {
            let _ = ui.table(obfstr!("##split_table1"), 2, IMGUI_TABLE_BORDERS_INNER_V, |ui| {
                let _ = ui.checkbox(obfstr!("Example 1"), &mut state.examples[0])?;
                ui.table_next_column()?;
                let _ = ui.checkbox(obfstr!("Example 2"), &mut state.examples[1])?;
                Ok(())
            })?;
            Ok(())
        }
        2 => {
            let _ = ui.table(obfstr!("##split_table2"), 2, IMGUI_TABLE_BORDERS_INNER_V, |ui| {
                let _ = ui.checkbox(obfstr!("Example 3"), &mut state.examples[2])?;
                ui.table_next_column()?;
                let _ = ui.checkbox(obfstr!("Example 4"), &mut state.examples[3])?;
                Ok(())
            })?;
            Ok(())
        }
        3 => {
            let _ = ui.table(obfstr!("##split_table3"), 2, IMGUI_TABLE_BORDERS_INNER_V, |ui| {
                let _ = ui.checkbox(obfstr!("Example 5"), &mut state.examples[4])?;
                ui.table_next_column()?;
                let _ = ui.checkbox(obfstr!("Example 6"), &mut state.examples[5])?;
                Ok(())
            })?;
            Ok(())
        }
        4 => {
            let _ = ui.table(obfstr!("##split_table4"), 2, IMGUI_TABLE_BORDERS_INNER_V, |ui| {
                let _ = ui.checkbox(obfstr!("Example 7"), &mut state.examples[6])?;
                ui.table_next_column()?;
                let _ = ui.checkbox(obfstr!("Example 8"), &mut state.examples[7])?;
                Ok(())
            })?;
            Ok(())
        }
        5 => {
            let _ = ui.table(obfstr!("##split_table5"), 2, IMGUI_TABLE_BORDERS_INNER_V, |ui| {
                let _ = ui.checkbox(obfstr!("Example 9"), &mut state.examples[8])?;
                ui.table_next_column()?;
                let _ = ui.checkbox(obfstr!("Example 10"), &mut state.examples[9])?;
                Ok(())
            })?;
            Ok(())
        }
        6 => draw_settings(ui, state, menu_width, display),
        7 => {
            let package_info = state.game_package_info.get_or_insert_with(|| {
                crate::helper::game_package_info()
            });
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
    state: &mut MenuState,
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

    let _ = ui.checkbox(obfstr!("Increase/decrease volume to open menu"), &mut state.volume_shortcut)?;
    let _ = ui.checkbox(obfstr!("Hide Menu Icon"), &mut state.hide_icon)?;
    draw_settings_popups(ui, state, display)
}

fn draw_settings_popups(
    ui: &mut Ui<'_>,
    state: &mut MenuState,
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
            centered_text(ui, obfstr!("Are you sure you want to delete the current menu?"))?;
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
    ui.set_cursor_position(
        (bounds[2] - width) * 0.5,
        cursor[1] - bounds[1],
    )?;
    ui.button_size(label, width, 0.0)
}

fn render_icon(
    ui: &mut Ui<'_>,
    state: &mut MenuState,
) -> Result<Option<TouchRect>, UiError> {
    ui.set_next_position(
        state.icon_position[0],
        state.icon_position[1],
        WindowCondition::Always,
    )?;
    let bounds = ui.window(obfstr!("##IconWindow"), ICON_WINDOW_FLAGS, |ui| {
        if !state.hide_icon {
            let cursor = ui.cursor_screen_position()?;
            ui.invisible_button(obfstr!("logo_btn"), 84.0, 84.0)?;
            let hovered = ui.item_hovered()?;
            let active = ui.item_active()?;
            let delta = ui.mouse_delta()?;
            if active && ui.mouse_dragging(0)? {
                state.icon_position[0] += delta[0];
                state.icon_position[1] += delta[1];
            }
            if hovered && ui.mouse_released(0)? && delta[0].abs() < 2.0 && delta[1].abs() < 2.0 {
                open_menu(state);
            }

            let logo_width = 84.0 * 370.0 / 376.0;
            ui.draw_logo_at(
                cursor[0] + (84.0 - logo_width) * 0.5,
                cursor[1],
                logo_width,
                84.0,
                if hovered { 1.0 } else { 0.8 },
            )?;
        }
        if state.hide_icon {
            Ok(None)
        } else {
            let [x, y, width, height] = ui.current_window_bounds()?;
            Ok(TouchRect::from_xywh(x, y, width, height))
        }
    })?;
    Ok(bounds.flatten())
}

fn open_menu(state: &mut MenuState) {
    state.menu_open = true;
    state.menu_opening = true;
    state.menu_closing = false;
    state.animation_progress = 0.0;
    state.menu_position = [state.icon_position[0] + 70.0, state.icon_position[1]];
}

fn close_menu(state: &mut MenuState) {
    state.menu_open = false;
    state.menu_closing = true;
    state.menu_opening = false;
}

fn clamp_menu_size(state: &mut MenuState, display: [f32; 2]) -> [f32; 2] {
    let max_width = (display[0] * 0.9).max(200.0);
    let max_height = (display[1] * 0.9).max(150.0);
    let mut width = (TAB_COUNT as f32 * 157.0).min(max_width);
    let mut height = (display[1] * 0.8).max(400.0).min(max_height);
    let max_right = (display[0] - 10.0).max(10.0);
    let max_bottom = (display[1] - 10.0).max(10.0);

    if state.menu_position[0] + width > max_right {
        width = max_right - state.menu_position[0];
    }
    if state.menu_position[1] + height > max_bottom {
        height = max_bottom - state.menu_position[1];
    }
    if state.menu_position[0] < 10.0 {
        width -= 10.0 - state.menu_position[0];
        state.menu_position[0] = 10.0;
    }
    if state.menu_position[1] < 10.0 {
        height -= 10.0 - state.menu_position[1];
        state.menu_position[1] = 10.0;
    }

    width = width.max(200.0).min(max_width);
    height = height.max(150.0).min(max_height);
    [width, height]
}

fn smooth_step(value: f32) -> f32 {
    value * value * (3.0 - 2.0 * value)
}

fn ease_out_back(value: f32) -> f32 {
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (value - 1.0).powi(3) + c1 * (value - 1.0).powi(2)
}

fn lerp_color(from: [f32; 4], to: [f32; 4], amount: f32) -> [f32; 4] {
    [
        from[0] + (to[0] - from[0]) * amount,
        from[1] + (to[1] - from[1]) * amount,
        from[2] + (to[2] - from[2]) * amount,
        from[3] + (to[3] - from[3]) * amount,
    ]
}
