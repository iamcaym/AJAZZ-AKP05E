//! Снимок метрик и заряд устройств. Заполняет `akp-sensors`, читают окно и плитки.

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct GpuInfo {
    pub name: String,
    pub temp_c: Option<f32>,
    pub load: Option<f32>,
    pub mem_used: u64,
    pub mem_total: u64,
    pub fan_percent: Option<u32>,
    /// Плата целиком, ватты. Отдельного питания видеопамяти NVML не отдаёт.
    pub power_w: Option<f32>,
}

#[derive(Clone, Debug, Default)]
#[allow(dead_code)]
pub struct Snapshot {
    pub cpu_load: f32,
    pub cpu_temp: Option<f32>,
    /// Пакет CPU, ватты. Считается по RAPL.
    pub cpu_power: Option<f32>,
    /// DRAM, ватты. Есть на Intel, на AMD этого регистра нет.
    pub ram_power: Option<f32>,
    pub cpu_freq_mhz: u64,
    pub cpu_max_core_load: f32,
    pub cpu_thread_count: u32,
    pub ram_percent: f32,
    pub ram_used: u64,
    pub ram_total: u64,
    pub gpu: Option<GpuInfo>,
    pub disk_percent: Option<f32>,
    /// Активное время дисков, %, как в диспетчере задач.
    pub disk_activity: Option<f32>,
    pub disk_used: u64,
    pub disk_total: u64,
    pub net_down_bps: u64,
    pub net_up_bps: u64,
    pub uptime_secs: u64,
    pub clock: String,
    /// Заряд мышей / геймпадов / Bluetooth с Battery Service.
    pub batteries: Vec<BatteryDevice>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatteryKind {
    Mouse,
    Controller,
    Bluetooth,
}

impl BatteryKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Mouse => "Мышь / донгл",
            Self::Controller => "Геймпад",
            Self::Bluetooth => "Bluetooth",
        }
    }
}

#[derive(Clone, Debug)]
pub struct BatteryDevice {
    pub id: String,
    pub name: String,
    pub kind: BatteryKind,
    pub percent: Option<u8>,
    pub charging: bool,
    pub connected: bool,
}

const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

/// Байты в гибибайты с одним знаком.
pub fn gib(bytes: u64) -> f64 {
    bytes as f64 / GIB
}
