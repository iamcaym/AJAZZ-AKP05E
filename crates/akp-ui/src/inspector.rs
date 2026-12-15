//! Правая панель, библиотека компонентов и окно настроек.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui;
use egui::{Align, Color32, CornerRadius, Layout, Margin, Stroke, Vec2};

use akp_core::config::{self, Config, EncoderBinding, EncoderPressAction, KeyCfg, MediaAction, Metric, Style, TileAction, TileColors, UiTheme};
use akp_core::Snapshot;
use akp_core::AudioState;

use super::theme::palette;
use super::widgets::*;
use super::{
    ComponentPayload, ConfigApp, DeleteTarget, KeyTemplate, LibraryTab, Selection, SettingsTab,
};

const CPU_METRICS: [Metric; 6] = [Metric::CpuLoad, Metric::CpuTemp, Metric::CpuFreq, Metric::CpuMaxCore, Metric::CpuThreads, Metric::CpuPower];
const MEMORY_METRICS: [Metric; 4] = [Metric::RamPercent, Metric::RamUsed, Metric::RamTotal, Metric::RamPower];
const GPU_METRICS: [Metric; 6] = [Metric::GpuLoad, Metric::GpuTemp, Metric::GpuVram, Metric::GpuVramPercent, Metric::GpuFan, Metric::GpuPower];
const STORAGE_NETWORK_METRICS: [Metric; 5] = [Metric::NetDown, Metric::NetUp, Metric::DiskUsed, Metric::DiskActivity, Metric::DiskUsedGb];
const SYSTEM_METRICS: [Metric; 2] = [Metric::Clock, Metric::Uptime];
const DEVICE_METRICS: [Metric; 1] = [Metric::DeviceBattery];

fn metric_groups() -> [(&'static str, &'static [Metric]); 6] {
    [
        ("Процессор", &CPU_METRICS),
        ("Память", &MEMORY_METRICS),
        ("Видеокарта", &GPU_METRICS),
        ("Сеть и накопители", &STORAGE_NETWORK_METRICS),
        ("Система", &SYSTEM_METRICS),
        ("Устройства", &DEVICE_METRICS),
    ]
}

fn metric_icon(metric: Metric) -> IconKind {
    match metric {
        Metric::CpuTemp | Metric::CpuLoad | Metric::CpuFreq | Metric::CpuMaxCore | Metric::CpuThreads | Metric::CpuPower => IconKind::Cpu,
        Metric::RamPercent | Metric::RamUsed | Metric::RamTotal | Metric::RamPower => IconKind::Memory,
        Metric::GpuTemp | Metric::GpuLoad | Metric::GpuVram | Metric::GpuVramPercent | Metric::GpuFan | Metric::GpuPower => IconKind::Gpu,
        Metric::NetDown | Metric::NetUp => IconKind::Network,
        Metric::DiskUsed | Metric::DiskActivity | Metric::DiskUsedGb => IconKind::Disk,
        Metric::Clock | Metric::Uptime => IconKind::System,
        Metric::DeviceBattery => IconKind::Battery,
    }
}

fn metric_available(metric: Metric, snapshot: &Snapshot) -> bool {
    match metric {
        Metric::CpuTemp => snapshot.cpu_temp.is_some(),
        Metric::CpuFreq => snapshot.cpu_freq_mhz > 0,
        Metric::GpuTemp | Metric::GpuLoad | Metric::GpuVram | Metric::GpuFan => snapshot.gpu.is_some(),
        Metric::GpuVramPercent => snapshot.gpu.as_ref().is_some_and(|gpu| gpu.mem_total > 0),
        Metric::DiskUsed => snapshot.disk_percent.is_some(),
        Metric::DiskActivity => snapshot.disk_activity.is_some(),
        Metric::DiskUsedGb => snapshot.disk_total > 0,
        Metric::DeviceBattery => true,
        _ => true,
    }
}

// ---------------------------------------------------------------------------
// Оформление egui
// ---------------------------------------------------------------------------


impl ConfigApp {
    // -- выдвижная панель --------------------------------------------------

    pub(super) fn inspector(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &Snapshot,
        volumes: [i32; 4],
        muted: [bool; 4],
        audio: &AudioState,
        status: &str,
    ) {
        let tab = usize::from(self.library_tab != LibraryTab::Button);
        if let Some(index) = segmented_control(ui, &["Кнопка", "Сенсор"], tab) {
            self.library_tab = if index == 0 { LibraryTab::Button } else { LibraryTab::Sensor };
            self.selected = Some(Selection::Library);
        }
        ui.add_space(16.0);
        let selection = self.selected.unwrap_or(Selection::Device);
        let (title, subtitle, _accent) = match selection {
            Selection::Library => ("Компоненты".to_string(), "перетащите на ячейку устройства".to_string(), palette().accent),
            Selection::Key(index) => {
                let (title, subtitle) = match self.key_cfg(index) {
                    Some(KeyCfg::Metric { metric, style, .. }) => {
                        (metric.label().to_string(), format!("{} · {}", metric.label(), style.label()))
                    }
                    Some(KeyCfg::NextPage { .. }) => ("Следующая страница".into(), "Переход между страницами".into()),
                    Some(KeyCfg::PrevPage { .. }) => ("Предыдущая страница".into(), "Переход между страницами".into()),
                    Some(KeyCfg::NextScene { .. }) => ("Следующая сцена".into(), "Переход между сценами".into()),
                    Some(KeyCfg::PrevScene { .. }) => ("Предыдущая сцена".into(), "Переход между сценами".into()),
                    Some(KeyCfg::Launch { path, .. }) => ("Приложение или ссылка".into(), format!("{path}")),
                    Some(KeyCfg::Hotkey { key, .. }) => ("Сочетание клавиш".into(), format!("{key}")),
                    Some(KeyCfg::Media { action, .. }) => ("Мультимедиа".into(), action.label().to_string()),
                    None => ("Компоненты кнопок".into(), format!("Клавиша {index}")),
                };
                (title, if self.key_cfg(index).is_some() { format!("Клавиша {index} · {subtitle}") } else { subtitle }, palette().accent)
            }
            Selection::Zone(index) => {
                let title = self
                    .page()
                    .and_then(|p| p.zones.iter().find(|z| z.index == index))
                    .map(|z| z.title.clone())
                    .unwrap_or_else(|| format!("VOL {index}"));
                (
                    format!("Зона {index}"),
                    format!("тач-стрип · {title}"),
                    palette().green,
                )
            }
            Selection::Encoder(index) => ("Крутилка".to_string(), format!("Энкодер {index}"), palette().green),
            Selection::StripSwipe => (
                "Свайпы панели".to_string(),
                "тач-стрип · влево / вправо".to_string(),
                palette().accent,
            ),
            Selection::Device => (
                "Устройство".to_string(),
                "AKP05E · общие настройки".to_string(),
                palette().muted,
            ),
        };

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(screen_title(title));
                ui.label(egui::RichText::new(subtitle).size(13.0).color(palette().muted));
            });
        });

        ui.add_space(8.0);

        let body_height = ui.available_height().max(120.0);
        egui::ScrollArea::vertical()
            .id_salt("inspector_body")
            .max_height(body_height)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // The inspector has a fixed width. An unbounded slider here can
                // claim the center panel's space and make the layout collapse.
                ui.spacing_mut().slider_width = ui.available_width().min(336.0).max(100.0);
                match selection {
                    Selection::Library => self.library_panel(ui, audio),
                    Selection::Key(index) => self.key_inspector(ui, index, snapshot),
                    Selection::Zone(index) => self.zone_inspector(ui, index, volumes, muted, audio, snapshot),
                    Selection::Encoder(index) => self.encoder_inspector(ui, index),
                    Selection::StripSwipe => self.strip_swipe_inspector(ui),
                    Selection::Device => self.device_inspector(ui),
                }
                ui.add_space(8.0);
            });

    }

    fn library_panel(&mut self, ui: &mut egui::Ui, _audio: &AudioState) {
        match self.library_tab {
            LibraryTab::Button => {
                ui.label(egui::RichText::new("Компоненты кнопок").size(13.0).strong());
                egui::CollapsingHeader::new("Команды и действия").default_open(true).show(ui, |ui| {
                    for (name, payload) in [
                    ("Следующая страница", KeyTemplate::NextPage),
                    ("Приложение или ссылка", KeyTemplate::Launch),
                    ("Сочетание клавиш", KeyTemplate::Hotkey),
                    ("Мультимедиа", KeyTemplate::Media),
                    ] {
                        ui.dnd_drag_source(ui.scope_id().with(("component", name)), ComponentPayload::Key(payload), |ui| {
                            component_row(ui, name, IconKind::Action);
                        });
                    }
                });
                ui.add_space(8.0);
                egui::CollapsingHeader::new("Мониторинг").default_open(true).show(ui, |ui| {
                for (group, metrics) in metric_groups() {
                    egui::CollapsingHeader::new(group).default_open(group == "Процессор").show(ui, |ui| {
                        for metric in metrics {
                            let icon = metric_icon(*metric);
                            ui.dnd_drag_source(ui.scope_id().with(("metric", group, metric.label())), ComponentPayload::Key(KeyTemplate::Metric(*metric)), |ui| {
                                component_row(ui, metric.label(), icon)
                            });
                        }
                    });
                }
                });
            }
            LibraryTab::Sensor => {
                ui.label(egui::RichText::new("Компоненты сенсора").size(13.0).strong());
                let has_audio = self.shared.lock().ok().and_then(|shared| shared.audio.lock().ok().map(|audio| !audio.sessions.is_empty())).unwrap_or(false);
                if has_audio {
                    ui.dnd_drag_source(ui.scope_id().with("sensor-app-volume"), ComponentPayload::SensorAppVolume, |ui| {
                        component_row(ui, "Громкость приложения", IconKind::Audio)
                    });
                }
                egui::CollapsingHeader::new("Мониторинг").default_open(true).show(ui, |ui| {
                    let snapshot = self.shared.lock().ok().and_then(|shared| shared.snapshot.clone()).unwrap_or_default();
                    for (group, metrics) in metric_groups() {
                        let available = metrics.iter().copied().filter(|metric| metric_available(*metric, &snapshot)).collect::<Vec<_>>();
                        if available.is_empty() { continue; }
                        egui::CollapsingHeader::new(group).show(ui, |ui| for metric in &available {
                            let kind = metric_icon(*metric);
                            ui.dnd_drag_source(ui.scope_id().with(("sensor-metric", group, metric.label())), ComponentPayload::SensorMetric(*metric), |ui| component_row(ui, metric.label(), kind));
                        });
                    }
                });
            }
        }
    }

    fn key_inspector(&mut self, ui: &mut egui::Ui, index: u8, snapshot: &Snapshot) {
        let Some(cfg) = self.key_cfg(index).cloned() else {
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("Выберите компонент справа и перетащите его на кнопку.")
                    .size(13.0)
                    .color(palette().text),
            );
            return;
        };

        if let KeyCfg::NextScene { .. } | KeyCfg::PrevScene { .. } = cfg {
            ui.add_space(8.0);
            ui.label(egui::RichText::new("Плитка перехода между сценами").size(13.0).color(palette().text));
            return;
        }

        if let KeyCfg::PrevPage { .. } = cfg {
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("Плитка перехода на предыдущую страницу")
                    .size(13.0)
                    .color(palette().text),
            );
            return;
        }

        if let KeyCfg::NextPage { .. } = cfg {
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("Плитка перехода на следующую страницу")
                    .size(13.0)
                    .color(palette().text),
            );
            ui.label(
                egui::RichText::new(
                    if self.pages().len() > 1 {
                        "Нажатие переключит на следующую страницу."
                    } else {
                        "Добавьте ещё одну страницу, чтобы переключение было доступно."
                    },
                )
                .size(11.0)
                .color(palette().muted),
            );
            return;
        }

        if let KeyCfg::Launch { path, .. } = cfg {
            section_label(ui, "Приложение или ссылка");
            let mut edited_path = path.clone();
            let response = ui.add(
                egui::TextEdit::singleline(&mut edited_path)
                    .desired_width(f32::INFINITY)
                    .hint_text("C:\\Путь\\к\\программе.exe или https://…"),
            );
            if response.changed() {
                if let Some(KeyCfg::Launch { path, .. }) = self.key_cfg_mut(index) {
                    *path = edited_path;
                }
                self.dirty = true;
                self.tex_dirty = true;
            }
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("Команда запускается по нажатию кнопки через обработчик Windows.")
                    .size(11.0)
                    .color(palette().muted),
            );
            if path.trim().is_empty() {
                ui.label(
                    egui::RichText::new("Заполните поле перед применением конфигурации.")
                        .size(11.0)
                        .color(palette().red_text),
                );
            }
            return;
        }

        if let KeyCfg::Hotkey { key, ctrl, alt, shift, win, .. } = cfg {
            section_label(ui, "Сочетание клавиш");
            let mut next_key = key.clone();
            egui::ComboBox::from_id_salt(("hotkey-key", index))
                .selected_text(&next_key)
                .width(ui.available_width())
                .show_ui(ui, |ui| {
                    for key in hotkey_choices() {
                        ui.selectable_value(&mut next_key, key.to_string(), key);
                    }
                });
            let mut next_ctrl = ctrl;
            let mut next_alt = alt;
            let mut next_shift = shift;
            let mut next_win = win;
            ui.horizontal(|ui| {
                ui.checkbox(&mut next_ctrl, "Ctrl");
                ui.checkbox(&mut next_alt, "Alt");
                ui.checkbox(&mut next_shift, "Shift");
                ui.checkbox(&mut next_win, "Win");
            });
            if next_key.as_str() != key.as_str()
                || next_ctrl != ctrl
                || next_alt != alt
                || next_shift != shift
                || next_win != win
            {
                if let Some(KeyCfg::Hotkey { key, ctrl, alt, shift, win, .. }) = self.key_cfg_mut(index) {
                    *key = next_key;
                    *ctrl = next_ctrl;
                    *alt = next_alt;
                    *shift = next_shift;
                    *win = next_win;
                }
                self.dirty = true;
                self.tex_dirty = true;
            }
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("Отправка выполняется при нажатии кнопки. Некоторые игры могут блокировать SendInput.")
                    .size(11.0)
                    .color(palette().muted),
            );
            return;
        }

        if let KeyCfg::Media { action, .. } = cfg {
            section_label(ui, "Мультимедиа");
            let mut next_action = action;
            egui::ComboBox::from_id_salt(("media-action", index))
                .selected_text(action.label())
                .width(ui.available_width())
                .show_ui(ui, |ui| {
                    for item in MediaAction::ALL {
                        ui.selectable_value(&mut next_action, item, item.label());
                    }
                });
            if next_action != action {
                if let Some(KeyCfg::Media { action, .. }) = self.key_cfg_mut(index) {
                    *action = next_action;
                }
                self.dirty = true;
                self.tex_dirty = true;
            }
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("Событие мультимедиа отправляется только при нажатии кнопки.")
                    .size(11.0)
                    .color(palette().muted),
            );
            return;
        }

        let (mut metric, mut style, mut interval) = match cfg {
            KeyCfg::Metric {
                metric,
                style,
                interval_ms,
                ..
            } => (metric, style, interval_ms),
            _ => return,
        };

        // Метрика.
        setting_title(ui, "Параметр", "Выберите системную метрику для этой кнопки.");
        ui.add_space(4.0);
        let mut next_metric = metric;
        ui.columns(2, |cols| {
            let (left, right) = Metric::ALL.split_at(Metric::ALL.len() / 2);
            for (col, items) in cols.iter_mut().zip([left, right]) {
                for m in items {
                    let selected = *m == metric;
                    let text = egui::RichText::new(m.label())
                        .size(13.0)
                        .color(palette().text);
                    let button = egui::Button::new(text)
                        .selected(selected)
                        .fill(if selected { palette().accent_dark } else { palette().card_2 })
                        .corner_radius(8.0);
                    if col
                        .add_sized([col.available_width(), 32.0], button)
                        .clicked()
                    {
                        next_metric = *m;
                    }
                }
            }
        });
        if next_metric != metric {
            metric = next_metric;
            if let Some(KeyCfg::Metric { metric: m, .. }) = self.key_cfg_mut(index) {
                *m = metric;
            }
            self.dirty = true;
            self.tex_dirty = true;
        }

        let battery_device = match self.key_cfg(index) {
            Some(KeyCfg::Metric { battery_device, .. }) => battery_device.clone(),
            _ => None,
        };

        if metric == Metric::DeviceBattery {
            ui.add_space(16.0);
            setting_title(
                ui,
                "Устройство",
                "Мышь (донгл/USB), DualSense или другое устройство с зарядом.",
            );
            ui.add_space(4.0);
            let devices = &snapshot.batteries;
            let selected_label = battery_device
                .as_deref()
                .and_then(|id| devices.iter().find(|d| d.id == id))
                .map(|d| {
                    let pct = d
                        .percent
                        .map(|p| format!("{p}%"))
                        .unwrap_or_else(|| "—".into());
                    let charge = if d.charging { " ⚡" } else { "" };
                    format!("{} · {pct}{charge}", d.name)
                })
                .unwrap_or_else(|| {
                    if devices.is_empty() {
                        "нет подключённых устройств".into()
                    } else {
                        "выберите устройство".into()
                    }
                });
            let mut next = battery_device.clone();
            egui::ComboBox::from_id_salt(("battery-device", index))
                .selected_text(selected_label)
                .width(ui.available_width())
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut next, None, "не выбрано");
                    for device in devices {
                        let pct = device
                            .percent
                            .map(|p| format!("{p}%"))
                            .unwrap_or_else(|| "—".into());
                        let charge = if device.charging { " ⚡" } else { "" };
                        let label = format!(
                            "{} · {} · {pct}{charge}",
                            device.kind.label(),
                            device.name
                        );
                        ui.selectable_value(&mut next, Some(device.id.clone()), label);
                    }
                });
            if next != battery_device {
                if let Some(KeyCfg::Metric { battery_device, .. }) = self.key_cfg_mut(index) {
                    *battery_device = next;
                }
                self.dirty = true;
                self.tex_dirty = true;
            }
            if devices.is_empty() {
                ui.label(
                    egui::RichText::new(
                        "Подключите мышь (Aurora/Sinowealth), DualSense или BT-устройство с Battery Service — они появятся в списке.",
                    )
                    .size(11.0)
                    .color(palette().muted),
                );
            }
        }

        let battery_device = match self.key_cfg(index) {
            Some(KeyCfg::Metric { battery_device, .. }) => battery_device.clone(),
            _ => None,
        };

        // Оформление (для заряда фиксированный layout — без выбора стиля).
        if metric != Metric::DeviceBattery {
            ui.add_space(16.0);
            setting_title(ui, "Оформление", "Выберите, как значение будет показано на экране устройства.");
            ui.add_space(4.0);
            self.ensure_style_previews(ui.ctx(), metric, snapshot, battery_device.as_deref());
            let mut next_style = style;
            ui.columns(3, |cols| {
                for (i, s) in Style::ALL.iter().enumerate() {
                    let selected = *s == style;
                    if style_card(
                        &mut cols[i],
                        self.style_previews[i].as_ref(),
                        s.label(),
                        selected,
                    ) {
                        next_style = *s;
                    }
                }
            });
            if next_style != style {
                style = next_style;
                if let Some(KeyCfg::Metric { style: st, .. }) = self.key_cfg_mut(index) {
                    *st = style;
                }
                self.dirty = true;
                self.tex_dirty = true;
            }
        }

        ui.add_space(16.0);

        // Интервал.
        setting_title(ui, "Обновление", "Задайте индивидуальную частоту обновления этой плитки или используйте общий интервал.");
        ui.add_space(4.0);
        let mut custom = interval.is_some();
        ui.horizontal_wrapped(|ui| {
        if ui.checkbox(&mut custom, "свой интервал").changed() {
            interval = if custom { Some(1000) } else { None };
            if let Some(KeyCfg::Metric { interval_ms, .. }) = self.key_cfg_mut(index) {
                *interval_ms = interval;
            }
            self.dirty = true;
            self.tex_dirty = true;
        }
        });
        match &mut interval {
            Some(ms) => {
                ui.add_space(4.0);
                if slider_row_u64(ui, ms, 250..=10_000, " мс", true) {
                    if let Some(KeyCfg::Metric { interval_ms, .. }) = self.key_cfg_mut(index) {
                        *interval_ms = Some(*ms);
                    }
                    self.dirty = true;
                    self.tex_dirty = true;
                }
            }
            None => {
                let common = self.draft.monitor.interval_ms;
                // Та же высота, что у строки слайдера, чтобы блоки ниже не прыгали.
                ui.add_space(4.0);
                ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 30.0), Layout::left_to_right(Align::Center), |ui| {
                    ui.set_min_height(30.0);
                    ui.label(
                        egui::RichText::new(format!("Как у всех: {common} мс"))
                            .size(11.0)
                            .color(palette().faint),
                    );
                });
            }
        }

        self.tile_colors_editor(ui, true, metric);

        ui.add_space(16.0);
        setting_title(
            ui,
            "При нажатии",
            "Действие при нажатии на плитку мониторинга: треки, пауза, URL, диспетчер задач, горячая клавиша.",
        );
        ui.add_space(4.0);
        let mut on_press = match self.key_cfg(index) {
            Some(KeyCfg::Metric { on_press, .. }) => on_press.clone(),
            _ => TileAction::NoAction,
        };
        if self.tile_action_editor(ui, egui::Id::new(("metric-press", index)), &mut on_press) {
            if let Some(KeyCfg::Metric { on_press: slot, .. }) = self.key_cfg_mut(index) {
                *slot = on_press;
            }
            self.dirty = true;
        }

        ui.add_space(16.0);
        let width = ui.available_width();
        ui.add_space(4.0);
        if ui
            .add_sized(
                [width, 32.0],
                egui::Button::new(egui::RichText::new("Сбросить ячейку").size(13.0).color(palette().red_text)).fill(palette().card).stroke(Stroke::new(1.0, palette().red)),
            )
            .clicked()
        {
            self.confirm_delete = Some(DeleteTarget::Key(index));
        }
    }

    fn zone_inspector(
        &mut self,
        ui: &mut egui::Ui,
        index: u8,
        volumes: [i32; 4],
        muted: [bool; 4],
        audio: &AudioState,
        snapshot: &Snapshot,
    ) {
        let position = self
            .page()
            .and_then(|p| p.zones.iter().position(|z| z.index == index));
        let Some(position) = position else {
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("Эта зона ещё не назначена.")
                    .size(13.0)
                    .color(palette().text),
            );
            ui.add_space(8.0);
            if ui.button("Добавить зону").clicked() {
                self.ensure_zone(index);
            }
            return;
        };

        let is_metric = self.page().and_then(|p| p.zones.get(position)).is_some_and(|z| z.metric.is_some());
        if is_metric {
            section_label(ui, "Компонент мониторинга");
            let metric = self.page().and_then(|p| p.zones.get(position)).and_then(|z| z.metric).unwrap_or(Metric::CpuLoad);
            let mut style = self.page().and_then(|p| p.zones.get(position)).map(|z| z.style).unwrap_or(Style::Value);
            ui.label(egui::RichText::new(metric.label()).size(13.0).color(palette().text));
            if metric == Metric::DeviceBattery {
                ui.add_space(8.0);
                setting_title(ui, "Устройство", "Какой заряд показывать на этом сенсоре.");
                let current = self
                    .page()
                    .and_then(|p| p.zones.get(position))
                    .and_then(|z| z.battery_device.clone());
                let devices = &snapshot.batteries;
                let mut next = current.clone();
                let label = current
                    .as_deref()
                    .and_then(|id| devices.iter().find(|d| d.id == id))
                    .map(|d| d.name.clone())
                    .unwrap_or_else(|| "выберите устройство".into());
                egui::ComboBox::from_id_salt(("zone-battery", index))
                    .selected_text(label)
                    .width(ui.available_width())
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut next, None, "не выбрано");
                        for device in devices {
                            ui.selectable_value(&mut next, Some(device.id.clone()), &device.name);
                        }
                    });
                if next != current {
                    if let Some(zone) = self.page_mut().and_then(|p| p.zones.get_mut(position)) {
                        zone.battery_device = next;
                    }
                    self.dirty = true;
                    self.tex_dirty = true;
                }
            }

            let battery_device = self
                .page()
                .and_then(|p| p.zones.get(position))
                .and_then(|z| z.battery_device.clone());

            if metric != Metric::DeviceBattery {
                ui.add_space(16.0);
                setting_title(ui, "Оформление", "Как значение будет показано на сенсоре.");
                ui.add_space(4.0);
                self.ensure_style_previews(ui.ctx(), metric, snapshot, battery_device.as_deref());
                let mut next_style = style;
                ui.columns(3, |cols| {
                    for (i, s) in Style::ALL.iter().enumerate() {
                        let selected = *s == style;
                        if style_card(
                            &mut cols[i],
                            self.style_previews[i].as_ref(),
                            s.label(),
                            selected,
                        ) {
                            next_style = *s;
                        }
                    }
                });
                if next_style != style {
                    style = next_style;
                    if let Some(zone) = self.page_mut().and_then(|p| p.zones.get_mut(position)) {
                        zone.style = style;
                    }
                    self.dirty = true;
                    self.tex_dirty = true;
                }
            }

            self.tile_colors_editor(ui, true, metric);
        } else {
        // Приложение.
        setting_title(ui, "Приложение Windows", "Выберите аудиосессию Windows, громкость которой показывает сенсор. Один микшер нельзя назначить двум сенсорам.");
        ui.add_space(4.0);

        let current_app = self
            .page()
            .and_then(|p| p.zones.get(position))
            .and_then(|z| z.app.clone());
        let current_path = self
            .page()
            .and_then(|p| p.zones.get(position))
            .and_then(|z| z.app_path.clone());
        let is_dynamic = self
            .page()
            .and_then(|p| p.zones.get(position))
            .is_some_and(|z| z.dynamic);
        let used_apps = self.page().map(|p| p.used_apps(Some(index))).unwrap_or_default();

        let selected_label = if is_dynamic {
            current_app
                .as_deref()
                .map(|app| match audio.session(app) {
                    Some(session) => format!("Динамический · {} · {}%", session.name, session.volume),
                    None => format!("Динамический · ищет…"),
                })
                .unwrap_or_else(|| "Динамический захват".to_string())
        } else {
            current_app
                .as_deref()
                .map(|app| match audio.session(app) {
                    Some(session) => format!("{} · {}%", session.name, session.volume),
                    None => format!("{app} · нет сессии"),
                })
                .unwrap_or_else(|| "не назначено".to_string())
        };

        #[derive(Clone, PartialEq)]
        enum AppChoice { None, Dynamic, App(String) }
        let mut choice = if is_dynamic {
            AppChoice::Dynamic
        } else if let Some(app) = current_app.clone() {
            AppChoice::App(app)
        } else {
            AppChoice::None
        };
        let previous = choice.clone();

        egui::ComboBox::from_id_salt(("zone-app", index))
            .width(ui.available_width())
            .selected_text(selected_label)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut choice, AppChoice::None, "не назначено");
                ui.selectable_value(&mut choice, AppChoice::Dynamic, "Динамический захват");

                let mut seen = HashSet::new();
                for session in &audio.sessions {
                    if self.draft.audio.is_hidden(&session.app) {
                        continue;
                    }
                    if !seen.insert(session.app.clone()) {
                        continue;
                    }
                    if used_apps.contains(&session.app) && current_app.as_ref() != Some(&session.app) {
                        continue;
                    }
                    ui.horizontal(|ui| {
                        if let Some(icon) = self.audio_icon_textures.get(&session.app) {
                            ui.add(egui::Image::new((icon.id(), Vec2::splat(20.0))));
                        }
                        ui.selectable_value(&mut choice, AppChoice::App(session.app.clone()), format!("{} · {}%", session.name, session.volume));
                    });
                }

                if let Some(app) = &current_app {
                    if !seen.contains(app) && !is_dynamic {
                        ui.selectable_value(
                            &mut choice,
                            AppChoice::App(app.clone()),
                            format!("{app} · нет сессии"),
                        );
                    }
                }
            });

        if choice != previous {
            match choice {
                AppChoice::None => {
                    if let Some(zone) = self.page_mut().and_then(|p| p.zones.get_mut(position)) {
                        zone.dynamic = false;
                        zone.app = None;
                        zone.app_path = None;
                        if zone.title.starts_with("VOL ") || zone.title == "Динамический" || zone.title.is_empty() {
                            zone.title = format!("VOL {index}");
                        }
                    }
                }
                AppChoice::Dynamic => {
                    if let Some(zone) = self.page_mut().and_then(|p| p.zones.get_mut(position)) {
                        zone.dynamic = true;
                        zone.app = None;
                        zone.app_path = None;
                        zone.title = "Динамический".into();
                    }
                    self.last_dynamic_at = Instant::now() - Duration::from_secs(5);
                }
                AppChoice::App(app) => {
                    let new_path = audio.session(&app).map(|session| session.exe_path.clone()).or_else(|| {
                        if current_app.as_ref() == Some(&app) { current_path.clone() } else { None }
                    });
                    let title = audio.session(&app).map(|session| session.name.clone()).unwrap_or_else(|| app_display(&app));
                    if let Some(zone) = self.page_mut().and_then(|p| p.zones.get_mut(position)) {
                        zone.dynamic = false;
                        if zone.title.starts_with("VOL ") || zone.title == "Динамический" || zone.title.is_empty() {
                            zone.title = title;
                        }
                        zone.app = Some(app);
                        zone.app_path = new_path;
                    }
                }
            }
            self.dirty = true;
            self.tex_dirty = true;
        }
        self.tile_colors_editor(ui, false, Metric::CpuLoad);
        }

        ui.add_space(16.0);

        // Название.
        setting_title(ui, "Название сенсора", "Короткая подпись сверху сенсорной плитки. Пустое название оставляет больше места содержимому.");
        ui.add_space(4.0);
        let mut title = self
            .page()
            .map(|p| p.zones[position].title.clone())
            .unwrap_or_default();
        let resp = ui.add(
            egui::TextEdit::singleline(&mut title)
                .desired_width(f32::INFINITY)
                .char_limit(24)
                .hint_text("VOL 1"),
        );
        if resp.changed() {
            if let Some(page) = self.page_mut() {
                if let Some(zone) = page.zones.get_mut(position) {
                    zone.title = title;
                }
            }
            self.dirty = true;
            self.tex_dirty = true;
        }

        ui.add_space(16.0);

        // Громкость.
        section_label(ui, "Громкость");
        let volume = volumes.get(index as usize - 1).copied().unwrap_or(50).clamp(0, 100);
        let is_muted = muted.get(index as usize - 1).copied().unwrap_or(false);

        egui::Frame::new()
            .fill(palette().card)
            .stroke(Stroke::new(1.0, palette().border))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!("{volume}%"))
                            .size(26.0)
                            .strong()
                            .color(if is_muted { palette().amber_text } else { palette().accent }),
                    );
                    if is_muted {
                        pill(ui, "заглушено", palette().amber_text);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!("Зона {index}"))
                                .size(11.0)
                                .color(palette().faint),
                        );
                    });
                });
                ui.add_space(8.0);
                meter(ui, volume as f32 / 100.0, if is_muted { palette().amber } else { palette().accent }, 6.0);
            });

        ui.add_space(8.0);
        ui.label(
            egui::RichText::new(
                "Громкость меняется крутилкой на устройстве, нажатие на крутилку — mute. \
                 Значение на плите обновляется сразу.",
            )
            .size(11.0)
            .color(palette().faint),
        );

        ui.add_space(16.0);
        setting_title(
            ui,
            "Нажатие на сенсор",
            "Действие при тапе по этой зоне стрипа: треки, горячая клавиша, страница, URL.",
        );
        ui.add_space(4.0);
        let mut tap_action = self
            .page()
            .and_then(|p| p.zones.get(position))
            .map(|z| z.tap_action.clone())
            .unwrap_or_default();
        if self.tile_action_editor(ui, egui::Id::new(("zone-tap", index)), &mut tap_action) {
            if let Some(zone) = self.page_mut().and_then(|p| p.zones.get_mut(position)) {
                zone.tap_action = tap_action;
            }
            self.dirty = true;
        }

        ui.add_space(16.0);
        let width = ui.available_width();
        if ui
            .add_sized(
                [width, 32.0],
                egui::Button::new(
                    egui::RichText::new("Вернуть название по умолчанию")
                        .size(13.0)
                        .color(palette().text),
                ),
            )
            .clicked()
        {
            if let Some(page) = self.page_mut() {
                if let Some(zone) = page.zones.get_mut(position) {
                    zone.title = format!("VOL {index}");
                }
            }
            self.dirty = true;
            self.tex_dirty = true;
        }

        ui.add_space(8.0);
        if ui.add_sized([ui.available_width(), 32.0], egui::Button::new(egui::RichText::new("Сбросить ячейку").size(13.0).color(palette().red_text)).fill(palette().card).stroke(Stroke::new(1.0, palette().red))).clicked() {
            self.confirm_delete = Some(DeleteTarget::Zone(index));
        }
    }

    fn strip_swipe_inspector(&mut self, ui: &mut egui::Ui) {
        setting_title(
            ui,
            "Свайп влево",
            "Жест пальцем влево по сенсорной панели. По умолчанию — предыдущая страница.",
        );
        ui.add_space(4.0);
        let mut left = self.page().map(|p| p.swipe_left.clone()).unwrap_or(TileAction::PrevPage);
        if self.tile_action_editor(ui, egui::Id::new("swipe-left"), &mut left) {
            if let Some(page) = self.page_mut() {
                page.swipe_left = left;
            }
            self.dirty = true;
        }

        ui.add_space(16.0);
        setting_title(
            ui,
            "Свайп вправо",
            "Жест пальцем вправо по сенсорной панели. По умолчанию — следующая страница.",
        );
        ui.add_space(4.0);
        let mut right = self.page().map(|p| p.swipe_right.clone()).unwrap_or(TileAction::NextPage);
        if self.tile_action_editor(ui, egui::Id::new("swipe-right"), &mut right) {
            if let Some(page) = self.page_mut() {
                page.swipe_right = right;
            }
            self.dirty = true;
        }

        ui.add_space(16.0);
        ui.label(
            egui::RichText::new(
                "Наведите курсор слева или справа от панели сенсоров, чтобы снова открыть эти настройки.",
            )
            .size(11.0)
            .color(palette().faint),
        );
    }

    /// Редактор общего действия (свайп / тап / нажатие метрики).
    fn tile_action_editor(
        &mut self,
        ui: &mut egui::Ui,
        id: egui::Id,
        action: &mut TileAction,
    ) -> bool {
        let before = action.clone();
        let label = action.label();
        egui::ComboBox::from_id_salt(id.with("tile-action"))
            .selected_text(label)
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                ui.selectable_value(action, TileAction::NoAction, "Не назначено");
                ui.selectable_value(action, TileAction::PrevPage, "Предыдущая страница");
                ui.selectable_value(action, TileAction::NextPage, "Следующая страница");
                ui.separator();
                for media in MediaAction::ALL {
                    ui.selectable_value(action, TileAction::Media(media), media.label());
                }
                ui.separator();
                ui.selectable_value(
                    action,
                    TileAction::Hotkey {
                        key: "SPACE".into(),
                        ctrl: false,
                        alt: false,
                        shift: false,
                        rshift: false,
                        win: false,
                        rctrl: false,
                        ralt: false,
                        rwin: false,
                    },
                    "Горячая клавиша",
                );
                ui.selectable_value(
                    action,
                    TileAction::Launch {
                        path: "taskmgr".into(),
                    },
                    "Диспетчер задач",
                );
                ui.selectable_value(
                    action,
                    TileAction::Launch {
                        path: String::new(),
                    },
                    "Открыть URL / программу",
                );
            });

        match action {
            TileAction::Hotkey {
                key,
                ctrl,
                alt,
                shift,
                win,
                ..
            } => {
                ui.add_space(8.0);
                let mut next_key = key.clone();
                egui::ComboBox::from_id_salt(id.with("tile-hotkey-key"))
                    .selected_text(&next_key)
                    .width(ui.available_width())
                    .show_ui(ui, |ui| {
                        for choice in hotkey_choices() {
                            ui.selectable_value(&mut next_key, choice.to_string(), choice);
                        }
                    });
                *key = next_key;
                ui.horizontal(|ui| {
                    ui.checkbox(ctrl, "Ctrl");
                    ui.checkbox(alt, "Alt");
                    ui.checkbox(shift, "Shift");
                    ui.checkbox(win, "Win");
                });
            }
            TileAction::Launch { path } => {
                ui.add_space(8.0);
                ui.add(
                    egui::TextEdit::singleline(path)
                        .desired_width(f32::INFINITY)
                        .hint_text("https://…  или  C:\\Path\\app.exe  или  taskmgr"),
                );
                ui.horizontal_wrapped(|ui| {
                    if ui.small_button("taskmgr").clicked() {
                        *path = "taskmgr".into();
                    }
                    if ui.small_button("https://").clicked() && !path.starts_with("http") {
                        *path = "https://".into();
                    }
                });
            }
            _ => {}
        }

        *action != before
    }

    fn encoder_inspector(&mut self, ui: &mut egui::Ui, index: u8) {
        let Some(cfg) = self.page().and_then(|p| p.encoders.iter().find(|e| e.index == index)).cloned() else {
            ui.label("Настройки крутилки недоступны."); return;
        };
        setting_title(ui, "Привязка к сенсору", "Выберите сенсор под которым будет отображаться эта крутилка. Выберите «Без привязки», чтобы использовать её отдельно.");
        let mut sensor = cfg.sensor_index;
        egui::ComboBox::from_id_salt(("encoder-sensor", index))
            .selected_text(sensor.map(|s| format!("Сенсор {s}")).unwrap_or_else(|| "Без привязки".into()))
            .width(ui.available_width()).show_ui(ui, |ui| {
                ui.selectable_value(&mut sensor, None, "Без привязки");
                for slot in 1..=4 { ui.selectable_value(&mut sensor, Some(slot), format!("Сенсор {slot}")); }
            });
        if sensor != cfg.sensor_index {
            if let Some(page) = self.page_mut() { page.bind_encoder_sensor(index, sensor); }
            self.dirty = true;
        }
        setting_title(ui, "Шаг изменения громкости", "На сколько процентов меняется громкость при каждом шаге энкодера.");
        let mut step = cfg.step_percent;
        if slider_row_u8(ui, &mut step, 1..=10, "% за шаг") {
            if let Some(e) = self.page_mut().and_then(|p| p.encoders.iter_mut().find(|e| e.index == index)) { e.step_percent = step; }
            self.dirty = true;
        }
        for (label, clockwise) in [("Вращение вправо", true), ("Вращение влево", false)] {
            setting_title(ui, label, if clockwise { "Действие при вращении энкодера вправо." } else { "Действие при вращении энкодера влево." });
            let mut binding = if clockwise { cfg.clockwise } else { cfg.counter_clockwise };
            egui::ComboBox::from_id_salt(("encoder-binding", index, clockwise)).selected_text(match binding {
                EncoderBinding::Volume => "Громкость по направлению",
                EncoderBinding::VolumeUp => "Прибавить громкость",
                EncoderBinding::VolumeDown => "Убавить громкость",
                EncoderBinding::NoAction => "Не назначено",
                EncoderBinding::Media(action) => action.label(),
            }).width(ui.available_width()).show_ui(ui, |ui| {
                ui.selectable_value(&mut binding, EncoderBinding::VolumeUp, "Прибавить громкость");
                ui.selectable_value(&mut binding, EncoderBinding::VolumeDown, "Убавить громкость");
                ui.selectable_value(&mut binding, EncoderBinding::Volume, "Громкость по направлению");
                ui.selectable_value(&mut binding, EncoderBinding::NoAction, "Не назначено");
                for action in MediaAction::ALL { ui.selectable_value(&mut binding, EncoderBinding::Media(action), action.label()); }
            });
            let current = if clockwise { cfg.clockwise } else { cfg.counter_clockwise };
            if binding != current {
                if let Some(e) = self.page_mut().and_then(|p| p.encoders.iter_mut().find(|e| e.index == index)) {
                    if clockwise { e.clockwise = binding } else { e.counter_clockwise = binding }
                }
                self.dirty = true;
            }
        }
        setting_title(ui, "Нажатие крутилки", "Действие при нажатии на энкодер.");
        let mut press = cfg.press_action.clone();
        egui::ComboBox::from_id_salt(("encoder-press", index)).selected_text(match &press { EncoderPressAction::MuteApplication => "Mute / выключить звук".to_owned(), EncoderPressAction::NoAction => "Не назначено".to_owned(), EncoderPressAction::Media(action) => action.label().to_owned(), EncoderPressAction::Hotkey { .. } => "Горячая клавиша".to_owned() }).width(ui.available_width()).show_ui(ui, |ui| {
            ui.selectable_value(&mut press, EncoderPressAction::MuteApplication, "Mute / выключить звук");
            ui.selectable_value(&mut press, EncoderPressAction::NoAction, "Не назначено");
            for action in MediaAction::ALL { ui.selectable_value(&mut press, EncoderPressAction::Media(action), action.label()); }
            ui.selectable_value(&mut press, EncoderPressAction::Hotkey { key: String::new(), ctrl: false, rctrl: false, alt: false, ralt: false, shift: false, rshift: false, win: false, rwin: false }, "Горячая клавиша");
        });
        if let EncoderPressAction::Hotkey { key, ctrl, alt, shift, win, .. } = &mut press {
            setting_title(ui, "Клавиша", "Например, F13, SPACE или M. Модификаторы отмечаются ниже.");
            ui.add(egui::TextEdit::singleline(key).desired_width(ui.available_width()).hint_text("Например, F13"));
            ui.horizontal(|ui| {
                for (label, value) in [("Ctrl", ctrl), ("Alt", alt), ("Shift", shift), ("Win", win)] {
                    ui.checkbox(value, label);
                }
            });
        }
        if press != cfg.press_action { if let Some(e) = self.page_mut().and_then(|p| p.encoders.iter_mut().find(|e| e.index == index)) { e.press_action = press; } self.dirty = true; }
    }

    fn device_inspector(&mut self, ui: &mut egui::Ui) {
        let tab_index = match self.settings_tab {
            SettingsTab::General => 0,
            SettingsTab::Mixers => 1,
            SettingsTab::Log => 2,
        };
        if let Some(index) = segmented_control(ui, &["Общие", "Микшеры", "Журнал"], tab_index) {
            self.settings_tab = [SettingsTab::General, SettingsTab::Mixers, SettingsTab::Log][index];
        }
        ui.add_space(16.0);
        match self.settings_tab {
            SettingsTab::General => {
                settings_group(ui, "Оформление", |ui| {
                    let dark = self.draft.app.theme != UiTheme::Light;
                    if switch_row(ui, "Тёмная тема", dark)
                        .on_hover_text("Светлое или тёмное оформление окна.")
                        .clicked()
                    {
                        self.set_app_theme(if dark { UiTheme::Light } else { UiTheme::Dark });
                    }
                });
                settings_group(ui, "Устройство", |ui| {
                    form_row(ui, "Яркость экрана", |ui| {
                        if slider_row_u8(ui, &mut self.draft.device.brightness, 0..=100, "%") { self.dirty = true; }
                    });
                    form_row(ui, "Цвет цифр", |ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let digit = self.draft.device.digit_color;
                            let mut digit_picker = Color32::from_rgb(digit[0], digit[1], digit[2]);
                            if ui.color_edit_button_srgba(&mut digit_picker).on_hover_text("Цвет значений на цифровых плитках.").changed() {
                                self.draft.device.digit_color = [digit_picker.r(), digit_picker.g(), digit_picker.b()];
                                self.dirty = true;
                                self.tex_dirty = true;
                            }
                        });
                    });
                    form_row(ui, "Цвет полосы", |ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let bar = self.draft.device.bar_color;
                            let mut bar_picker = Color32::from_rgb(bar[0], bar[1], bar[2]);
                            if ui.color_edit_button_srgba(&mut bar_picker).on_hover_text("Цвет полос и колец без градиента.").changed() {
                                self.draft.device.bar_color = [bar_picker.r(), bar_picker.g(), bar_picker.b()];
                                self.dirty = true;
                                self.tex_dirty = true;
                            }
                        });
                    });
                });
                settings_group(ui, "Экран", |ui| {
                    form_row(ui, "Частота обновления", |ui| {
                        if slider_row_u32(ui, &mut self.draft.device.refresh_hz, 1..=60, " Гц") { self.dirty = true; }
                    });
                });
                settings_group(ui, "Система", |ui| {
                    let autostart = self.draft.app.autostart;
                    if switch_row(ui, "Запускать вместе с Windows", autostart)
                        .on_hover_text("Запускать akp-deck при входе в Windows. Может появиться запрос UAC.")
                        .clicked()
                    {
                        let next = !autostart;
                        self.draft.app.autostart = next;
                        if let Err(error) = (self.apply_autostart)(next) {
                            self.save_error = Some(format!("Автозапуск: {error}"));
                        }
                        self.dirty = true;
                    }
                });
                settings_group(ui, "Мониторинг", |ui| {
                    form_row(ui, "Интервал опроса", |ui| {
                        if slider_row_u64(ui, &mut self.draft.monitor.interval_ms, 250..=10_000, " мс", true) { self.dirty = true; }
                    });
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new("Пороги градиента").size(13.0).color(palette().text))
                        .on_hover_text("Только для мониторинга: зелёный, оранжевый и красный пороги.");
                    egui::ScrollArea::vertical().id_salt("gradient_scroll").max_height(220.0).show(ui, |ui| {
                        for metric in Metric::ALL.into_iter().filter(|metric| metric.supports_gradient()) {
                            let entry = self.draft.monitor.gradients.iter().find(|item| item.metric == metric).map(|item| item.gradient)
                                .unwrap_or_else(|| config::default_gradient(metric));
                            let mut green = entry.green;
                            let mut orange = entry.orange;
                            let mut red = entry.red;
                            ui.label(egui::RichText::new(metric.label()).size(13.0).color(palette().text));
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("G").size(11.0).color(palette().green_text));
                                let mut changed = ui.add(egui::DragValue::new(&mut green).speed(0.5).range(0.0..=200.0)).changed();
                                ui.label(egui::RichText::new("O").size(11.0).color(palette().amber_text));
                                changed |= ui.add(egui::DragValue::new(&mut orange).speed(0.5).range(0.0..=200.0)).changed();
                                ui.label(egui::RichText::new("R").size(11.0).color(palette().red_text));
                                changed |= ui.add(egui::DragValue::new(&mut red).speed(0.5).range(0.0..=200.0)).changed();
                                if changed {
                                    if let Some(item) = self.draft.monitor.gradients.iter_mut().find(|item| item.metric == metric) {
                                        item.gradient = config::Gradient { green, orange, red };
                                    } else {
                                        self.draft.monitor.gradients.push(config::MetricGradient {
                                            metric,
                                            gradient: config::Gradient { green, orange, red },
                                        });
                                    }
                                    self.dirty = true;
                                    self.tex_dirty = true;
                                }
                            });
                            ui.add_space(4.0);
                        }
                    });
                });
                ui.add_space(16.0);
                if ui.add_sized([ui.available_width(), 32.0], egui::Button::new(egui::RichText::new("Вернуть значения по умолчанию").size(13.0).color(palette().text))).clicked() {
                    self.draft = Config::default(); self.selected_scene = 0; self.selected_page = 0; self.dirty = true; self.tex_dirty = true; self.style_key = None;
                }
            }
            SettingsTab::Mixers => self.mixers_tab(ui),
            SettingsTab::Log => {
                let log = self.shared.lock().map(|s| s.log.iter().rev().take(120).cloned().collect::<Vec<_>>()).unwrap_or_default();
                egui::Frame::new().fill(palette().field_bg).stroke(Stroke::new(1.0, palette().border)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(16)).show(ui, |ui| {
                    egui::ScrollArea::vertical().id_salt("log_scroll").max_height(360.0).auto_shrink([false, true]).show(ui, |ui| {
                        if log.is_empty() { ui.label(egui::RichText::new("Журнал пока пуст.").size(13.0).color(palette().text)); }
                        for line in &log { ui.label(egui::RichText::new(line).size(11.0).monospace().color(palette().muted)); }
                    });
                });
            }
        }
    }

    fn mixers_tab(&mut self, ui: &mut egui::Ui) {
        setting_title(ui, "Все микшеры", "Список всех когда-либо увиденных аудиосессий. Скрытые не доступны в выпадающем списке и игнорируются динамическим захватом.");
        ui.add_space(8.0);
        let live: HashSet<String> = {
            let audio = self.shared.lock().ok().map(|s| Arc::clone(&s.audio));
            audio.and_then(|audio| audio.lock().ok().map(|state| state.sessions.iter().map(|s| s.app.clone()).collect())).unwrap_or_default()
        };
        if self.draft.audio.mixers.is_empty() {
            ui.label(egui::RichText::new("Пока нет известных микшеров. Они появятся, когда Windows отдаст аудиосессии.").size(13.0).color(palette().text));
            return;
        }
        egui::ScrollArea::vertical().id_salt("mixers_scroll").max_height(420.0).show(ui, |ui| {
            let mixers = self.draft.audio.mixers.clone();
            for entry in mixers {
                egui::Frame::new().fill(palette().card).stroke(Stroke::new(1.0, palette().border)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(16)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if let Some(icon) = self.audio_icon_textures.get(&entry.app) {
                            ui.add(egui::Image::new((icon.id(), Vec2::splat(22.0))));
                        }
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new(if entry.name.is_empty() { entry.app.clone() } else { entry.name.clone() }).size(13.0).color(palette().text));
                            ui.label(egui::RichText::new(format!("{}{}", entry.app, if live.contains(&entry.app) { " · активен" } else { " · нет сессии" })).size(11.0).color(palette().faint));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let hidden = entry.hidden;
                            let label = if hidden { "Показать" } else { "Скрыть" };
                            let tip = if hidden {
                                "Микшер скрыт: не в списке и не для динамического захвата"
                            } else {
                                "Скрыть из списка и динамического захвата"
                            };
                            if ui.add(egui::Button::new(egui::RichText::new(label).size(13.0).color(if hidden { palette().amber_text } else { palette().text })).fill(palette().card)).on_hover_text(tip).clicked() {
                                if self.draft.audio.set_hidden(&entry.app, !hidden) {
                                    self.dirty = true;
                                    self.tex_dirty = true;
                                    self.last_dynamic_at = Instant::now() - Duration::from_secs(5);
                                }
                            }
                        });
                    });
                });
                ui.add_space(8.0);
            }
        });
    }

    /// Свои цвета плитки: галочка включает цвет цифр и полосы вместо общих.
    fn tile_colors_editor(&mut self, ui: &mut egui::Ui, for_metric: bool, metric: Metric) {
        ui.add_space(16.0);
        section_label(ui, "Цвета");
        let colors = match self.selected {
            Some(Selection::Key(index)) => self.key_cfg(index).map(|key| *key.colors()),
            Some(Selection::Zone(index)) => self.page().and_then(|p| p.zones.iter().find(|z| z.index == index)).map(|z| z.colors),
            _ => None,
        };
        let Some(colors) = colors else { return };
        let mut custom = colors.digit.is_some() || colors.bar.is_some();
        if ui.checkbox(&mut custom, "Свои цвета для этой плитки").changed() {
            let next = if custom {
                TileColors {
                    bg: colors.bg,
                    digit: Some(self.draft.device.digit_color),
                    bar: Some(self.draft.device.bar_color),
                    gradient: colors.gradient,
                }
            } else {
                TileColors { bg: colors.bg, digit: None, bar: None, gradient: colors.gradient }
            };
            self.write_tile_colors(next);
        }
        if custom {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label("Цифры");
                let mut digit = Color32::from_rgb(colors.digit.unwrap_or(self.draft.device.digit_color)[0], colors.digit.unwrap_or(self.draft.device.digit_color)[1], colors.digit.unwrap_or(self.draft.device.digit_color)[2]);
                if ui.color_edit_button_srgba(&mut digit).changed() {
                    let mut next = colors;
                    next.digit = Some([digit.r(), digit.g(), digit.b()]);
                    self.write_tile_colors(next);
                }
                ui.add_space(16.0);
                ui.label("Полоса");
                let mut bar = Color32::from_rgb(colors.bar.unwrap_or(self.draft.device.bar_color)[0], colors.bar.unwrap_or(self.draft.device.bar_color)[1], colors.bar.unwrap_or(self.draft.device.bar_color)[2]);
                if ui.color_edit_button_srgba(&mut bar).changed() {
                    let mut next = colors;
                    next.bar = Some([bar.r(), bar.g(), bar.b()]);
                    self.write_tile_colors(next);
                }
            });
        }
        if for_metric && metric.supports_gradient() {
            ui.add_space(8.0);
            let mut use_grad = colors.gradient.is_some();
            if ui.checkbox(&mut use_grad, "Свой градиент метрики").changed() {
                let mut next = colors;
                next.gradient = if use_grad {
                    Some(self.draft.monitor.gradient(metric).unwrap_or_else(|| config::default_gradient(metric)))
                } else {
                    None
                };
                self.write_tile_colors(next);
            }
            if let Some(mut gradient) = colors.gradient {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("G").size(11.0).color(palette().green_text));
                    let mut changed = ui.add(egui::DragValue::new(&mut gradient.green).speed(0.5).range(0.0..=200.0)).changed();
                    ui.label(egui::RichText::new("O").size(11.0).color(palette().amber_text));
                    changed |= ui.add(egui::DragValue::new(&mut gradient.orange).speed(0.5).range(0.0..=200.0)).changed();
                    ui.label(egui::RichText::new("R").size(11.0).color(palette().red_text));
                    changed |= ui.add(egui::DragValue::new(&mut gradient.red).speed(0.5).range(0.0..=200.0)).changed();
                    if changed {
                        let mut next = colors;
                        next.gradient = Some(gradient);
                        self.write_tile_colors(next);
                    }
                });
            }
        }
    }

    fn write_tile_colors(&mut self, colors: TileColors) {
        match self.selected {
            Some(Selection::Key(index)) => {
                if let Some(key) = self.key_cfg_mut(index) {
                    *key.colors_mut() = colors;
                }
            }
            Some(Selection::Zone(index)) => {
                if let Some(zone) = self.page_mut().and_then(|p| p.zones.iter_mut().find(|z| z.index == index)) {
                    zone.colors = colors;
                }
            }
            _ => {}
        }
        self.dirty = true;
        self.tex_dirty = true;
    }

    pub(super) fn settings_column(&mut self, ui: &mut egui::Ui) {
        egui::Frame::new().fill(palette().bg).inner_margin(Margin::same(20)).show(ui, |ui| {
            let column = ui.available_width().min(520.0);
            let side = ((ui.available_width() - column) * 0.5).max(0.0);
            ui.horizontal(|ui| {
                ui.add_space(side);
                ui.vertical(|ui| {
                    ui.set_min_width(column);
                    ui.set_max_width(column);
                    ui.label(screen_title("Настройки"));
                    ui.add_space(8.0);
                    egui::ScrollArea::vertical()
                        .id_salt("settings_column")
                        .max_height(ui.available_height())
                        .show(ui, |ui| {
                            ui.spacing_mut().slider_width = (ui.available_width() - 168.0).max(120.0);
                            self.device_inspector(ui);
                        });
                });
            });
        });
    }

    pub(super) fn delete_modal(&mut self, ui: &mut egui::Ui) {
        if let Some(target) = self.confirm_delete {
            let (title, body) = match target {
                DeleteTarget::Key(index) => (
                    format!("Удалить назначение клавиши {index}?"),
                    "Кнопка на устройстве останется пустой.".to_string(),
                ),
                DeleteTarget::Zone(index) => (
                    format!("Удалить назначение зоны {index}?"),
                    "Сенсор на устройстве останется пустым.".to_string(),
                ),
                DeleteTarget::Page(index) => {
                    let name = self.pages().get(index).map(|page| page.name.clone()).unwrap_or_else(|| format!("Страница {}", index + 1));
                    (format!("Удалить страницу «{name}»?"), "Кнопки и сенсоры этой страницы будут стёрты.".to_string())
                }
                DeleteTarget::Scene(index) => {
                    let name = self.draft.scenes.get(index).map(|scene| scene.name.clone()).unwrap_or_else(|| format!("Сцена {}", index + 1));
                    (format!("Удалить сцену «{name}»?"), "Страницы этой сцены будут стёрты.".to_string())
                }
            };
            let confirm = egui::Modal::new(ui.make_persistent_id("confirm-delete-modal"))
                .frame(egui::Frame::new().fill(palette().panel).stroke(Stroke::new(1.0, palette().border)).corner_radius(CornerRadius::same(16)).inner_margin(Margin::same(20)))
                .show(ui.ctx(), |ui| {
                ui.set_width(360.0);
                ui.label(screen_title(title));
                ui.add_space(8.0);
                ui.label(egui::RichText::new(body).size(13.0).color(palette().text));
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    if ui.add(egui::Button::new(egui::RichText::new("Удалить").size(13.0).color(palette().red_text)).fill(palette().card).stroke(Stroke::new(1.0, palette().red))).clicked() {
                        match target {
                            DeleteTarget::Key(index) => { if let Some(page) = self.page_mut() { page.keys.retain(|key| key.index() != index); } self.library_tab = LibraryTab::Button; self.selected = Some(Selection::Library); },
                            DeleteTarget::Zone(index) => { if let Some(page) = self.page_mut() { page.zones.retain(|zone| zone.index != index); for encoder in &mut page.encoders { if encoder.sensor_index == Some(index) { encoder.sensor_index = None; } } } self.library_tab = LibraryTab::Sensor; self.selected = Some(Selection::Library); },
                            DeleteTarget::Page(index) => { let mut new_len = None; if let Some(pages) = self.pages_mut() { if index > 0 && index < pages.len() { pages.remove(index); new_len = Some(pages.len()); } } if let Some(len) = new_len { self.selected_page = self.selected_page.min(len.saturating_sub(1)); } },
                            DeleteTarget::Scene(index) => if self.draft.scenes.len() > 1 && index < self.draft.scenes.len() { self.draft.scenes.remove(index); if self.selected_scene == index { self.selected_scene = self.selected_scene.min(self.draft.scenes.len() - 1); } else if self.selected_scene > index { self.selected_scene -= 1; } self.draft.active_scene = self.selected_scene; self.selected_page = 0; self.selected = Some(Selection::Library); },
                        }
                        self.confirm_delete = None; self.dirty = true; self.tex_dirty = true;
                    }
                    if ui.button("Отмена").clicked() { self.confirm_delete = None; }
                });
            });
            if confirm.should_close() { self.confirm_delete = None; }
        }
    }
}
