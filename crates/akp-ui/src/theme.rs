//! Палитра и стиль окна.

use std::sync::atomic::{AtomicU8, Ordering};

use eframe::egui;
use egui::epaint::text::{FontData, FontDefinitions};
use egui::{Color32, CornerRadius, Stroke, Vec2};

use akp_core::config::UiTheme;

// Палитра окна: системные цвета iOS, светлая и тёмная.
// Корпус макета панели задаётся отдельно и остаётся «железом».
// ---------------------------------------------------------------------------

static UI_THEME: AtomicU8 = AtomicU8::new(0);
static STYLE_APPLIED: AtomicU8 = AtomicU8::new(255);

#[derive(Clone, Copy)]
pub(crate) struct Palette {
    pub(crate) bg: Color32,
    pub(crate) header: Color32,
    pub(crate) panel: Color32,
    pub(crate) card: Color32,
    pub(crate) card_2: Color32,
    pub(crate) card_3: Color32,
    pub(crate) border: Color32,
    pub(crate) text: Color32,
    pub(crate) muted: Color32,
    pub(crate) faint: Color32,
    pub(crate) accent: Color32,
    pub(crate) accent_dark: Color32,
    pub(crate) accent_text: Color32,
    pub(crate) green: Color32,
    pub(crate) amber: Color32,
    pub(crate) red: Color32,
    /// Текст статуса. В светлой теме темнее заливки, чтобы мелкий текст держал контраст.
    pub(crate) green_text: Color32,
    pub(crate) amber_text: Color32,
    pub(crate) red_text: Color32,
    pub(crate) chassis: Color32,
    pub(crate) chassis_stroke: Color32,
    pub(crate) chassis_rim: Color32,
    pub(crate) screen: Color32,
    pub(crate) field_bg: Color32,
    /// Плашка выбранного сегмента: белая на светлой теме, светлее дорожки на тёмной.
    pub(crate) raised: Color32,
}

const LIGHT: Palette = Palette {
    bg: Color32::from_rgb(242, 242, 247),
    header: Color32::from_rgb(255, 255, 255),
    panel: Color32::from_rgb(242, 242, 247),
    card: Color32::from_rgb(255, 255, 255),
    card_2: Color32::from_rgb(229, 229, 234),
    card_3: Color32::from_rgb(209, 209, 214),
    border: Color32::from_rgb(198, 198, 200),
    text: Color32::from_rgb(0, 0, 0),
    muted: Color32::from_rgb(102, 102, 106),
    faint: Color32::from_rgb(110, 110, 114),
    accent: Color32::from_rgb(0, 122, 255),
    accent_dark: Color32::from_rgb(217, 235, 255),
    accent_text: Color32::from_rgb(0, 99, 207),
    green: Color32::from_rgb(52, 199, 89),
    amber: Color32::from_rgb(255, 149, 0),
    red: Color32::from_rgb(255, 59, 48),
    green_text: Color32::from_rgb(31, 118, 53),
    amber_text: Color32::from_rgb(151, 88, 0),
    red_text: Color32::from_rgb(194, 45, 37),
    chassis: Color32::from_rgb(232, 232, 237),
    chassis_stroke: Color32::from_rgb(199, 199, 204),
    chassis_rim: Color32::from_rgba_premultiplied(0, 0, 0, 18),
    screen: Color32::from_rgb(0, 0, 0),
    field_bg: Color32::from_rgb(255, 255, 255),
    raised: Color32::from_rgb(255, 255, 255),
};

const DARK: Palette = Palette {
    bg: Color32::from_rgb(0, 0, 0),
    header: Color32::from_rgb(28, 28, 30),
    panel: Color32::from_rgb(0, 0, 0),
    card: Color32::from_rgb(28, 28, 30),
    card_2: Color32::from_rgb(44, 44, 46),
    card_3: Color32::from_rgb(58, 58, 60),
    border: Color32::from_rgb(56, 56, 58),
    text: Color32::from_rgb(255, 255, 255),
    muted: Color32::from_rgb(174, 174, 178),
    faint: Color32::from_rgb(142, 142, 147),
    accent: Color32::from_rgb(10, 132, 255),
    accent_dark: Color32::from_rgb(23, 57, 93),
    accent_text: Color32::from_rgb(10, 132, 255),
    green: Color32::from_rgb(48, 209, 88),
    amber: Color32::from_rgb(255, 159, 10),
    red: Color32::from_rgb(255, 69, 58),
    green_text: Color32::from_rgb(48, 209, 88),
    amber_text: Color32::from_rgb(255, 159, 10),
    red_text: Color32::from_rgb(255, 69, 58),
    chassis: Color32::from_rgb(28, 28, 30),
    chassis_stroke: Color32::from_rgb(58, 58, 60),
    chassis_rim: Color32::from_rgba_premultiplied(16, 16, 16, 16),
    screen: Color32::from_rgb(0, 0, 0),
    field_bg: Color32::from_rgb(28, 28, 30),
    raised: Color32::from_rgb(99, 99, 102),
};

pub(crate) fn set_palette_theme(theme: UiTheme) {
    UI_THEME.store(match theme {
        UiTheme::Dark => 0,
        UiTheme::Light => 1,
    }, Ordering::Relaxed);
}

fn current_theme() -> UiTheme {
    match UI_THEME.load(Ordering::Relaxed) {
        1 => UiTheme::Light,
        _ => UiTheme::Dark,
    }
}

pub(crate) fn palette() -> Palette {
    match current_theme() {
        UiTheme::Light => LIGHT,
        UiTheme::Dark => DARK,
    }
}

pub(crate) fn tint(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

pub fn setup(ctx: &egui::Context) {
    setup_fonts(ctx);
    install_theme(ctx, UiTheme::Dark);
}

/// Включает светлую или тёмную палитру и стиль egui. Повторный вызов с той же темой ничего не пишет.
pub fn install_theme(ctx: &egui::Context, theme: UiTheme) {
    set_palette_theme(theme);
    let token = match theme {
        UiTheme::Dark => 0,
        UiTheme::Light => 1,
    };
    if STYLE_APPLIED.swap(token, Ordering::Relaxed) == token {
        return;
    }
    ctx.set_theme(match theme {
        UiTheme::Dark => egui::ThemePreference::Dark,
        UiTheme::Light => egui::ThemePreference::Light,
    });
    ctx.global_style_mut(|style| {
        style.animation_time = 0.18;
        // HIG, regular width: поле 20 pt, шаг 8 pt, внутренний отступ контрола 12 pt.
        style.spacing.item_spacing = Vec2::new(8.0, 8.0);
        style.spacing.button_padding = Vec2::new(12.0, 6.0);
        style.spacing.menu_margin = egui::Margin::symmetric(8, 8);
        style.spacing.interact_size = Vec2::new(32.0, 32.0);
        style.spacing.slider_width = 340.0;
        style.spacing.combo_width = 160.0;
        style.visuals = ios_visuals();
    });
}

/// Calibri с диска Windows. San Francisco в программу не вшивается.
/// Сдвига строки нет: иконки и подписи делят геометрический центр кнопки.
pub fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let fonts_dir = {
        let windir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
        std::path::PathBuf::from(windir).join("Fonts")
    };
    if let Ok(bytes) = std::fs::read(fonts_dir.join("calibri.ttf")) {
        fonts.font_data.insert(
            "calibri".to_string(),
            FontData::from_owned(bytes).into(),
        );
        if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            family.insert(0, "calibri".to_string());
        }
        if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
            family.push("calibri".to_string());
        }
    }
    if let Ok(bytes) = std::fs::read(fonts_dir.join("calibrib.ttf")) {
        fonts.font_data.insert(
            "calibrib".to_string(),
            FontData::from_owned(bytes).into(),
        );
    }
    fonts.families.insert(
        egui::FontFamily::Name("semibold".into()),
        vec!["calibrib".into(), "calibri".into()],
    );
    ctx.set_fonts(fonts);
}

fn ios_visuals() -> egui::Visuals {
    let p = palette();
    let light = current_theme() == UiTheme::Light;
    let mut v = if light { egui::Visuals::light() } else { egui::Visuals::dark() };
    v.dark_mode = !light;
    v.panel_fill = p.bg;
    v.window_fill = p.card;
    v.extreme_bg_color = p.field_bg;
    v.faint_bg_color = p.card_2;
    v.code_bg_color = p.card_2;
    v.text_edit_bg_color = Some(p.field_bg);
    v.hyperlink_color = p.accent_text;
    v.warn_fg_color = p.amber_text;
    v.error_fg_color = p.red_text;
    v.weak_text_color = Some(p.muted);
    v.selection.bg_fill = p.accent_dark;
    v.selection.stroke = Stroke::new(1.0, p.accent);
    v.window_corner_radius = CornerRadius::same(16);
    v.menu_corner_radius = CornerRadius::same(12);
    v.window_stroke = Stroke::new(1.0, p.border);
    v.window_highlight_topmost = false;
    v.window_shadow.color = Color32::from_black_alpha(if light { 28 } else { 88 });
    v.popup_shadow.color = Color32::from_black_alpha(if light { 24 } else { 80 });
    v.slider_trailing_fill = true;
    v.handle_shape = egui::style::HandleShape::Circle;
    v.widgets.noninteractive = widget_visual(p.bg, p.bg, p.border, p.text);
    v.widgets.inactive = widget_visual(p.card_2, p.card_2, Color32::TRANSPARENT, p.text);
    v.widgets.hovered = widget_visual(p.card_3, p.card_3, Color32::TRANSPARENT, p.text);
    v.widgets.active = widget_visual(p.card_3, p.card_3, p.accent, p.text);
    v.widgets.open = widget_visual(p.card, p.card, p.border, p.text);
    v
}

fn widget_visual(bg: Color32, weak: Color32, border: Color32, fg: Color32) -> egui::style::WidgetVisuals {
    egui::style::WidgetVisuals {
        bg_fill: bg,
        weak_bg_fill: weak,
        bg_stroke: Stroke::new(1.0, border),
        corner_radius: CornerRadius::same(10),
        fg_stroke: Stroke::new(1.0, fg),
        expansion: 0.0,
    }
}
