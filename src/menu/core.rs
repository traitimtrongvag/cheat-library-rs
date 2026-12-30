use crate::imgui_api::window::{WINDOW_NO_SCROLLBAR, WINDOW_NO_SCROLL_WITH_MOUSE};
use crate::imgui_api::{
    font::FontId, Ui, UiError, WindowCondition, WINDOW_ALWAYS_AUTO_RESIZE, WINDOW_NO_BACKGROUND,
    WINDOW_NO_TITLE_BAR,
};
use crate::includes::tools::obfuscation::{obfstr, with_obfstr};
use crate::integration::TouchRect;
use std::cell::RefCell;

use super::main::{with_tab_label, TABS, TAB_COUNT};

const TAB_GAP: f32 = 3.0;
const TAB_HEIGHT: f32 = 45.0;
const ANIMATION_SPEED: f32 = 2.4;
const MENU_MARGIN: f32 = 10.0;
const MENU_MIN_WIDTH: f32 = 320.0;
const MENU_MIN_HEIGHT: f32 = 240.0;
const ICON_SIZE: f32 = 84.0;
const IMGUI_COL_BUTTON: i32 = 21;
const IMGUI_COL_BUTTON_HOVERED: i32 = 22;
const IMGUI_COL_BUTTON_ACTIVE: i32 = 23;
const IMGUI_STYLE_ALPHA: i32 = 0;
const IMGUI_STYLE_FRAME_PADDING: i32 = 11;
const IMGUI_STYLE_FRAME_ROUNDING: i32 = 12;
const IMGUI_STYLE_ITEM_SPACING: i32 = 14;
const IMGUI_MOUSE_CURSOR_HAND: i32 = 7;
const TAB_WINDOW_FLAGS: i32 =
    WINDOW_NO_TITLE_BAR | WINDOW_NO_SCROLLBAR | WINDOW_NO_SCROLL_WITH_MOUSE;
const ICON_WINDOW_FLAGS: i32 =
    WINDOW_NO_TITLE_BAR | WINDOW_ALWAYS_AUTO_RESIZE | WINDOW_NO_BACKGROUND | WINDOW_NO_SCROLLBAR;

struct MenuState {
    menu_open: bool,
    menu_opening: bool,
    menu_closing: bool,
    animation_progress: f32,
    menu_position: [f32; 2],
    menu_size: Option<[f32; 2]>,
    applied_menu_size: Option<[f32; 2]>,
    opening_size_pending: bool,
    icon_position: [f32; 2],
    selected_tab: usize,
    tab_animation: [f32; TAB_COUNT],
    click_wave: [f32; TAB_COUNT],
}

impl Default for MenuState {
    fn default() -> Self {
        Self {
            menu_open: false,
            menu_opening: false,
            menu_closing: false,
            animation_progress: 0.0,
            menu_position: [120.0, 50.0],
            menu_size: None,
            applied_menu_size: None,
            opening_size_pending: false,
            icon_position: [50.0, 50.0],
            selected_tab: 1,
            tab_animation: [0.0; TAB_COUNT],
            click_wave: [0.0; TAB_COUNT],
        }
    }
}

thread_local! {
    static MENU_STATE: RefCell<MenuState> = RefCell::new(MenuState::default());
}

pub(super) fn render(
    ui: &mut Ui<'_>,
    width: i32,
    height: i32,
    icon_font: FontId,
) -> Result<Option<TouchRect>, UiError> {
    super::main::initialize();
    let delta_time = ui.delta_time()?.clamp(0.0, 0.1);
    let display = sanitize_display_size([width as f32, height as f32]);
    MENU_STATE.with(|state| {
        let mut state = state.borrow_mut();
        if super::main::volume_shortcut() {
            match crate::helper::media_volume_change() {
                Some(crate::helper::VolumeChange::Up) if !state.menu_open => open_menu(&mut state),
                Some(crate::helper::VolumeChange::Down) if state.menu_open => {
                    close_menu(&mut state)
                }
                _ => {}
            }
        }
        advance_animation(&mut state, delta_time);
        let result = if state.menu_open || state.menu_closing || state.animation_progress > 0.0 {
            render_menu(ui, &mut state, display, icon_font)
        } else {
            render_icon(ui, &mut state, display)
        };
        result
    })
}

fn advance_animation(state: &mut MenuState, delta_time: f32) {
    state.animation_progress = if state.animation_progress.is_finite() {
        state.animation_progress.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let delta_time = if delta_time.is_finite() {
        delta_time.clamp(0.0, 0.1)
    } else {
        0.0
    };
    if state.menu_open && !state.menu_opening && state.animation_progress <= 0.0 {
        state.menu_opening = true;
        state.menu_closing = false;
    }
    if state.menu_opening {
        state.animation_progress =
            (state.animation_progress + delta_time * ANIMATION_SPEED).clamp(0.0, 1.0);
        if state.animation_progress >= 1.0 {
            state.menu_animation_complete();
        }
    }
    if state.menu_closing {
        state.animation_progress =
            (state.animation_progress - delta_time * ANIMATION_SPEED).clamp(0.0, 1.0);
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
    display: [f32; 2],
    icon_font: FontId,
) -> Result<Option<TouchRect>, UiError> {
    let icon_position = clamp_icon_position(state.icon_position, display);
    if state.icon_position != icon_position {
        state.icon_position = icon_position;
    }
    let default_layout = menu_layout(state.menu_position, display);
    let preferred_size = state.menu_size.unwrap_or(default_layout.size);
    state.menu_position = clamp_menu_position(state.menu_position, display);
    let menu_size = fit_menu_size(preferred_size, state.menu_position, display);
    let eased = smooth_step(state.animation_progress);
    let size_forced = state.animation_progress < 1.0
        || state.opening_size_pending
        || state.applied_menu_size != Some(menu_size);
    let animated_position = [
        state.icon_position[0] + (state.menu_position[0] - state.icon_position[0]) * eased,
        state.icon_position[1] + (state.menu_position[1] - state.icon_position[1]) * eased,
    ];

    ui.open_popup(obfstr!("##MenuMod"))?;
    if size_forced {
        ui.set_next_size(
            menu_size[0] * eased,
            menu_size[1] * eased,
            WindowCondition::Always,
        )?;
    }
    if state.animation_progress >= 1.0 {
        state.opening_size_pending = false;
        let (min_size, max_size) = menu_size_constraints(state.menu_position, display);
        ui.set_next_size_constraints(min_size[0], min_size[1], max_size[0], max_size[1])?;
    }
    ui.set_next_position(
        animated_position[0],
        animated_position[1],
        WindowCondition::Always,
    )?;
    let bounds = ui.popup_modal(obfstr!("##MenuMod"), None, TAB_WINDOW_FLAGS, |ui| {
        let [mut x, mut y, width, height] = ui.current_window_bounds()?;
        if state.animation_progress >= 1.0 && !state.menu_closing {
            let position = clamp_menu_position([x, y], display);
            if position != [x, y] {
                ui.set_current_window_position(position[0], position[1])?;
                x = position[0];
                y = position[1];
            }
            let size = [width, height];
            if !size_forced {
                state.menu_size = Some(remember_menu_size(preferred_size, size, menu_size));
            }
            state.applied_menu_size = Some(if size_forced { menu_size } else { size });
            state.menu_position = position;
        }
        if state.animation_progress > 0.2 {
            draw_menu_contents(ui, state, icon_font, display)?;
        }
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
    icon_font: FontId,
    display: [f32; 2],
) -> Result<(), UiError> {
    let [window_x, window_y, window_width, window_height] = ui.current_window_bounds()?;
    draw_header(ui, state, window_x, window_y, window_width, display)?;
    draw_tabs(ui, state, window_x, window_y, window_width, icon_font)?;

    let cursor = ui.cursor_screen_position()?;
    let current_y = cursor[1] - window_y;
    let child_height = (window_height - current_y - 20.0).max(100.0);
    let _ = ui.child(obfstr!("##TabContent"), 0.0, child_height, false, 0, |ui| {
        super::main::render_tab_contents(ui, state.selected_tab, window_width, display)
    })?;
    Ok(())
}

fn draw_header(
    ui: &mut Ui<'_>,
    state: &mut MenuState,
    window_x: f32,
    window_y: f32,
    window_width: f32,
    display: [f32; 2],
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
        state.menu_position = clamp_menu_position(
            [
                state.menu_position[0] + delta[0],
                state.menu_position[1] + delta[1],
            ],
            display,
        );
        state.icon_position = clamp_icon_position(
            [state.menu_position[0] - 70.0, state.menu_position[1]],
            display,
        );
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
    let close_clicked = ui.with_style_var_vec2(IMGUI_STYLE_ITEM_SPACING, [6.0, 6.0], |ui| {
        ui.with_style_var(IMGUI_STYLE_FRAME_ROUNDING, 300.0, |ui| {
            ui.with_style_color(IMGUI_COL_BUTTON, [1.0, 0.0, 0.0, 1.0], |ui| {
                ui.with_style_color(IMGUI_COL_BUTTON_HOVERED, [0.8, 0.0, 0.0, 1.0], |ui| {
                    ui.with_style_color(IMGUI_COL_BUTTON_ACTIVE, [0.6, 0.0, 0.0, 1.0], |ui| {
                        ui.button_size(obfstr!("##CloseMenu"), 27.0, 27.0)
                    })
                })
            })
        })
    })?;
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
                    let adjusted = ((smooth_step(state.animation_progress) - stagger).max(0.0)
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
                            [screen[0] + size[0] + glow, screen[1] + size[1] + glow],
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
                ui.set_cursor_position(start_x, start_y + TAB_HEIGHT * button_scale + 8.0)
            })
        })
    })
}

fn render_icon(
    ui: &mut Ui<'_>,
    state: &mut MenuState,
    display: [f32; 2],
) -> Result<Option<TouchRect>, UiError> {
    let hide_icon = super::main::hide_icon();
    let icon_size = icon_render_size(display);
    let icon_position = clamp_icon_position(state.icon_position, display);
    if state.icon_position != icon_position {
        state.icon_position = icon_position;
    }
    ui.set_next_position(
        state.icon_position[0],
        state.icon_position[1],
        WindowCondition::Always,
    )?;
    let bounds = ui.window(obfstr!("##IconWindow"), ICON_WINDOW_FLAGS, |ui| {
        if !hide_icon {
            let cursor = ui.cursor_screen_position()?;
            ui.invisible_button(obfstr!("logo_btn"), icon_size, icon_size)?;
            let hovered = ui.item_hovered()?;
            let active = ui.item_active()?;
            let delta = ui.mouse_delta()?;
            if active && ui.mouse_dragging(0)? {
                state.icon_position = clamp_icon_position(
                    [
                        state.icon_position[0] + delta[0],
                        state.icon_position[1] + delta[1],
                    ],
                    display,
                );
            }
            if hovered && ui.mouse_released(0)? && delta[0].abs() < 2.0 && delta[1].abs() < 2.0 {
                open_menu(state);
            }

            let logo_width = icon_size * 370.0 / 376.0;
            ui.draw_logo_at(
                cursor[0] + (icon_size - logo_width) * 0.5,
                cursor[1],
                logo_width,
                icon_size,
                if hovered { 1.0 } else { 0.8 },
            )?;
        }
        if hide_icon {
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
    state.opening_size_pending = true;
    state.menu_position = [state.icon_position[0] + 70.0, state.icon_position[1]];
}

fn close_menu(state: &mut MenuState) {
    state.menu_open = false;
    state.menu_closing = true;
    state.menu_opening = false;
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct MenuLayout {
    position: [f32; 2],
    size: [f32; 2],
}

fn sanitize_display_size(display: [f32; 2]) -> [f32; 2] {
    display.map(|dimension| {
        if dimension.is_finite() && dimension > 0.0 {
            dimension
        } else {
            0.0
        }
    })
}

fn menu_layout(position: [f32; 2], display: [f32; 2]) -> MenuLayout {
    let display = sanitize_display_size(display);
    let margin = display.map(|dimension| MENU_MARGIN.min(dimension * 0.05));
    let available = [
        (display[0] - margin[0] * 2.0).max(0.0),
        (display[1] - margin[1] * 2.0).max(0.0),
    ];
    let size = [
        (TAB_COUNT as f32 * 157.0)
            .min(display[0] * 0.9)
            .min(available[0]),
        (display[1] * 0.8)
            .max(400.0)
            .min(display[1] * 0.9)
            .min(available[1]),
    ];
    let position = clamp_menu_position(position, display);
    MenuLayout { position, size }
}

fn menu_size_constraints(position: [f32; 2], display: [f32; 2]) -> ([f32; 2], [f32; 2]) {
    let display = sanitize_display_size(display);
    let margin = display.map(|dimension| MENU_MARGIN.min(dimension * 0.05));
    let position = clamp_menu_position(position, display);
    let max_size = [
        (display[0] - margin[0] - position[0]).max(0.0),
        (display[1] - margin[1] - position[1]).max(0.0),
    ];
    let min_size = [
        MENU_MIN_WIDTH.min(max_size[0]),
        MENU_MIN_HEIGHT.min(max_size[1]),
    ];
    (min_size, max_size)
}

fn fit_menu_size(size: [f32; 2], position: [f32; 2], display: [f32; 2]) -> [f32; 2] {
    let (min_size, max_size) = menu_size_constraints(position, display);
    [
        if size[0].is_finite() {
            size[0].clamp(min_size[0], max_size[0])
        } else {
            min_size[0]
        },
        if size[1].is_finite() {
            size[1].clamp(min_size[1], max_size[1])
        } else {
            min_size[1]
        },
    ]
}

fn remember_menu_size(preferred: [f32; 2], actual: [f32; 2], fitted: [f32; 2]) -> [f32; 2] {
    let mut remembered = preferred;
    for axis in 0..2 {
        if preferred[axis] <= fitted[axis] || actual[axis] < fitted[axis] - 1.0 {
            remembered[axis] = actual[axis];
        }
    }
    remembered
}

fn clamp_menu_position(position: [f32; 2], display: [f32; 2]) -> [f32; 2] {
    let display = sanitize_display_size(display);
    let mut clamped = [0.0; 2];
    for axis in 0..2 {
        let margin = MENU_MARGIN.min(display[axis] * 0.05);
        let available = (display[axis] - margin * 2.0).max(0.0);
        let min_size = if axis == 0 {
            MENU_MIN_WIDTH.min(available)
        } else {
            MENU_MIN_HEIGHT.min(available)
        };
        let min = margin;
        let max = (display[axis] - margin - min_size).max(min);
        let requested = if position[axis].is_finite() {
            position[axis]
        } else {
            min
        };
        clamped[axis] = requested.clamp(min, max);
    }
    clamped
}

fn icon_render_size(display: [f32; 2]) -> f32 {
    let display = sanitize_display_size(display);
    ICON_SIZE.min(display[0]).min(display[1])
}

fn clamp_icon_position(position: [f32; 2], display: [f32; 2]) -> [f32; 2] {
    let display = sanitize_display_size(display);
    let size = icon_render_size(display);
    [
        clamp_axis(position[0], display[0], size),
        clamp_axis(position[1], display[1], size),
    ]
}

fn clamp_axis(position: f32, display: f32, size: f32) -> f32 {
    let max = (display - size).max(0.0);
    if position.is_finite() {
        position.clamp(0.0, max)
    } else {
        0.0
    }
}

fn smooth_step(value: f32) -> f32 {
    let value = if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    };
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_layout_clamps_top_left_and_bottom_right() {
        let top_left = menu_layout([-100.0, -100.0], [1080.0, 1920.0]);
        assert_eq!(top_left.position, [MENU_MARGIN, MENU_MARGIN]);

        let bottom_right = menu_layout([5000.0, 5000.0], [1080.0, 1920.0]);
        assert_eq!(bottom_right.position, [750.0, 1670.0]);
        assert_eq!(
            fit_menu_size(bottom_right.size, bottom_right.position, [1080.0, 1920.0]),
            [320.0, 240.0]
        );
    }

    #[test]
    fn dragging_menu_is_clamped_at_each_boundary() {
        let display = [800.0, 600.0];
        let top_left = clamp_menu_position([-50.0, -60.0], display);
        assert_eq!(top_left, [MENU_MARGIN, MENU_MARGIN]);

        let bottom_right = clamp_menu_position([900.0, 700.0], display);
        assert_eq!(bottom_right, [470.0, 350.0]);
    }

    #[test]
    fn resized_menu_stays_inside_display_at_bottom_right() {
        let display = [800.0, 600.0];
        let resized_size = [500.0, 400.0];
        let position = clamp_menu_position([900.0, 700.0], display);
        assert_eq!(position, [470.0, 350.0]);

        let (min_size, max_size) = menu_size_constraints(position, display);
        assert_eq!(max_size, [320.0, 240.0]);
        assert_eq!(min_size, [MENU_MIN_WIDTH, MENU_MIN_HEIGHT]);
        let fitted = fit_menu_size(resized_size, position, display);
        assert_eq!(fitted, [320.0, 240.0]);
        assert!(position[0] + fitted[0] <= display[0] - MENU_MARGIN);
        assert!(position[1] + fitted[1] <= display[1] - MENU_MARGIN);
    }

    #[test]
    fn dragging_menu_right_resizes_it_to_remain_on_screen() {
        let display = [800.0, 600.0];
        let preferred_size = [600.0, 400.0];

        let left_position = clamp_menu_position([100.0, 100.0], display);
        let right_position = clamp_menu_position([400.0, 200.0], display);
        let left_size = fit_menu_size(preferred_size, left_position, display);
        let right_size = fit_menu_size(preferred_size, right_position, display);

        assert_eq!(left_size, preferred_size);
        assert_eq!(right_size, [390.0, 390.0]);
        assert!(right_position[0] + right_size[0] <= display[0] - MENU_MARGIN);
        assert!(right_position[1] + right_size[1] <= display[1] - MENU_MARGIN);
    }

    #[test]
    fn constrained_size_does_not_replace_preferred_size() {
        let display = [800.0, 600.0];
        let preferred = [600.0, 400.0];
        let edge_position = clamp_menu_position([400.0, 200.0], display);
        let fitted = fit_menu_size(preferred, edge_position, display);

        assert_eq!(fitted, [390.0, 390.0]);
        assert_eq!(remember_menu_size(preferred, fitted, fitted), preferred);
        assert_eq!(
            fit_menu_size(
                preferred,
                clamp_menu_position([100.0, 100.0], display),
                display
            ),
            preferred
        );
        assert_eq!(
            remember_menu_size(preferred, [450.0, 300.0], preferred),
            [450.0, 300.0]
        );
    }

    #[test]
    fn menu_size_respects_displays_smaller_than_normal_minimum() {
        let layout = menu_layout([80.0, 60.0], [100.0, 80.0]);
        assert_eq!(layout.size, [90.0, 72.0]);
        assert_eq!(layout.position, [5.0, 4.0]);

        let invalid = menu_layout([f32::NAN, f32::INFINITY], [0.0, -1.0]);
        assert_eq!(invalid.size, [0.0, 0.0]);
        assert_eq!(invalid.position, [0.0, 0.0]);
    }

    #[test]
    fn icon_drag_stays_inside_display_using_rendered_size() {
        let display = [320.0, 240.0];
        let size = icon_render_size(display);
        assert_eq!(clamp_icon_position([-20.0, -30.0], display), [0.0, 0.0]);
        assert_eq!(
            clamp_icon_position([500.0, 500.0], display),
            [display[0] - size, display[1] - size]
        );
        assert_eq!(icon_render_size([40.0, 30.0]), 30.0);
        assert_eq!(
            clamp_icon_position([100.0, 100.0], [40.0, 30.0]),
            [10.0, 0.0]
        );
    }

    #[test]
    fn animation_progress_stays_bounded_and_reverses_without_resetting() {
        let mut state = MenuState::default();
        state.menu_open = true;
        state.menu_opening = true;
        state.animation_progress = 0.4;
        advance_animation(&mut state, 0.1);
        assert!((state.animation_progress - 0.64).abs() < 0.00001);

        close_menu(&mut state);
        advance_animation(&mut state, 0.05);
        assert!((state.animation_progress - 0.52).abs() < 0.00001);
        open_menu(&mut state);
        assert!((state.animation_progress - 0.52).abs() < 0.00001);
        advance_animation(&mut state, 0.05);
        assert!(state.animation_progress > 0.0 && state.animation_progress < 1.0);

        state.animation_progress = f32::INFINITY;
        advance_animation(&mut state, f32::NAN);
        assert!(state.animation_progress.is_finite());
        assert!((0.0..=1.0).contains(&state.animation_progress));
    }
}
