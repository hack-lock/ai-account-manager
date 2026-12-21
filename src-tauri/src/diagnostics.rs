use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::error::{AppError, AppResult};
use crate::providers::find_adapter;
use crate::security::parse_account_uuid;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(4);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkCheckResult {
    pub host: String,
    pub dns_ok: bool,
    pub dns_ms: u64,
    pub resolved_ip: Option<String>,
    pub tcp_ok: bool,
    pub tcp_ms: u64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChromeLaunchResult {
    pub launch_ms: u64,
    pub pid: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryPolicy {
    pub total_mb: u64,
    pub free_mb: u64,
    pub mode_label: String,
    pub recommended_max_open: usize,
    pub recommended_hibernate_minutes: u64,
}

/// Detect total and available physical RAM on Windows using `GlobalMemoryStatusEx`.
#[cfg(windows)]
pub fn detect_system_memory_mb() -> (u64, u64) {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    // SAFETY: Properly zeroed struct with `dwLength` set to exact struct size.
    let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    status.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
    if ok == 0 {
        return (0, 0);
    }
    let total_mb = status.ullTotalPhys / (1024 * 1024);
    let free_mb = status.ullAvailPhys / (1024 * 1024);
    (total_mb, free_mb)
}

#[cfg(not(windows))]
pub fn detect_system_memory_mb() -> (u64, u64) {
    (0, 0)
}

/// Compute adaptive memory guardrails so 5+ accounts run smoothly even on 4 GB RAM laptops.
pub fn recommend_memory_policy(total_mb: u64, free_mb: u64) -> MemoryPolicy {
    if total_mb > 0 && total_mb <= 5120 {
        MemoryPolicy {
            total_mb,
            free_mb,
            mode_label: "Ultra-Low RAM (4 GB mode)".to_string(),
            recommended_max_open: 2,
            recommended_hibernate_minutes: 2,
        }
    } else if total_mb > 0 && total_mb <= 9216 {
        MemoryPolicy {
            total_mb,
            free_mb,
            mode_label: "Balanced Low-RAM (8 GB mode)".to_string(),
            recommended_max_open: 3,
            recommended_hibernate_minutes: 5,
        }
    } else {
        MemoryPolicy {
            total_mb,
            free_mb,
            mode_label: "Standard".to_string(),
            recommended_max_open: 5,
            recommended_hibernate_minutes: 15,
        }
    }
}

pub fn current_memory_policy() -> MemoryPolicy {
    let (total_mb, free_mb) = detect_system_memory_mb();
    recommend_memory_policy(total_mb, free_mb)
}

/// Check DNS resolution and TCP port 443 connectivity to an AI provider host.
/// Never bypasses TLS, certificates, proxy rules, or firewall policies.
pub fn check_network_for_provider(provider_id: &str) -> AppResult<NetworkCheckResult> {
    let adapter = find_adapter(provider_id)
        .ok_or_else(|| AppError::Validation("Unknown AI provider.".to_string()))?;
    let host = adapter
        .allowed_hosts()
        .first()
        .copied()
        .unwrap_or("muse.ai")
        .to_string();

    let dns_start = Instant::now();
    let addrs = match (host.as_str(), 443u16).to_socket_addrs() {
        Ok(iter) => iter.collect::<Vec<_>>(),
        Err(_) => {
            let dns_ms = dns_start.elapsed().as_millis() as u64;
            log::warn!("Network check DNS failed for host={host} in {dns_ms}ms");
            return Ok(NetworkCheckResult {
                host: host.clone(),
                dns_ok: false,
                dns_ms,
                resolved_ip: None,
                tcp_ok: false,
                tcp_ms: 0,
                message: format!(
                    "DNS lookup failed for {host}. Check your Wi-Fi/internet connection."
                ),
            });
        }
    };
    let dns_ms = dns_start.elapsed().as_millis() as u64;

    if addrs.is_empty() {
        return Ok(NetworkCheckResult {
            host: host.clone(),
            dns_ok: false,
            dns_ms,
            resolved_ip: None,
            tcp_ok: false,
            tcp_ms: 0,
            message: format!("No IP address returned for {host}."),
        });
    }

    let first_ip = addrs[0].ip().to_string();
    let tcp_start = Instant::now();
    let mut connected = false;
    for addr in addrs.iter().take(2) {
        if TcpStream::connect_timeout(addr, CONNECT_TIMEOUT).is_ok() {
            connected = true;
            break;
        }
    }
    let tcp_ms = tcp_start.elapsed().as_millis() as u64;

    let message = if connected {
        format!("Connected to {host} (DNS {dns_ms}ms, TCP {tcp_ms}ms).")
    } else {
        format!(
            "DNS resolved {host} ({dns_ms}ms), but port 443 timed out ({tcp_ms}ms). Check your Wi-Fi/hotspot or enable a system-wide Windows VPN."
        )
    };

    log::info!(
        "Network check host={host} dns_ok=true dns_ms={dns_ms} tcp_ok={connected} tcp_ms={tcp_ms}"
    );

    Ok(NetworkCheckResult {
        host,
        dns_ok: true,
        dns_ms,
        resolved_ip: Some(first_ip),
        tcp_ok: connected,
        tcp_ms,
        message,
    })
}

/// Detect Google Chrome executable on Windows without hardcoding a single path.
pub fn detect_chrome_path() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(pf) = std::env::var("ProgramFiles") {
        candidates.push(PathBuf::from(pf).join(r"Google\Chrome\Application\chrome.exe"));
    }
    if let Ok(pf86) = std::env::var("ProgramFiles(x86)") {
        candidates.push(PathBuf::from(pf86).join(r"Google\Chrome\Application\chrome.exe"));
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        candidates.push(PathBuf::from(local).join(r"Google\Chrome\Application\chrome.exe"));
    }
    candidates.into_iter().find(|p| p.is_file())
}

/// Build fast, minimal, **security-preserving** Chrome CLI arguments for controlled fallback.
/// Never disables sandbox, TLS verification, or web security.
pub fn build_chrome_fallback_args(profile_dir: &Path, entry_url: &str) -> Vec<String> {
    vec![
        format!("--user-data-dir={}", profile_dir.display()),
        format!("--app={entry_url}"),
        "--no-first-run".to_string(),
        "--no-default-browser-check".to_string(),
        "--disable-default-apps".to_string(),
        "--disable-sync".to_string(),
    ]
}

/// Launch an isolated Chrome app-mode window as a controlled fallback when requested by the user.
pub fn launch_chrome_fallback(
    local_data_dir: &Path,
    account_id: &str,
    provider_id: &str,
) -> AppResult<ChromeLaunchResult> {
    let uuid = parse_account_uuid(account_id)?;
    let adapter = find_adapter(provider_id)
        .ok_or_else(|| AppError::Validation("Unknown AI provider.".to_string()))?;
    if !adapter.is_enabled() {
        return Err(AppError::ProviderDisabled(
            adapter.display_name().to_string(),
        ));
    }
    let entry_url = adapter
        .entry_url()
        .ok_or_else(|| AppError::Validation("Provider has no configured URL.".to_string()))?;

    let chrome_exe = detect_chrome_path().ok_or_else(|| {
        AppError::Validation(
            "Google Chrome was not found on this PC. Embedded WebView2 remains active.".to_string(),
        )
    })?;

    let profile_dir = local_data_dir
        .join("chrome-profiles")
        .join(uuid.to_string());
    std::fs::create_dir_all(&profile_dir).map_err(|e| {
        AppError::Internal(format!("Could not prepare Chrome fallback profile: {e}"))
    })?;

    let args = build_chrome_fallback_args(&profile_dir, entry_url);
    let started = Instant::now();
    let child = Command::new(&chrome_exe)
        .args(&args)
        .spawn()
        .map_err(|e| AppError::Internal(format!("Could not launch Chrome: {e}")))?;

    let launch_ms = started.elapsed().as_millis() as u64;
    let pid = child.id();
    log::info!("Chrome fallback spawned account={uuid} pid={pid} spawn_ms={launch_ms}");

    Ok(ChromeLaunchResult { launch_ms, pid })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chrome_fallback_args_preserve_security_and_isolate_profile() {
        let args = build_chrome_fallback_args(Path::new(r"C:\tmp\profile-a"), "https://muse.ai");
        assert!(args
            .iter()
            .any(|a| a == "--user-data-dir=C:\\tmp\\profile-a"));
        assert!(args.iter().any(|a| a == "--app=https://muse.ai"));
        assert!(args.iter().any(|a| a == "--no-first-run"));

        // Must NEVER include dangerous security-disabling flags.
        let joined = args.join(" ").to_ascii_lowercase();
        assert!(!joined.contains("--no-sandbox"));
        assert!(!joined.contains("--disable-web-security"));
        assert!(!joined.contains("--ignore-certificate-errors"));
    }

    #[test]
    fn memory_policy_adapts_for_4gb_8gb_and_16gb_systems() {
        let p4 = recommend_memory_policy(4096, 800);
        assert_eq!(p4.recommended_max_open, 2);
        assert_eq!(p4.recommended_hibernate_minutes, 2);

        let p8 = recommend_memory_policy(7521, 1200);
        assert_eq!(p8.recommended_max_open, 3);
        assert_eq!(p8.recommended_hibernate_minutes, 5);

        let p16 = recommend_memory_policy(16384, 8000);
        assert_eq!(p16.recommended_max_open, 5);
        assert_eq!(p16.recommended_hibernate_minutes, 15);
    }
}
