use gpui::{App, Hsla, px, rgb, rgba};
use gpui_kit::component::{Theme, ThemeMode};

/// Kanagawa Dragon base palette shared across Bookworm & VKarma.
pub mod kd {
    pub const BG_DEEP: u32 = 0x0e0c0f;
    pub const BG_MAIN: u32 = 0x181619;
    pub const BG_SIDEBAR: u32 = 0x1e1c20;
    pub const BG_PANEL: u32 = 0x28262b;
    pub const BG_BTN: u32 = 0x39363d;
    pub const BG_BTN_HOVER: u32 = 0x46424c;
    pub const BG_BTN_ACTIVE: u32 = 0x312e35;

    pub const BORDER: u32 = 0x3a3640;
    pub const BORDER_SUBTLE: u32 = 0x2b2830;

    pub const FG: u32 = 0xdcd7ba;
    pub const FG_MUTED: u32 = 0x727169;
    pub const FG_SUBTLE: u32 = 0x9e9b93;

    pub const ACCENT: u32 = 0x957fb8;
    pub const ACCENT_HOVER: u32 = 0xa994cc;
    pub const ACCENT_ACTIVE: u32 = 0x816ca3;

    pub const BLUE: u32 = 0x8ba4b0;
    pub const LINK: u32 = 0xa490c7;
    pub const GREEN: u32 = 0x87a987;
    pub const YELLOW: u32 = 0xc4b28a;
    pub const RED: u32 = 0xc4746e;
    pub const VIOLET: u32 = 0xa38ec7;
    pub const AQUA: u32 = 0x8ea4a2;
    pub const PINK: u32 = 0xa292a3;
}

#[inline]
pub fn hex_color(hex: u32) -> Hsla {
    rgb(hex).into()
}

#[inline]
pub fn hex_alpha(hex_rgba: u32) -> Hsla {
    rgba(hex_rgba).into()
}

#[inline]
pub fn accent_alpha(alpha: u8) -> Hsla {
    rgba((kd::ACCENT << 8) | (alpha as u32)).into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReaderTheme {
    DragonDark,
    Amoled,
    Sepia,
    Paper,
}

#[derive(Debug, Clone, Copy)]
pub struct ReaderPalette {
    pub bg: u32,
    pub surface: u32,
    pub fg: u32,
    pub muted: u32,
    pub accent: u32,
    pub border: u32,
    pub quote_bg: u32,
}

impl ReaderTheme {
    pub fn all() -> &'static [ReaderTheme] {
        &[Self::DragonDark, Self::Amoled, Self::Sepia, Self::Paper]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::DragonDark => "Dragon",
            Self::Amoled => "AMOLED",
            Self::Sepia => "Sepia",
            Self::Paper => "Paper",
        }
    }

    pub fn palette(self) -> ReaderPalette {
        match self {
            Self::DragonDark => ReaderPalette {
                bg: kd::BG_MAIN,
                surface: kd::BG_PANEL,
                fg: kd::FG,
                muted: kd::FG_SUBTLE,
                accent: kd::ACCENT,
                border: kd::BORDER,
                quote_bg: 0x222026,
            },
            Self::Amoled => ReaderPalette {
                bg: 0x000000,
                surface: 0x111014,
                fg: 0xdcd7ba,
                muted: 0x8b8980,
                accent: kd::ACCENT,
                border: 0x26242b,
                quote_bg: 0x121116,
            },
            Self::Sepia => ReaderPalette {
                bg: 0xf4ecd8,
                surface: 0xeae0c8,
                fg: 0x3b2e1e,
                muted: 0x73624b,
                accent: 0x8c5e3c,
                border: 0xd5c7ab,
                quote_bg: 0xebe1cc,
            },
            Self::Paper => ReaderPalette {
                bg: 0xfaf8f5,
                surface: 0xefece6,
                fg: 0x1e1d1b,
                muted: 0x67645e,
                accent: 0x6f559c,
                border: 0xdcd8cf,
                quote_bg: 0xf1eee8,
            },
        }
    }
}

pub fn load_embedded_fonts(cx: &mut App) {
    use std::borrow::Cow;
    let fonts = vec![
        Cow::Borrowed(include_bytes!("../assets/fonts/IBMPlexSans-Regular.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/NotoSans-Regular.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/NotoSans-Bold.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/NotoSans-Italic.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/NotoSerif-Regular.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/NotoSerif-Bold.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/NotoSerif-Italic.ttf").as_slice()),
    ];
    if let Err(err) = cx.text_system().add_fonts(fonts) {
        log::warn!("Bookworm Mobile: failed to load embedded fonts: {err:#}");
    }
}

pub fn apply_mobile_theme(cx: &mut App) {
    Theme::change(ThemeMode::Dark, None, cx);

    Theme::update(cx, |theme| {
        theme.font_family = "Noto Sans".into();
        theme.mono_font_family = "Noto Sans".into();
        theme.radius = px(8.);
        theme.radius_lg = px(12.);
        theme.font_size = px(15.);
        theme.mono_font_size = px(13.5);

        let c = &mut theme.colors;
        c.background = hex_color(kd::BG_MAIN);
        c.foreground = hex_color(kd::FG);
        c.border = hex_color(kd::BORDER);
        c.window_border = hex_color(kd::BORDER);
        c.muted = hex_color(kd::BG_PANEL);
        c.muted_foreground = hex_color(kd::FG_MUTED);
        c.accent = hex_color(kd::BG_PANEL);
        c.accent_foreground = hex_color(kd::FG);
        c.overlay = hex_alpha(0x0e0c0fcc);

        c.popover = hex_color(kd::BG_PANEL);
        c.popover_foreground = hex_color(kd::FG);
        c.group_box = hex_color(kd::BG_SIDEBAR);
        c.group_box_foreground = hex_color(kd::FG);

        c.button = hex_color(kd::BG_BTN);
        c.button_hover = hex_color(kd::BG_BTN_HOVER);
        c.button_active = hex_color(kd::BG_BTN_ACTIVE);
        c.button_foreground = hex_color(kd::FG);

        c.button_secondary = hex_color(kd::BG_PANEL);
        c.button_secondary_hover = hex_color(kd::BG_BTN);
        c.button_secondary_active = hex_color(kd::BG_BTN_ACTIVE);
        c.button_secondary_foreground = hex_color(kd::FG);

        c.primary = hex_color(kd::ACCENT);
        c.primary_hover = hex_color(kd::ACCENT_HOVER);
        c.primary_active = hex_color(kd::ACCENT_ACTIVE);
        c.primary_foreground = hex_color(kd::BG_MAIN);

        c.button_primary = hex_color(kd::ACCENT);
        c.button_primary_hover = hex_color(kd::ACCENT_HOVER);
        c.button_primary_active = hex_color(kd::ACCENT_ACTIVE);
        c.button_primary_foreground = hex_color(kd::BG_MAIN);

        c.secondary = hex_color(kd::BG_BTN);
        c.secondary_hover = hex_color(kd::BG_BTN_HOVER);
        c.secondary_active = hex_color(kd::BG_BTN_ACTIVE);
        c.secondary_foreground = hex_color(kd::FG);

        c.danger = hex_color(kd::RED);
        c.danger_hover = hex_color(0xd4847e);
        c.danger_active = hex_color(0xb0635e);
        c.danger_foreground = hex_color(kd::BG_MAIN);

        c.button_danger = hex_color(kd::RED);
        c.button_danger_hover = hex_color(0xd4847e);
        c.button_danger_active = hex_color(0xb0635e);
        c.button_danger_foreground = hex_color(kd::BG_MAIN);

        c.success = hex_color(kd::GREEN);
        c.success_hover = hex_color(0x97ba97);
        c.success_active = hex_color(0x759675);
        c.success_foreground = hex_color(kd::BG_MAIN);

        c.button_success = hex_color(kd::GREEN);
        c.button_success_hover = hex_color(0x97ba97);
        c.button_success_active = hex_color(0x759675);
        c.button_success_foreground = hex_color(kd::BG_MAIN);

        c.info = hex_color(kd::BLUE);
        c.info_hover = hex_color(0x9fb8c4);
        c.info_active = hex_color(0x7a929e);
        c.info_foreground = hex_color(kd::BG_MAIN);

        c.warning = hex_color(kd::YELLOW);
        c.warning_hover = hex_color(0xd2c19a);
        c.warning_active = hex_color(0xb2a07a);
        c.warning_foreground = hex_color(kd::BG_MAIN);

        c.input = hex_color(kd::BORDER);
        c.ring = hex_color(kd::ACCENT);
        c.caret = hex_color(kd::ACCENT);
        c.selection = accent_alpha(0x45);

        c.link = hex_color(kd::LINK);
        c.link_hover = hex_color(0xb8a6d9);
        c.link_active = hex_color(kd::ACCENT);

        c.list = hex_color(kd::BG_SIDEBAR);
        c.list_even = hex_color(kd::BG_SIDEBAR);
        c.list_head = hex_color(kd::BG_PANEL);
        c.list_hover = hex_color(kd::BG_PANEL);
        c.list_active = accent_alpha(0x2e);
        c.list_active_border = hex_color(kd::ACCENT);

        c.scrollbar = hex_alpha(0x00000000);
        c.scrollbar_thumb = hex_alpha(0x72716966);
        c.scrollbar_thumb_hover = hex_alpha(0x9e9b93aa);

        c.red = hex_color(kd::RED);
        c.green = hex_color(kd::GREEN);
        c.blue = hex_color(kd::BLUE);
        c.yellow = hex_color(kd::YELLOW);
        c.magenta = hex_color(kd::PINK);
        c.cyan = hex_color(kd::AQUA);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reader_themes_have_distinct_backgrounds_and_labels() {
        let mut bgs = std::collections::HashSet::new();
        for theme in ReaderTheme::all() {
            assert!(!theme.label().is_empty());
            assert!(bgs.insert(theme.palette().bg));
        }
        assert_eq!(ReaderTheme::DragonDark.palette().bg, kd::BG_MAIN);
        assert_eq!(ReaderTheme::Amoled.palette().bg, 0x000000);
    }
}
