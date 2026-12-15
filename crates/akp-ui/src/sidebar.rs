//! Левая колонка: сцены и тема.

use eframe::egui;
use egui::{Align, Color32, CornerRadius, CursorIcon, Layout, Margin, Sense, Stroke, StrokeKind, Vec2};

use akp_core::config::{self, Page};
use akp_core::Snapshot;

use super::theme::palette;
use super::widgets::*;
use super::{ConfigApp, DeleteTarget, SceneDrag, Selection};

impl ConfigApp {
    // -- шапка и подвал ----------------------------------------------------

    fn header(&mut self, ui: &mut egui::Ui, snapshot: Option<&Snapshot>, status: &str) {
        egui::Panel::top("header")
            .frame(
                egui::Frame::new()
                    .fill(palette().header)
                    .inner_margin(Margin::symmetric(20, 10)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new("AKP Deck")
                                .size(16.0)
                                .strong()
                                .color(palette().text),
                        );
                        ui.label(
                            egui::RichText::new("AKP05E · панель управления")
                                .size(10.5)
                                .color(palette().faint),
                        );
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        status_chip(ui, status);

                        let mut page_choice = self.selected_page;
                        egui::ComboBox::from_id_salt("page-selector")
                            .selected_text(
                                self.page()
                                    .map(|page| page.name.as_str())
                                    .unwrap_or("Страница"),
                            )
                            .width(118.0)
                            .show_ui(ui, |ui| {
                                for (index, page) in self.pages().iter().enumerate() {
                                    ui.selectable_value(&mut page_choice, index, &page.name);
                                }
                            });
                        if page_choice != self.selected_page {
                            self.selected_page = page_choice;
                            self.dirty = true;
                            self.tex_dirty = true;
                            self.style_key = None;
                            self.selected = None;
                            self.inspector_open = false;
                        }
                        if ui.small_button("+").on_hover_text("Добавить страницу").clicked() {
                            let next_number = self.pages().len() + 1;
                            if let Some(pages) = self.pages_mut() {
                                pages.push(Page {
                                    name: format!("Страница {next_number}"),
                                    ..Page::default()
                                });
                            }
                            self.selected_page = self.pages().len().saturating_sub(1);
                            self.dirty = true;
                            self.tex_dirty = true;
                            self.selected = None;
                            self.inspector_open = false;
                        }
                        if self.pages().len() > 1
                            && ui.small_button("−").on_hover_text("Удалить выбранную страницу").clicked()
                        {
                            let index = self.selected_page;
                            if let Some(pages) = self.pages_mut() { pages.remove(index); }
                            self.selected_page = self.selected_page.min(self.pages().len().saturating_sub(1));
                            self.dirty = true;
                            self.tex_dirty = true;
                            self.selected = None;
                            self.inspector_open = false;
                        }

                        let device_selected = matches!(self.selected, Some(Selection::Device))
                            && self.inspector_open;
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new("Устройство").size(12.5),
                                )
                                .selected(device_selected),
                            )
                            .clicked()
                        {
                            self.open_cell(Selection::Device);
                        }

                        ui.add_space(4.0);

                    });
                });
            });
    }

    fn footer(&mut self, ui: &mut egui::Ui) {
        egui::Panel::bottom("footer")
            .frame(
                egui::Frame::new()
                    .fill(palette().header)
                    .inner_margin(Margin::symmetric(20, 8)),
            )
            .show(ui, |ui| {
                if let Some(error) = &self.save_error {
                    ui.label(egui::RichText::new(error).size(11.0).color(palette().red));
                    ui.add_space(4.0);
                }
                ui.horizontal(|ui| {
                    let (color, text) = if self.dirty {
                        (palette().amber, "есть несохранённые изменения")
                    } else {
                        (palette().green, "все изменения применены")
                    };
                    dot(ui, color, 5.0);
                    ui.label(egui::RichText::new(text).size(11.0).color(palette().muted));

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new("Esc — закрыть панель · Ctrl+S — применить")
                                .size(10.5)
                                .color(palette().faint),
                        );
                        ui.add_space(10.0);
                        ui.label(
                            egui::RichText::new(format!(
                                "config.toml · {}",
                                config::config_path().display()
                            ))
                            .size(10.0)
                            .color(palette().faint),
                        );
                    });
                });
            });
    }

    pub(super) fn sidebar(&mut self, ui: &mut egui::Ui, config_error: &Option<String>) {
        egui::Panel::left("scene_sidebar").resizable(false).exact_size(240.0).frame(
            egui::Frame::new().fill(palette().header).inner_margin(Margin::same(16))
        ).show(ui, |ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(ui.available_width(), 34.0),
                Layout::left_to_right(Align::Center).with_main_align(Align::Center),
                |ui| {
                    if icon_button(ui, IconKind::Settings).on_hover_text("Настройки").clicked() {
                        self.global_settings = !self.global_settings;
                        if self.global_settings {
                            self.inspector_open = false;
                            self.selected = None;
                        }
                    }
                    if icon_button(ui, IconKind::Undo).on_hover_text("Отменить последнее изменение").clicked() { self.undo(); }
                },
            );
            ui.add_space(16.0);
            ui.spacing_mut().item_spacing.y = 4.0;
            for idx in 0..self.draft.scenes.len() {
                let name = self.draft.scenes[idx].name.clone();
                let selected = idx == self.selected_scene;
                let width = ui.available_width();
                let framed = egui::Frame::new()
                    .fill(if selected { palette().accent_dark } else { Color32::TRANSPARENT })
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(8, 4))
                    .show(ui, |ui| {
                        ui.set_min_width((width - 16.0).max(1.0));
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            scene_glyph(ui);
                            let response = ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&name)
                                        .size(13.0)
                                        .color(palette().text),
                                )
                                .sense(Sense::click()),
                            );
                            let drag = ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.dnd_drag_source(ui.scope_id().with(("scene-handle", idx)), SceneDrag(idx), |ui| {
                                    icon_button(ui, IconKind::Grip).on_hover_cursor(CursorIcon::Grab).on_hover_text("Перетащить сцену");
                                }).response
                            }).inner;
                            (response, drag)
                        }).inner
                    });
                let row = framed.response;
                let (response, drag_response) = framed.inner;
                if response.clicked() {
                    self.selected_scene = idx; self.draft.active_scene = idx; self.selected_page = 0;
                    self.global_settings = false; self.selected = None; self.inspector_open = false;
                    self.dirty = true; self.tex_dirty = true;
                }
                if egui::DragAndDrop::payload::<SceneDrag>(ui.ctx()).is_some_and(|payload| payload.0 != idx) {
                    ui.painter().rect_stroke(row.rect, CornerRadius::same(8), Stroke::new(1.5, palette().accent), StrokeKind::Inside);
                }
                response.context_menu(|ui| {
                    ui.spacing_mut().button_padding = egui::vec2(12.0, 6.0);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    if ui.button("Переименовать").clicked() { self.renaming_scene = Some(idx); ui.close(); }
                    if self.draft.scenes.len() > 1 && ui.button("Удалить сцену").clicked() { self.confirm_delete = Some(DeleteTarget::Scene(idx)); ui.close(); }
                });
                if let Some(payload) = response.dnd_release_payload::<SceneDrag>().or_else(|| drag_response.dnd_release_payload::<SceneDrag>()) {
                    let from = payload.0;
                    if from < self.draft.scenes.len() && from != idx {
                        let scene = self.draft.scenes.remove(from); self.draft.scenes.insert(idx, scene);
                        self.selected_scene = if self.selected_scene == from { idx } else if from < self.selected_scene && idx >= self.selected_scene { self.selected_scene - 1 } else if from > self.selected_scene && idx <= self.selected_scene { self.selected_scene + 1 } else { self.selected_scene };
                        self.draft.active_scene = self.selected_scene; self.dirty = true;
                    }
                }
                if self.renaming_scene == Some(idx) {
                    let mut value = self.draft.scenes[idx].name.clone();
                    let response = ui.add(egui::TextEdit::singleline(&mut value).desired_width(ui.available_width()));
                    if response.changed() { self.draft.scenes[idx].name = value; self.dirty = true; }
                    if response.lost_focus() { self.renaming_scene = None; }
                }
            }
            if plus_icon_button(ui).on_hover_text("Новая сцена").clicked() {
                let idx = self.draft.scenes.len();
                self.draft.scenes.push(akp_core::config::Scene { name: format!("Сцена {}", idx + 1), pages: vec![Page::default()] });
                self.selected_scene = idx; self.draft.active_scene = idx; self.selected_page = 0; self.dirty = true; self.tex_dirty = true;
            }
            ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                egui::ComboBox::from_id_salt("device-selector").selected_text("AKP05E").width(ui.available_width()).show_ui(ui, |ui| {
                    ui.spacing_mut().button_padding = egui::vec2(12.0, 6.0);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    let _ = ui.selectable_label(true, "AKP05E");
                });
                ui.add_space(8.0);
                ui.label(egui::RichText::new("Устройство").size(11.0).color(palette().muted));
                ui.add_space(8.0);
                ui.separator();
            });
            if let Some(error) = &self.save_error { ui.add_space(8.0); ui.label(egui::RichText::new(error).size(11.0).color(palette().red_text)); }
            if let Some(error) = config_error { ui.add_space(8.0); ui.label(egui::RichText::new(error).size(11.0).color(palette().red_text)); }
        });
    }
}
