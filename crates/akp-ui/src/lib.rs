//! Окно конфигурации (egui/eframe).
//!
//! Устроено как «зеркало» устройства: 2×5 плиток клавиш и полоса из четырёх
//! зон стрипа рисуются тем же [`Renderer`], что и идущие на устройство
//! картинки, поэтому значения в окне совпадают с экраном панели в реальном
//! времени.
//!
//! Настройка ячейки открывается выдвижной панелью справа и только по клику
//! на плитку (или на крутилку под зоной). Правки попадают в черновик,
//! «Применить» пишет `config.toml` — цикл устройства подхватывает файл сам.

mod device;
mod inspector;
mod sidebar;
mod theme;
mod widgets;

pub use theme::setup;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui;
use egui::{Margin, TextureHandle, TextureOptions};
use image::Rgb;

use akp_core::config::{self, Config, KeyCfg, Metric, Page, Style, TileColors, UiTheme, ZoneCfg};
use akp_core::Snapshot;
use akp_render::{Renderer, TilePalette, KEY_W, ZONE_H, ZONE_W};
use akp_core::{AudioState, Shared};

use theme::{install_theme, palette, set_palette_theme};
use widgets::{put_texture, snapshot_hash};

/// Пауза после последнего нажатия клавиши в поле ввода перед сохранением конфига.
const APPLY_DELAY: Duration = Duration::from_millis(400);

// ---------------------------------------------------------------------------
// Состояние окна
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Selection {
    Key(u8),
    Zone(u8),
    Encoder(u8),
    /// Свайпы влево/вправо по тач-стрипу.
    StripSwipe,
    Device,
    Library,
}
#[derive(Clone, Copy)]
enum DeleteTarget { Key(u8), Zone(u8), Page(usize), Scene(usize) }
#[derive(Clone, Copy)]
struct SceneDrag(usize);
#[derive(Clone, Copy)]
struct PageDrag(usize);
#[derive(Clone, Copy)]
enum CellDrag { Key(u8), Zone(u8) }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LibraryTab { Button, Sensor }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SettingsTab { General, Mixers, Log }

#[derive(Clone)]
enum ComponentPayload {
    Key(KeyTemplate),
    SensorAppVolume,
    SensorMetric(Metric),
}

#[derive(Clone)]
enum KeyTemplate {
    Metric(Metric),
    NextPage,
    Launch,
    Hotkey,
    Media,
}

struct CachedTex {
    hash: u64,
    texture: TextureHandle,
}

#[derive(Default)]
struct Tiles {
    key: [Option<CachedTex>; 10],
    zone: [Option<CachedTex>; 4],
}

fn ignore_autostart(_: bool) -> Result<(), String> {
    Ok(())
}

pub struct ConfigApp {
    shared: Arc<Mutex<Shared>>,
    /// Запись автозапуска. Ставит склейка, окно само реестр не трогает.
    apply_autostart: fn(bool) -> Result<(), String>,
    draft: Config,
    saved_config: Config,
    undo_stack: Vec<Config>,
    selected_scene: usize,
    selected_page: usize,
    dirty: bool,
    save_error: Option<String>,
    renderer: Option<Renderer>,
    tiles: Tiles,
    style_previews: [Option<CachedTex>; 3],
    style_key: Option<(Metric, u64)>,
    /// Устройство заряда для кэша превью оформления.
    style_battery_tag: Option<String>,
    selected: Option<Selection>,
    inspector_open: bool,
    tex_dirty: bool,
    last_snap_hash: u64,
    library_tab: LibraryTab,
    confirm_delete: Option<DeleteTarget>,
    renaming_page: Option<usize>,
    renaming_scene: Option<usize>,
    global_settings: bool,
    settings_tab: SettingsTab,
    audio_icon_textures: HashMap<String, TextureHandle>,
    cell_drop_handled: bool,
    /// Когда сохранить изменения, набранные с клавиатуры.
    apply_at: Option<Instant>,
    /// Окно спрятано в трей.
    hidden: bool,
    /// Трей попросил завершить приложение: закрытие больше не отменяем.
    quitting: bool,
    /// Последний проход динамического захвата в окне.
    last_dynamic_at: Instant,
}

impl ConfigApp {
    pub fn new(shared: Arc<Mutex<Shared>>) -> Self {
        let (draft, selected_scene, selected_page) = shared
            .lock()
            .map(|s| (s.config.clone(), s.active_scene, s.active_page))
            .unwrap_or_else(|p| {
                let s = p.into_inner();
                (s.config.clone(), s.active_scene, s.active_page)
            });

        let renderer = match Renderer::new() {
            Ok(r) => Some(r),
            Err(e) => {
                eprintln!("[ui] превью недоступно: {e}");
                None
            }
        };
        let selected_scene = selected_scene.min(draft.scenes.len().saturating_sub(1));
        let selected_page = selected_page.min(draft.scenes.get(selected_scene)
            .map(|scene| scene.pages.len().saturating_sub(1)).unwrap_or(0));
        let saved_config = draft.clone();
        set_palette_theme(draft.app.theme);

        Self {
            shared,
            apply_autostart: ignore_autostart,
            draft,
            saved_config,
            undo_stack: Vec::new(),
            selected_scene,
            selected_page,
            dirty: false,
            save_error: None,
            renderer,
            tiles: Tiles::default(),
            style_previews: std::array::from_fn(|_| None),
            style_key: None,
            style_battery_tag: None,
            selected: None,
            inspector_open: false,
            tex_dirty: true,
            last_snap_hash: 0,
            library_tab: LibraryTab::Button,
            confirm_delete: None,
            renaming_page: None,
            renaming_scene: None,
            global_settings: false,
            settings_tab: SettingsTab::General,
            audio_icon_textures: HashMap::new(),
            cell_drop_handled: false,
            apply_at: None,
            hidden: false,
            quitting: false,
            last_dynamic_at: Instant::now() - Duration::from_secs(5),
        }
    }

    // -- общие действия ----------------------------------------------------

    /// Куда писать флаг автозапуска. Вызывает программа, не окно.
    pub fn set_autostart(&mut self, apply: fn(bool) -> Result<(), String>) {
        self.apply_autostart = apply;
    }

    /// Открывает настройки клавиши сразу при запуске (для офлайн-превью).
    #[allow(dead_code)]
    pub fn preview_open_key(&mut self, index: u8) {
        self.selected = Some(Selection::Key(index));
        self.inspector_open = true;
    }

    fn apply(&mut self) {
        if !self.dirty { return; }
        if let Err(error) = config::try_save(&self.draft) {
            self.save_error = Some(format!("Не удалось сохранить настройки: {error}"));
            return;
        }
        self.undo_stack.push(self.saved_config.clone());
        if self.undo_stack.len() > 64 { self.undo_stack.remove(0); }
        if let Ok(mut shared) = self.shared.lock() {
            shared.config = self.draft.clone();
            shared.active_scene = self.selected_scene;
            shared.active_page = self.selected_page.min(self.pages().len().saturating_sub(1));
            shared.config_revision = shared.config_revision.wrapping_add(1);
            shared.config_error = None;
            shared.push_log("конфигурация применена".to_string());
        }
        self.saved_config = self.draft.clone();
        self.save_error = None;
        self.dirty = false;
        self.apply_at = None;
    }

    fn set_app_theme(&mut self, theme: UiTheme) {
        if self.draft.app.theme == theme {
            return;
        }
        self.draft.app.theme = theme;
        self.dirty = true;
    }

    fn undo(&mut self) {
        let Some(previous) = self.undo_stack.pop() else { return; };
        if let Err(error) = config::try_save(&previous) {
            self.save_error = Some(format!("Не удалось отменить изменение: {error}"));
            self.undo_stack.push(previous);
            return;
        }
        self.draft = previous.clone();
        self.saved_config = previous.clone();
        self.selected_scene = previous.active_scene.min(previous.scenes.len().saturating_sub(1));
        self.selected_page = self.selected_page.min(self.pages().len().saturating_sub(1));
        self.tex_dirty = true;
        self.dirty = false;
        if let Ok(mut shared) = self.shared.lock() {
            shared.config = previous;
            shared.active_scene = self.selected_scene;
            shared.active_page = self.selected_page;
            shared.config_revision = shared.config_revision.wrapping_add(1);
            shared.push_log("изменение отменено".to_string());
        }
    }

    /// Обрабатывает просьбы трея и прячет окно вместо закрытия.
    /// Возвращает `true`, пока окно спрятано и рисовать его не нужно.
    fn handle_tray(&mut self, ctx: &egui::Context) -> bool {
        let (hide_to_tray, show, quit) = {
            let mut shared = match self.shared.lock() {
                Ok(shared) => shared,
                Err(poisoned) => poisoned.into_inner(),
            };
            (shared.hide_to_tray, std::mem::take(&mut shared.tray_show), std::mem::take(&mut shared.tray_quit))
        };
        if quit {
            self.quitting = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if show && !self.quitting {
            self.hidden = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        if hide_to_tray && !self.quitting && ctx.input(|input| input.viewport().close_requested()) {
            self.apply();
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            self.hidden = true;
        }
        self.hidden
    }

    fn discard(&mut self) {
        if let Ok(shared) = self.shared.lock() {
            self.draft = shared.config.clone();
            self.selected_scene = shared.active_scene.min(self.draft.scenes.len().saturating_sub(1));
            self.draft.active_scene = self.selected_scene;
            self.selected_page = shared.active_page.min(self.pages().len().saturating_sub(1));
        }
        self.dirty = false;
        self.tex_dirty = true;
        self.style_key = None;
    }

    fn touch(&mut self, resp: &egui::Response) {
        if resp.changed() {
            self.dirty = true;
            self.tex_dirty = true;
        }
    }

    fn open_cell(&mut self, selection: Selection) {
        self.selected = Some(selection);
        self.inspector_open = true;
        self.global_settings = false;
    }

    // -- конфиг ------------------------------------------------------------

    fn page(&self) -> Option<&akp_core::config::Page> {
        self.pages().get(self.selected_page)
    }

    fn pages(&self) -> &[Page] {
        self.draft.active_pages()
    }

    fn pages_mut(&mut self) -> Option<&mut Vec<Page>> {
        self.draft.active_scene_mut().map(|scene| &mut scene.pages)
    }

    fn page_mut(&mut self) -> Option<&mut Page> {
        let index = self.selected_page;
        self.pages_mut()?.get_mut(index)
    }

    fn key_cfg(&self, index: u8) -> Option<&KeyCfg> {
        self.page()?.keys.iter().find(|k| k.index() == index)
    }

    fn key_cfg_mut(&mut self, index: u8) -> Option<&mut KeyCfg> {
        self.page_mut()?
            .keys
            .iter_mut()
            .find(|k| k.index() == index)
    }

    fn ensure_key(&mut self, index: u8) {
        let page = match self.page_mut() {
            Some(p) => p,
            None => return,
        };
        if page.keys.iter().any(|k| k.index() == index) {
            return;
        }
        page.keys.push(KeyCfg::Metric {
            index,
            metric: Metric::CpuLoad,
            style: Style::Value,
            interval_ms: None,
            battery_device: None,
            dynamic: false,
            battery_icon: None,
            on_press: akp_core::config::TileAction::NoAction,
            colors: TileColors::default(),
        });
        page.keys.sort_by_key(|k| k.index());
        self.dirty = true;
        self.tex_dirty = true;
    }

    fn ensure_zone(&mut self, index: u8) {
        let page = match self.page_mut() {
            Some(p) => p,
            None => return,
        };
        if page.zones.iter().any(|z| z.index == index) {
            return;
        }
        page.zones.push(ZoneCfg {
            index,
            title: format!("VOL {index}"),
            metric: None,
            style: Style::Value,
            app: None,
            app_path: None,
            dynamic: false,
            step_percent: 5,
            press_action: akp_core::config::EncoderPressAction::MuteApplication,
            tap_action: akp_core::config::TileAction::NoAction,
            battery_device: None,
            battery_icon: None,
            colors: TileColors::default(),
        });
        page.zones.sort_by_key(|z| z.index);
        self.dirty = true;
        self.tex_dirty = true;
    }

    // -- текстуры ----------------------------------------------------------

    fn refresh_tiles(
        &mut self,
        ctx: &egui::Context,
        snapshot: &Snapshot,
        volumes: [i32; 4],
        muted: [bool; 4],
        audio: &AudioState,
    ) -> bool {
        let hash = snapshot_hash(snapshot, volumes, muted, audio);
        if !self.tex_dirty && hash == self.last_snap_hash {
            return false;
        }
        self.tex_dirty = false;
        self.last_snap_hash = hash;
        self.style_key = None;

        let Some(renderer) = &self.renderer else {
            return false;
        };
        let Some(page) = self.pages().get(self.selected_page).cloned() else {
            return false;
        };

        for slot in 1..=10u8 {
            let img = match page.keys.iter().find(|k| k.index() == slot) {
                Some(KeyCfg::Metric { metric, style, colors, battery_device, battery_icon, .. }) => {
                    let palette = TilePalette::resolve(&self.draft, colors, Some(*metric));
                    renderer.key_tile(*metric, *style, snapshot, palette, battery_device.as_deref(), *battery_icon)
                }
                Some(key) => {
                    let palette = TilePalette::resolve(&self.draft, key.colors(), None);
                    match key {
                        KeyCfg::NextPage { .. } => renderer.arrow_tile(true, Rgb(palette.digit), palette.bg),
                        KeyCfg::PrevPage { .. } => renderer.arrow_tile(false, Rgb(palette.digit), palette.bg),
                        KeyCfg::NextScene { .. } => renderer.scene_tile(true, Rgb(palette.digit), palette.bg),
                        KeyCfg::PrevScene { .. } => renderer.scene_tile(false, Rgb(palette.digit), palette.bg),
                        KeyCfg::Launch { path, .. } => renderer.message_tile("ОТКРЫТЬ", path, Rgb(palette.digit), palette.bg),
                        KeyCfg::Hotkey { key, .. } => renderer.message_tile("КЛАВИША", key, Rgb(palette.digit), palette.bg),
                        KeyCfg::Media { action, .. } => renderer.message_tile("MEDIA", action.label(), Rgb(palette.digit), palette.bg),
                        KeyCfg::Metric { .. } => unreachable!(),
                    }
                }
                None => renderer.blank_tile(KEY_W, KEY_W, self.draft.device.bg_color),
            };
            put_texture(
                ctx,
                &mut self.tiles.key[slot as usize - 1],
                format!("tile-key-{slot}"),
                img,
            );
        }

        for slot in 1..=4u8 {
            let zone = page.zones.iter().find(|z| z.index == slot);
            let volume = volumes
                .get(slot as usize - 1)
                .copied()
                .unwrap_or(50);
            let is_muted = muted
                .get(slot as usize - 1)
                .copied()
                .unwrap_or(false);
            let img = match zone {
                Some(zone) if zone.has_content() => {
                    let palette = TilePalette::resolve(&self.draft, &zone.colors, zone.metric);
                    renderer.zone_tile(zone, snapshot, volume, is_muted, audio, palette)
                }
                _ => renderer.blank_tile(ZONE_W, ZONE_H, self.draft.device.bg_color),
            };
            put_texture(
                ctx,
                &mut self.tiles.zone[slot as usize - 1],
                format!("tile-zone-{slot}"),
                img,
            );
        }

        true
    }

    fn refresh_audio_icons(&mut self, ctx: &egui::Context, audio: &AudioState) {
        for (app, icon) in &audio.icons {
            if !self.audio_icon_textures.contains_key(app) {
                let size = [icon.width() as usize, icon.height() as usize];
                let color = egui::ColorImage::from_rgba_unmultiplied(size, icon.as_raw());
                self.audio_icon_textures.insert(app.clone(), ctx.load_texture(format!("audio-{app}"), color, TextureOptions::LINEAR));
            }
        }
    }

    fn ensure_style_previews(
        &mut self,
        ctx: &egui::Context,
        metric: Metric,
        snapshot: &Snapshot,
        battery_device: Option<&str>,
    ) {
        let key = (
            metric,
            snapshot_hash(snapshot, [0; 4], [false; 4], &AudioState::default()),
        );
        let cache_tag = battery_device.unwrap_or("").to_string();
        if self.style_key == Some(key) && self.style_battery_tag.as_deref() == Some(cache_tag.as_str())
        {
            return;
        }
        self.style_key = Some(key);
        self.style_battery_tag = Some(cache_tag);

        let Some(renderer) = &self.renderer else { return };
        let palette = TilePalette::resolve(&self.draft, &TileColors::default(), Some(metric));

        let mut preview_snap = snapshot.clone();
        let preview_battery = if metric == Metric::DeviceBattery {
            let id = battery_device
                .map(str::trim)
                .filter(|id| !id.is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| "__preview__".into());
            if !preview_snap.batteries.iter().any(|d| d.id == id) {
                preview_snap.batteries.push(akp_core::BatteryDevice {
                    id: id.clone(),
                    name: "DEVICE".into(),
                    kind: akp_core::BatteryKind::Mouse,
                    percent: Some(72),
                    charging: false,
                    connected: true,
                });
            }
            Some(id)
        } else {
            None
        };

        for (i, style) in Style::ALL.iter().enumerate() {
            let img = renderer.key_tile(
                metric,
                *style,
                &preview_snap,
                palette,
                preview_battery.as_deref(),
                None,
            );
            put_texture(
                ctx,
                &mut self.style_previews[i],
                format!("style-{i}"),
                img,
            );
        }
    }
}

impl eframe::App for ConfigApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        install_theme(ui.ctx(), self.draft.app.theme);
        if self.handle_tray(ui.ctx()) {
            return;
        }
        self.cell_drop_handled = false;
        let (snapshot_opt, volumes, muted, status, audio, active_page, config_error) = match self.shared.lock() {
            Ok(shared) => (
                shared.snapshot.clone(),
                shared.volumes,
                shared.muted,
                shared.status.clone(),
                Arc::clone(&shared.audio),
                shared.active_page,
                shared.config_error.clone(),
            ),
            Err(poisoned) => {
                let shared = poisoned.into_inner();
                (
                    shared.snapshot.clone(),
                    shared.volumes,
                    shared.muted,
                    shared.status.clone(),
                    Arc::clone(&shared.audio),
                    shared.active_page,
                    shared.config_error.clone(),
                )
            }
        };

        if !self.dirty && active_page < self.pages().len() && active_page != self.selected_page {
            self.selected_page = active_page;
            self.tex_dirty = true;
            self.style_key = None;
        }

        let audio_state = match audio.lock() {
            Ok(state) => state.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        self.refresh_audio_icons(ui.ctx(), &audio_state);

        // Подтягиваем живые сессии в список известных микшеров.
        let sessions: Vec<(&str, &str, &str)> = audio_state
            .sessions
            .iter()
            .map(|session| (session.app.as_str(), session.name.as_str(), session.exe_path.as_str()))
            .collect();
        let _ = self.draft.audio.merge_sessions(sessions.iter().copied());
        if !self.dirty {
            if let Ok(shared) = self.shared.lock() {
                // Скрытые флаги и динамические назначения с устройства.
                for entry in &shared.config.audio.mixers {
                    if let Some(local) = self.draft.audio.mixers.iter_mut().find(|item| item.app == entry.app) {
                        local.hidden = entry.hidden;
                    }
                }
                self.draft.scenes = shared.config.scenes.clone();
                self.saved_config.audio.mixers = self.draft.audio.mixers.clone();
                self.saved_config.scenes = self.draft.scenes.clone();
            }
        }
        if self.last_dynamic_at.elapsed() >= Duration::from_secs(5) {
            self.last_dynamic_at = Instant::now();
            if self.draft.resolve_dynamic_apps(sessions.iter().copied()) {
                self.tex_dirty = true;
                if !self.dirty {
                    if let Ok(mut shared) = self.shared.lock() {
                        shared.config.scenes = self.draft.scenes.clone();
                        shared.config.audio.mixers = self.draft.audio.mixers.clone();
                    }
                    self.saved_config.scenes = self.draft.scenes.clone();
                }
            }
        }

        let snapshot = snapshot_opt.clone().unwrap_or_default();
        self.refresh_tiles(ui.ctx(), &snapshot, volumes, muted, &audio_state);

        // Горячие клавиши.
        let (escape, apply_hotkey) = ui.ctx().input(|i| {
            (
                i.key_pressed(egui::Key::Escape),
                i.modifiers.command && i.key_pressed(egui::Key::S),
            )
        });
        if escape && self.global_settings {
            self.global_settings = false;
        } else if escape && self.inspector_open {
            self.inspector_open = false;
        }
        if apply_hotkey && self.dirty {
            self.apply();
        }

        let undo_hotkey = !ui.ctx().egui_wants_keyboard_input() && ui.ctx().input(|i| i.modifiers.command && i.key_pressed(egui::Key::Z));
        if undo_hotkey { self.undo(); }

        self.sidebar(ui, &config_error);

        if self.global_settings {
            self.settings_column(ui);
        } else {
            if self.inspector_open && self.selected.is_some() {
                egui::Panel::right("inspector")
                    .resizable(false)
                    .exact_size(360.0)
                    .show_separator_line(true)
                    .frame(
                        egui::Frame::new()
                            .fill(palette().panel)
                            .inner_margin(Margin::same(20)),
                    )
                    .show(ui, |ui| {
                        self.inspector(ui, &snapshot, volumes, muted, &audio_state, &status);
                    });
            }
            self.central(ui, snapshot_opt.as_ref(), volumes, muted);
        }
        self.delete_modal(ui);
        let pointer_held = ui.ctx().input(|input| input.pointer.button_down(egui::PointerButton::Primary));
        let pointer_released = ui.ctx().input(|input| input.pointer.button_released(egui::PointerButton::Primary));
        if pointer_released && !self.cell_drop_handled {
            if let Some(payload) = egui::DragAndDrop::payload::<CellDrag>(ui.ctx()) {
                self.confirm_delete = Some(match *payload { CellDrag::Key(index) => DeleteTarget::Key(index), CellDrag::Zone(index) => DeleteTarget::Zone(index) });
            }
        }
        let typing = ui.ctx().input(|input| input.events.iter().any(|event| matches!(event, egui::Event::Text(_) | egui::Event::Key { .. })));
        if self.dirty && typing { self.apply_at = Some(Instant::now() + APPLY_DELAY); }
        if self.dirty && !pointer_held && self.apply_at.is_none_or(|at| Instant::now() >= at) { self.apply(); }

        let repaint = match self.apply_at {
            Some(at) if self.dirty => at.saturating_duration_since(Instant::now()).min(Duration::from_millis(900)),
            _ => Duration::from_millis(900),
        };
        ui.ctx().request_repaint_after(repaint);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.apply();
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        palette().bg.to_normalized_gamma_f32()
    }
}
