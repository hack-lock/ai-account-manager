# AI ACCOUNT MANAGER — Project Plan

> **Status:** Phase 0 — Architecture (Documents Only, No Code)  
> **Target Platform:** Windows 10 & Windows 11 (x64 only)  
> **Version Target:** v1.0.0  
> **Last Updated:** 2026-12-20

---

## 1. Goal (One Line)

Manage multiple **Muse** accounts from one lightweight Windows desktop app, where each account runs in its own isolated pop-up virtual browser window.

---

## 2. Core Principles

1. **Simplicity first** — Big clear labels, minimal screens, zero clutter. Usable without instructions.
2. **Security is priority #1** — Fewer moving parts, least-privilege permissions, strict CSP, zero passwords/cookies/tokens in the app database or logs.
3. **Compatibility is Task #1** — Installs and runs cleanly on any Windows 10/11 x64 laptop without developer tools, including machines without WebView2 preinstalled.
4. **Low-spec friendly** — Engineered for 8 GB RAM laptops via lazy profile opening and automatic hibernation of inactive browser windows.
5. **Offline-first shell** — Accounts list, labels, task board, and settings work completely offline. Only the Muse virtual browser windows require internet (`muse.ai`).
6. **Own accounts, official pages only** — Users log in manually on official `muse.ai` pages. Never automate logins or bypass terms, authentication, or rate limits.

---

## 3. Scope

### In Scope (v1)
- Windows desktop app built with **Tauri 2 (2.13+)**, **Rust**, **React + TypeScript + Vite**, **Tailwind CSS**, **Lucide icons**, and **SQLite**.
- Left sidebar AI list with **Muse** active; Claude, Antigravity, and other browser-based AIs displayed as disabled `"Coming later"` entries, backed by a provider adapter interface.
- Center accounts view supporting add, rename, open, hibernate, and remove operations.
- Multi-account login switcher panel (opened via top-left logo or account click).
- Isolated pop-up virtual browser windows per account (`profile_identifier` with `data_directory` fallback).
- Side-by-side multi-window support with lazy open and inactivity hibernation.
- Right sidebar per-account task board (status tracking maintained locally by the app).
- Account tier enforcement: Free = **5 accounts**, Paid = **20+ accounts**, design capacity = **35–50 profiles**.
- Keyboard shortcuts (`Ctrl+1..9` account switching), system tray icon, single-instance lock, desktop notifications.
- Window controls (minimize, maximize, close) and dark professional theme.
- Short in-app informational note that a system-wide Windows VPN works automatically with the app.
- Signed auto-updater with signature verification.
- Distribution exclusively via **GitHub Releases** (NSIS installer with WebView2 bootstrapper/offline option + portable build + SHA-256 checksums).

### Strictly Out of Scope (Excluded)
The following features from reference architectures or alternative tools will **NOT** be built:
- Proxy pools or IP rotation
- Quota-based automatic account switching
- Cookie-import login or session token extraction
- Reverse-engineered protocol channels or unofficial APIs
- Automated credential entry / password storage / password manager features
- Built-in VPN features
- Cross-account API scraping or group-chat bridging
- Computer Use / OS automation tools
- Cloud sync servers or platform user accounts/sign-up in v1
- macOS, Linux, Android, iOS, Windows 7, or Windows 8 support in v1
- App store publishing or separate download websites

---

## 4. Reference Project Analysis

Reference studied for high-level architecture ideas **only** (original code and branding will be written from scratch):
- Repository: `https://github.com/ldjx7/multi-agent-account-manager` (Apache-2.0)

| Idea Borrowed (Concept Only) | How We Adapt It (Simply & Safely) |
|---|---|
| Tauri 2 + Rust + Web frontend | Same lightweight foundation targeting Windows WebView2 instead of bundling Chromium |
| Isolated web sessions per account | Tauri 2.13+ `profile_identifier` (16-byte UUID) on WebView2 named profiles, with `data_directory` fallback |
| Dynamic slot & idle memory recycling | Simple lazy-open + hibernate inactive pop-up windows to keep RAM usage low on 8 GB machines |
| Window management, tray icon, shortcuts | Pop-up side-by-side windows, system tray, `Ctrl+1..9` switcher, single-instance lock |

Explicitly rejected from the reference: proxy routing, cookie-import backups, protocol-direct chat channels, multi-agent group-chat orchestration, Computer Use automation, and self-hosted sync servers.

---

## 5. Compatibility Requirements (Task #1)

| Requirement | Plan |
|---|---|
| Operating systems | Windows 10 (64-bit, with WebView2 support) and Windows 11 (64-bit) only. Windows 7/8 are **not** supported and will not be promised. |
| Architecture | `x86_64` (x64) only in v1. |
| WebView2 dependency | NSIS installer configured with `webviewInstallMode`: default `offlineInstaller` option (~127 MB added) so installation works offline without WebView2 preinstalled, plus documented `embedBootstrapper` (~1.8 MB, online fetch) variant. |
| End-user prerequisites | None — no Node.js, Rust, Python, or developer tools needed. SQLite is statically compiled/bundled. |
| RAM target | Smooth operation on **8 GB RAM** systems. Lazy-open profiles only when clicked; hibernate inactive windows automatically or manually. |
| Portable build | Standalone x64 executable zipped for GitHub Releases (uses `%LOCALAPPDATA%` for app data, requires WebView2 on host or notes the prerequisite clearly). |

---

## 6. Environment Inspection Findings (2026-12-20)

Inspected directly on the current development machine before starting any code:

| Component | Detected Value | Status |
|---|---|---|
| OS | Microsoft Windows 11 Home Single Language, `10.0.26300` (Build 26300), 64-bit | Ready |
| CPU | AMD Ryzen 5 5600H (6 cores / 12 threads) | Ready |
| RAM | **7.34 GB usable** (matches our 8 GB low-spec target for real testing!) | Ready |
| Disk Free (`C:`) | 105.23 GB free (132.01 GB used) | Ready |
| Git | `C:\Program Files\Git\cmd\git.exe` (repo not yet initialized) | Ready |
| Node.js | `v24.19.0` (`C:\Program Files\nodejs\node.exe`) | Ready |
| npm | `11.17.0` (`C:\Program Files\nodejs\npm.ps1`) | Ready |
| GitHub CLI (`gh`) | `2.104.0` (`C:\Program Files\GitHub CLI\gh.exe`) | Ready |
| winget | `v1.30.320` | Ready |
| WebView2 Runtime | `159.0.4402.72` (Microsoft Edge WebView2 Runtime — supports named profiles, requires 101+) | Ready |
| VS Code | Installed | Optional |
| pnpm | Not found (plan uses `npm` to minimize extra tooling) | Not needed |
| **Rust (`rustc` / `cargo`)** | **NOT FOUND** (no `%USERPROFILE%\.cargo\bin`) | **Must install before Phase 1** |
| **MSVC / VS C++ Build Tools** | **NOT FOUND** (`vswhere.exe` missing) | **Must install before Phase 1** |
| **Windows 10/11 SDK** | **NOT FOUND** (`Windows Kits\10\Include` missing) | **Must install before Phase 1** |
| **Tauri CLI** | **NOT FOUND** (will install `@tauri-apps/cli` locally in Phase 1) | **Install in Phase 1** |

### Workspace Path Advisory
The workspace is currently located inside OneDrive (`c:\Users\Admin\OneDrive\Documents\ai multi tool manager`). During Phase 1+, `node_modules/` and `src-tauri/target/` grow large and cause heavy OneDrive syncing or file-lock issues. Before heavy builds, consider pausing OneDrive sync on this folder, keeping Cargo's target directory outside OneDrive, or moving the repo outside OneDrive. Runtime app data (SQLite DB and WebView2 profiles) will **always** live in `%LOCALAPPDATA%` — never inside OneDrive.

---

## 7. Verification & Release Gate Summary

No release is permitted unless **100%** of checks pass (see `DEVELOPMENT_ROADMAP.md` for phase-level gates):
- `cargo audit` (RustSec) — zero known vulnerabilities
- `cargo clippy -- -D warnings` & `cargo fmt --check`
- ESLint & `tsc --noEmit` (TypeScript strict mode) — zero errors
- `npm audit` — zero critical/high vulnerabilities
- Static analysis (CodeQL or equivalent)
- Unit + integration tests, including:
  - **Account Isolation Test** (login in Account A must never appear in Account B)
  - **Session-Expiry Test**
  - **Data-Wipe Test** (removing an account deletes its profile folder completely)
- Clean Windows 10 (without WebView2 preinstalled) & Windows 11 installer tests
- 8 GB RAM performance test with many profiles created (35–50 created, several open, inactive hibernated)
- GitHub Actions CI running the full suite on every push/PR/release

**Gate Rule:** Any failure blocks release until fixed and the **full** suite is re-run. Never release with known critical or high issues.

---

## 8. Open Decisions to Confirm Before Phase 1

1. **Task board column labels:** The text prompt lists `Running / Waiting / Done`, while the PDF diagram shows `To Do / Running / Done`. Proposed default: **`To Do` / `Running` / `Done`** (internally mapped as `waiting` / `running` / `done` so both terms stay aligned). Confirm preferred UI label.
2. **Tier switching mechanism in v1:** With no platform account/sign-up in v1, default mode is **Free (5 accounts)**; a local license/tier config flag or build setting can unlock **Paid (20+ accounts)**. Confirm how you want Paid tier unlocked for v1 (e.g., local offline license key vs simple settings toggle for testing only).
3. **Default NSIS WebView2 mode:** Ship `offlineInstaller` (~130–140 MB single exe, works fully offline) as the primary GitHub Release installer, or provide both `offlineInstaller` and `embedBootstrapper` (~5–10 MB online installer)?
4. **OneDrive folder:** Keep building in current folder (with Cargo target dir redirected outside OneDrive) or move the repo to a non-OneDrive path such as `C:\dev\ai-account-manager`?
5. **Prerequisites install:** Approve installing **Rust (`rustup`)** and **Visual Studio C++ Build Tools + Windows 10/11 SDK** at the start of Phase 1.
