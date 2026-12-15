//! Макет панели в центре окна.

use eframe::egui;
use egui::{
    Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Layout, Margin, Pos2, Rect, Sense,
    Stroke, StrokeKind, Vec2,
};

use akp_core::config::{KeyCfg, MediaAction, Metric, Page, Style, TileColors};
use akp_core::Snapshot;
use akp_render::{KEY_W, ZONE_W};

use super::theme::{palette, tint};
use super::widgets::*;
use super::{
    CellDrag, ComponentPayload, ConfigApp, DeleteTarget, KeyTemplate, LibraryTab, PageDrag, Selection,
};

impl ConfigApp {
    // -- центральная часть -------------------------------------------------

    pub(super) fn central(&mut self, ui: &mut egui::Ui, _snapshot: Option<&Snapshot>, volumes: [i32; 4], muted: [bool; 4]) {
        egui::Frame::new().fill(palette().bg).inner_margin(Margin::same(20)).show(ui, |ui| {
            let device_height = (5.3 * ((ui.available_width() - 32.0) / 7.15).clamp(40.0, 92.0)) + 50.0;
            let vertical_space = (ui.available_height() - device_height - 54.0).max(0.0) * 0.5;
            ui.add_space(vertical_space);
            egui::Frame::new().fill(palette().card).stroke(Stroke::new(1.0, palette().border)).corner_radius(CornerRadius::same(22)).inner_margin(Margin::same(16)).show(ui, |ui| self.device_card(ui, volumes, muted));
            ui.add_space(16.0);
            let row_width = ui.available_width();
            ui.allocate_ui_with_layout(
                Vec2::new(row_width, 32.0),
                Layout::left_to_right(Align::Center).with_main_align(Align::Center),
                |ui| {
                let count = self.pages().len();
                for idx in 0..count {
                    let stored_name = self.pages()[idx].name.clone();
                    let name = if stored_name.starts_with("Страница ") { (idx + 1).to_string() } else { stored_name };
                    // Перетаскивание начинается только после сдвига мыши, поэтому клик переключает страницу.
                    let response = ui.add(egui::Button::new(name).selected(idx == self.selected_page).sense(Sense::click_and_drag()));
                    if response.drag_started() { egui::DragAndDrop::set_payload(ui.ctx(), PageDrag(idx)); }
                    if response.dragged() { ui.ctx().set_cursor_icon(CursorIcon::Grabbing); }
                    if egui::DragAndDrop::payload::<PageDrag>(ui.ctx()).is_some_and(|payload| payload.0 != idx) && response.contains_pointer() {
                        ui.painter().rect_stroke(response.rect, CornerRadius::same(10), Stroke::new(1.5, palette().accent), StrokeKind::Inside);
                    }
                    if response.clicked() { self.selected_page = idx; self.draft.active_scene = self.selected_scene; self.dirty = true; self.tex_dirty = true; self.selected = None; self.inspector_open = false; self.global_settings = false; }
                    if let Some(payload) = response.dnd_release_payload::<PageDrag>() {
                        let from = payload.0;
                        if from < self.pages().len() && from != idx {
                            if let Some(pages) = self.pages_mut() { let page = pages.remove(from); pages.insert(idx, page); }
                            self.selected_page = if self.selected_page == from { idx } else if from < self.selected_page && idx >= self.selected_page { self.selected_page - 1 } else if from > self.selected_page && idx <= self.selected_page { self.selected_page + 1 } else { self.selected_page };
                            self.draft.active_scene = self.selected_scene; self.dirty = true; self.tex_dirty = true;
                        }
                    }
                    response.context_menu(|ui| {
                        ui.spacing_mut().button_padding = egui::vec2(12.0, 6.0);
                        ui.spacing_mut().item_spacing.y = 2.0;
                        if ui.button("Дублировать страницу").clicked() && self.pages().len() < 8 {
                            let mut page = self.pages()[idx].clone(); page.name = format!("{} копия", page.name);
                            self.pages_mut().unwrap().insert(idx + 1, page); self.selected_page = idx + 1; self.dirty = true; self.tex_dirty = true; ui.close();
                        }
                        if ui.button("Переименовать страницу").clicked() { self.renaming_page = Some(idx); ui.close(); }
                        if idx > 0 && ui.button("Удалить страницу").clicked() { self.confirm_delete = Some(DeleteTarget::Page(idx)); ui.close(); }
                    });
                }
                if count < 8 && plus_icon_button(ui).on_hover_text("Добавить страницу").clicked() {
                    let idx = count + 1; self.pages_mut().unwrap().push(Page { name: format!("Страница {idx}"), ..Page::default() });
                    self.selected_page = count; self.dirty = true; self.tex_dirty = true;
                }
            });
            ui.add_space(4.0);
            if let Some(idx) = self.renaming_page {
                if let Some(page) = self.pages_mut().and_then(|pages| pages.get_mut(idx)) {
                    let mut name = page.name.clone();
                    let response = ui.add(egui::TextEdit::singleline(&mut name).desired_width(f32::INFINITY));
                    if response.changed() { page.name = name; self.dirty = true; }
                    if response.lost_focus() { self.renaming_page = None; }
                }
            }
        });
    }

    // -- макет устройства --------------------------------------------------

    fn device_card(
        &mut self,
        ui: &mut egui::Ui,
        volumes: [i32; 4],
        muted: [bool; 4],
    ) {
        let keys = self.page().map(|p| p.keys.clone()).unwrap_or_default();
        let zones = self.page().map(|p| p.zones.clone()).unwrap_or_default();
        let encoders = self.page().map(|p| p.encoders.clone()).unwrap_or_default();

        let avail_w = ui.available_width().max(320.0);
        let unit = (avail_w / 7.15).clamp(40.0, 92.0);
        let body_w = 6.9 * unit;
        let body_h = 5.3 * unit;

        let (outer, _) = ui.allocate_exact_size(
            Vec2::new(avail_w, body_h + 26.0),
            Sense::hover(),
        );
        let body = Rect::from_center_size(
            Pos2::new(outer.center().x, outer.top() + 8.0 + body_h / 2.0),
            Vec2::new(body_w, body_h),
        );

        let painter = ui.painter().clone();
        let clip = painter.with_clip_rect(outer);

        // Мягкое свечение под корпусом.
        let glow = body.center();
        clip.circle_filled(glow, body_w * 0.46, tint(palette().accent, 7));
        clip.circle_filled(glow, body_w * 0.34, tint(palette().accent, 6));

        // Тень.
        for i in (1..=7).rev() {
            let grow = i as f32 * 1.8;
            clip.rect(
                body.expand(grow).translate(Vec2::new(0.0, 5.0)),
                CornerRadius::same((24 + grow as i32).min(255) as u8),
                Color32::from_black_alpha(9),
                Stroke::NONE,
                StrokeKind::Outside,
            );
        }

        // Корпус.
        clip.rect(
            body,
            CornerRadius::same((0.22 * unit) as u8),
            palette().chassis,
            Stroke::new(1.0, palette().chassis_stroke),
            StrokeKind::Inside,
        );
        clip.rect(
            body.shrink(1.5),
            CornerRadius::same((0.21 * unit) as u8),
            Color32::TRANSPARENT,
            Stroke::new(1.0, palette().chassis_rim),
            StrokeKind::Inside,
        );

        // Логотип.
        clip.text(
            Pos2::new(body.center().x, body.top() + 0.33 * unit),
            Align2::CENTER_CENTER,
            "A K P   D E C K",
            FontId::proportional((0.135 * unit).max(9.0)),
            Color32::from_rgb(96, 106, 126),
        );

        // ---- клавиши ----
        let gap = 0.09 * unit;
        let grid_w = 5.0 * unit + 4.0 * gap;
        let grid_left = body.center().x - grid_w / 2.0;
        let grid_top = body.top() + 0.62 * unit;
        let radius = (0.14 * unit) as u8;

        for slot in 1..=10u8 {
            let col = ((slot - 1) % 5) as f32;
            let row = ((slot - 1) / 5) as f32;
            let rect = Rect::from_min_size(
                Pos2::new(
                    grid_left + col * (unit + gap),
                    grid_top + row * (unit + gap),
                ),
                Vec2::splat(unit),
            );
            let hovered = ui
                .rect_contains_pointer(rect)
                .then(|| ui.ctx().pointer_hover_pos())
                .flatten()
                .is_some_and(|p| rect.contains(p));

            clip.rect(
                rect,
                CornerRadius::same(radius),
                Color32::from_rgb(11, 13, 18),
                Stroke::new(1.0, Color32::from_white_alpha(10)),
                StrokeKind::Inside,
            );

            let image = rect.shrink(0.035 * unit);
            paint_tile(&clip, self.tiles.key[slot as usize - 1].as_ref(), image);

            let selected = self.selected == Some(Selection::Key(slot));
            if hovered || selected {
                let color = if selected {
                    palette().accent
                } else {
                    tint(palette().accent, 170)
                };
                if selected {
                    clip.rect(
                        rect.expand(3.0),
                        CornerRadius::same(radius.saturating_add(3)),
                        Color32::TRANSPARENT,
                        Stroke::new(4.0, tint(palette().accent, 28)),
                        StrokeKind::Outside,
                    );
                }
                clip.rect(
                    rect.expand(0.5),
                    CornerRadius::same(radius.saturating_add(1)),
                    Color32::TRANSPARENT,
                    Stroke::new(if selected { 2.5 } else { 1.8 }, color),
                    StrokeKind::Outside,
                );
                if hovered {
                    let c = Pos2::new(image.right() - 0.09 * unit, image.top() + 0.09 * unit);
                    let r = (0.022 * unit).clamp(1.2, 2.6);
                    for k in 0..3 {
                        clip.circle_filled(
                            Pos2::new(c.x - k as f32 * r * 2.6, c.y),
                            r,
                            palette().accent,
                        );
                    }
                }
            }
            if egui::DragAndDrop::payload::<ComponentPayload>(ui.ctx()).is_some_and(|payload| matches!(payload.as_ref(), ComponentPayload::Key(_))) {
                clip.rect(rect.shrink(1.0), CornerRadius::same(radius), tint(palette().accent, 34), Stroke::new(2.0, palette().accent), StrokeKind::Inside);
            }
            if egui::DragAndDrop::payload::<CellDrag>(ui.ctx()).is_some_and(|payload| matches!(*payload, CellDrag::Key(from) if from != slot)) {
                let target = rect.shrink(1.0);
                clip.rect(target, CornerRadius::same(radius), if hovered { tint(palette().accent, 78) } else { tint(palette().accent, 26) }, Stroke::new(if hovered { 3.0 } else { 1.8 }, palette().accent), StrokeKind::Inside);
            }

            let resp = ui
                .interact(rect, ui.scope_id().with(("deck-key", slot)), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if hovered {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }

            let cfg = keys.iter().find(|k| k.index() == slot);
            let hint = match cfg {
                Some(KeyCfg::Metric { metric, .. }) => {
                    format!("Клавиша {slot} · {} — нажмите, чтобы настроить", metric.label())
                }
                Some(KeyCfg::NextPage { .. }) => {
                    format!("Клавиша {slot} · следующая страница — нажмите, чтобы настроить")
                }
                Some(KeyCfg::PrevPage { .. }) => {
                    format!("Клавиша {slot} · предыдущая страница — нажмите, чтобы настроить")
                }
                Some(KeyCfg::NextScene { .. }) => {
                    format!("Клавиша {slot} · следующая сцена — нажмите, чтобы настроить")
                }
                Some(KeyCfg::PrevScene { .. }) => {
                    format!("Клавиша {slot} · предыдущая сцена — нажмите, чтобы настроить")
                }
                Some(KeyCfg::Launch { path, .. }) => {
                    format!("Клавиша {slot} · запуск {path} — нажмите, чтобы настроить")
                }
                Some(KeyCfg::Hotkey { key, .. }) => {
                    format!("Клавиша {slot} · сочетание {key} — нажмите, чтобы настроить")
                }
                Some(KeyCfg::Media { action, .. }) => {
                    format!("Клавиша {slot} · {} — нажмите, чтобы настроить", action.label())
                }
                None => format!("Клавиша {slot} · пусто — нажмите, чтобы назначить"),
            };
            let resp = resp.on_hover_text(hint);

            if cfg.is_some() {
                let handle_rect = Rect::from_min_size(Pos2::new(rect.right() - 30.0, rect.top() + 2.0), Vec2::splat(28.0));
                ui.put(handle_rect, |ui: &mut egui::Ui| {
                    ui.dnd_drag_source(ui.scope_id().with(("key-cell-drag", slot)), CellDrag::Key(slot), |ui| {
                        grip_handle(ui)
                    }).response.on_hover_text("Перетащить ячейку")
                });
            }

            if resp.clicked() {
                if cfg.is_none() { self.library_tab = LibraryTab::Button; self.selected = Some(Selection::Library); self.inspector_open = true; }
                else { self.open_cell(Selection::Key(slot)); }
            }
            if egui::DragAndDrop::payload::<ComponentPayload>(ui.ctx()).is_some() {
            if let Some(payload) = resp.dnd_release_payload::<ComponentPayload>() {
                if let ComponentPayload::Key(template) = payload.as_ref().clone() {
                    let cfg = match template {
                        KeyTemplate::Metric(metric) => KeyCfg::Metric {
                            index: slot,
                            metric,
                            style: Style::Value,
                            interval_ms: None,
                            battery_device: None,
                            dynamic: false,
                            battery_icon: None,
                            on_press: akp_core::config::TileAction::NoAction,
                            colors: TileColors::default(),
                        },
                        KeyTemplate::NextPage => KeyCfg::NextPage { index: slot, colors: TileColors::default() },
                        KeyTemplate::Launch => KeyCfg::Launch { index: slot, path: String::new(), colors: TileColors::default() },
                        KeyTemplate::Hotkey => KeyCfg::Hotkey { index: slot, key: "A".into(), ctrl: false, rctrl: false, alt: false, ralt: false, shift: false, rshift: false, win: false, rwin: false, colors: TileColors::default() },
                        KeyTemplate::Media => KeyCfg::Media { index: slot, action: MediaAction::PlayPause, colors: TileColors::default() },
                    };
                    if let Some(page) = self.page_mut() { page.keys.retain(|k| k.index() != slot); page.keys.push(cfg); page.keys.sort_by_key(|k| k.index()); }
                    self.dirty = true; self.tex_dirty = true; self.selected = Some(Selection::Key(slot));
                }
            }
            }
            if egui::DragAndDrop::payload::<CellDrag>(ui.ctx()).is_some() {
            if let Some(payload) = resp.dnd_release_payload::<CellDrag>() {
                self.cell_drop_handled = true;
                if let CellDrag::Key(from) = *payload {
                    if from != slot {
                        if let Some(page) = self.page_mut() {
                            let a = page.keys.iter().position(|k| k.index() == from);
                            let b = page.keys.iter().position(|k| k.index() == slot);
                            match (a, b) {
                                (Some(a), Some(b)) => { page.keys.swap(a, b); page.keys[a].set_index(from); page.keys[b].set_index(slot); }
                                (Some(a), None) => page.keys[a].set_index(slot),
                                _ => {}
                            }
                        }
                        self.dirty = true; self.tex_dirty = true;
                    }
                }
            }
            }
        }

        // ---- полоса тач-стрипа ----
        let zone_w = unit * ZONE_W as f32 / KEY_W as f32;
        let strip_w = zone_w * 4.0;
        let strip_left = body.center().x - strip_w / 2.0;
        let strip_top = grid_top + 2.0 * unit + gap + 0.27 * unit;
        let strip_rect = Rect::from_min_size(
            Pos2::new(strip_left, strip_top),
            Vec2::new(strip_w, unit),
        );

        clip.rect(
            strip_rect.expand(0.055 * unit),
            CornerRadius::same((0.1 * unit) as u8),
            Color32::from_rgb(8, 9, 13),
            Stroke::new(1.0, Color32::from_white_alpha(12)),
            StrokeKind::Inside,
        );

        // Поля слева/справа от панели сенсоров — настройка свайпов.
        // При наведении подсвечивается вся панель целиком.
        let margin = (0.22 * unit).max(18.0);
        let left_margin = Rect::from_min_max(
            Pos2::new(strip_rect.left() - margin, strip_rect.top()),
            Pos2::new(strip_rect.left(), strip_rect.bottom()),
        );
        let right_margin = Rect::from_min_max(
            Pos2::new(strip_rect.right(), strip_rect.top()),
            Pos2::new(strip_rect.right() + margin, strip_rect.bottom()),
        );
        let strip_selected = self.selected == Some(Selection::StripSwipe);
        let strip_hovered = ui.ctx().pointer_hover_pos().is_some_and(|p| {
            left_margin.contains(p) || right_margin.contains(p)
        });
        if strip_selected || strip_hovered {
            clip.rect(
                strip_rect.expand(0.04 * unit),
                CornerRadius::same((0.1 * unit) as u8),
                if strip_selected {
                    tint(palette().accent, 28)
                } else {
                    tint(palette().accent, 14)
                },
                Stroke::new(
                    if strip_selected { 2.5 } else { 1.6 },
                    if strip_selected { palette().accent } else { tint(palette().accent, 160) },
                ),
                StrokeKind::Outside,
            );
        }
        for (side, rect) in [("left", left_margin), ("right", right_margin)] {
            let resp = ui
                .interact(rect, ui.scope_id().with(("strip-swipe", side)), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text("Свайпы панели · нажмите, чтобы настроить");
            if resp.clicked() {
                self.open_cell(Selection::StripSwipe);
            }
        }

        for slot in 1..=4u8 {
            let rect = Rect::from_min_size(
                Pos2::new(strip_left + (slot - 1) as f32 * zone_w, strip_top),
                Vec2::new(zone_w, unit),
            );
            paint_tile(&clip, self.tiles.zone[slot as usize - 1].as_ref(), rect);

            let selected = self.selected == Some(Selection::Zone(slot));
            let hovered = ui.ctx().pointer_hover_pos().is_some_and(|p| rect.contains(p));

            if selected || hovered {
                if selected {
                    clip.rect(
                        rect.shrink(1.0),
                        CornerRadius::same(1),
                        Color32::TRANSPARENT,
                        Stroke::new(2.5, palette().accent),
                        StrokeKind::Inside,
                    );
                } else {
                    clip.rect(
                        rect,
                        CornerRadius::same(1),
                        Color32::from_white_alpha(8),
                        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 60)),
                        StrokeKind::Inside,
                    );
                }
            }
            if egui::DragAndDrop::payload::<ComponentPayload>(ui.ctx()).is_some_and(|payload| matches!(payload.as_ref(), ComponentPayload::SensorAppVolume | ComponentPayload::SensorMetric(_))) {
                clip.rect(rect.shrink(1.0), CornerRadius::same(2), tint(palette().green, 35), Stroke::new(2.0, palette().green), StrokeKind::Inside);
            }
            if egui::DragAndDrop::payload::<CellDrag>(ui.ctx()).is_some_and(|payload| matches!(*payload, CellDrag::Zone(from) if from != slot)) {
                clip.rect(rect.shrink(1.0), CornerRadius::same(2), if hovered { tint(palette().green, 82) } else { tint(palette().green, 28) }, Stroke::new(if hovered { 3.0 } else { 1.8 }, palette().green), StrokeKind::Inside);
            }

            let zone_cfg = zones.iter().find(|z| z.index == slot);
            let volume = volumes.get(slot as usize - 1).copied().unwrap_or(50);
            let is_muted = muted.get(slot as usize - 1).copied().unwrap_or(false);
            let title = zone_cfg.map(|z| z.title.as_str()).unwrap_or("VOL");

            let hint = if is_muted {
                format!("Зона {slot} · {title} · заглушено — нажмите, чтобы настроить")
            } else {
                format!("Зона {slot} · {title} · {volume}% — нажмите, чтобы настроить")
            };

            let resp = ui
                .interact(rect, ui.scope_id().with(("deck-zone", slot)), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(hint);
            if zone_cfg.is_some() {
                let handle_rect = Rect::from_min_size(Pos2::new(rect.right() - 30.0, rect.top() + 2.0), Vec2::splat(28.0));
                ui.put(handle_rect, |ui: &mut egui::Ui| {
                    ui.dnd_drag_source(ui.scope_id().with(("zone-cell-drag", slot)), CellDrag::Zone(slot), |ui| {
                        grip_handle(ui)
                    }).response.on_hover_text("Перетащить сенсор")
                });
            }
            if resp.clicked() {
                if zone_cfg.is_none() { self.library_tab = LibraryTab::Sensor; self.selected = Some(Selection::Library); self.inspector_open = true; }
                else { self.open_cell(Selection::Zone(slot)); }
            }
            if egui::DragAndDrop::payload::<ComponentPayload>(ui.ctx()).is_some() {
            if let Some(payload) = resp.dnd_release_payload::<ComponentPayload>() {
                match *payload {
                    ComponentPayload::SensorAppVolume => {
                        self.ensure_zone(slot);
                        if let Some(page) = self.page_mut() {
                            if let Some(zone) = page.zones.iter_mut().find(|z| z.index == slot) {
                                // Замена содержимого слота: старая метрика/заряд снимаются.
                                if zone.metric.take().is_some() {
                                    zone.title = format!("VOL {slot}");
                                    zone.battery_device = None;
                                    zone.style = Style::Value;
                                }
                                zone.dynamic = false;
                            }
                            page.auto_bind_free_encoder(slot);
                        }
                        self.selected = Some(Selection::Zone(slot)); self.dirty = true; self.tex_dirty = true;
                    }
                    ComponentPayload::SensorMetric(metric) => {
                        self.ensure_zone(slot);
                        if let Some(zone) = self.page_mut().and_then(|p| p.zones.iter_mut().find(|z| z.index == slot)) {
                            // Замена: приложение на этом сенсоре снимается.
                            zone.metric = Some(metric);
                            zone.app = None;
                            zone.app_path = None;
                            zone.dynamic = false;
                            if metric != Metric::DeviceBattery {
                                zone.battery_device = None;
                            }
                        }
                        self.selected = Some(Selection::Zone(slot)); self.dirty = true; self.tex_dirty = true;
                    }
                    ComponentPayload::Key(_) => {}
                }
            }
            }
            if egui::DragAndDrop::payload::<CellDrag>(ui.ctx()).is_some() {
            if let Some(payload) = resp.dnd_release_payload::<CellDrag>() {
                self.cell_drop_handled = true;
                if let CellDrag::Zone(from) = *payload {
                    if from != slot {
                        let mut destination_occupied = false;
                        if let Some(page) = self.page_mut() {
                            let a = page.zones.iter().position(|z| z.index == from);
                            let b = page.zones.iter().position(|z| z.index == slot);
                            destination_occupied = b.is_some();
                            match (a, b) {
                                (Some(a), Some(b)) => { page.zones.swap(a, b); page.zones[a].index = from; page.zones[b].index = slot; }
                                (Some(a), None) => page.zones[a].index = slot,
                                _ => {}
                            }
                            page.move_encoder_links(from, slot, destination_occupied);
                        }
                        // Громкости в shared привязаны к слотам сенсоров — двигаем вместе с контентом.
                        if let Ok(mut shared) = self.shared.lock() {
                            let from_i = (from as usize).saturating_sub(1).min(3);
                            let to_i = (slot as usize).saturating_sub(1).min(3);
                            if from_i != to_i {
                                if destination_occupied {
                                    shared.volumes.swap(from_i, to_i);
                                    shared.muted.swap(from_i, to_i);
                                } else {
                                    shared.volumes[to_i] = shared.volumes[from_i];
                                    shared.muted[to_i] = shared.muted[from_i];
                                    shared.volumes[from_i] = 50;
                                    shared.muted[from_i] = false;
                                }
                            }
                        }
                        self.dirty = true; self.tex_dirty = true;
                    }
                }
            }
            }
        }

        // ---- крутилки ----
        let plate_top = strip_rect.bottom() + 0.17 * unit;
        let plate = Rect::from_min_max(
            Pos2::new(strip_left, plate_top),
            Pos2::new(strip_left + strip_w, body.bottom() - 0.15 * unit),
        );
        clip.rect(
            plate,
            CornerRadius::same((0.07 * unit) as u8),
            Color32::from_rgb(29, 33, 43),
            Stroke::new(1.0, Color32::from_white_alpha(6)),
            StrokeKind::Inside,
        );
        // Лёгкая «металлическая» штриховка.
        let mut y = plate.top() + 4.0;
        while y < plate.bottom() {
            clip.line_segment(
                [Pos2::new(plate.left() + 1.0, y), Pos2::new(plate.right() - 1.0, y)],
                Stroke::new(0.5, Color32::from_white_alpha(4)),
            );
            y += 5.0;
        }

        let knob_cy = plate.center().y;
        let knob_r = 0.3 * unit;

        for slot in 1..=4u8 {
            // Крутилка рисуется под сенсором, к которому привязана. Без привязки
            // остаётся на своём «домашнем» месте. Не показываем призрак ушедшей крутилки.
            let encoder_id = encoders.iter().find(|e| e.sensor_index == Some(slot)).map(|e| e.index)
                .or_else(|| encoders.iter().find(|e| e.index == slot && e.sensor_index.is_none()).map(|e| e.index));
            let Some(encoder_id) = encoder_id else { continue };
            let center = Pos2::new(strip_left + (slot as f32 - 0.5) * zone_w, knob_cy);
            let volume = volumes.get(slot as usize - 1).copied().unwrap_or(50).clamp(0, 100);
            let is_muted = muted.get(slot as usize - 1).copied().unwrap_or(false);
            let selected = self.selected == Some(Selection::Encoder(encoder_id));
            let hovered = ui
                .ctx()
                .pointer_hover_pos()
                .is_some_and(|p| (p - center).length() <= knob_r * 1.15);

            // Дуга уровня по ободу.
            arc(
                &clip,
                center,
                knob_r * 1.02,
                135.0,
                405.0,
                3.0,
                Color32::from_white_alpha(18),
            );
            if volume > 0 {
                let color = if is_muted { palette().amber } else { palette().accent };
                arc(
                    &clip,
                    center,
                    knob_r * 1.02,
                    135.0,
                    135.0 + 270.0 * volume as f32 / 100.0,
                    3.0,
                    color,
                );
            }

            // Корпус крутилки.
            clip.circle_filled(center, knob_r, Color32::from_rgb(18, 21, 28));
            clip.circle_filled(center, knob_r * 0.94, Color32::from_rgb(45, 52, 66));
            clip.circle_filled(
                center + Vec2::new(0.0, -knob_r * 0.05),
                knob_r * 0.82,
                Color32::from_rgb(52, 60, 75),
            );
            clip.circle_stroke(center, knob_r * 0.82, Stroke::new(1.0, Color32::from_white_alpha(14)));
            clip.circle_filled(
                center + Vec2::new(-knob_r * 0.18, -knob_r * 0.22),
                knob_r * 0.42,
                Color32::from_rgba_unmultiplied(255, 255, 255, 12),
            );

            // Риска положения.
            let angle = (135.0 + 270.0 * volume as f32 / 100.0).to_radians();
            let inner = center + Vec2::new(angle.cos(), angle.sin()) * knob_r * 0.35;
            let outer_pt = center + Vec2::new(angle.cos(), angle.sin()) * knob_r * 0.74;
            clip.line_segment(
                [inner, outer_pt],
                Stroke::new((0.035 * unit).max(2.0), Color32::from_rgb(28, 33, 43)),
            );

            clip.text(
                center + Vec2::new(0.0, knob_r * 0.02),
                Align2::CENTER_CENTER,
                if is_muted { "MUTE".to_string() } else { format!("{volume}%") },
                FontId::proportional((0.12 * unit).max(8.0)),
                if is_muted { palette().amber } else { Color32::from_rgb(190, 200, 216) },
            );

            if selected || hovered {
                clip.circle_stroke(
                    center,
                    knob_r * 1.12,
                    Stroke::new(if selected { 2.0 } else { 1.2 }, palette().accent),
                );
            }

            let resp = ui
                .interact(
                    Rect::from_center_size(center, Vec2::splat(knob_r * 2.4)),
                    ui.scope_id().with(("deck-knob", encoder_id)),
                    Sense::click(),
                )
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(format!(
                    "Крутилка {encoder_id} · {volume}%{} — нажмите, чтобы настроить",
                    if is_muted { " · заглушено" } else { "" }
                ));
            if resp.clicked() { self.open_cell(Selection::Encoder(encoder_id)); }
        }

        // Винтики в углах корпуса.
        for p in [
            Pos2::new(body.left() + 0.16 * unit, body.bottom() - 0.16 * unit),
            Pos2::new(body.right() - 0.16 * unit, body.bottom() - 0.16 * unit),
        ] {
            clip.circle_filled(p, (0.028 * unit).max(1.5), Color32::from_white_alpha(10));
        }
    }

}
