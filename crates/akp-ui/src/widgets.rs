//! Общие рисовалки окна.

use eframe::egui;
use egui::{
    Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Layout, Margin, Pos2, Rect, Sense,
    Stroke, StrokeKind, TextureOptions, Vec2,
};

use akp_core::{gib, Snapshot};
use akp_core::AudioState;

use super::theme::{palette, tint};
use super::CachedTex;

pub(crate) fn uv() -> Rect {
    Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0))
}

pub(crate) fn plus_icon_button(ui: &mut egui::Ui) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::click());
    ui.painter().rect(rect, CornerRadius::same(16), if response.hovered() { palette().card_3 } else { Color32::TRANSPARENT }, Stroke::NONE, StrokeKind::Inside);
    let center = rect.center();
    let half = 6.0;
    ui.painter().line_segment([Pos2::new(center.x - half, center.y), Pos2::new(center.x + half, center.y)], Stroke::new(2.0, palette().text));
    ui.painter().line_segment([Pos2::new(center.x, center.y - half), Pos2::new(center.x, center.y + half)], Stroke::new(2.0, palette().text));
    response
}

pub(crate) fn grip_handle(ui: &mut egui::Ui) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::drag());
    let color = if response.hovered() || response.dragged() { palette().accent_text } else { palette().muted };
    for row in -1..=1 { for col in -1..=1 { ui.painter().circle_filled(rect.center()+Vec2::new(col as f32*4.0,row as f32*4.0),1.1,color); } }
    response
}

pub(crate) fn scene_glyph(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(18.0, 22.0), Sense::hover());
    let p = ui.painter();
    p.rect_stroke(Rect::from_min_size(rect.min + Vec2::new(3.0, 3.0), Vec2::new(12.0, 14.0)), CornerRadius::same(2), Stroke::new(1.2, palette().accent_text), StrokeKind::Inside);
    p.rect_stroke(Rect::from_min_size(rect.min + Vec2::new(1.0, 5.0), Vec2::new(12.0, 14.0)), CornerRadius::same(2), Stroke::new(1.2, palette().muted), StrokeKind::Inside);
}

#[derive(Clone, Copy)]
pub(crate) enum IconKind { Settings, Undo, Grip, Action, Cpu, Memory, Gpu, Network, Disk, System, Audio, Battery }

pub(crate) fn icon_button(ui: &mut egui::Ui, kind: IconKind) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
    if response.hovered() { ui.painter().rect(rect, CornerRadius::same(17), palette().card_3, Stroke::NONE, StrokeKind::Inside); }
    let p = ui.painter();
    let c = rect.center();
    let color = if response.hovered() { palette().text } else { palette().muted };
    match kind {
        IconKind::Settings => {
            p.circle_stroke(c, 6.0, Stroke::new(1.7, color)); p.circle_filled(c, 2.0, color);
            for i in 0..8 { let a = i as f32 * std::f32::consts::TAU / 8.0; let v = Vec2::new(a.cos(), a.sin()); p.line_segment([c + v * 7.0, c + v * 9.0], Stroke::new(2.0, color)); }
        }
        IconKind::Undo => {
            p.line_segment([c + Vec2::new(8.0, 0.0), c + Vec2::new(-7.0, 0.0)], Stroke::new(2.0, color));
            p.line_segment([c + Vec2::new(-7.0, 0.0), c + Vec2::new(-1.0, -6.0)], Stroke::new(2.0, color));
            p.line_segment([c + Vec2::new(-7.0, 0.0), c + Vec2::new(-1.0, 6.0)], Stroke::new(2.0, color));
            p.line_segment([c + Vec2::new(8.0, 0.0), c + Vec2::new(8.0, 6.0)], Stroke::new(1.5, color));
            p.line_segment([c + Vec2::new(8.0, 6.0), c + Vec2::new(3.0, 8.0)], Stroke::new(1.5, color));
        }
        IconKind::Grip => for row in -1..=1 { for col in -1..=1 { p.circle_filled(c + Vec2::new(col as f32 * 4.0, row as f32 * 4.0), 1.0, color); } },
        IconKind::Cpu => {
            p.rect_stroke(Rect::from_center_size(c, Vec2::splat(12.0)), CornerRadius::same(2), Stroke::new(1.5,color), StrokeKind::Inside);
            for i in -1..=1 { let d=i as f32*4.0; p.line_segment([c+Vec2::new(d,-9.0),c+Vec2::new(d,-6.0)],Stroke::new(1.3,color));p.line_segment([c+Vec2::new(d,6.0),c+Vec2::new(d,9.0)],Stroke::new(1.3,color)); }
            p.rect_filled(Rect::from_center_size(c,Vec2::splat(4.0)),CornerRadius::same(1),color);
        }
        IconKind::Memory => { p.rect_stroke(Rect::from_center_size(c,Vec2::new(17.0,9.0)),CornerRadius::same(2),Stroke::new(1.5,color),StrokeKind::Inside);for i in -2..=2 {p.line_segment([c+Vec2::new(i as f32*3.0,-3.0),c+Vec2::new(i as f32*3.0,3.0)],Stroke::new(1.0,color));} }
        IconKind::Gpu => { p.rect_stroke(Rect::from_center_size(c,Vec2::new(18.0,12.0)),CornerRadius::same(2),Stroke::new(1.5,color),StrokeKind::Inside);p.circle_stroke(c+Vec2::new(-3.0,0.0),3.2,Stroke::new(1.2,color));p.line_segment([c+Vec2::new(6.0,-3.0),c+Vec2::new(6.0,3.0)],Stroke::new(1.2,color)); }
        IconKind::Network => { p.circle_stroke(c,8.0,Stroke::new(1.4,color));p.line_segment([c+Vec2::new(-7.0,0.0),c+Vec2::new(7.0,0.0)],Stroke::new(1.1,color));p.circle_stroke(c,4.0,Stroke::new(1.0,color));p.line_segment([c+Vec2::new(0.0,-7.0),c+Vec2::new(0.0,7.0)],Stroke::new(1.0,color)); }
        IconKind::Disk => { p.rect_stroke(Rect::from_center_size(c,Vec2::new(16.0,14.0)),CornerRadius::same(2),Stroke::new(1.5,color),StrokeKind::Inside);p.circle_filled(c+Vec2::new(0.0,3.0),2.0,color);p.line_segment([c+Vec2::new(-5.0,-3.0),c+Vec2::new(5.0,-3.0)],Stroke::new(1.2,color)); }
        IconKind::System => { p.circle_stroke(c,7.0,Stroke::new(1.4,color));p.line_segment([c,c+Vec2::new(0.0,-4.0)],Stroke::new(1.4,color));p.line_segment([c,c+Vec2::new(4.0,2.0)],Stroke::new(1.4,color)); }
        IconKind::Audio => { p.add(egui::Shape::convex_polygon(vec![c+Vec2::new(-8.0,-3.0),c+Vec2::new(-4.0,-3.0),c+Vec2::new(1.0,-7.0),c+Vec2::new(1.0,7.0),c+Vec2::new(-4.0,3.0),c+Vec2::new(-8.0,3.0)],color,Stroke::NONE));p.circle_stroke(c+Vec2::new(-1.0,0.0),6.0,Stroke::new(1.2,color)); }
        IconKind::Battery => {
            p.rect_stroke(Rect::from_center_size(c, Vec2::new(14.0, 9.0)), CornerRadius::same(2), Stroke::new(1.5, color), StrokeKind::Inside);
            p.rect_filled(Rect::from_center_size(c + Vec2::new(-1.0, 0.0), Vec2::new(8.0, 5.0)), CornerRadius::same(1), color);
            p.rect_filled(Rect::from_center_size(c + Vec2::new(8.0, 0.0), Vec2::new(2.0, 4.0)), CornerRadius::same(1), color);
        }
        IconKind::Action => { p.rect_stroke(Rect::from_center_size(c,Vec2::new(15.0,13.0)),CornerRadius::same(3),Stroke::new(1.4,color),StrokeKind::Inside);p.line_segment([c+Vec2::new(-4.0,-2.0),c+Vec2::new(0.0,2.0)],Stroke::new(1.5,color));p.line_segment([c+Vec2::new(0.0,2.0),c+Vec2::new(5.0,-4.0)],Stroke::new(1.5,color)); }
    }
    response
}

pub(crate) fn component_row(ui: &mut egui::Ui, label: &str, kind: IconKind) -> egui::Response {
    let width = ui.available_width().max(80.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 44.0), Sense::click_and_drag());
    let painter = ui.painter();
    painter.rect(rect, CornerRadius::same(10), if response.hovered() { palette().card_3 } else { palette().card_2 }, Stroke::NONE, StrokeKind::Inside);
    let c = rect.left_center() + Vec2::new(20.0, 0.0);
    let col = if response.hovered() { palette().text } else { palette().accent_text };
    match kind {
        IconKind::Cpu => { painter.rect_stroke(Rect::from_center_size(c,Vec2::splat(12.0)),CornerRadius::same(2),Stroke::new(1.5,col),StrokeKind::Inside);painter.rect_filled(Rect::from_center_size(c,Vec2::splat(4.0)),CornerRadius::same(1),col); }
        IconKind::Memory => { painter.rect_stroke(Rect::from_center_size(c,Vec2::new(16.0,9.0)),CornerRadius::same(2),Stroke::new(1.5,col),StrokeKind::Inside);for i in -2..=2 {painter.line_segment([c+Vec2::new(i as f32*3.0,-3.0),c+Vec2::new(i as f32*3.0,3.0)],Stroke::new(1.0,col));} }
        IconKind::Gpu | IconKind::Disk => { painter.rect_stroke(Rect::from_center_size(c,Vec2::new(17.0,13.0)),CornerRadius::same(2),Stroke::new(1.5,col),StrokeKind::Inside);painter.circle_stroke(c,3.0,Stroke::new(1.1,col)); }
        IconKind::Network => { painter.circle_stroke(c,7.0,Stroke::new(1.4,col));painter.line_segment([c+Vec2::new(-6.0,0.0),c+Vec2::new(6.0,0.0)],Stroke::new(1.0,col));painter.line_segment([c+Vec2::new(0.0,-6.0),c+Vec2::new(0.0,6.0)],Stroke::new(1.0,col)); }
        IconKind::Audio => { painter.rect_filled(Rect::from_center_size(c,Vec2::new(7.0,9.0)),CornerRadius::same(1),col);painter.circle_stroke(c+Vec2::new(5.0,0.0),5.0,Stroke::new(1.2,col)); }
        IconKind::Battery => {
            painter.rect_stroke(Rect::from_center_size(c, Vec2::new(12.0, 8.0)), CornerRadius::same(2), Stroke::new(1.4, col), StrokeKind::Inside);
            painter.rect_filled(Rect::from_center_size(c + Vec2::new(-1.0, 0.0), Vec2::new(6.0, 4.0)), CornerRadius::same(1), col);
        }
        _ => { painter.rect_stroke(Rect::from_center_size(c,Vec2::new(14.0,12.0)),CornerRadius::same(3),Stroke::new(1.4,col),StrokeKind::Inside);painter.circle_filled(c,2.0,col); }
    }
    painter.text(Pos2::new(rect.left()+40.0,rect.center().y),Align2::LEFT_CENTER,label,FontId::proportional(13.0),palette().text);
    response
}

pub(crate) fn dot(ui: &mut egui::Ui, color: Color32, radius: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(radius * 2.0 + 2.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), radius, color);
}

pub(crate) fn pill(ui: &mut egui::Ui, text: &str, color: Color32) {
    egui::Frame::new()
        .fill(palette().card_2)
        .stroke(Stroke::new(1.0, palette().border))
        .corner_radius(CornerRadius::same(20))
        .inner_margin(Margin::symmetric(12, 4))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(11.0).color(color));
        });
}

pub(crate) fn status_chip(ui: &mut egui::Ui, status: &str) {
    let connected = status.starts_with("подключено");
    let color = if connected { palette().green } else { palette().amber };
    let label = if connected {
        "подключено".to_string()
    } else if status.is_empty() {
        "запуск…".to_string()
    } else {
        let short: String = status.chars().take(28).collect();
        if status.chars().count() > 28 {
            format!("{short}…")
        } else {
            short
        }
    };

    egui::Frame::new()
        .fill(palette().card_2)
        .stroke(Stroke::new(1.0, palette().border))
        .corner_radius(CornerRadius::same(20))
        .inner_margin(Margin::symmetric(10, 5))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                dot(ui, color, 4.5);
                ui.label(egui::RichText::new(label).size(10.5).color(palette().muted));
            });
        })
        .response
        .on_hover_text(status);
}

pub(crate) fn live_badge(ui: &mut egui::Ui) {
    let t = ui.input(|i| i.time) as f32;
    let pulse = 0.55 + 0.45 * (t * 2.2).sin().abs();
    let green = palette().green;
    let color = Color32::from_rgba_unmultiplied(
        green.r(),
        green.g(),
        green.b(),
        (pulse * 255.0).clamp(0.0, 255.0) as u8,
    );

    egui::Frame::new()
        .fill(tint(green, 36))
        .stroke(Stroke::new(1.0, tint(green, 90)))
        .corner_radius(CornerRadius::same(20))
        .inner_margin(Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                dot(ui, color, 4.0);
                ui.label(
                    egui::RichText::new("в реальном времени")
                        .size(10.5)
                        .color(green),
                );
            });
        });
}

pub(crate) fn section_label(ui: &mut egui::Ui, text: &str) {
    ui.add_space(8.0);
    ui.label(egui::RichText::new(text).size(13.0).color(palette().muted));
    ui.add_space(8.0);
}

pub(crate) fn screen_title(text: impl Into<String>) -> egui::RichText {
    egui::RichText::new(text.into())
        .font(FontId::new(17.0, egui::FontFamily::Name("semibold".into())))
        .color(palette().text)
}

fn mix_color(from: Color32, to: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    Color32::from_rgb(ch(from.r(), to.r()), ch(from.g(), to.g()), ch(from.b(), to.b()))
}

/// Тумблер 51 на 31, как переключатель в настройках Apple.
pub(crate) fn switch_row(ui: &mut egui::Ui, label: &str, on: bool) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::click());
    let painter = ui.painter();
    painter.text(
        Pos2::new(rect.left(), rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.0),
        palette().text,
    );
    let switch = Vec2::new(51.0, 31.0);
    let switch_rect = Rect::from_center_size(
        Pos2::new(rect.right() - switch.x * 0.5, rect.center().y),
        switch,
    );
    let t = ui.ctx().animate_bool(response.id, on);
    painter.rect(
        switch_rect,
        CornerRadius::same(16),
        mix_color(palette().card_3, palette().accent, t),
        Stroke::NONE,
        StrokeKind::Inside,
    );
    let knob = 27.0;
    let x = switch_rect.left() + 2.0 + t * (switch.x - 4.0 - knob);
    painter.circle_filled(
        Pos2::new(x + knob * 0.5, switch_rect.center().y),
        knob * 0.5,
        Color32::WHITE,
    );
    response.on_hover_cursor(CursorIcon::PointingHand)
}

pub(crate) fn settings_group(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(20.0);
    ui.label(egui::RichText::new(title).size(11.0).color(palette().muted));
    ui.add_space(8.0);
    add(ui);
}

/// Строка формы: подпись слева на 160, элемент на оставшейся ширине.
pub(crate) fn form_row(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(160.0, 32.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.label(egui::RichText::new(label).size(13.0).color(palette().text));
            },
        );
        add(ui);
    });
}

/// Сегмент как в iOS: серая капсула и светлая плашка у выбранного пункта.
pub(crate) fn segmented_control(ui: &mut egui::Ui, labels: &[&str], selected: usize) -> Option<usize> {
    let p = palette();
    let mut clicked = None;
    egui::Frame::new()
        .fill(p.card_2)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(2))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let count = labels.len().max(1) as f32;
                let gaps = 2.0 * (count - 1.0);
                let button_width = ((ui.available_width() - gaps) / count).max(1.0);
                for (index, label) in labels.iter().enumerate() {
                    let on = index == selected;
                    let button = egui::Button::new(
                        egui::RichText::new(*label).size(13.0).color(if on { p.text } else { p.muted }),
                    )
                    .fill(if on { p.raised } else { Color32::TRANSPARENT })
                    .stroke(Stroke::NONE)
                    .corner_radius(CornerRadius::same(8));
                    if ui.add_sized([button_width, 32.0], button).clicked() && !on {
                        clicked = Some(index);
                    }
                }
            });
        });
    clicked
}

pub(crate) fn setting_title(ui: &mut egui::Ui, title: &str, description: &str) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(title).size(13.0).color(palette().text));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let (rect, response) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
            ui.painter().circle_stroke(rect.center(), 8.5, Stroke::new(1.0, palette().faint));
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, "?", FontId::proportional(11.0), palette().muted);
            response.on_hover_text(description);
        });
    });
}

pub(crate) fn slider_row_u32(
    ui: &mut egui::Ui,
    value: &mut u32,
    range: std::ops::RangeInclusive<u32>,
    suffix: &str,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().slider_width = (ui.available_width() - 72.0).max(80.0);
        changed = ui.add(egui::Slider::new(value, range).show_value(false)).changed();
        ui.label(egui::RichText::new(format!("{value}{suffix}")).size(13.0).color(palette().text));
    });
    changed
}

pub(crate) fn slider_row_u64(
    ui: &mut egui::Ui,
    value: &mut u64,
    range: std::ops::RangeInclusive<u64>,
    suffix: &str,
    logarithmic: bool,
) -> bool {
    let gap = ui.spacing().item_spacing.x;
    let width = (ui.available_width() - gap).max(80.0);
    let input_width = (width * 0.2).max(90.0).min(width * 0.5);
    let slider_width = width - input_width;
    let mut changed = false;
    ui.horizontal(|ui| {
        // Слайдер берёт ширину из spacing, а не из add_sized.
        ui.spacing_mut().slider_width = slider_width;
        let mut slider = egui::Slider::new(value, range.clone()).show_value(false).trailing_fill(true);
        if logarithmic { slider = slider.logarithmic(true); }
        let slider_changed = ui.add_sized([slider_width, 32.0], slider).changed();
        let input_changed = ui.add_sized([input_width, 32.0], egui::DragValue::new(value).range(range).suffix(suffix)).changed();
        changed = slider_changed || input_changed;
    });
    changed
}

pub(crate) fn slider_row_u8(
    ui: &mut egui::Ui,
    value: &mut u8,
    range: std::ops::RangeInclusive<u8>,
    suffix: &str,
) -> bool {
    let gap = ui.spacing().item_spacing.x;
    let width = (ui.available_width() - gap).max(80.0);
    let input_width = (width * 0.2).max(90.0).min(width * 0.5);
    let slider_width = width - input_width;
    let mut changed = false;
    ui.horizontal(|ui| {
        // Слайдер берёт ширину из spacing, а не из add_sized.
        ui.spacing_mut().slider_width = slider_width;
        let slider_changed = ui.add_sized([slider_width, 32.0], egui::Slider::new(value, range.clone()).show_value(false).trailing_fill(true)).changed();
        let input_changed = ui.add_sized([input_width, 32.0], egui::DragValue::new(value).range(range).suffix(suffix)).changed();
        changed = slider_changed || input_changed;
    });
    changed
}

pub(crate) fn close_icon_button(ui: &mut egui::Ui) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::click());
    if response.hovered() { ui.painter().circle_filled(rect.center(), 15.0, palette().card_3); }
    let center = rect.center();
    let half = 4.0;
    ui.painter().line_segment([Pos2::new(center.x - half, center.y - half), Pos2::new(center.x + half, center.y + half)], Stroke::new(1.7, palette().text));
    ui.painter().line_segment([Pos2::new(center.x + half, center.y - half), Pos2::new(center.x - half, center.y + half)], Stroke::new(1.7, palette().text));
    response
}

pub(crate) fn paint_tile(painter: &egui::Painter, tex: Option<&CachedTex>, rect: Rect) {
    match tex {
        Some(t) => {
            painter.image(t.texture.id(), rect, uv(), Color32::WHITE);
        }
        None => {
            painter.rect(
                rect,
                CornerRadius::ZERO,
                palette().screen,
                Stroke::NONE,
                StrokeKind::Inside,
            );
        }
    }
}

/// Человеческое имя приложения из ключа: `chrome.exe` → `Chrome`.
pub(crate) fn hotkey_choices() -> Vec<String> {
    let mut keys = Vec::with_capacity(60);
    keys.extend((b'A'..=b'Z').map(|byte| (byte as char).to_string()));
    keys.extend((b'0'..=b'9').map(|byte| (byte as char).to_string()));
    keys.extend((1..=12).map(|number| format!("F{number}")));
    keys.extend(
        ["Space", "Enter", "Tab", "Esc", "Up", "Down", "Left", "Right"]
            .into_iter()
            .map(str::to_string),
    );
    keys
}

pub(crate) fn app_display(app: &str) -> String {
    let stem = app.strip_suffix(".exe").unwrap_or(app);
    let mut chars = stem.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => app.to_string(),
    }
}

pub(crate) fn style_card(
    ui: &mut egui::Ui,
    tex: Option<&CachedTex>,
    label: &str,
    selected: bool,
) -> bool {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, width + 22.0), Sense::click());

    ui.painter().rect(
        rect,
        CornerRadius::same(12),
        if selected { palette().accent_dark } else { palette().card_2 },
        Stroke::new(1.0, if selected { palette().accent } else { palette().border }),
        StrokeKind::Inside,
    );

    let image = Rect::from_min_size(rect.min, Vec2::splat(width)).shrink(4.0);
    paint_tile(ui.painter(), tex, image);

    ui.painter().text(
        Pos2::new(rect.center().x, rect.bottom() - 11.0),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(11.0),
        palette().text,
    );

    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.clicked()
}

pub(crate) fn meter(ui: &mut egui::Ui, fraction: f32, color: Color32, height: f32) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let radius = CornerRadius::same((height * 0.5) as u8);
    ui.painter()
        .rect(rect, radius, palette().card_3, Stroke::NONE, StrokeKind::Inside);
    let filled = (width * fraction.clamp(0.0, 1.0)).round();
    if filled >= 2.0 {
        ui.painter().rect(
            Rect::from_min_size(rect.min, Vec2::new(filled, height)),
            radius,
            color,
            Stroke::NONE,
            StrokeKind::Inside,
        );
    }
}

pub(crate) fn arc(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    start_deg: f32,
    end_deg: f32,
    width: f32,
    color: Color32,
) {
    if end_deg <= start_deg {
        return;
    }
    let steps = 28;
    let points: Vec<Pos2> = (0..=steps)
        .map(|i| {
            let angle = (start_deg + (end_deg - start_deg) * i as f32 / steps as f32)
                .to_radians();
            center + Vec2::new(angle.cos(), angle.sin()) * radius
        })
        .collect();
    painter.add(egui::Shape::line(points, Stroke::new(width, color)));
}

pub(crate) fn stats_row(ui: &mut egui::Ui, snapshot: Option<&Snapshot>) {
    let default = Snapshot::default();
    let s = snapshot.unwrap_or(&default);
    let live = snapshot.is_some();

    ui.columns(4, |cols| {
        let cpu_temp = s
            .cpu_temp
            .map(|t| format!("{t:.0} °C"))
            .unwrap_or_else(|| "— °C".to_string());
        let cpu_frac = live.then_some((s.cpu_load / 100.0).clamp(0.0, 1.0));
        stat_card(
            &mut cols[0],
            "ПРОЦЕССОР",
            &if live { format!("{:.0}%", s.cpu_load) } else { "—".into() },
            "",
            &format!("{cpu_temp} · {:.2} ГГц", s.cpu_freq_mhz as f64 / 1000.0),
            cpu_frac,
            if s.cpu_load >= 85.0 { palette().red } else { palette().accent },
        );

        if let Some(gpu) = &s.gpu {
            let temp = gpu
                .temp_c
                .map(|t| format!("{t:.0} °C"))
                .unwrap_or_else(|| "— °C".to_string());
            let load = gpu.load.unwrap_or(0.0);
            stat_card(
                &mut cols[1],
                "ВИДЕОКАРТА",
                &if live { format!("{load:.0}%") } else { "—".into() },
                "",
                &format!("{temp} · {:.1} ГБ", gib(gpu.mem_used)),
                live.then_some((load / 100.0).clamp(0.0, 1.0)),
                if load >= 85.0 { palette().red } else { palette().green },
            );
        } else {
            stat_card(
                &mut cols[1],
                "ВИДЕОКАРТА",
                "—",
                "",
                "нет данных GPU",
                None,
                palette().faint,
            );
        }

        stat_card(
            &mut cols[2],
            "ПАМЯТЬ",
            &if live { format!("{:.0}%", s.ram_percent) } else { "—".into() },
            "",
            &format!("{:.1} ГБ из {:.0} ГБ", gib(s.ram_used), gib(s.ram_total)),
            live.then_some((s.ram_percent / 100.0).clamp(0.0, 1.0)),
            if s.ram_percent >= 85.0 { palette().amber } else { palette().accent },
        );

        stat_card(
            &mut cols[3],
            "СЕТЬ",
            &if live {
                format!("↓ {:.1}", s.net_down_bps as f64 / 1_000_000.0)
            } else {
                "—".into()
            },
            "Мбит/с",
            &format!(
                "↑ {:.1} Мбит/с · диск {:.0}%",
                s.net_up_bps as f64 / 1_000_000.0,
                s.disk_percent.unwrap_or(0.0)
            ),
            None,
            palette().accent,
        );
    });
}

pub(crate) fn stat_card(
    ui: &mut egui::Ui,
    title: &str,
    value: &str,
    unit: &str,
    sub: &str,
    fraction: Option<f32>,
    color: Color32,
) {
    egui::Frame::new()
        .fill(palette().card)
        .stroke(Stroke::new(1.0, palette().border))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(title)
                    .size(9.5)
                    .strong()
                    .color(palette().faint),
            );
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(value)
                        .size(23.0)
                        .strong()
                        .color(color),
                );
                if !unit.is_empty() {
                    ui.label(egui::RichText::new(unit).size(10.5).color(palette().muted));
                }
            });
            ui.label(egui::RichText::new(sub).size(10.5).color(palette().muted));
            if let Some(f) = fraction {
                ui.add_space(4.0);
                meter(ui, f, color, 4.0);
            }
        });
}

// ---------------------------------------------------------------------------
// Текстуры и хеши
// ---------------------------------------------------------------------------

pub(crate) fn put_texture(
    ctx: &egui::Context,
    slot: &mut Option<CachedTex>,
    name: String,
    img: image::RgbImage,
) {
    let hash = image_hash(&img);
    if slot.as_ref().is_some_and(|cached| cached.hash == hash) {
        return;
    }
    let size = [img.width() as usize, img.height() as usize];
    let color = egui::ColorImage::from_rgb(size, img.as_raw());

    match slot {
        Some(cached) => {
            cached.texture.set(color, TextureOptions::LINEAR);
            cached.hash = hash;
        }
        None => {
            let texture = ctx.load_texture(name, color, TextureOptions::LINEAR);
            *slot = Some(CachedTex { hash, texture });
        }
    }
}

pub(crate) fn image_hash(img: &image::RgbImage) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in img.as_raw() {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

pub(crate) fn snapshot_hash(s: &Snapshot, volumes: [i32; 4], muted: [bool; 4], audio: &AudioState) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;

    fn mix(h: &mut u64, v: u64) {
        *h ^= v;
        *h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }

    mix(&mut h, s.cpu_load.to_bits() as u64);
    mix(&mut h, s.cpu_temp.map(|v| v.to_bits() as u64).unwrap_or(u64::MAX));
    mix(&mut h, s.cpu_freq_mhz);
    mix(&mut h, s.ram_percent.to_bits() as u64);
    mix(&mut h, s.ram_used);
    mix(&mut h, s.ram_total);
    mix(&mut h, s.disk_percent.map(|v| v.to_bits() as u64).unwrap_or(u64::MAX));
    mix(&mut h, s.disk_used);
    mix(&mut h, s.disk_total);
    mix(&mut h, s.net_down_bps);
    mix(&mut h, s.net_up_bps);
    mix(&mut h, s.uptime_secs);
    for b in s.clock.bytes() {
        mix(&mut h, b as u64);
    }
    mix(&mut h, s.batteries.len() as u64);
    for device in &s.batteries {
        for b in device.id.bytes() {
            mix(&mut h, b as u64);
        }
        mix(&mut h, device.percent.unwrap_or(255) as u64);
        mix(&mut h, u64::from(device.charging));
    }
    match &s.gpu {
        Some(gpu) => {
            mix(&mut h, 1);
            mix(&mut h, gpu.temp_c.map(|v| v.to_bits() as u64).unwrap_or(u64::MAX));
            mix(&mut h, gpu.load.map(|v| v.to_bits() as u64).unwrap_or(u64::MAX));
            mix(&mut h, gpu.mem_used);
            mix(&mut h, gpu.mem_total);
            mix(&mut h, gpu.fan_percent.unwrap_or(0) as u64);
            for b in gpu.name.bytes() {
                mix(&mut h, b as u64);
            }
        }
        None => mix(&mut h, 2),
    }
    for v in volumes {
        mix(&mut h, v as u64);
    }
    for m in muted {
        mix(&mut h, m as u64);
    }

    for session in &audio.sessions {
        for byte in session.app.bytes() {
            mix(&mut h, byte as u64);
        }
        mix(&mut h, session.volume as u64);
        mix(&mut h, session.muted as u64);
    }
    mix(&mut h, audio.icons.len() as u64);
    mix(&mut h, audio.ready as u64);

    h
}
