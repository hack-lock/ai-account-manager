# Changelog — AI ACCOUNT MANAGER

All notable changes to this project are documented here.
This project follows Semantic Versioning (`MAJOR.MINOR.PATCH`).

**Versioning rule:** Every completed phase or notable fix updates `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src/lib/version.ts`, and this file together.

---

## [1.0.0] — 2026-12-22 (Phase 6 Fixes + Phase 7 Windows v1 Release)
### Security & Verification
- **Strict URL Allowlist & Phishing Guard (`profiles.rs`, `windows.rs`):** Restricted embedded WebView2 navigations and `on_new_window` popups to verified HTTPS domains (`muse.ai` plus official OAuth hosts `meta.ai`, `meta.com`, `facebook.com`, `instagram.com`, `accounts.google.com`, `appleid.apple.com`, `challenges.cloudflare.com`, `hcaptcha.com`) and `about:blank`; rejects credentials-in-URL (`user@host`), punycode (`xn--`), bare/IP literal hosts, and unsafe schemes.
- **Complete Account Deletion Wipe (`profiles.rs`):** `remove_account` now wipes `chrome-profiles/<uuid>` alongside `profiles/<uuid>` fallback directories and WebView2 named profiles with `fs::canonicalize` path confinement.
- **Database Restore, Label & Log Hardening (`db.rs`, `security.rs`, `lib.rs`):** `restore_from` rejects symlinks/non-regular files, caps backup size at `64 MB`, verifies `PRAGMA integrity_check == ok`, and validates all restored account & task rows; `open_at` creates a pre-migration backup on upgrades; account labels and task titles reject control and Unicode Bidi override characters; log redaction masks emails, URL query strings, and `Users\<name>` paths with a `2 MB` log rotation cap.
- **IPC Defense-in-Depth & Release Hardening (`commands.rs`, `Cargo.toml`):** Enforced `webview.label() == "main"` + unlock gate on every data/browser/backup/update command; enabled `[profile.release]` `strip = "symbols"`, `lto = "thin"`, `codegen-units = 1`.
- **Signed Auto-Updater (`tauri-plugin-updater`, `tauri-plugin-process`, `SettingsModal.tsx`):** Configured Ed25519 signature verification pinned to GitHub Releases `latest.json` (`check_for_app_update` / `install_app_update`) with private signing key stored exclusively outside the repository.
- **CI Pipeline (`.github/workflows/ci.yml`):** Added SHA-pinned GitHub Actions workflow covering `tsc`, `eslint`, `vite build`, `npm audit`, `cargo fmt`, `cargo clippy`, `cargo test`, `cargo-audit`, `gitleaks`, and `CodeQL`.

---

## [0.5.4] — 2026-12-21
### Added
- **Startup & Manual Access Lock (`HACK-LOCK`):** Application boots locked (`LockScreen.tsx`, `AppLockState` in `security.rs`) using salted SHA-256 constant-time digest verification (zero plaintext key embedded in bundle/binary), a 15s cooldown after 5 wrong attempts, `Ctrl+L` / TitleBar / Tray **Lock App** action, and full Rust IPC blocking while locked.

---

## [0.5.3] — 2026-12-20
### Optimized (4 GB RAM / 5+ Tab Support)
- **WebView2 `TrySuspend` / `Resume` (`windows.rs`):** Hidden tabs immediately suspend via official `ICoreWebView2_3::TrySuspend` (freezing JS/timers and slashing renderer RAM while keeping DOM/login warm) and wake instantaneously via `Resume()` on switch.
- **Adaptive Low-RAM Policy (`diagnostics.rs`):** Auto-detects system RAM via Windows `GlobalMemoryStatusEx` (`≤ 5 GB` → 4 GB Ultra-Low RAM mode: max `2` warm sessions, `2 min` hibernate; `≤ 9 GB` → 8 GB Balanced: max `3` warm, `5 min` hibernate; `> 9 GB` → Standard: max `5` warm, `15 min` hibernate).
- **Automatic LRU Eviction (`windows.rs`):** Opening tab #3/#4/#5 automatically hibernates the oldest hidden account (preserving login session) instead of throwing a limit error — 5+ accounts run effortlessly on 4 GB RAM.
- **Memory-pressure guard:** Background monitor ticks every `20s` and immediately hibernates hidden idle tabs when free physical RAM drops below `450 MB`.
- **Live RAM mode diagnostics** added to `SettingsModal.tsx`.

---

## [0.5.2] — 2026-12-20
### Fixed & Added
- **Diagnosed & surfaced real browser/network errors:** Added inline Workspace error banner (`AccountWorkspace.tsx`) with **Retry**, **Check Network**, and **Chrome Fallback** actions (errors were previously only visible on the Home page).
- **Network preflight diagnostic (`diagnostics.rs`):** Measures real DNS + TCP port 443 latency to `muse.ai` (4s timeout, zero TLS/firewall bypass) with actionable timeout messages.
- **Controlled Chrome fallback (`diagnostics.rs`):** Detects installed Chrome and launches fast app-mode (`--app=https://muse.ai`, isolated `--user-data-dir`, `--no-first-run`, `--no-default-browser-check`, `--disable-default-apps`, `--disable-sync`) with zero disabled security flags.
- **Performance & logging (`windows.rs`):** Cached GDI rounded-corner region dims `(phys_w, phys_h, diam)` to skip redundant `SetWindowRgn` calls, cleared `pending_bounds` on open failure, and logged open/reuse/fallback/error timings in `app.log`.

---

## [0.5.1] — 2026-12-20
### Fixed
- **Embedded browser auto-sizing race:** Added `pending_bounds` queue in `WindowManager` and post-transition settle sync (`210ms` / `420ms` + immediate post-open re-sync) so embedded `muse.ai` fills 100% of the Workspace area after sidebar animations finish.
- **Curved corners on embedded browser:** Applied DPI-scaled Win32 GDI `CreateRoundRectRgn` / `SetWindowRgn` (`12px` radius) to the child WebView2 container HWND inside a matching padded bordered frame.
- Centralized displayed version in `src/lib/version.ts`.

---

## [0.5.0] — 2026-12-20 (Phase 5 — Task Board & Extras)
### Added
- SQLite Task Board persistence (`list_tasks`, `add_task`, `update_task_status`, `delete_task`) with cascade delete.
- `rusqlite` `backup` online backup & validated restore API.
- Official Tauri 2 plugins: `single-instance`, `window-state`, redacted `log`, `notification`, and `dialog`.
- `cmdk` Command Palette (`Ctrl+K`) for quick account switching, actions, and theme changes.
- Settings modal (auto-hibernate timeout, max loaded sessions, notifications toggle, plan & WebView2 diagnostics, Backup/Restore).
- Enhanced system tray menu (`Show AI Account Manager` / `Hibernate All Accounts` / `Quit`).

---

## [0.4.1] — 2026-12-20 (Embedded Browser Integration)
### Changed
- Embedded isolated account WebView2 directly inside the main Workspace (`window.add_child`, Tauri `unstable` feature) instead of external pop-up windows.
- Added `on_new_window` redirect keeping HTTPS `target="_blank"` links inside the same isolated WebView.
- Tightened `capabilities/main.json` scoping strictly to `"webviews": ["main"]` (zero IPC permissions on remote pages).
- Added compact top browser navigation bar (`Home`, `Back`, `Forward`, `Refresh`, account name) and `ResizeObserver` bounds sync.

---

## [0.4.0] — 2026-12-20 (Phase 4 — Isolated Virtual Browsers)
### Added
- WebView2 version detection + Tauri 2.13+ `profile_identifier([u8; 16])` isolation with automatic `data_directory` fallback.
- Deadlock-free `async` window lifecycle manager with race guards, soft RAM cap, hibernation monitor, and live `account-status-changed` events.
- Verified full account removal profile-wipe sequence (`remove_profile` + fallback folder deletion retry).
- Dev-only live WebView2 `isolation_test` passing isolation, persistence, wipe, and neighbor preservation checks.

---

## [0.3.0] — 2026-12-20 (Phase 3 — Database & Account Management)
### Added
- Embedded SQLite (`rusqlite 0.35`, `bundled`, WAL mode) with `accounts`, `tasks`, `settings`, and `schema_migrations`.
- Windows DPAPI encryption/decryption helper, log redaction, UUID validator, and path-traversal wipe guard.
- `AiProviderAdapter` trait & registry (`MuseAdapter` active; Claude / Antigravity / Other disabled).
- Transactional Free (`5`) / Paid (`20+`, cap `50`) tier enforcement, inline rename, and SQLite theme persistence.

---

## [0.2.2] — 2026-12-20 (Branding & Layout Polish)
### Changed
- Integrated official uploaded **AI Account Manager** dark/light logos, regenerated Windows `.ico`/tray icons, and fixed Cargo icon caching via `build.rs`.
- Added uploaded **Muse AI** logo inside AI sidebar, switcher, and every created account (`ProviderLogo`).
- Added compact collapsible `AccountSidebar`, maximum-space `AccountWorkspace`, and context-based collapsible `TaskBoard` (Master on Home / Individual collapsed in Workspace).

---

## [0.2.1] — 2026-12-20 (Design System & Themes)
### Added
- Centralized Deep Navy + Executive Blue + Refined Teal design system (`DESIGN_SYSTEM.md`, `src/styles/tokens.css`).
- Light, Dark, and Auto (live device preference) theme modes with CSP-safe pre-render init.
- Collapsible left AI rail and subtle specular surface highlights.

---

## [0.2.0] — 2026-12-20 (Phase 2 — Simple UI Shell)
### Added
- Modular UI shell: `TitleBar`, `AiSidebar`, `AccountsView`, `AccountSwitcher`, `TaskBoard`, `Ctrl+1..9` account switching, and VPN note.

---

## [0.1.0] — 2026-12-20 (Phase 1 — Desktop Foundation)
### Added
- Tauri `2.13.1` + React 19 + TypeScript (strict) + Vite 6 + Tailwind CSS 4 scaffold.
- Custom frameless title bar, window controls, system tray icon, strict CSP, and least-privilege capability.
