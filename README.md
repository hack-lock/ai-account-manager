# AI ACCOUNT MANAGER

Desktop application for **Windows 10 and Windows 11 (x64)** to manage multiple **Muse** accounts from one workspace, each sealed inside its own isolated virtual browser profile (`WebView2` named profiles / per-account `data_directory` fallback).

> **Repository:** https://github.com/hack-lock/ai-account-manager  
> **Latest Release (`v1.0.0`):** https://github.com/hack-lock/ai-account-manager/releases/latest

---

## Downloads (Windows 10 / 11 x64)

Go to the [**Releases page**](https://github.com/hack-lock/ai-account-manager/releases/latest) or download directly:

| Package | Best For | Direct Link |
|---|---|---|
| **Offline Setup Installer (`.exe`)** | Most users — includes the **Microsoft WebView2 Runtime offline installer** (no internet/Node/Rust required to install) | [Download `AI-Account-Manager_1.0.0_x64-offline-setup.exe`](https://github.com/hack-lock/ai-account-manager/releases/latest/download/AI-Account-Manager_1.0.0_x64-offline-setup.exe) |
| **Portable Build (`.zip`)** | Extract & run without installation (requires Windows 11 or pre-installed WebView2 Runtime) | [Download `AI-Account-Manager_1.0.0_x64-portable.zip`](https://github.com/hack-lock/ai-account-manager/releases/latest/download/AI-Account-Manager_1.0.0_x64-portable.zip) |
| **SHA-256 Checksums** | Verify file integrity before running | [Download `SHA256SUMS.txt`](https://github.com/hack-lock/ai-account-manager/releases/latest/download/SHA256SUMS.txt) |

### Verify Checksum on Windows (PowerShell)
```powershell
Get-FileHash .\AI-Account-Manager_1.0.0_x64-offline-setup.exe -Algorithm SHA256
```
Compare the output against `SHA256SUMS.txt` on the release page.

> **Authenticode Notice:** `v1.0.0` builds are signed with an Ed25519 updater key (`latest.json` + `.sig`) and published with SHA-256 checksums, **without** a commercial Windows Authenticode certificate. Windows SmartScreen may prompt **"Windows protected your PC"** — verify the SHA-256 hash matches `SHA256SUMS.txt`, then click **More info → Run anyway**.

---

## Quick Start & Default Lock Key

1. Download **Offline Setup Installer** (or **Portable Zip**).
2. Double-click to install/launch (**AI ACCOUNT MANAGER**).
3. On the startup lock screen, enter the access key **`HACK-LOCK`** to unlock.
4. Click **+ Add Account**, pick an account, and sign in directly on the official `https://muse.ai` page inside its isolated embedded browser.

- **Shortcuts:** `Ctrl+1..9` switches accounts, `Ctrl+K` opens quick commands, `Ctrl+L` locks the app immediately.
- **VPN Note:** A system-wide Windows VPN works automatically with all embedded browser sessions.
- **System Requirements:** Windows 10 (1809+) or Windows 11, **x64 only**. Windows 7/8 are not supported because WebView2 does not run on them. Optimized for **4 GB / 8 GB RAM** laptops using `TrySuspend` + LRU auto-hibernation.

---

## Platform Status

| Platform | Status | Notes |
|---|---|---|
| **Windows 10 / 11 (x64)** | **Released (`v1.0.0`)** | NSIS offline installer + Portable zip on GitHub Releases |
| **Android (`.apk`)** | **Planned (after Windows v1)** | Deferred until native multi-process Android WebView isolation is implemented and proven with a 2-account device test |

---

## Key Security & Architecture Highlights

- **Strict Session Isolation:** Each account gets its own `profile_identifier` (`[u8; 16]` UUID) or `data_directory` fallback; deleting an account wipes its WebView2 and Chrome fallback profile data.
- **Zero IPC on Remote Pages:** Only the bundled `main` dashboard window holds Tauri IPC capabilities (`"webviews": ["main"]`); embedded `muse.ai` webviews cannot invoke app commands.
- **Zero Stored Passwords or Cookies in App DB:** `manager.sqlite` stores only account labels, task board items, and settings (sensitive settings encrypted via Windows DPAPI). Logins live strictly inside each browser profile.
- **Navigation Allowlist:** Blocks non-HTTPS schemes, URL userinfo (`@`), punycode (`xn--`), bare/IP literal hosts, and unapproved external domains inside account webviews.
- **Signed Auto-Updater:** In-app update check (`Settings → Check for Updates`) verifies Ed25519 signatures against GitHub Releases `latest.json`.
- **Offline-First:** Account list, lock screen, settings, and task boards work completely offline; internet is needed only to load `muse.ai` or check updates.

---

## Building from Source

```powershell
npm ci
npm run typecheck
npm run lint
npm run build
cd src-tauri
cargo test --locked
cargo clippy --all-targets -- -D warnings
```
