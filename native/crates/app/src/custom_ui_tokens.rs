// CUSTOM_UI: Centralized design tokens for the dark-slate & soft-lavender pill UI.

use gpui::{Background, BoxShadow, Hsla, Pixels, Rgba, linear_color_stop, linear_gradient, point, px, rgba};

/// Corner radius for detached pills (title pill, active tabs, active sidebar row).
pub const PILL_RADIUS: f32 = 6.0;
/// Border width for detached lavender pills.
pub const PILL_BORDER_WIDTH: f32 = 1.0;
/// Left-edge vertical accent strip width on the active sidebar file row.
pub const ACTIVE_ROW_ACCENT_WIDTH: f32 = 3.0;

/// Soft lavender accent (`#cba6f7`).
pub const LAVENDER_ACCENT_HEX: u32 = 0xcba6f7ff;
/// Crisp lavender border (`#9c82e8`).
pub const LAVENDER_BORDER_HEX: u32 = 0x9c82e8ff;
/// Bright light-lavender for the root workspace folder title (`#d8b4fe`).
pub const ROOT_TITLE_LAVENDER_HEX: u32 = 0xd8b4feff;
/// Crisp off-white text on active pills (`#f5f5fc`).
pub const ACTIVE_PILL_TEXT_HEX: u32 = 0xf5f5fcff;
/// Muted grey-lavender text for inactive tabs and controls (`#8b8fa8`).
pub const INACTIVE_MUTED_TEXT_HEX: u32 = 0x8b8fa8ff;

/// Mint-green foreground color for the top-right hollow Run button (`#7ee787`).
pub const RUN_MINT_GREEN_HEX: u32 = 0x7ee787ff;
/// Brightened mint-green hover foreground color (`#b7f0b1`).
pub const RUN_MINT_GREEN_HOVER_HEX: u32 = 0xb7f0b1ff;
/// Icon size (px) of the hollow Run play glyph.
pub const RUN_BUTTON_ICON_PX: f32 = 18.0;
/// Comfortable hit target width and height (px) for the top-right Run button.
pub const RUN_BUTTON_WIDTH: f32 = 34.0;
pub const RUN_BUTTON_HEIGHT: f32 = 28.0;

pub fn pill_radius() -> Pixels {
    px(PILL_RADIUS)
}

#[allow(dead_code, reason = "centralized custom UI token retained for future border tuning")]
pub fn pill_border_width() -> Pixels {
    px(PILL_BORDER_WIDTH)
}

pub fn active_row_accent_width() -> Pixels {
    px(ACTIVE_ROW_ACCENT_WIDTH)
}

pub fn lavender_accent() -> Rgba {
    rgba(LAVENDER_ACCENT_HEX)
}

#[allow(dead_code, reason = "centralized custom UI token retained for future border tuning")]
pub fn lavender_border() -> Rgba {
    rgba(LAVENDER_BORDER_HEX)
}

pub fn root_title_lavender() -> Rgba {
    rgba(ROOT_TITLE_LAVENDER_HEX)
}

pub fn active_pill_text() -> Rgba {
    rgba(ACTIVE_PILL_TEXT_HEX)
}

#[allow(dead_code, reason = "centralized custom UI token retained for future muted text tuning")]
pub fn inactive_muted_text() -> Rgba {
    rgba(INACTIVE_MUTED_TEXT_HEX)
}

// CUSTOM_UI: single-pass lightweight shadow (keeps scrolling & hover buttery smooth on integrated GPUs), O(1).
#[inline]
fn glow_shadow(color_hex: u32, blur: f32) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: Hsla::from(rgba(color_hex)),
        offset: point(px(0.), px(0.)),
        blur_radius: px(blur),
        spread_radius: px(0.),
        inset: false,
    }]
}

// CUSTOM_UI: symmetric left/right halves for a center-bright lavender LED strip that fades cleanly at both pill corners (zero blur cost).
#[inline]
pub fn active_tab_top_led_left() -> Background {
    linear_gradient(
        90.,
        linear_color_stop(Hsla::from(rgba(0xcba6f700)), 0.),
        linear_color_stop(Hsla::from(rgba(0xd8b4fecc)), 1.),
    )
}

#[inline]
pub fn active_tab_top_led_right() -> Background {
    linear_gradient(
        90.,
        linear_color_stop(Hsla::from(rgba(0xd8b4fecc)), 0.),
        linear_color_stop(Hsla::from(rgba(0xcba6f700)), 1.),
    )
}

#[inline]
pub fn title_pill_background() -> Rgba {
    rgba(0x1f212ecc)
}

#[inline]
pub fn title_pill_border() -> Rgba {
    rgba(0xcba6f738)
}

#[inline]
pub fn title_pill_shadow() -> Vec<BoxShadow> {
    glow_shadow(0xcba6f71e, 4.)
}

#[inline]
pub fn active_tab_background() -> Background {
    linear_gradient(
        90.,
        linear_color_stop(Hsla::from(rgba(0xcba6f72c)), 0.),
        linear_color_stop(Hsla::from(rgba(0x282c34e6)), 1.),
    )
}

#[inline]
pub fn active_tab_border() -> Rgba {
    rgba(0xcba6f788)
}

#[inline]
pub fn active_tab_shadow() -> Vec<BoxShadow> {
    glow_shadow(0xcba6f728, 5.)
}

#[inline]
pub fn active_row_background() -> Background {
    linear_gradient(
        90.,
        linear_color_stop(Hsla::from(rgba(0xcba6f728)), 0.),
        linear_color_stop(Hsla::from(rgba(0x89b4fa10)), 1.),
    )
}

#[inline]
pub fn active_row_border() -> Rgba {
    rgba(0xcba6f766)
}

// No blur shadow on scrolling tree rows so Explorer scrolling stays 100% stutter-free.
#[inline]
pub fn active_row_shadow() -> Vec<BoxShadow> {
    Vec::new()
}

pub fn active_row_accent() -> Rgba {
    rgba(0xd8b4feff)
}

pub fn settings_button_hover_background() -> Rgba {
    rgba(0xcba6f720)
}

pub fn run_button_color() -> Rgba {
    rgba(RUN_MINT_GREEN_HEX)
}

pub fn run_button_hover_color() -> Rgba {
    rgba(RUN_MINT_GREEN_HOVER_HEX)
}

pub fn run_button_hover_background() -> Rgba {
    rgba(0x7ee78730)
}

#[inline]
pub fn run_button_hover_shadow() -> Vec<BoxShadow> {
    glow_shadow(0x7ee78758, 6.)
}

pub fn run_button_width() -> Pixels {
    px(RUN_BUTTON_WIDTH)
}

pub fn run_button_height() -> Pixels {
    px(RUN_BUTTON_HEIGHT)
}
