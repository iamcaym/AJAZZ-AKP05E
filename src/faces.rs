//! Кадры клавиш и зон для страницы. Тот же Renderer, что заливает панель.
//! Поворот и JPEG остаются в цикле устройства.

use std::sync::{Mutex, OnceLock};

use akp_core::config::{Config, KeyCfg};
use akp_core::{AudioState, Shared, Snapshot};
use akp_render::{Renderer, TilePalette, KEY_H, KEY_W, ZONE_H, ZONE_W};
use image::{ImageEncoder, Rgb, RgbImage};
use serde_json::{json, Value};

struct Slot {
    hash: u64,
    png: Vec<u8>,
}

struct Faces {
    page: usize,
    keys: Vec<Slot>,
    zones: Vec<Slot>,
}

static FACES: Mutex<Option<Faces>> = Mutex::new(None);
static RENDERER: OnceLock<Option<Renderer>> = OnceLock::new();

pub fn refresh(shared: &std::sync::Arc<std::sync::Mutex<Shared>>) -> Value {
    let (cfg, page_index, snapshot, volumes, muted, audio) = {
        let state = shared.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let audio = state
            .audio
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .as_ref()
            .clone();
        (
            state.config.clone(),
            state.active_page,
            state.snapshot.clone().unwrap_or_default(),
            state.volumes,
            state.muted,
            audio,
        )
    };
    let next = draw(&cfg, page_index, &snapshot, volumes, muted, &audio);
    let hashes = hashes_of(&next);
    *FACES.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(next);
    hashes
}

pub fn png(kind: &str, index: usize) -> Option<Vec<u8>> {
    let guard = FACES.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let faces = guard.as_ref()?;
    let slot = match kind {
        "key" => faces.keys.get(index),
        "zone" => faces.zones.get(index),
        _ => None,
    }?;
    Some(slot.png.clone())
}

fn hashes_of(faces: &Faces) -> Value {
    json!({
        "page": faces.page,
        "keys": faces.keys.iter().map(|slot| slot.hash.to_string()).collect::<Vec<_>>(),
        "zones": faces.zones.iter().map(|slot| slot.hash.to_string()).collect::<Vec<_>>(),
    })
}

fn draw(
    cfg: &Config,
    page_index: usize,
    snapshot: &Snapshot,
    volumes: [i32; 4],
    muted: [bool; 4],
    audio: &AudioState,
) -> Faces {
    let page_index = page_index.min(cfg.active_pages().len().saturating_sub(1));
    let page = cfg.active_pages().get(page_index);
    let mut keys = Vec::with_capacity(10);
    let mut zones = Vec::with_capacity(4);
    let Some(renderer) = renderer() else {
        return Faces { page: page_index, keys, zones };
    };
    for slot in 1..=10u8 {
        let img = match page.and_then(|page| page.keys.iter().find(|key| key.index() == slot)) {
            Some(KeyCfg::Metric { metric, style, colors, battery_device, battery_icon, .. }) => {
                let palette = TilePalette::resolve(cfg, colors, Some(*metric));
                renderer.key_tile(*metric, *style, snapshot, palette, battery_device.as_deref(), *battery_icon)
            }
            Some(key) => {
                let palette = TilePalette::resolve(cfg, key.colors(), None);
                match key {
                    KeyCfg::NextPage { .. } => renderer.arrow_tile(true, Rgb(palette.digit), palette.bg),
                    KeyCfg::PrevPage { .. } => renderer.arrow_tile(false, Rgb(palette.digit), palette.bg),
                    KeyCfg::NextScene { .. } => renderer.scene_tile(true, Rgb(palette.digit), palette.bg),
                    KeyCfg::PrevScene { .. } => renderer.scene_tile(false, Rgb(palette.digit), palette.bg),
                    KeyCfg::Launch { path, .. } => renderer.message_tile("ОТКРЫТЬ", path, Rgb(palette.digit), palette.bg),
                    KeyCfg::Hotkey { key, .. } => renderer.message_tile("КЛАВИША", key, Rgb(palette.digit), palette.bg),
                    KeyCfg::Media { action, .. } => renderer.message_tile("MEDIA", action.label(), Rgb(palette.digit), palette.bg),
                    KeyCfg::Metric { .. } => renderer.blank_tile(KEY_W, KEY_H, palette.bg),
                }
            }
            None => renderer.blank_tile(KEY_W, KEY_H, cfg.device.bg_color),
        };
        keys.push(slot_of(img));
    }
    for slot in 1..=4u8 {
        let zone = page.and_then(|page| page.zones.iter().find(|zone| zone.index == slot));
        let volume = volumes.get(slot as usize - 1).copied().unwrap_or(50);
        let is_muted = muted.get(slot as usize - 1).copied().unwrap_or(false);
        let img = match zone {
            Some(zone) if zone.has_content() => {
                let palette = TilePalette::resolve(cfg, &zone.colors, zone.metric);
                renderer.zone_tile(zone, snapshot, volume, is_muted, audio, palette)
            }
            _ => renderer.blank_tile(ZONE_W, ZONE_H, cfg.device.bg_color),
        };
        zones.push(slot_of(img));
    }
    Faces { page: page_index, keys, zones }
}

fn slot_of(img: RgbImage) -> Slot {
    let hash = hash_image(&img);
    let previous = {
        let guard = FACES.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        guard.as_ref().and_then(|faces| {
            faces.keys.iter().chain(faces.zones.iter()).find(|slot| slot.hash == hash).map(|slot| slot.png.clone())
        })
    };
    Slot {
        hash,
        png: previous.unwrap_or_else(|| encode_png(&img)),
    }
}

fn renderer() -> Option<&'static Renderer> {
    RENDERER.get_or_init(|| Renderer::new().ok()).as_ref()
}

fn encode_png(img: &RgbImage) -> Vec<u8> {
    let mut bytes = Vec::new();
    let encoder = image::codecs::png::PngEncoder::new(&mut bytes);
    let _ = encoder.write_image(img.as_raw(), img.width(), img.height(), image::ExtendedColorType::Rgb8);
    bytes
}

fn hash_image(img: &RgbImage) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in img.as_raw() {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}
