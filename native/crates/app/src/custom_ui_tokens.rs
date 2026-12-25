// CUSTOM_UI: Centralized design tokens for the dark-slate & soft-lavender pill UI.

use gpui::{Background, BoxShadow, Hsla, Pixels, Rgba, linear_color_stop, linear_gradient, point, px, rgba};

/// Corner radius for detached pills (title pill, active sidebar row).
pub const PILL_RADIUS: f32 = 6.0;
/// Corner radius for editor tabs and sidebar/panel header icon pills (`custom-vscode.css` `8px`).
pub const TAB_PILL_RADIUS: f32 = 8.0;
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
/// Subtle scale factor applied to the active editor line number (matches `custom-vscode.css` `1.08`).
pub const ACTIVE_LINE_NUMBER_SCALE: f32 = 1.08;
/// Smooth caret glide duration (ms) matching `custom-vscode.css` `0.08s`.
pub const CURSOR_GLIDE_MS: u64 = 80;
/// Settings gear hover rotation/scale transition duration (ms) matching `custom-vscode.css` `0.35s`.
pub const SETTINGS_GEAR_HOVER_MS: u64 = 350;
/// Settings gear clockwise hover rotation in full turns (`65deg`).
pub const SETTINGS_GEAR_HOVER_TURNS: f32 = 65.0 / 360.0;
/// Settings gear hover scale factor.
pub const SETTINGS_GEAR_HOVER_SCALE: f32 = 1.12;
/// Run button hover glow/scale transition duration (ms).
pub const RUN_BUTTON_HOVER_MS: u64 = 180;
/// Run button hover scale factor (matches `custom-vscode.css` `1.1`).
pub const RUN_BUTTON_HOVER_SCALE: f32 = 1.10;
/// Icon size (px) of the hollow Run play glyph.
pub const RUN_BUTTON_ICON_PX: f32 = 18.0;
/// Square hit target width and height (px) for the circular hover halo on the top-right Run button.
pub const RUN_BUTTON_WIDTH: f32 = 28.0;
pub const RUN_BUTTON_HEIGHT: f32 = 28.0;

pub fn pill_radius() -> Pixels {
    px(PILL_RADIUS)
}

pub fn tab_pill_radius() -> Pixels {
    px(TAB_PILL_RADIUS)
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
fn glow_shadow_rgba(color: Rgba, blur: f32) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: Hsla::from(color),
        offset: point(px(0.), px(0.)),
        blur_radius: px(blur),
        spread_radius: px(0.),
        inset: false,
    }]
}

#[inline]
fn glow_shadow(color_hex: u32, blur: f32) -> Vec<BoxShadow> {
    glow_shadow_rgba(rgba(color_hex), blur)
}

// CUSTOM_UI: linear RGBA interpolation for smooth hover color transitions.
#[inline]
pub fn lerp_rgba(from: Rgba, to: Rgba, t: f32) -> Rgba {
    let t = t.clamp(0., 1.);
    Rgba {
        r: from.r + (to.r - from.r) * t,
        g: from.g + (to.g - from.g) * t,
        b: from.b + (to.b - from.b) * t,
        a: from.a + (to.a - from.a) * t,
    }
}

// CUSTOM_UI: symmetric left/right halves for a subtle center-bright lavender strip fading cleanly to transparent at both corners.
#[inline]
pub fn active_tab_top_led_left() -> Background {
    linear_gradient(
        90.,
        linear_color_stop(Hsla::from(rgba(0xcba6f700)), 0.),
        linear_color_stop(Hsla::from(rgba(0xcba6f7cc)), 1.),
    )
}

#[inline]
pub fn active_tab_top_led_right() -> Background {
    linear_gradient(
        90.,
        linear_color_stop(Hsla::from(rgba(0xcba6f7cc)), 0.),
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

// CUSTOM_UI: calm top-to-bottom slate-lavender gradient matching custom-vscode.css (rgba(203,166,247,0.16) -> #282c34).
#[inline]
pub fn active_tab_background() -> Background {
    linear_gradient(
        180.,
        linear_color_stop(Hsla::from(rgba(0xcba6f729)), 0.),
        linear_color_stop(Hsla::from(rgba(0x282c34e6)), 1.),
    )
}

#[inline]
pub fn active_tab_border() -> Rgba {
    rgba(0xcba6f75c)
}

#[inline]
pub fn active_tab_shadow() -> Vec<BoxShadow> {
    glow_shadow(0xcba6f724, 5.)
}

#[inline]
pub fn inactive_tab_hover_background() -> Rgba {
    rgba(0xcba6f714)
}

#[inline]
pub fn inactive_tab_hover_border() -> Rgba {
    rgba(0xcba6f729)
}

// CUSTOM_UI: understated translucent pill for the active sidebar/auxiliary header icon (no top LED bar or neon glow).
#[inline]
pub fn sidebar_icon_active_background() -> Background {
    linear_gradient(
        135.,
        linear_color_stop(Hsla::from(rgba(0xcba6f71c)), 0.),
        linear_color_stop(Hsla::from(rgba(0x89b4fa0d)), 1.),
    )
}

#[inline]
pub fn sidebar_icon_active_border() -> Rgba {
    rgba(0xcba6f72e)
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

// CUSTOM_UI: clean lavender active line number and soft horizontal active-line gradient matching custom-vscode.css.
#[inline]
pub fn active_line_number_color() -> Rgba {
    rgba(0xcba6f7ff)
}

#[inline]
pub fn active_line_gradient() -> Background {
    linear_gradient(
        90.,
        linear_color_stop(Hsla::from(rgba(0xcba6f717)), 0.),
        linear_color_stop(Hsla::from(rgba(0x89b4fa08)), 1.),
    )
}

// CUSTOM_UI: glowing lavender-to-blue gradient caret matching custom-vscode.css.
#[inline]
pub fn cursor_gradient() -> Background {
    linear_gradient(
        180.,
        linear_color_stop(Hsla::from(rgba(0xcba6f7ff)), 0.),
        linear_color_stop(Hsla::from(rgba(0x89b4faff)), 1.),
    )
}

#[inline]
pub fn cursor_glow_shadow() -> Vec<BoxShadow> {
    glow_shadow(0xcba6f7d0, 7.)
}

pub fn settings_button_hover_background() -> Rgba {
    rgba(0xcba6f724)
}

pub fn settings_gear_hover_color() -> Rgba {
    rgba(0xf5c2e7ff)
}

#[inline]
pub fn settings_button_hover_shadow_at(progress: f32) -> Vec<BoxShadow> {
    let t = progress.clamp(0., 1.);
    let base = rgba(0xcba6f758);
    glow_shadow_rgba(Rgba { a: base.a * t, ..base }, 6. * t)
}

pub fn run_button_color() -> Rgba {
    rgba(RUN_MINT_GREEN_HEX)
}

pub fn run_button_hover_color() -> Rgba {
    rgba(RUN_MINT_GREEN_HOVER_HEX)
}

pub fn run_button_hover_background() -> Rgba {
    rgba(0xa6e3a124)
}

// CUSTOM_UI: zero glow at rest; fades in a soft circular mint halo on hover matching custom-vscode.css.
#[inline]
pub fn run_button_shadow_at(progress: f32) -> Vec<BoxShadow> {
    let t = progress.clamp(0., 1.);
    let base = rgba(0xa6e3a142);
    glow_shadow_rgba(Rgba { a: base.a * t, ..base }, 8. * t)
}

pub fn run_button_width() -> Pixels {
    px(RUN_BUTTON_WIDTH)
}

pub fn run_button_height() -> Pixels {
    px(RUN_BUTTON_HEIGHT)
}
