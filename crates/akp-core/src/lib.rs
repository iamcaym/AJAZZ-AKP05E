//! Конфиг, снимок метрик и общее состояние. Без окна, HID и Windows.

pub mod config;
pub mod snapshot;
pub mod state;

pub use snapshot::{gib, BatteryDevice, BatteryKind, GpuInfo, Snapshot};
pub use state::{AudioState, SessionInfo, Shared};
