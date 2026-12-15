//! Температура кристалла CPU через драйвер PawnIO.
//!
//! Драйвер бесплатный (GPL). Мы его не линкуем: только DeviceIoControl,
//! это как раз исключение из лицензии. В драйвер грузятся официальные
//! модули IntelMSR и AMDFamily17 (LGPL), их подпись проверяет сам PawnIO.
//! Каталог `%LOCALAPPDATA%\akp-deck\pawnio`, в репозиторий бинарники не входят.
//!
//! Устройство открыто только администраторам, а окно у нас без повышения.
//! Поэтому читает отдельный процесс `akp-deck --pawnio-helper`: один запрос
//! UAC на запуск, дальше одно чтение в секунду и запись числа в файл.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, ERROR_SUCCESS, HANDLE};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
    OPEN_EXISTING,
};
use windows::Win32::System::IO::DeviceIoControl;
use windows::Win32::System::Registry::{RegCloseKey, RegOpenKeyExW, HKEY_LOCAL_MACHINE, KEY_READ};
use windows::Win32::System::Threading::{
    CreateMutexW, OpenMutexW, SYNCHRONIZATION_ACCESS_RIGHTS,
};

const MODULES_URL: &str =
    "https://github.com/namazso/PawnIO.Modules/releases/download/0.2.12/release_0_2_12.zip";
const MODULES_SHA: &str = "09698897ce19b92f1043a2e322cfcf0b1fe823e0b576971b178a65244fb0af9d";
const INTEL_SHA: &str = "30a5a302283de1e080dfee99e686eca91d7e53e911095cb91a320fb961f1ce12";
const AMD_SHA: &str = "dae74615761b78bdf064dfb3e136252ddcc6fc727d88f14738d0e5800d427a91";
const SETUP_URL: &str =
    "https://github.com/namazso/PawnIO.Setup/releases/download/2.2.0/PawnIO_setup.exe";
const SETUP_SHA: &str = "1f519a22e47187f70a1379a48ca604981c4f694f4e65b734aaa74a9fba3032";

/// CTL_CODE(41394, function, METHOD_BUFFERED, FILE_ANY_ACCESS).
const IOCTL_LOAD: u32 = (41394 << 16) | (0x821 << 2);
const IOCTL_EXEC: u32 = (41394 << 16) | (0x841 << 2);
const FN_NAME_LEN: usize = 32;

const MSR_THERM_STATUS: u64 = 0x19C;
const MSR_TEMPERATURE_TARGET: u64 = 0x1A2;
const MSR_PACKAGE_THERM_STATUS: u64 = 0x1B1;
/// AMD Family 17h+: THM_TCON_CUR_TMP.
const SMN_CUR_TEMP: u64 = 0x0005_9800;

const GENERIC_READ_WRITE: u32 = 0x8000_0000 | 0x4000_0000;
const SYNCHRONIZE: u32 = 0x0010_0000;
const MAIN_MUTEX: &str = "Local\\AkpDeck.Singleton.v3";
const HELPER_MUTEX: &str = "Local\\AkpDeck.PawnIoHelper";

static DIR: OnceLock<PathBuf> = OnceLock::new();
static IN_FLIGHT: AtomicBool = AtomicBool::new(false);
static GAVE_UP: AtomicBool = AtomicBool::new(false);
static PREPARE_FAILS: AtomicU32 = AtomicU32::new(0);
static LAST_TRY: Mutex<Option<Instant>> = Mutex::new(None);

/// Свежая температура из файла помощника. Нет файла или он старше 4 с: None.
pub(super) fn read_cached() -> Option<f32> {
    let path = base()?.join("cpu-temp");
    let modified = std::fs::metadata(&path).ok()?.modified().ok()?;
    if modified.elapsed().ok()? > Duration::from_secs(4) {
        return None;
    }
    let text = std::fs::read_to_string(path).ok()?;
    let temp: f32 = text.trim().parse().ok()?;
    (1.0..=130.0).contains(&temp).then_some(temp)
}

/// Пакет CPU и DRAM в ваттах. Файл пишет тот же помощник, свежесть 4 с.
/// Строки: CPU, затем DRAM. Прочерк значит, что регистра нет.
pub(super) fn read_power() -> (Option<f32>, Option<f32>) {
    let Some(base) = base() else {
        return (None, None);
    };
    let path = base.join("power");
    let Ok(modified) = std::fs::metadata(&path).and_then(|meta| meta.modified()) else {
        return (None, None);
    };
    if modified.elapsed().unwrap_or(Duration::from_secs(60)) > Duration::from_secs(4) {
        return (None, None);
    }
    let Ok(text) = std::fs::read_to_string(path) else {
        return (None, None);
    };
    let mut lines = text.lines();
    (parse_watts(lines.next()), parse_watts(lines.next()))
}

fn parse_watts(line: Option<&str>) -> Option<f32> {
    let value: f32 = line?.trim().parse().ok()?;
    (0.0..=500.0).contains(&value).then_some(value)
}

fn format_power(cpu: Option<f32>, ram: Option<f32>) -> String {
    fn cell(value: Option<f32>) -> String {
        value.map(|watts| format!("{watts:.1}")).unwrap_or_else(|| "-".into())
    }
    format!("{}\n{}\n", cell(cpu), cell(ram))
}

/// PawnIO в этом запуске уже не получится: отказ UAC, неподдерживаемый CPU
/// или помощник вышел, не отдав температуру.
pub(super) fn failed() -> bool {
    GAVE_UP.load(Ordering::Relaxed) || unsupported_marked()
}

/// Качает модули и при необходимости драйвер, затем поднимает помощника.
/// Повторный вызов ничего не делает, пока предыдущий ещё идёт.
pub(super) fn request_ensure() {
    if failed() || read_cached().is_some() || helper_running() {
        return;
    }
    if IN_FLIGHT.swap(true, Ordering::SeqCst) {
        return;
    }
    if LAST_TRY
        .lock()
        .ok()
        .and_then(|guard| *guard)
        .is_some_and(|at| at.elapsed() < Duration::from_secs(20))
    {
        IN_FLIGHT.store(false, Ordering::SeqCst);
        return;
    }
    if std::thread::Builder::new()
        .name("pawnio-ensure".into())
        .spawn(|| {
            if let Ok(mut guard) = LAST_TRY.lock() {
                *guard = Some(Instant::now());
            }
            ensure();
            IN_FLIGHT.store(false, Ordering::SeqCst);
        })
        .is_err()
    {
        IN_FLIGHT.store(false, Ordering::SeqCst);
    }
}

/// Точка входа `akp-deck --pawnio-helper <каталог>`. Без окна и без мьютекса приложения.
pub fn run_helper() {
    if let Some(dir) = std::env::args().nth(2) {
        let _ = DIR.set(PathBuf::from(dir));
    }
    let Some(dir) = base() else {
        return;
    };
    let Some(_guard) = helper_mutex() else {
        return;
    };
    if !wait_for_main() {
        return;
    }
    if !device_present() && install_driver(&dir).is_err() {
        let _ = std::fs::write(dir.join("error"), "v1\ninstall\n");
        return;
    }
    let Some(reader) = open_reader(&dir) else {
        let _ = std::fs::write(dir.join("error"), "v1\nunsupported\n");
        return;
    };
    let _ = std::fs::remove_file(dir.join("error"));
    let temp_path = dir.join("cpu-temp");
    let power_path = dir.join("power");
    let mut stopped_hwinfo = false;
    let mut power = PowerTrack::default();
    while main_alive() {
        if let Some(temp) = reader.sample() {
            let _ = std::fs::write(&temp_path, format!("{temp:.1}\n"));
            if !stopped_hwinfo {
                super::hwinfo::stop_installed();
                stopped_hwinfo = true;
            }
        }
        let (cpu, ram) = reader.power(&mut power);
        if cpu.is_some() || ram.is_some() {
            let _ = std::fs::write(&power_path, format_power(cpu, ram));
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}

fn ensure() {
    if unsupported_marked() {
        GAVE_UP.store(true, Ordering::Relaxed);
        return;
    }
    let Some(dir) = base() else {
        return;
    };
    if let Err(error) = prepare(&dir) {
        eprintln!("[monitor] PawnIO: {error}");
        if PREPARE_FAILS.fetch_add(1, Ordering::Relaxed) >= 2 {
            GAVE_UP.store(true, Ordering::Relaxed);
            eprintln!("[monitor] PawnIO не скачался, температура через HWiNFO");
        }
        return;
    }
    PREPARE_FAILS.store(0, Ordering::Relaxed);
    if read_cached().is_some() || helper_running() {
        return;
    }
    if let Err(error) = spawn_helper(&dir) {
        if error == "отменено" {
            GAVE_UP.store(true, Ordering::Relaxed);
            eprintln!("[monitor] PawnIO: права не выданы, температура через HWiNFO");
        } else {
            eprintln!("[monitor] PawnIO: {error}");
        }
        return;
    }
    for _ in 0..90 {
        if read_cached().is_some() {
            return;
        }
        if unsupported_marked() {
            GAVE_UP.store(true, Ordering::Relaxed);
            eprintln!("[monitor] этот процессор модули PawnIO не читают, температура через HWiNFO");
            return;
        }
        std::thread::sleep(Duration::from_secs(1));
        if !helper_running() {
            GAVE_UP.store(true, Ordering::Relaxed);
            eprintln!("[monitor] PawnIO не запустился, температура через HWiNFO");
            return;
        }
    }
}

fn prepare(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|error| format!("каталог: {error}"))?;
    if !modules_ready(dir) {
        download_modules(dir)?;
    }
    if !driver_registered() && !installer_ready(dir) {
        download_installer(dir)?;
    }
    Ok(())
}

fn download_modules(dir: &Path) -> Result<(), String> {
    let zip = dir.join("modules.zip");
    download(MODULES_URL, &zip)?;
    if file_sha256(&zip).as_deref() != Some(MODULES_SHA) {
        let _ = std::fs::remove_file(&zip);
        return Err("архив модулей PawnIO не совпал с контрольной суммой".into());
    }
    let status = silent_command(
        "tar.exe",
        &[
            "-xf",
            zip.to_str().ok_or("путь zip")?,
            "-C",
            dir.to_str().ok_or("путь каталога")?,
            "IntelMSR.bin",
            "AMDFamily17.bin",
        ],
    )?;
    let _ = std::fs::remove_file(&zip);
    if !status.success() || !modules_ready(dir) {
        return Err("не удалось распаковать модули PawnIO".into());
    }
    println!("[monitor] модули PawnIO проверены");
    Ok(())
}

fn download_installer(dir: &Path) -> Result<(), String> {
    let exe = dir.join("PawnIO_setup.exe");
    download(SETUP_URL, &exe)?;
    if file_sha256(&exe).as_deref() != Some(SETUP_SHA) {
        let _ = std::fs::remove_file(&exe);
        return Err("установщик PawnIO не совпал с контрольной суммой".into());
    }
    Ok(())
}

fn download(url: &str, dest: &Path) -> Result<(), String> {
    let dest_str = dest.to_str().ok_or("путь загрузки")?;
    println!("[monitor] скачиваю {url}");
    let status = silent_command(
        "curl.exe",
        &["-fsSL", "-L", "--retry", "2", url, "-o", dest_str],
    )?;
    if !status.success() {
        let _ = std::fs::remove_file(dest);
        return Err(format!("curl завершился с кодом {status}"));
    }
    Ok(())
}

fn install_driver(dir: &Path) -> Result<(), String> {
    let exe = dir.join("PawnIO_setup.exe");
    if !installer_ready(dir) {
        return Err("нет проверенного установщика PawnIO".into());
    }
    println!("[monitor] ставлю драйвер PawnIO");
    let status = silent_command(
        exe.to_str().ok_or("путь установщика")?,
        &["-install", "-silent"],
    )?;
    let code = status.code();
    // 3010: установщик просит перезагрузку, устройство может уже открываться.
    if code != Some(0) && code != Some(3010) {
        return Err(format!("установщик PawnIO завершился с кодом {status}"));
    }
    if device_present() {
        return Ok(());
    }
    Err("драйвер PawnIO не открылся".into())
}

fn spawn_helper(dir: &Path) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|error| format!("exe: {error}"))?;
    if elevated() {
        use std::os::windows::process::CommandExt;
        return Command::new(&exe)
            .arg("--pawnio-helper")
            .arg(dir)
            .creation_flags(0x0800_0000)
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("запуск: {error}"));
    }
    let params = format!("--pawnio-helper \"{}\"", dir.display());
    shell_execute_runas(&exe, dir, &params)
}

fn shell_execute_runas(exe: &Path, dir: &Path, params: &str) -> Result<(), String> {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
    use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;

    let exe_h = HSTRING::from(exe.as_os_str());
    let dir_h = HSTRING::from(dir.as_os_str());
    let params_h = HSTRING::from(params);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        hwnd: HWND::default(),
        lpVerb: w!("runas"),
        lpFile: PCWSTR(exe_h.as_ptr()),
        lpParameters: PCWSTR(params_h.as_ptr()),
        lpDirectory: PCWSTR(dir_h.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    unsafe {
        ShellExecuteExW(&mut info).map_err(|error| {
            if error.code().0 == 0x8007_04C7u32 as i32 {
                return "отменено".into();
            }
            format!("ShellExecuteEx: {error}")
        })?;
        if !info.hProcess.is_invalid() {
            let _ = CloseHandle(info.hProcess);
        }
    }
    Ok(())
}

fn modules_ready(dir: &Path) -> bool {
    file_sha256(&dir.join("IntelMSR.bin")).as_deref() == Some(INTEL_SHA)
        && file_sha256(&dir.join("AMDFamily17.bin")).as_deref() == Some(AMD_SHA)
}

fn installer_ready(dir: &Path) -> bool {
    file_sha256(&dir.join("PawnIO_setup.exe")).as_deref() == Some(SETUP_SHA)
}

fn unsupported_marked() -> bool {
    let Some(dir) = base() else {
        return false;
    };
    std::fs::read_to_string(dir.join("error"))
        .ok()
        .is_some_and(|text| text.starts_with("v1\nunsupported"))
}

fn file_sha256(path: &Path) -> Option<String> {
    let path = path.to_str()?;
    let output = silent_output("certutil.exe", &["-hashfile", path, "SHA256"]).ok()?;
    hash_line(&String::from_utf8_lossy(&output))
}

fn hash_line(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim)
        .find(|line| line.len() == 64 && line.chars().all(|ch| ch.is_ascii_hexdigit()))
        .map(|line| line.to_ascii_lowercase())
}

fn driver_registered() -> bool {
    unsafe {
        let mut key = Default::default();
        let opened = RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            w!("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\PawnIO"),
            Some(0),
            KEY_READ,
            &mut key,
        ) == ERROR_SUCCESS;
        if opened {
            let _ = RegCloseKey(key);
        }
        opened
    }
}

fn elevated() -> bool {
    unsafe { windows::Win32::UI::Shell::IsUserAnAdmin().as_bool() }
}

fn base() -> Option<PathBuf> {
    if let Some(dir) = DIR.get() {
        return Some(dir.clone());
    }
    let root = std::env::var_os("LOCALAPPDATA")?;
    Some(PathBuf::from(root).join("akp-deck").join("pawnio"))
}

fn helper_running() -> bool {
    open_mutex(HELPER_MUTEX).is_some()
}

fn main_alive() -> bool {
    if open_mutex(MAIN_MUTEX).is_some() {
        return true;
    }
    // Мьютекс есть, но у повышенного процесса нет права его открыть.
    unsafe {
        OpenMutexW(
            SYNCHRONIZATION_ACCESS_RIGHTS(SYNCHRONIZE),
            false,
            &HSTRING::from(MAIN_MUTEX),
        )
            .err()
            .is_some_and(|error| error.code().0 == 0x8007_0005u32 as i32)
    }
}

fn wait_for_main() -> bool {
    for _ in 0..40 {
        if main_alive() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    false
}

fn helper_mutex() -> Option<HANDLE> {
    unsafe {
        let mutex = CreateMutexW(None, false, &HSTRING::from(HELPER_MUTEX)).ok()?;
        if last_error() == ERROR_ALREADY_EXISTS {
            let _ = CloseHandle(mutex);
            return None;
        }
        Some(mutex)
    }
}

fn last_error() -> windows::Win32::Foundation::WIN32_ERROR {
    unsafe { windows::Win32::Foundation::GetLastError() }
}

fn open_mutex(name: &str) -> Option<HANDLE> {
    unsafe {
        OpenMutexW(SYNCHRONIZATION_ACCESS_RIGHTS(SYNCHRONIZE), false, &HSTRING::from(name))
            .ok()
            .inspect(|handle| {
                let _ = CloseHandle(*handle);
            })
    }
}

enum Kind {
    Intel,
    Amd,
}

struct Reader {
    handle: HANDLE,
    kind: Kind,
}

impl Drop for Reader {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.handle);
        }
    }
}

impl Reader {
    fn sample(&self) -> Option<f32> {
        match self.kind {
            Kind::Intel => sample_intel(self.handle),
            Kind::Amd => sample_amd(self.handle),
        }
    }

    fn power(&self, track: &mut PowerTrack) -> (Option<f32>, Option<f32>) {
        sample_power(self.handle, &self.kind, track)
    }
}

#[derive(Default)]
struct PowerTrack {
    joules: f32,
    prev_pkg: u32,
    prev_dram: u32,
    at: Option<Instant>,
}

fn open_reader(dir: &Path) -> Option<Reader> {
    try_module(dir, "IntelMSR.bin", INTEL_SHA, Kind::Intel)
        .or_else(|| try_module(dir, "AMDFamily17.bin", AMD_SHA, Kind::Amd))
}

fn try_module(dir: &Path, name: &str, sha: &str, kind: Kind) -> Option<Reader> {
    let path = dir.join(name);
    if file_sha256(&path).as_deref() != Some(sha) {
        return None;
    }
    let blob = std::fs::read(&path).ok()?;
    let handle = open_device()?;
    if !load_blob(handle, &blob) {
        unsafe {
            let _ = CloseHandle(handle);
        }
        return None;
    }
    Some(Reader { handle, kind })
}

fn device_present() -> bool {
    let Some(handle) = open_device() else {
        return false;
    };
    unsafe {
        let _ = CloseHandle(handle);
    }
    true
}

fn open_device() -> Option<HANDLE> {
    let path = HSTRING::from(r"\\?\GLOBALROOT\Device\PawnIO");
    unsafe {
        CreateFileW(
            &path,
            GENERIC_READ_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            None,
        )
        .ok()
    }
}

fn load_blob(handle: HANDLE, blob: &[u8]) -> bool {
    let mut returned = 0u32;
    unsafe {
        DeviceIoControl(
            handle,
            IOCTL_LOAD,
            Some(blob.as_ptr().cast()),
            blob.len() as u32,
            None,
            0,
            Some(&mut returned),
            None,
        )
        .is_ok()
    }
}

fn exec(handle: HANDLE, name: &str, input: u64) -> Option<u64> {
    if name.len() >= FN_NAME_LEN {
        return None;
    }
    let mut buffer = [0u8; FN_NAME_LEN + 8];
    buffer[..name.len()].copy_from_slice(name.as_bytes());
    buffer[FN_NAME_LEN..].copy_from_slice(&input.to_le_bytes());
    let mut output = 0u64;
    let mut returned = 0u32;
    let ok = unsafe {
        DeviceIoControl(
            handle,
            IOCTL_EXEC,
            Some(buffer.as_ptr().cast()),
            buffer.len() as u32,
            Some((&mut output as *mut u64).cast()),
            8,
            Some(&mut returned),
            None,
        )
        .is_ok()
    };
    (ok && returned >= 8).then_some(output)
}

fn sample_intel(handle: HANDLE) -> Option<f32> {
    let tjmax = tjmax_of(exec(handle, "ioctl_read_msr", MSR_TEMPERATURE_TARGET)?)?;
    if let Some(temp) = exec(handle, "ioctl_read_msr", MSR_PACKAGE_THERM_STATUS)
        .and_then(|status| intel_celsius(status, tjmax))
    {
        return Some(temp);
    }
    exec(handle, "ioctl_read_msr", MSR_THERM_STATUS)
        .and_then(|status| intel_celsius(status, tjmax))
}

fn sample_amd(handle: HANDLE) -> Option<f32> {
    amd_celsius(exec(handle, "ioctl_read_smn", SMN_CUR_TEMP)?)
}

const MSR_RAPL_UNIT: u64 = 0x606;
const MSR_PKG_ENERGY: u64 = 0x611;
const MSR_DRAM_ENERGY: u64 = 0x619;
const MSR_AMD_PWR_UNIT: u64 = 0xC001_0299;
const MSR_AMD_PKG_ENERGY: u64 = 0xC001_029B;

/// Энергия с прошлого чтения, делённая на время. Первая точка только запоминается.
fn sample_power(handle: HANDLE, kind: &Kind, track: &mut PowerTrack) -> (Option<f32>, Option<f32>) {
    let (unit_msr, pkg_msr, dram_msr) = match kind {
        Kind::Intel => (MSR_RAPL_UNIT, MSR_PKG_ENERGY, Some(MSR_DRAM_ENERGY)),
        Kind::Amd => (MSR_AMD_PWR_UNIT, MSR_AMD_PKG_ENERGY, None),
    };
    if track.joules == 0.0 {
        let Some(unit) = exec(handle, "ioctl_read_msr", unit_msr) else {
            return (None, None);
        };
        let Some(joules) = rapl_joules(unit) else {
            return (None, None);
        };
        track.joules = joules;
    }
    let Some(pkg) = exec(handle, "ioctl_read_msr", pkg_msr) else {
        return (None, None);
    };
    let pkg = pkg as u32;
    let dram = dram_msr.and_then(|msr| exec(handle, "ioctl_read_msr", msr)).map(|value| value as u32);
    let now = Instant::now();
    let result = match track.at {
        Some(at) => {
            let seconds = now.duration_since(at).as_secs_f32();
            let cpu = rapl_watts(track.prev_pkg, pkg, seconds, track.joules);
            let ram = dram.and_then(|value| rapl_watts(track.prev_dram, value, seconds, track.joules));
            (cpu, ram)
        }
        None => (None, None),
    };
    track.prev_pkg = pkg;
    if let Some(value) = dram {
        track.prev_dram = value;
    }
    track.at = Some(now);
    result
}

/// RAPL energy unit: биты 12:8, джоуль на единицу счётчика равен 1/2^ESU.
fn rapl_joules(unit: u64) -> Option<f32> {
    let esu = ((unit >> 8) & 0x1F) as u32;
    (1..=20).contains(&esu).then_some(1.0 / (1u32 << esu) as f32)
}

fn rapl_watts(prev: u32, now: u32, seconds: f32, joules: f32) -> Option<f32> {
    if !(0.2..=5.0).contains(&seconds) {
        return None;
    }
    let watts = now.wrapping_sub(prev) as f32 * joules / seconds;
    (0.0..=500.0).contains(&watts).then_some(watts)
}

/// IA32_TEMPERATURE_TARGET, биты 23:16. Вне 60..=130 регистр не тот.
fn tjmax_of(target: u64) -> Option<u32> {
    let tjmax = ((target >> 16) & 0xFF) as u32;
    (60..=130).contains(&tjmax).then_some(tjmax)
}

/// THERM_STATUS: бит 31 «значение верно», биты 22:16 это градусы ниже TjMax.
fn intel_celsius(status: u64, tjmax: u32) -> Option<f32> {
    if status & (1 << 31) == 0 {
        return None;
    }
    let delta = ((status >> 16) & 0x7F) as u32;
    let temp = tjmax.checked_sub(delta)?;
    (1..=130).contains(&temp).then_some(temp as f32)
}

/// THM_TCON_CUR_TMP: биты 31:21 по 0.125 °C. Бит 19 (или оба TJ_SEL) вычитают 49.
fn amd_celsius(raw: u64) -> Option<f32> {
    let raw = (raw & 0xFFFF_FFFF) as u32;
    let mut temp = ((raw >> 21) as f32) * 0.125;
    if raw & 0x8_0000 != 0 || (raw & 0x3_0000) == 0x3_0000 {
        temp -= 49.0;
    }
    (1.0..=130.0).contains(&temp).then_some(temp)
}

fn silent_command(program: &str, args: &[&str]) -> Result<std::process::ExitStatus, String> {
    use std::os::windows::process::CommandExt;
    Command::new(program)
        .args(args)
        .creation_flags(0x0800_0000)
        .status()
        .map_err(|error| format!("{program}: {error}"))
}

fn silent_output(program: &str, args: &[&str]) -> Result<Vec<u8>, String> {
    use std::os::windows::process::CommandExt;
    Command::new(program)
        .args(args)
        .creation_flags(0x0800_0000)
        .output()
        .map(|out| out.stdout)
        .map_err(|error| format!("{program}: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intel_package_is_tjmax_minus_distance() {
        assert_eq!(tjmax_of(0x0064_0000), Some(100));
        assert_eq!(intel_celsius(0x8000_0000 | (52 << 16), 100), Some(48.0));
        assert_eq!(intel_celsius(0x8000_0000, 100), Some(100.0));
        assert_eq!(intel_celsius(52 << 16, 100), None);
        assert_eq!(tjmax_of(0), None);
        assert_eq!(intel_celsius(0x8000_0000 | (100 << 16), 100), None);
    }

    #[test]
    fn amd_tctl_uses_the_range_bit() {
        assert_eq!(amd_celsius(480 << 21), Some(60.0));
        assert_eq!(amd_celsius((480 << 21) | 0x8_0000), Some(11.0));
        assert_eq!(amd_celsius((480 << 21) | 0x3_0000), Some(11.0));
        assert_eq!(amd_celsius(0), None);
    }

    #[test]
    fn rapl_power_is_energy_over_time() {
        let joules = rapl_joules(14 << 8).unwrap();
        assert!((joules - 1.0 / 16384.0).abs() < 1e-12);
        assert_eq!(rapl_watts(0, 16384, 1.0, joules), Some(1.0));
        assert_eq!(rapl_watts(u32::MAX, 16383, 1.0, joules), Some(1.0));
        assert_eq!(rapl_joules(0), None);
        assert_eq!(rapl_watts(0, 1, 0.0, joules), None);
    }

    #[test]
    fn hash_line_picks_the_hex_row() {
        let text = "SHA256 hash of file:\r\n09698897ce19b92f1043a2e322cfcf0b1fe823e0b576971b178a65244fb0af9d\r\n";
        assert_eq!(
            hash_line(text).as_deref(),
            Some("09698897ce19b92f1043a2e322cfcf0b1fe823e0b576971b178a65244fb0af9d")
        );
        assert_eq!(hash_line("нет суммы"), None);
    }
}
