//! Свою копию HWiNFO не ставим и не перезапускаем.
//! Если portable-каталог остался от прошлых запусков, гасим процесс из него
//! и удаляем каталог. Чужой HWiNFO по другому пути не трогаем.

use std::path::PathBuf;
use std::process::Command;

/// Гасит portable-копию из нашего каталога и удаляет её.
pub(crate) fn stop_installed() {
    let Some(dir) = hwinfo_dir() else {
        return;
    };
    if !dir.exists() {
        return;
    }
    let pattern = dir.to_string_lossy().replace('\'', "''");
    let script = format!(
        "Get-Process -ErrorAction SilentlyContinue | Where-Object {{ $_.Path -like '{pattern}*' }} | Stop-Process -Force"
    );
    let _ = silent_command(
        "powershell.exe",
        &["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script],
    );
    let _ = std::fs::remove_dir_all(&dir);
}

fn hwinfo_dir() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    Some(PathBuf::from(base).join("akp-deck").join("hwinfo"))
}

fn silent_command(program: &str, args: &[&str]) -> Result<std::process::ExitStatus, String> {
    use std::os::windows::process::CommandExt;
    Command::new(program)
        .args(args)
        .creation_flags(0x0800_0000)
        .status()
        .map_err(|e| format!("{program}: {e}"))
}
