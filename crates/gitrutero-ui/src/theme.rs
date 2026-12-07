use iced::border::Border;
use iced::widget::{button, container, text_input};
use iced::{Background, Color, Theme};

pub const BG_CANVAS: Color = Color::from_rgb(0.051, 0.067, 0.090); // #0D1117
pub const BG_SURFACE: Color = Color::from_rgb(0.086, 0.106, 0.133); // #161B22
pub const BG_ELEVATED: Color = Color::from_rgb(0.122, 0.145, 0.180); // #1F252E
pub const BORDER_HAIRLINE: Color = Color::from_rgb(0.188, 0.212, 0.239); // #30363D
pub const TEXT_PRIMARY: Color = Color::from_rgb(0.902, 0.929, 0.953); // #E6EDF3
pub const TEXT_MUTED: Color = Color::from_rgb(0.545, 0.580, 0.620); // #8B949E

pub const ACCENT_BLUE: Color = Color::from_rgb(0.184, 0.506, 0.969); // #2F81F7
pub const ACCENT_GREEN: Color = Color::from_rgb(0.180, 0.627, 0.263); // #2EA043
pub const ACCENT_AMBER: Color = Color::from_rgb(0.824, 0.600, 0.133); // #D29922
pub const ACCENT_RED: Color = Color::from_rgb(0.973, 0.318, 0.286); // #F85149
pub const ACCENT_PURPLE: Color = Color::from_rgb(0.639, 0.443, 0.969); // #A371F7

// Dimmed variants for diff backgrounds
pub const ACCENT_RED_DIM: Color = Color::from_rgba(0.973, 0.318, 0.286, 0.15);
pub const ACCENT_GREEN_DIM: Color = Color::from_rgba(0.180, 0.627, 0.263, 0.15);
pub const TRANSPARENT: Color = Color::from_rgba(0.0, 0.0, 0.0, 0.0);

pub fn app_theme() -> Theme {
    Theme::custom(
        "GitRutero Dark".to_string(),
        iced::theme::Palette {
            background: BG_CANVAS,
            text: TEXT_PRIMARY,
            primary: ACCENT_BLUE,
            success: ACCENT_GREEN,
            danger: ACCENT_RED,
        },
    )
}

pub fn surface_card(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_SURFACE)),
        border: Border {
            color: BORDER_HAIRLINE,
            width: 1.0,
            radius: 12.0.into(),
        },
        text_color: Some(TEXT_PRIMARY),
        ..Default::default()
    }
}

pub fn canvas_box(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_CANVAS)),
        border: Border {
            color: BORDER_HAIRLINE,
            width: 1.0,
            radius: 9.0.into(),
        },
        text_color: Some(TEXT_PRIMARY),
        ..Default::default()
    }
}

pub fn pill_badge(color: Color) -> impl Fn(&Theme) -> container::Style {
    move |_theme: &Theme| container::Style {
        background: Some(Background::Color(Color::from_rgba(
            color.r, color.g, color.b, 0.15,
        ))),
        border: Border {
            color: Color::from_rgba(color.r, color.g, color.b, 0.45),
            width: 1.0,
            radius: 999.0.into(),
        },
        text_color: Some(color),
        ..Default::default()
    }
}

pub fn highlight_box(border_color: Color) -> impl Fn(&Theme) -> container::Style {
    move |_theme: &Theme| container::Style {
        background: Some(Background::Color(BG_SURFACE)),
        border: Border {
            color: border_color,
            width: 1.2,
            radius: 12.0.into(),
        },
        text_color: Some(TEXT_PRIMARY),
        ..Default::default()
    }
}

pub fn sidebar_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_SURFACE)),
        border: Border {
            color: BORDER_HAIRLINE,
            width: 1.0,
            radius: 0.0.into(),
        },
        text_color: Some(TEXT_PRIMARY),
        ..Default::default()
    }
}

pub fn interactive_card_btn(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        let (bg, border) = if active {
            (
                Color::from_rgba(ACCENT_BLUE.r, ACCENT_BLUE.g, ACCENT_BLUE.b, 0.14),
                ACCENT_BLUE,
            )
        } else if matches!(status, button::Status::Hovered) {
            (BG_ELEVATED, ACCENT_BLUE)
        } else {
            (BG_CANVAS, BORDER_HAIRLINE)
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: TEXT_PRIMARY,
            border: Border {
                color: border,
                width: 1.0,
                radius: 10.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn primary_btn(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Color::from_rgb(0.25, 0.57, 1.0),
        button::Status::Disabled => BG_ELEVATED,
        _ => ACCENT_BLUE,
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: Color::WHITE,
        border: Border {
            color: bg,
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn secondary_btn(_theme: &Theme, status: button::Status) -> button::Style {
    let (bg, border) = match status {
        button::Status::Hovered => (BG_ELEVATED, Color::from_rgb(0.32, 0.36, 0.42)),
        _ => (BG_CANVAS, BORDER_HAIRLINE),
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: TEXT_PRIMARY,
        border: Border {
            color: border,
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn nav_btn(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        let (bg, border, text_color) = if active {
            (ACCENT_BLUE, ACCENT_BLUE, Color::WHITE)
        } else if matches!(status, button::Status::Hovered) {
            (BG_ELEVATED, BORDER_HAIRLINE, TEXT_PRIMARY)
        } else {
            (Color::TRANSPARENT, Color::TRANSPARENT, TEXT_PRIMARY)
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color,
            border: Border {
                color: border,
                width: 1.0,
                radius: 8.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn pill_btn(color: Color) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        let alpha = if matches!(status, button::Status::Hovered) {
            0.28
        } else {
            0.15
        };
        button::Style {
            background: Some(Background::Color(Color::from_rgba(
                color.r, color.g, color.b, alpha,
            ))),
            text_color: color,
            border: Border {
                color: Color::from_rgba(color.r, color.g, color.b, 0.55),
                width: 1.0,
                radius: 8.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn dark_input(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let border_color = match status {
        text_input::Status::Focused => ACCENT_BLUE,
        _ => BORDER_HAIRLINE,
    };
    text_input::Style {
        background: Background::Color(BG_CANVAS),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: 8.0.into(),
        },
        icon: TEXT_MUTED,
        placeholder: TEXT_MUTED,
        value: TEXT_PRIMARY,
        selection: Color::from_rgba(0.184, 0.506, 0.969, 0.35),
    }
}

// ==== Motion / Easing helpers ====
pub fn ease_out_cubic(t: f32) -> f32 {
    let clamped = t.clamp(0.0, 1.0);
    1.0 - (1.0 - clamped).powi(3)
}

pub fn ease_out_expo(t: f32) -> f32 {
    1.0 - 2.0f32.powf(-10.0 * t)
}

pub fn ease_out_back(t: f32) -> f32 {
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

pub fn spring(t: f32, damping: f32, stiffness: f32) -> f32 {
    let omega = stiffness.sqrt();
    (-damping * omega * t).exp() * (omega * t + 1.0)
}

// Button press micro-animation: returns (scale, bg_alpha_boost) for given press_progress 0..1
pub fn button_press_curve(press_progress: f32) -> (f32, f32) {
    let s = ease_out_back(press_progress.min(1.0));
    (0.96 + 0.04 * s, 0.15 * s)
}

// Overlay enter/exit: returns (opacity, y_offset_px) for progress 0..1
pub fn overlay_transition(progress: f32, entering: bool) -> (f32, f32) {
    let p = if entering { ease_out_expo(progress) } else { 1.0 - ease_out_cubic(progress) };
    (p, (1.0 - p) * 8.0)
}

// Page tab switch: (opacity, x_offset_px)
pub fn page_transition(progress: f32) -> (f32, f32) {
    (ease_out_cubic(progress), (1.0 - progress) * 12.0)
}

// Toast/notification slide from top: (opacity, y_offset_px)
pub fn toast_slide(progress: f32) -> (f32, f32) {
    (ease_out_expo(progress), -12.0 * (1.0 - progress))
}
