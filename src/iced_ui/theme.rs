use iced::{
    Background, Border, Color, Shadow, Theme, Vector,
    border::Radius,
    widget::{button, checkbox, container, text, text_input},
};

/// User-selectable interface text scale, as a percentage.
///
/// Read through [`fs`] rather than captured per-view: every text size in the UI
/// is a literal in a deeply nested widget tree with no `App` in scope, so the
/// preference has to be reachable without threading state through the builder
/// calls. It is a process-wide UI preference, so a global is the honest scope.
static TEXT_SCALE_PERCENT: std::sync::atomic::AtomicU16 =
    std::sync::atomic::AtomicU16::new(crate::settings::FontSize::Medium.scale_percent());

/// Applies the user's font-size preference to a base text size.
///
/// Every literal size in the views passes through here, so the setting changes
/// the whole interface rather than only the widgets that happened to remember.
///
/// No clamp is applied: the percentage comes from a closed enum, and a floor
/// here would silently shrink the smallest captions (10px) even at the default
/// setting.
#[must_use]
pub fn fs(base: f32) -> f32 {
    let percent = TEXT_SCALE_PERCENT.load(std::sync::atomic::Ordering::Relaxed);
    base * f32::from(percent) / 100.0
}

/// Publishes the user's font-size preference to [`fs`].
pub fn set_text_scale(size: crate::settings::FontSize) {
    TEXT_SCALE_PERCENT.store(size.scale_percent(), std::sync::atomic::Ordering::Relaxed);
}

// --- Spacing Scale (4px grid, like fastframe) ---
pub const SPACE_XS: f32 = 4.0;
pub const SPACE_SM: f32 = 8.0;
pub const SPACE_MD: f32 = 12.0;
pub const SPACE_LG: f32 = 16.0;
pub const SPACE_XL: f32 = 24.0;
pub const SPACE_XXL: f32 = 32.0;

// --- Color Palette (Windows 11 Fluent UI Standards) ---
pub const SURFACE_DARK: Color = Color::from_rgb(0.125, 0.125, 0.125); // #202020 (Fluent Mica Dark)
pub const PANEL_DARK: Color = Color::from_rgb(0.176, 0.176, 0.176); // #2d2d2d (Fluent Solid Layer)
pub const BORDER_DARK: Color = Color::from_rgb(0.22, 0.22, 0.24); // #38383d (Fluent Subtle Border)
pub const ACCENT_BLUE: Color = Color::from_rgb(0.0, 0.47, 0.83); // #0078d4 (Fluent Windows Accent)
pub const ACCENT_BLUE_HOVER: Color = Color::from_rgb(0.06, 0.52, 0.89); // #1084d8
pub const HIT_AMBER: Color = Color::from_rgb(0.96, 0.62, 0.04); // #f59e0b

pub const TEXT_BRIGHT: Color = Color::from_rgb(0.98, 0.98, 0.98); // #fafafa
pub const TEXT_MUTED: Color = Color::from_rgb(0.82, 0.82, 0.82); // #d1d1d1
pub const TEXT_DIM: Color = Color::from_rgb(0.55, 0.55, 0.55); // #8e8e8e

// --- Light Theme Colors ---
pub const SURFACE_LIGHT: Color = Color::from_rgb(0.95, 0.95, 0.96); // #f3f3f5 (Fluent Light Surface)
pub const PANEL_LIGHT: Color = Color::from_rgb(1.0, 1.0, 1.0); // #ffffff (Fluent Light Card)
pub const BORDER_LIGHT: Color = Color::from_rgb(0.88, 0.88, 0.90); // #e0e0e6 (Fluent Light Border)

pub const TEXT_BRIGHT_LIGHT: Color = Color::from_rgb(0.10, 0.10, 0.12); // #1a1a1e
pub const TEXT_MUTED_LIGHT: Color = Color::from_rgb(0.37, 0.37, 0.40); // #5e5e66
pub const TEXT_DIM_LIGHT: Color = Color::from_rgb(0.55, 0.55, 0.60); // #8e8e99

#[must_use]
pub const fn accent_color() -> Color {
    ACCENT_BLUE
}

#[must_use]
pub const fn accent_color_light() -> Color {
    let mut c = ACCENT_BLUE;
    c.a = 0.15;
    c
}

fn is_dark_theme(theme: &Theme) -> bool {
    shadcn_iced::tokens(theme).is_dark()
}

fn surface_color(theme: &Theme) -> Color {
    shadcn_iced::tokens(theme).palette.background
}

fn panel_color(theme: &Theme) -> Color {
    shadcn_iced::tokens(theme).palette.card
}

fn border_color(theme: &Theme) -> Color {
    shadcn_iced::tokens(theme).palette.border
}

fn text_bright_color(theme: &Theme) -> Color {
    shadcn_iced::tokens(theme).palette.foreground
}

fn text_muted_color(theme: &Theme) -> Color {
    shadcn_iced::tokens(theme).palette.muted_foreground
}

fn text_dim_color(theme: &Theme) -> Color {
    let mut c = shadcn_iced::tokens(theme).palette.muted_foreground;
    c.a = 0.72;
    c
}

// --- Container Styles ---

#[must_use]
pub fn main_content_container(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(surface_color(theme))),
        text_color: Some(text_bright_color(theme)),
        ..Default::default()
    }
}

#[must_use]
pub fn sidebar_container(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(panel_color(theme))),
        border: Border::default(),
        ..Default::default()
    }
}

#[must_use]
pub fn side_nav_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::TRANSPARENT)),
        ..Default::default()
    }
}

#[must_use]
pub fn top_bar_container(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(panel_color(theme))),
        border: Border::default(),
        ..Default::default()
    }
}

#[must_use]
pub fn header_container(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(panel_color(theme))),
        border: Border::default(),
        ..Default::default()
    }
}

#[must_use]
pub fn input_container(theme: &Theme) -> container::Style {
    let t = shadcn_iced::tokens(theme);
    container::Style {
        background: Some(Background::Color(t.palette.card)),
        border: Border {
            color: t.palette.border,
            width: 1.0,
            radius: Radius::from(8.0),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, if t.is_dark() { 0.2 } else { 0.04 }),
            offset: Vector::new(0.0, 1.0),
            blur_radius: 2.0,
        },
        ..Default::default()
    }
}

#[must_use]
pub fn result_card_normal(theme: &Theme) -> container::Style {
    let t = shadcn_iced::tokens(theme);
    container::Style {
        background: Some(Background::Color(t.palette.card)),
        border: Border {
            color: t.palette.border,
            width: 1.0,
            radius: Radius::from(8.0),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, if t.is_dark() { 0.25 } else { 0.04 }),
            offset: Vector::new(0.0, 1.0),
            blur_radius: 3.0,
        },
        ..Default::default()
    }
}

#[must_use]
pub fn result_card_hover(theme: &Theme) -> container::Style {
    let t = shadcn_iced::tokens(theme);
    container::Style {
        background: Some(Background::Color(t.palette.accent)),
        border: Border {
            color: t.palette.primary,
            width: 1.0,
            radius: Radius::from(8.0),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, if t.is_dark() { 0.35 } else { 0.08 }),
            offset: Vector::new(0.0, 2.0),
            blur_radius: 6.0,
        },
        ..Default::default()
    }
}

#[must_use]
pub fn result_card_selected(theme: &Theme) -> container::Style {
    let t = shadcn_iced::tokens(theme);
    let mut bg = t.palette.primary;
    bg.a = if t.is_dark() { 0.16 } else { 0.10 };
    container::Style {
        background: Some(Background::Color(bg)),
        border: Border {
            color: t.palette.primary,
            width: 1.5,
            radius: Radius::from(8.0),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, if t.is_dark() { 0.3 } else { 0.06 }),
            offset: Vector::new(0.0, 2.0),
            blur_radius: 6.0,
        },
        ..Default::default()
    }
}

#[must_use]
pub fn table_header_container(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(panel_color(theme))),
        border: Border {
            color: border_color(theme),
            width: 1.0,
            radius: Radius::from(8.0),
        },
        text_color: Some(text_muted_color(theme)),
        ..Default::default()
    }
}

#[must_use]
pub fn hits_container(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(panel_color(theme))),
        border: Border {
            color: border_color(theme),
            width: 1.0,
            radius: Radius::from(8.0),
        },
        ..Default::default()
    }
}

#[must_use]
pub fn hit_highlight_container(theme: &Theme) -> container::Style {
    let is_dark = is_dark_theme(theme);
    container::Style {
        background: Some(Background::Color(if is_dark {
            Color::from_rgba(0.96, 0.62, 0.04, 0.08)
        } else {
            Color::from_rgba(0.96, 0.62, 0.04, 0.10)
        })),
        border: Border {
            color: Color::from_rgba(0.96, 0.62, 0.04, 0.35),
            width: 1.0,
            radius: Radius::from(6.0),
        },
        ..Default::default()
    }
}

/// Stronger amber outline + tint for the currently stepped `F3` match in Preview.
pub fn active_match_container(theme: &Theme) -> container::Style {
    let is_dark = is_dark_theme(theme);
    container::Style {
        background: Some(Background::Color(if is_dark {
            Color::from_rgba(0.96, 0.62, 0.04, 0.16)
        } else {
            Color::from_rgba(0.96, 0.62, 0.04, 0.20)
        })),
        border: Border {
            color: HIT_AMBER,
            width: 2.0,
            radius: Radius::from(6.0),
        },
        ..Default::default()
    }
}

#[must_use]
pub fn code_block_container(theme: &Theme) -> container::Style {
    let is_dark = is_dark_theme(theme);
    container::Style {
        background: Some(Background::Color(if is_dark {
            Color::from_rgb(0.09, 0.09, 0.10)
        } else {
            Color::from_rgb(0.96, 0.96, 0.97)
        })),
        border: Border {
            color: border_color(theme),
            width: 1.0,
            radius: Radius::from(6.0),
        },
        ..Default::default()
    }
}

// --- Button Styles ---

pub fn primary_button() -> impl Fn(&Theme, button::Status) -> button::Style + use<> {
    move |_theme: &Theme, status: button::Status| {
        let base = button::Style {
            background: Some(Background::Color(ACCENT_BLUE)),
            text_color: Color::WHITE,
            border: Border {
                color: ACCENT_BLUE,
                width: 0.0,
                radius: Radius::from(6.0),
            },
            ..Default::default()
        };

        match status {
            button::Status::Hovered => button::Style {
                background: Some(Background::Color(ACCENT_BLUE_HOVER)),
                ..base
            },
            button::Status::Pressed => button::Style {
                background: Some(Background::Color(Color::from_rgb(0.0, 0.40, 0.72))),
                ..base
            },
            _ => base,
        }
    }
}

pub fn search_button() -> impl Fn(&Theme, button::Status) -> button::Style + use<> {
    primary_button()
}

pub fn secondary_button() -> impl Fn(&Theme, button::Status) -> button::Style + use<> {
    move |theme: &Theme, status: button::Status| {
        let is_dark = is_dark_theme(theme);
        let bg_normal = if is_dark {
            Color::from_rgba(1.0, 1.0, 1.0, 0.06)
        } else {
            Color::from_rgba(0.0, 0.0, 0.0, 0.04)
        };
        let bg_hover = if is_dark {
            Color::from_rgba(1.0, 1.0, 1.0, 0.10)
        } else {
            Color::from_rgba(0.0, 0.0, 0.0, 0.08)
        };

        let base = button::Style {
            background: Some(Background::Color(bg_normal)),
            text_color: text_bright_color(theme),
            border: Border {
                color: border_color(theme),
                width: 1.0,
                radius: Radius::from(6.0),
            },
            ..Default::default()
        };

        match status {
            button::Status::Hovered => button::Style {
                background: Some(Background::Color(bg_hover)),
                ..base
            },
            _ => base,
        }
    }
}

pub fn clear_filter_button() -> impl Fn(&Theme, button::Status) -> button::Style + use<> {
    secondary_button()
}

pub fn ghost_button() -> impl Fn(&Theme, button::Status) -> button::Style + use<> {
    move |theme: &Theme, status: button::Status| {
        let hover_bg = if is_dark_theme(theme) {
            Color::from_rgba(1.0, 1.0, 1.0, 0.08)
        } else {
            Color::from_rgba(0.0, 0.0, 0.0, 0.06)
        };

        let base = button::Style {
            background: Some(Background::Color(Color::TRANSPARENT)),
            text_color: text_muted_color(theme),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: Radius::from(6.0),
            },
            ..Default::default()
        };

        match status {
            button::Status::Hovered => button::Style {
                text_color: text_bright_color(theme),
                background: Some(Background::Color(hover_bg)),
                ..base
            },
            _ => base,
        }
    }
}

pub fn nav_button(is_active: bool) -> impl Fn(&Theme, button::Status) -> button::Style + use<> {
    move |theme: &Theme, status: button::Status| {
        if is_active {
            button::Style {
                background: Some(Background::Color(Color::from_rgba(0.0, 0.47, 0.83, 0.16))),
                text_color: if is_dark_theme(theme) {
                    Color::from_rgb(0.40, 0.75, 1.0)
                } else {
                    ACCENT_BLUE
                },
                border: Border {
                    color: ACCENT_BLUE,
                    width: 1.0,
                    radius: Radius::from(6.0),
                },
                ..Default::default()
            }
        } else {
            ghost_button()(theme, status)
        }
    }
}

pub fn top_menu_button() -> impl Fn(&Theme, button::Status) -> button::Style + use<> {
    move |theme: &Theme, status: button::Status| {
        let mut style = ghost_button()(theme, status);
        style.text_color = text_bright_color(theme);
        style
    }
}

pub fn icon_button() -> impl Fn(&Theme, button::Status) -> button::Style + use<> {
    ghost_button()
}

// --- Input Styles ---

pub fn search_input() -> impl Fn(&Theme, text_input::Status) -> text_input::Style + use<> {
    move |theme: &Theme, _status: text_input::Status| text_input::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: Border::default(),
        icon: text_dim_color(theme),
        placeholder: text_dim_color(theme),
        value: text_bright_color(theme),
        selection: accent_color_light(),
    }
}

pub fn small_input() -> impl Fn(&Theme, text_input::Status) -> text_input::Style + use<> {
    search_input()
}

/// Compact bordered text input for inline table column filters.
pub fn bordered_input() -> impl Fn(&Theme, text_input::Status) -> text_input::Style + use<> {
    move |theme: &Theme, status: text_input::Status| {
        let is_focused = matches!(status, text_input::Status::Focused { .. });
        text_input::Style {
            background: Background::Color(panel_color(theme)),
            border: Border {
                color: if is_focused {
                    ACCENT_BLUE
                } else {
                    border_color(theme)
                },
                width: 1.0,
                radius: Radius::from(4.0),
            },
            icon: text_dim_color(theme),
            placeholder: text_dim_color(theme),
            value: text_bright_color(theme),
            selection: accent_color_light(),
        }
    }
}

/// Checkbox style with a visible unchecked border in both light and dark themes.
pub fn filter_checkbox() -> impl Fn(&Theme, checkbox::Status) -> checkbox::Style + use<> {
    move |theme: &Theme, status: checkbox::Status| {
        let (is_checked, is_hovered) = match status {
            checkbox::Status::Hovered { is_checked } => (is_checked, true),
            checkbox::Status::Active { is_checked } | checkbox::Status::Disabled { is_checked } => {
                (is_checked, false)
            }
        };
        let unchecked_border = if is_dark_theme(theme) {
            Color::from_rgb(0.40, 0.40, 0.44)
        } else {
            Color::from_rgb(0.62, 0.62, 0.68)
        };
        checkbox::Style {
            background: Background::Color(if is_checked {
                ACCENT_BLUE
            } else {
                panel_color(theme)
            }),
            icon_color: Color::WHITE,
            border: Border {
                color: if is_checked || is_hovered {
                    ACCENT_BLUE
                } else {
                    unchecked_border
                },
                width: 1.25,
                radius: Radius::from(4.0),
            },
            text_color: Some(text_bright_color(theme)),
        }
    }
}

// --- Text Styles ---

pub fn dim_text_style() -> impl Fn(&Theme) -> text::Style + use<> {
    |theme| text::Style {
        color: Some(text_dim_color(theme)),
    }
}

pub fn muted_text_style() -> impl Fn(&Theme) -> text::Style + use<> {
    |theme| text::Style {
        color: Some(text_muted_color(theme)),
    }
}

pub fn error_text_style() -> impl Fn(&Theme) -> text::Style + use<> {
    |_| text::Style {
        color: Some(Color::from_rgb(0.95, 0.25, 0.25)),
    }
}

pub fn danger_text_style() -> impl Fn(&Theme) -> text::Style + use<> {
    error_text_style()
}

#[must_use]
pub fn error_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba(0.95, 0.25, 0.25, 0.10))),
        border: Border {
            color: Color::from_rgb(0.95, 0.25, 0.25),
            width: 1.0,
            radius: Radius::from(6.0),
        },
        ..Default::default()
    }
}

#[must_use]
pub fn error_banner(theme: &Theme) -> container::Style {
    error_container(theme)
}

#[must_use]
pub fn warning_banner(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba(0.96, 0.62, 0.04, 0.12))),
        border: Border {
            color: Color::from_rgb(0.96, 0.62, 0.04),
            width: 1.0,
            radius: Radius::from(6.0),
        },
        ..Default::default()
    }
}

// --- Badge / Pill Styles ---
#[must_use]
pub fn badge_container(theme: &Theme) -> container::Style {
    let t = shadcn_iced::tokens(theme);
    container::Style {
        background: Some(Background::Color(t.palette.secondary)),
        border: Border {
            color: t.palette.border,
            width: 1.0,
            radius: Radius::from(6.0),
        },
        text_color: Some(t.palette.secondary_foreground),
        ..Default::default()
    }
}

#[must_use]
pub fn accent_badge_container(theme: &Theme) -> container::Style {
    let t = shadcn_iced::tokens(theme);
    let mut bg = t.palette.primary;
    bg.a = if t.is_dark() { 0.16 } else { 0.10 };
    container::Style {
        background: Some(Background::Color(bg)),
        border: Border {
            color: t.palette.primary,
            width: 1.0,
            radius: Radius::from(6.0),
        },
        text_color: Some(t.palette.primary),
        ..Default::default()
    }
}

// Extension Specific Color Badges for Client visual polish
#[must_use]
pub fn file_badge_container(theme: &Theme, ext: Option<&str>) -> container::Style {
    let is_dark = is_dark_theme(theme);
    let (bg, border, text_c) = match ext.unwrap_or("").to_lowercase().as_str() {
        "pdf" => (
            Color::from_rgba(0.88, 0.20, 0.20, 0.15),
            Color::from_rgba(0.88, 0.20, 0.20, 0.4),
            Color::from_rgb(0.95, 0.35, 0.35),
        ),
        "rs" | "py" | "js" | "ts" | "cpp" | "c" | "cs" | "java" | "go" | "html" | "css"
        | "json" | "toml" | "yaml" => (
            Color::from_rgba(0.38, 0.40, 0.95, 0.15),
            Color::from_rgba(0.38, 0.40, 0.95, 0.4),
            if is_dark {
                Color::from_rgb(0.65, 0.68, 1.0)
            } else {
                Color::from_rgb(0.30, 0.32, 0.85)
            },
        ),
        "md" | "txt" | "doc" | "docx" | "rtf" => (
            Color::from_rgba(0.0, 0.47, 0.83, 0.15),
            Color::from_rgba(0.0, 0.47, 0.83, 0.4),
            if is_dark {
                Color::from_rgb(0.40, 0.78, 1.0)
            } else {
                ACCENT_BLUE
            },
        ),
        "png" | "jpg" | "jpeg" | "svg" | "gif" | "webp" => (
            Color::from_rgba(0.05, 0.60, 0.55, 0.15),
            Color::from_rgba(0.05, 0.60, 0.55, 0.4),
            Color::from_rgb(0.20, 0.75, 0.70),
        ),
        "mp4" | "mkv" | "mp3" | "wav" | "flac" => (
            Color::from_rgba(0.58, 0.20, 0.92, 0.15),
            Color::from_rgba(0.58, 0.20, 0.92, 0.4),
            Color::from_rgb(0.75, 0.40, 1.0),
        ),
        _ => return badge_container(theme),
    };

    container::Style {
        background: Some(Background::Color(bg)),
        border: Border {
            color: border,
            width: 1.0,
            radius: Radius::from(6.0),
        },
        text_color: Some(text_c),
        ..Default::default()
    }
}

// --- Helper for Hit Highlights ---
#[must_use]
pub fn hit_tag_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba(0.96, 0.62, 0.04, 0.15))),
        border: Border {
            color: Color::from_rgba(0.96, 0.62, 0.04, 0.4),
            width: 1.0,
            radius: Radius::from(4.0),
        },
        text_color: Some(HIT_AMBER),
        ..Default::default()
    }
}

// Compatibility shims

pub fn result_button(
    is_selected: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style + use<> {
    nav_button(is_selected)
}

pub fn tab_button(is_active: bool) -> impl Fn(&Theme, button::Status) -> button::Style + use<> {
    nav_button(is_active)
}

/// Button style for a mutually-exclusive option group (font size, double-click
/// action), where the selected option must read as pressed.
///
/// `primary_button` and `ghost_button` are distinct `impl Fn` types, so an
/// `if selected { primary_button() } else { ghost_button() }` cannot typecheck.
/// This collapses the choice into one closure behind a single opaque type.
pub fn selectable_button(
    is_selected: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style + use<> {
    let primary = primary_button();
    let ghost = ghost_button();
    move |theme, status| {
        if is_selected {
            primary(theme, status)
        } else {
            ghost(theme, status)
        }
    }
}

#[must_use]
pub fn padded_card_container(theme: &Theme) -> container::Style {
    let t = shadcn_iced::tokens(theme);
    container::Style {
        background: Some(Background::Color(t.palette.card)),
        border: Border {
            color: t.palette.border,
            width: 1.0,
            radius: Radius::from(8.0),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, if t.is_dark() { 0.2 } else { 0.04 }),
            offset: Vector::new(0.0, 1.0),
            blur_radius: 4.0,
        },
        ..Default::default()
    }
}

#[must_use]
pub fn sidebar_panel_container(theme: &Theme) -> container::Style {
    padded_card_container(theme)
}

#[must_use]
pub fn error_container_style() -> container::Style {
    error_container(&Theme::Dark)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Serialises the scale tests, which share one process-wide atomic.
    static TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// The scale currently published, so a guard can put it back.
    fn current_text_scale() -> crate::settings::FontSize {
        let percent = TEXT_SCALE_PERCENT.load(std::sync::atomic::Ordering::Relaxed);
        [
            crate::settings::FontSize::Small,
            crate::settings::FontSize::Medium,
            crate::settings::FontSize::Large,
        ]
        .into_iter()
        .find(|size| size.scale_percent() == percent)
        // Unreachable: only `set_text_scale` writes the atomic, and it only
        // writes values produced by `scale_percent`.
        .unwrap_or(crate::settings::FontSize::Medium)
    }

    /// Restores the process-wide scale so tests cannot leak a preference into
    /// each other, and holds a mutex so concurrent tests do not observe each
    /// other's setting.
    struct ScaleGuard {
        _lock: std::sync::MutexGuard<'static, ()>,
        previous: crate::settings::FontSize,
    }

    impl ScaleGuard {
        fn set(size: crate::settings::FontSize) -> Self {
            let lock = TEST_LOCK
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let previous = current_text_scale();
            set_text_scale(size);
            Self {
                _lock: lock,
                previous,
            }
        }
    }

    impl Drop for ScaleGuard {
        fn drop(&mut self) {
            set_text_scale(self.previous);
        }
    }

    #[test]
    fn medium_scale_is_identity() {
        let _guard = ScaleGuard::set(crate::settings::FontSize::Medium);
        assert!((fs(14.0) - 14.0).abs() < f32::EPSILON);
    }

    #[test]
    fn scale_is_monotonic_across_sizes() {
        let small = {
            let _g = ScaleGuard::set(crate::settings::FontSize::Small);
            fs(20.0)
        };
        let medium = {
            let _g = ScaleGuard::set(crate::settings::FontSize::Medium);
            fs(20.0)
        };
        let large = {
            let _g = ScaleGuard::set(crate::settings::FontSize::Large);
            fs(20.0)
        };
        assert!(
            small < medium,
            "small ({small}) must be under medium ({medium})"
        );
        assert!(
            medium < large,
            "medium ({medium}) must be under large ({large})"
        );
    }

    #[test]
    fn scale_has_a_legibility_floor() {
        let _guard = ScaleGuard::set(crate::settings::FontSize::Small);
        // 10px captions are the smallest literal in the views. Shrinking them
        // further would be the floor's job, but a floor would also shrink them
        // at the default setting -- so the smallest preset is what sets the
        // effective minimum instead.
        assert!((fs(10.0) - 9.0).abs() < 0.001, "got {}", fs(10.0));
    }

    /// Guards the invariant the mechanical `.size(N)` -> `.size(theme::fs(N))`
    /// rewrite depends on: the default setting must be an exact identity
    /// transform, or the whole UI silently reflows.
    #[test]
    fn default_scale_is_an_exact_identity() {
        let _guard = ScaleGuard::set(crate::settings::FontSize::Medium);
        for base in [10.0, 11.0, 12.0, 13.0, 14.0, 16.0, 18.0, 24.0] {
            assert!(
                (fs(base) - base).abs() < 1e-6,
                "base {base} was altered at the default scale, got {}",
                fs(base)
            );
        }
    }
}
