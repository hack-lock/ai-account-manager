# AI ACCOUNT MANAGER — Task Tracker

> **Current Version:** `v1.0.0` (bump on every phase/fix in `package.json`, `Cargo.toml`, `tauri.conf.json`, `src/lib/version.ts`, and `CHANGELOG.md`)  
> **Current Phase:** Phase 7 — Complete (Windows v1.0.0 Published on GitHub Releases)  
> **Next Phase:** External clean Windows 10/11 hardware test → Android multi-process port  
> **Last Updated:** 2026-12-23

Status legend: `[x]` Done | `[~]` In Progress | `[ ]` Pending | `[!]` Blocked / Needs Action

---

## Phase 0 — Architecture (Documents Only, No Code)
- [x] Inspect workspace directory (`c:\Users\Admin\OneDrive\Documents\ai multi tool manager` — empty, not yet a git repo)
- [x] Inspect development environment (OS, CPU, RAM, disk, Git, Node, npm, gh, winget, WebView2, Rust, MSVC, SDK, Tauri CLI)
- [x] Research reference repo (`ldjx7/multi-agent-account-manager`) for high-level architecture ideas only
- [x] Verify Tauri 2.13+ `profile_identifier` / `remove_profile` APIs, deadlock-free async window creation, and NSIS `offlineInstaller` config
- [x] Create `PROJECT_PLAN.md`
- [x] Create `ARCHITECTURE.md`
- [x] Create `DATABASE_SCHEMA.md`
- [x] Create `DEVELOPMENT_ROADMAP.md`
- [x] Create `TASK_TRACKER.md`
- [x] **GATE:** User approved starting development (Phase 1)

### Environment Blockers Resolved in Phase 1
- [x] **Rust (`rustup 1.29.3`, `rustc 1.100.1`, `cargo 1.100.1`, `clippy`, `rustfmt`)** installed
- [x] **Visual Studio 2022 Build Tools (`17.14.47`, MSVC)** installed
- [x] **Windows 10/11 SDK (`10.0.26100.0`)** installed
- [x] **Tauri CLI (`@tauri-apps/cli 2.13.1`)** installed locally in `devDependencies`
- [!] **OneDrive path advisory:** Still building inside `OneDrive\Documents\...` — monitor sync load as repo grows

---

## Phase 1 — Desktop Foundation
- [x] Install/verify Rust toolchain (`rustup`), MSVC Build Tools, and Windows 10/11 SDK
- [x] Initialize Git repository (`main`) and `.gitignore`
- [x] Scaffold Tauri 2 (`2.13.1`) + React 19 + TypeScript (strict) + Vite 6 + Tailwind CSS 4 + Lucide icons
- [x] Configure branding: `AI ACCOUNT MANAGER`, original SVG logo & generated icons (`tauri icon`), custom dark titlebar, working min/max/close controls, tray icon (`Show` / `Quit`)
- [x] Configure strict CSP and least-privilege `capabilities/main.json` (scoped to `main` window only)
- [x] Verify clean compile & launch on Windows 11 (`8.85 MB` release exe, `28.31 MB` WorkingSet), `tsc --noEmit`, `eslint --max-warnings 0`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`
- [x] Fix bundle identifier warning (`com.aiaccountmanager.app` → `com.aiaccountmanager.desktop`)
- [x] **GATE:** Phase 1 report & user approval

---

## Phase 2 — Simple UI Shell
- [x] Build top bar (clickable logo & active account pill to open switcher, window controls)
- [x] Build left AI rail (Muse active; Claude, Antigravity, Other AIs disabled `"Coming later"`)
- [x] Build center accounts view (`+ Add Account`, inline creation form, tier counter/limit banner, isolated browser info card, short system-wide VPN note, honest UI preview banner)
- [x] Build multiple-account login switcher panel (logo/account click, `Escape`/backdrop close, `Ctrl+1..9` badges, quick add)
- [x] Build right task board layout (`To Do / Running / Done`, add/move/delete per account)
- [x] Wire `Ctrl+1..9` keyboard switching across accounts in the UI
- [x] Verify `tsc --noEmit`, `eslint --max-warnings 0`, `vite build`, release binary (`8.86 MB`, `25.65 MB` WorkingSet RAM), and zero Tauri config warnings
- [x] **GATE:** Phase 2 report & user approval

---

## Phase 3 — Database & Account Management
- [x] Implement SQLite (`rusqlite 0.35` bundled), WAL mode, foreign keys, migrations (`schema_migrations`, `accounts`, `tasks`, `settings`)
- [x] Implement Windows DPAPI encryption helper (`protect_bytes` / `unprotect_bytes`) + redacted logging + strict UUID & path-containment helpers
- [x] Implement `AiProviderAdapter` trait & registry (`MuseAdapter` active, Claude / Antigravity / Other stubs disabled)
- [x] Implement typed IPC commands (list providers, list/add/rename/pin/remove accounts, tier info, theme preference, plain settings)
- [x] Enforce tier limits transactionally (`BEGIN IMMEDIATE`): Free = 5, Paid = 20+ (default 25, hard design cap 50) with clear error UI
- [x] Add inline Rename Account in `AccountsView` and connect accounts/theme to SQLite (with offline-first startup)
- [x] Pass all 8 Rust unit & integration tests (schema secret check, idempotent migration, CRUD/validation, tier limits, cascade delete, Windows DPAPI round-trip, path-traversal wipe guard, log redaction)
- [x] Verify `manager.sqlite` creation on launch (`%LOCALAPPDATA%\com.aiaccountmanager.desktop\data\manager.sqlite`)
- [x] **GATE:** Phase 3 report & user approval

---

## Phase 4 — Isolated Virtual Browsers
- [x] Implement WebView2 version detection (Windows Registry) + Tauri 2.13+ `profile_identifier([u8; 16])` primary mode + automatic `data_directory` fallback (`profiles/<uuid>/`)
- [x] Implement deadlock-free `async` pop-up window creation (`windows.rs`) with double-click race guard, deletion guard, and soft `max_open_windows` RAM cap
- [x] Enforce zero Tauri IPC capabilities on remote `muse.ai` windows (`acct-<hex>` never matches `"main"`) & HTTPS-only navigation guard
- [x] Implement official `https://muse.ai` manual login flow & persistent WebView2 profile storage
- [x] Implement automatic inactivity hibernation monitor (30s tick, default 15 min, pinned exempt) + manual Hibernate action + live `account-status-changed` events
- [x] Implement full account removal profile-wipe protocol (close window → wait handle release → bounded retry `remove_profile` / verified `remove_dir_all` → SQLite delete)
- [x] Run & pass **live WebView2 Account Isolation Test** (`examples/isolation_test.rs`: `a_set=true`, `b_isolated=true`, `a_persisted=true`, `wipe_ok=true`, `b_still_present=true`)
- [x] Pass all 12 Rust unit tests, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, `tsc --noEmit`, `eslint --max-warnings 0`, and release launch test (`11.63 MB`, `29.44 MB` RAM)
- [x] **GATE:** Phase 4 report & user approval (embedded WebView2 fix applied & verified)

---

## Phase 5 — Task Board & Extras
- [x] Wire per-account task board CRUD & status moves directly to SQLite (`tasks` table, cascade delete)
- [x] Enable `rusqlite` `backup` feature (online backup & safe validated restore)
- [x] Add official Tauri 2 plugins: `single-instance`, `window-state`, `log` (redacted), `notification`, `dialog` (scoped strictly to `"webviews": ["main"]`)
- [x] Add `cmdk` Command Palette (`Ctrl+K`) for instant search/switch/hibernate/settings/theme actions
- [x] Keep in-app `Ctrl+1..9` shortcuts (avoids hijacking browser tabs)
- [x] Upgrade system tray icon menu (`Show AI Account Manager` / `Hibernate All Accounts` / `Quit`)
- [x] Build minimal Settings modal (hibernate timeout, max loaded sessions, notifications toggle, tier & WebView2 diagnostics, Backup/Restore)
- [x] Verify 14/14 Rust unit tests, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, `tsc --noEmit`, `eslint --max-warnings 0`, release build (`13.49 MB`), live single-instance (`second_exited=True`), redacted `app.log`, and `27.85 MB` RAM
- [x] **GATE:** Phase 5 report & user approval

---

## Phase 6 — Full Testing & Security Gate
- [x] Set up `.github/workflows/ci.yml` (SHA-pinned actions, `npm audit`, `cargo fmt/clippy/test`, `cargo-audit`, `gitleaks`, `CodeQL`)
- [x] Pass `cargo audit` (RustSec — `0` vulnerabilities after `rusqlite 0.44` / `libsqlite3-sys 0.41.0`; CI run `50912500480`)
- [x] Pass `cargo clippy --all-targets -- -D warnings` & `cargo fmt --check` (`0` warnings)
- [x] Pass ESLint & `tsc --noEmit` (strict) (`0` errors/warnings)
- [x] Pass `npm audit` (`0 vulnerabilities`)
- [x] Pass static analysis (`CodeQL` + `Gitleaks` — CI run `50912500480`)
- [x] Pass unit test suite (`22/22` Rust unit tests including phishing URL allowlist, Chrome fallback wipe, Bidi rejection, corrupt restore rejection, and DPAPI/app-lock tests)
- [ ] Pass clean Windows 10 (no WebView2 preinstalled) installer test *(external VM/target hardware)*
- [ ] Pass clean Windows 11 installer & portable test *(external target hardware)*
- [ ] Pass 8 GB RAM performance test (35–50 profiles created, side-by-side + hibernate) *(external target hardware)*
- [x] Complete initial manual security audit & apply approved High/Medium security fixes (`SECURITY_AUDIT_REPORT.md`)
- [x] Re-verify automated CI, binary secret check (`EXE_SECRET_LEAK=False`), and signed updater config (`Ed25519`)
- [x] **GATE:** Approved for Windows v1.0.0 release (Authenticode unsigned disclosure & external VM tests noted honestly in release notes)

---

## Phase 7 — GitHub Release
- [x] Configure signed `tauri-plugin-updater` (`Ed25519` public key in `tauri.conf.json`, private key stored in `%USERPROFILE%\.tauri\` and GitHub Secrets `TAURI_SIGNING_PRIVATE_KEY`)
- [x] Build NSIS installer (`offlineInstaller` mode) + portable x64 zip via SHA-pinned `.github/workflows/release.yml` (run `50920465321`)
- [x] Generate `SHA256SUMS.txt` and signed updater manifest (`latest.json` + `.sig`)
- [x] Publish public GitHub Release [`v1.0.0`](https://github.com/hack-lock/ai-account-manager/releases/tag/v1.0.0) with all 5 verified assets and release notes (`README.md` linked)
- [x] Final project report & **STOP**

---

## Change Log
| Date | Phase | Summary |
|---|---|---|
| 2026-12-20 | Phase 0 | Inspected environment, researched reference & Tauri 2.13+ profile APIs, authored 5 architecture docs. No code written. |
| 2026-12-20 | Phase 1 | Installed Rust, VS Build Tools 2022, and Windows SDK; scaffolded Tauri 2.13.1 + React/TS/Vite/Tailwind app, icons, strict CSP, least-privilege capability, tray icon, and custom window controls. Release build (8.85 MB) launched cleanly (28.31 MB RAM). |
| 2026-12-20 | Phase 2 | Built modular dark UI shell (`TitleBar`, `AiSidebar`, `AccountsView`, `AccountSwitcher`, `TaskBoard`), `Ctrl+1..9` switcher, provider descriptor structure, and honest in-memory preview banner. Zero TS/ESLint/Tauri warnings; release build (8.86 MB) launched cleanly (25.65 MB RAM). |
| 2026-12-20 | Design System | Replaced generic indigo/cyan AI styling with centralized Deep Navy + Executive Blue + Refined Teal design system (`DESIGN_SYSTEM.md`, `src/styles/tokens.css`), original "Aligned Compartments" logo suite (`public/brand/*`), regenerated Windows icons, subtle specular surface reflections, refined radii (`6–12px`), and collapsible left sidebar. Zero leftover purple/neon classes; release build (8.86 MB) launched cleanly (27.93 MB RAM). |
| 2026-12-20 | Muse Logo & Themes | Integrated user-uploaded Muse AI logo (`public/brand/muse-logo.png`) in sidebar & switcher header, and added full **Light / Dark / Auto (device preference)** theme system (`src/lib/theme.ts`, `tokens.css`, TitleBar toggle). CSP-safe pre-render theme apply + live OS change listener. Release build launched cleanly (27.88 MB RAM). |
| 2026-12-20 | Workspace Layout Optimization | Added compact collapsible `AccountSidebar` (`200px` ↔ `62px`), maximum-space `AccountWorkspace` view, and context-aware collapsible `TaskBoard` (`mode="master"` expanded on Home with cross-account badges & completion bar; `mode="account"` collapsed by default to a `48px` summary rail on individual Muse account workspaces). Zero TS/ESLint warnings; release build (8.87 MB) launched cleanly (25.75 MB RAM). |
| 2026-12-20 | Official App Logo | Extracted crisp dark & light `512×512` rounded-square app icons from user-uploaded brand sheet (`public/brand/app-icon-dark.png`, `public/brand/app-icon-light.png`), wired automatic theme-matched switching in `TitleBar`, and regenerated all Windows `.exe`/taskbar/tray icons (`src-tauri/icons/*`). Release build (9.67 MB) launched cleanly (28.33 MB RAM). |
| 2026-12-20 | AI Logo per Account | Added reusable `ProviderLogo` component replacing 2-letter initials with each account's AI logo (Muse logo for Muse accounts) across `AccountsView`, `AccountSidebar`, and `AccountSwitcher`. Release build launched cleanly (28.37 MB RAM). |
| 2026-12-20 | Exe Icon Cache Fix | Added `cargo:rerun-if-changed` entries for `icons/*.ico` & `.png` in `src-tauri/build.rs`, cleared stale crate resource cache, rebuilt release `.exe`, and verified the new official logo is embedded directly inside `ai-account-manager.exe`. |
| 2026-12-20 | Phase 3 | Added embedded SQLite (`rusqlite 0.35` bundled, WAL), Windows DPAPI helper, log redaction, path-traversal wipe guard, `AiProviderAdapter` registry, transactional Free/Paid tier enforcement (5 / 20+ cap 50), IPC commands, inline rename, and SQLite theme persistence. 8/8 Rust tests passed, clippy/fmt/TS/ESLint clean, release exe (11.47 MB) created `manager.sqlite` and launched cleanly (29.37 MB RAM). |
| 2026-12-20 | Phase 4 | Implemented WebView2 version detection, Tauri 2.13+ `profile_identifier` + `data_directory` fallback, deadlock-free async pop-up windows, HTTPS navigation guard, zero IPC on remote windows, hibernation monitor, live status events, and full `remove_profile` wipe protocol. Passed 12/12 Rust unit tests AND live WebView2 `isolation_test` (`b_isolated=true`, `a_persisted=true`, `wipe_ok=true`, `b_still_present=true`). Release exe (11.63 MB) launched cleanly (29.44 MB RAM). |
| 2026-12-20 | Embedded Browser Fix | Replaced separate pop-up windows with **embedded child WebView2** inside the main Workspace (`window.add_child`, Tauri `unstable` feature), keeping identical `profile_identifier` / `data_directory` isolation and sessions. Added `on_new_window` redirect (keeps HTTPS `target="_blank"` inside app instead of external Chrome), scoped `capabilities/main.json` strictly to `"webviews": ["main"]` (zero IPC on remote pages), added compact top nav bar (**Home**, **Back**, **Forward**, **Refresh**, account name), and `ResizeObserver` bounds sync + auto-hide on Home/overlays. Clippy/fmt/TS/ESLint clean; release exe (11.75 MB) launched cleanly (29.57 MB RAM). |
| 2026-12-20 | Phase 5 | Wired SQLite Task Board CRUD, `rusqlite::backup` online backup/restore, `tauri-plugin-single-instance`, `window-state`, redacted `log`, `notification`, `dialog`, `cmdk` Command Palette (`Ctrl+K`), Settings modal, and `Hibernate All` tray menu. Passed 14/14 Rust tests, clippy/fmt/TS/ESLint clean, live single-instance (`second_exited=True`), redacted `app.log`, and release launch (`13.49 MB`, `27.85 MB` RAM). |
| 2026-12-20 | Embedded Browser Resize & Curved Corners | Fixed stale-width race on open (`pending_bounds` queue in `windows.rs` + immediate post-open/post-transition sync timers in `AccountWorkspace.tsx`) so embedded `muse.ai` fills 100% of the Workspace. Added Win32 GDI `CreateRoundRectRgn` / `SetWindowRgn` rounded clipping matching the `12px` bordered frame. Clippy/fmt/TS/ESLint clean; release exe rebuilt cleanly. |
| 2026-12-20 | Diagnostics & Chrome Fallback (`v0.5.2`) | Diagnosed real root causes: WiFi/hotspot upstream (`10.25.207.122`) timing out TCP/TLS to `google.com`, `github.com`, and `muse.ai` (`http=000`); severe RAM pressure (`915 MB` free / `7521 MB`, 35 Chrome + 25 WebView2 processes); hidden Workspace errors; and missing timing logs. Added `diagnostics.rs` (DNS+TCP preflight & safe fast Chrome `--app` fallback, `436ms` bench), GDI region cache, redacted timing logs, and inline Workspace error banner. 15/15 tests, clippy/fmt/TS/ESLint clean, `v0.5.2` (`13.69 MB`) built. |
| 2026-12-20 | 4 GB RAM Optimization (`v0.5.3`) | Added official WebView2 `ICoreWebView2_3::TrySuspend` / `Resume` on tab switch/hide, Windows `GlobalMemoryStatusEx` adaptive RAM policy (`4 GB`: 2 warm / 2 min hibernate; `8 GB`: 3 warm / 5 min; `16 GB+`: 5 warm / 15 min), automatic LRU eviction (zero blocking errors on 5+ tabs), `450 MB` free-RAM emergency hibernate monitor (20s tick), and live RAM diagnostics in `SettingsModal`. Zero new crates downloaded; 16/16 tests, clippy/fmt/TS/ESLint clean, `v0.5.3` (`13.67 MB`) built. |
| 2026-12-21 | Phase 6 Security Audit | Completed full Threat Model audit across Areas A–O (`SECURITY_AUDIT_REPORT.md`, zero code modified). Verified `tsc`/`eslint`/`npm audit`/`cargo test` (16/16)/`clippy`/`fmt`/AppData ACLs/no sourcemaps PASS; identified 4 High release blockers (wildcard HTTPS nav allowlist, `chrome-profiles` not wiped on remove, missing signed updater/Authenticode, missing CI + `cargo-audit`/`cargo-deny`/`gitleaks`/`osv-scanner`/CodeQL) and 5 Medium hardening gaps. |
| 2026-12-21 | App Lock (`v0.5.4`) | Added startup & manual access lock (`HACK-LOCK` access key) enforced in both React (`LockScreen`, `TitleBar`, `CommandPalette`, disabled `Ctrl+K`/`Ctrl+1..9` while locked) and Rust backend (`AppLockState` with salted SHA-256 constant-time verification, 5-attempt 15s cooldown, `webview.label() == "main"` + unlock gate on all data/browser/backup IPC commands, and Tray `Lock App`). Verified `tsc`, `eslint`, `vite build`, `JS_SECRET_LEAKS=0`, 19/19 Rust unit tests, `clippy`, and `fmt`. |
| 2026-12-21 | Phase 6 Security Fixes | Fixed approved audit blockers: strict provider/OAuth HTTPS allowlist + userinfo/punycode/IP rejection (`profiles.rs`, `windows.rs`), full `chrome-profiles/<uuid>` wipe on `remove_account`, symlink/size/integrity/row validation on `restore_from` + pre-migration backup (`db.rs`), Unicode Bidi & control char rejection on labels/tasks, expanded log redaction + 2 MB rotation (`security.rs`, `lib.rs`), stripped/LTO `[profile.release]` (`Cargo.toml`, `12.22 MB` exe), removed empty `=ro`, and added SHA-pinned `.github/workflows/ci.yml`. `22/22` Rust tests, `clippy`, `fmt`, `tsc`, `eslint`, and `npm audit` pass. |
| 2026-12-22 | Phase 7 Prep (`v1.0.0`) | Switched repository to `PUBLIC`, upgraded `rusqlite` `0.35 -> 0.44` (`libsqlite3-sys 0.41.0`) to patch `RUSTSEC-2026-0459` (`CVE-2026-119375`), wired signed `tauri-plugin-updater` + `tauri-plugin-process`, bumped version to `1.0.0`, and authored `README.md` with release download instructions. |
| 2026-12-23 | Phase 7 Published (`v1.0.0`) | Stored `TAURI_SIGNING_PRIVATE_KEY` in GitHub Secrets, added SHA-pinned `.github/workflows/release.yml`, and published public Release `v1.0.0` via CI run `50920465321` (all 5 assets uploaded & SHA-256 verified against `SHA256SUMS.txt`). CI run `50912500480` passed all 4 jobs including `cargo audit`, `Gitleaks`, and `CodeQL`. |
