//! Текущая версия и проверка релиза на GitHub.
//! Файл программа не скачивает и себя не подменяет.

use std::time::Duration;

use serde::Deserialize;
use serde_json::{json, Value};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

const LATEST: &str = "https://api.github.com/repos/iamcaym/AJAZZ-AKP05E/releases/latest";

const RELEASE_TAG: &str = "https://github.com/iamcaym/AJAZZ-AKP05E/releases/tag/";
const RELEASE_FILE: &str = "https://github.com/iamcaym/AJAZZ-AKP05E/releases/download/";

#[derive(Deserialize)]
struct Probe {
    op: String,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
}

pub fn is_check(body: &str) -> bool {
    serde_json::from_str::<Probe>(body).is_ok_and(|cmd| cmd.op == "update")
}

pub fn check_body(body: &str) -> String {
    let id = serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|value| value.get("id").and_then(|item| item.as_u64()))
        .unwrap_or(0);
    serde_json::to_string(&check(id)).unwrap_or_else(|_| r#"{"id":0,"ok":false,"error":"не удалось проверить обновления"}"#.into())
}

pub fn check(id: u64) -> Value {
    match fetch_latest() {
        Ok(release) => {
            let latest = release.tag_name.trim().trim_start_matches('v').to_string();
            let newer = is_newer(&latest, VERSION);
            let file = release.assets.iter().find(|asset| asset.name == "akp-deck.exe");
            let url = if newer {
                file.map(|asset| asset.browser_download_url.clone())
                    .filter(|url| allowed(url))
                    .unwrap_or(release.html_url)
            } else {
                release.html_url
            };
            json!({
                "id": id,
                "ok": true,
                "update": {
                    "current": VERSION,
                    "latest": latest,
                    "newer": newer,
                    "url": url,
                }
            })
        }
        Err(error) => json!({ "id": id, "ok": false, "error": error }),
    }
}

pub fn open_release(id: u64, url: Option<&str>) -> Value {
    let Some(url) = url.filter(|url| allowed(url)) else {
        return json!({ "id": id, "ok": false, "error": "нельзя открыть эту ссылку" });
    };
    if let Err(error) = open_url(url) {
        return json!({ "id": id, "ok": false, "error": error });
    }
    json!({ "id": id, "ok": true })
}

fn fetch_latest() -> Result<Release, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(8))
        .build();
    let response = agent
        .get(LATEST)
        .set("User-Agent", "akp-deck")
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(explain)?;
    let text = response.into_string().map_err(|_| "не удалось проверить обновления".to_string())?;
    serde_json::from_str(&text).map_err(|_| "не удалось проверить обновления".to_string())
}

fn explain(error: ureq::Error) -> String {
    match error {
        ureq::Error::Status(403 | 429, _) => "GitHub ограничил запросы, попробуйте позже".into(),
        ureq::Error::Transport(transport) => {
            let text = transport.to_string();
            if text.to_ascii_lowercase().contains("timed out") || text.to_ascii_lowercase().contains("timeout") {
                "нет связи с GitHub".into()
            } else {
                "не удалось проверить обновления".into()
            }
        }
        ureq::Error::Status(_, _) => "не удалось проверить обновления".into(),
    }
}

fn open_url(url: &str) -> Result<(), String> {
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let wide: Vec<u16> = url.encode_utf16().chain(std::iter::once(0)).collect();
    let result = unsafe {
        ShellExecuteW(
            None,
            windows::core::w!("open"),
            PCWSTR(wide.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    if (result.0 as isize) <= 32 {
        return Err("не удалось открыть страницу".into());
    }
    Ok(())
}

fn allowed(url: &str) -> bool {
    if url.chars().any(|ch| ch.is_whitespace() || ch == '\\' || ch == '?' || ch == '#') {
        return false;
    }
    if url.contains("..") {
        return false;
    }
    let tag = url.starts_with(RELEASE_TAG) && url.len() > RELEASE_TAG.len();
    let file = url.starts_with(RELEASE_FILE) && url.ends_with("/akp-deck.exe");
    tag || file
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    match (parts(latest), parts(current)) {
        (Some(latest), Some(current)) => latest > current,
        _ => false,
    }
}

fn parts(version: &str) -> Option<[u64; 3]> {
    let version = version.trim().trim_start_matches('v');
    let mut nums = version.split('.');
    let major = nums.next()?.parse().ok()?;
    let minor = nums.next()?.parse().ok()?;
    let patch = nums.next()?.parse().ok()?;
    if nums.next().is_some() {
        return None;
    }
    Some([major, minor, patch])
}

#[cfg(test)]
mod tests {
    use super::{allowed, is_newer};

    #[test]
    fn same_version_is_not_an_update() {
        assert!(!is_newer("v0.1.0", "0.1.0"));
        assert!(is_newer("v0.2.0", "0.1.0"));
        assert!(is_newer("0.1.1", "0.1.0"));
        assert!(!is_newer("0.1.0", "0.2.0"));
        assert!(!is_newer("beta", "0.1.0"));
    }

    #[test]
    fn only_our_release_links_open() {
        assert!(allowed("https://github.com/iamcaym/AJAZZ-AKP05E/releases/tag/v0.1.0"));
        assert!(allowed(
            "https://github.com/iamcaym/AJAZZ-AKP05E/releases/download/v0.2.0/akp-deck.exe"
        ));
        assert!(!allowed("https://example.com/akp-deck.exe"));
        assert!(!allowed(
            "https://github.com/iamcaym/AJAZZ-AKP05E/releases/tag/v0.1.0/../../evil"
        ));
    }
}
