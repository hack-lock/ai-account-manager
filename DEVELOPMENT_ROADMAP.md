# AI ACCOUNT MANAGER — Development Roadmap

> **Status:** Phase 0 — Architecture (Documents Only, No Code)  
> **Workflow Rule:** Stop after **every** phase, report results, update `TASK_TRACKER.md`, and wait for explicit user approval before starting the next phase.

---

## Phase Overview

```mermaid
flowchart LR
    P0["Phase 0\nArchitecture\n(Docs Only)"] --> P1["Phase 1\nDesktop\nFoundation"]
    P1 --> P2["Phase 2\nSimple UI\nShell"]
    P2 --> P3["Phase 3\nDatabase &\nAccounts"]
    P3 --> P4["Phase 4\nIsolated Virtual\nBrowsers"]
    P4 --> P5["Phase 5\nTask Board &\nExtras"]
    P5 --> P6["Phase 6\nFull Testing &\nSecurity Gate"]
    P6 --> P7["Phase 7\nGitHub\nRelease"]
```

---

## Phase 0 — Architecture (Current)
**Goal:** Inspect environment, research reference ideas & Tauri 2.13+ APIs, produce all architecture documents. **No code.**
- Deliverables: `PROJECT_PLAN.md`, `ARCHITECTURE.md`, `DATABASE_SCHEMA.md`, `DEVELOPMENT_ROADMAP.md`, `TASK_TRACKER.md`.
- Exit gate: Environment documented, open decisions highlighted, user approves Phase 1.

---

## Phase 1 — Desktop Foundation
**Goal:** Set up Windows build prerequisites and scaffold a minimal, clean, launching Tauri 2 + React + TS + Vite desktop app.
- Tasks:
  1. Install/verify **Rust (`rustup`, stable MSVC toolchain)** and **Visual Studio C++ Build Tools + Windows 10/11 SDK**.
  2. Initialize Git repo with proper `.gitignore` (excluding `node_modules/`, `target/`, `.env`, signing keys, local DBs).
  3. Scaffold Tauri 2 (`2.13+`), React, TypeScript (`strict: true`), Vite, Tailwind CSS, `lucide-react`.
  4. Configure app name (`AI ACCOUNT MANAGER`), original SVG/PNG/ICO logo, window title, native min/max/close controls, dark background, strict baseline CSP, and least-privilege `capabilities/main.json`.
  5. Wire minimal system tray icon stub (Show / Quit) if desired at foundation stage or verify stub cleanly.
- Tests / Gate:
  - `npm run build` succeeds; `tsc --noEmit` clean; `cargo clippy` clean.
  - App launches cleanly on Windows 11 with logo, title, and working window controls.
  - No console errors or warnings.

---

## Phase 2 — Simple UI Shell
**Goal:** Build the clean, dark, clutter-free UI layout matching Section 3 (using typed local mock/state interface clearly separated from Phase 3 DB layer).
- Tasks:
  1. Top bar with app logo (clickable to open switcher), active AI label, window controls.
  2. Left sidebar AI list: **Muse** active; Claude, Antigravity, Other AIs disabled as `"Coming later"`.
  3. Center accounts view with big clear labels, `+ Add Account` button, tier counter badge, and short system-wide Windows VPN note.
  4. Multiple-account login switcher panel (opened from logo or account header).
  5. Right sidebar task board layout (`To Do / Running / Done`).
  6. Dark professional theme, keyboard focus states, responsive layout for standard laptop screens (e.g. 1280×720 and 1366×768).
- Tests / Gate:
  - Every UI control responds visibly (no dead placeholders pretending to persist data; clearly labeled until Phase 3 wires SQLite).
  - ESLint + `tsc --noEmit` pass.
  - Visual walkthrough verified.

---

## Phase 3 — Database & Account Management
**Goal:** Replace UI mock state with real embedded SQLite (`rusqlite` bundled) and atomic tier enforcement.
- Tasks:
  1. Implement `db.rs` with WAL mode, foreign keys, `schema_migrations`, and tables (`accounts`, `tasks`, `settings`).
  2. Implement `security.rs` with Windows DPAPI encryption/decryption helper for sensitive settings and log redaction helpers.
  3. Implement `providers/` trait registry (`MuseAdapter` active, stubs disabled).
  4. Implement typed async IPC commands for Account CRUD: list, add, rename, reorder, pin/unpin, remove.
  5. Enforce tier limits transactionally in Rust: Free = 5, Paid = 20+ (up to design cap 50), with clear error UI messages.
  6. Implement clean profile data-wipe hook invoked on account removal (full WebView2 profile removal tested once Phase 4 creates real profiles).
  7. Verify offline-first behavior (accounts list, labels, settings work with network disabled).
- Tests / Gate:
  - Rust unit & integration tests: CRUD, schema migration idempotency, cascade delete, Free limit (6th rejected), Paid limit (20+ allowed up to cap), DPAPI round-trip test, data-wipe path-traversal guard test.
  - Manual check: restart app and confirm accounts persist in `%LOCALAPPDATA%`.

---

## Phase 4 — Isolated Virtual Browsers
**Goal:** Launch truly isolated per-account pop-up WebView2 windows loading only the official `muse.ai` page.
- Tasks:
  1. Implement `profiles.rs`: detect WebView2 version, assign Tauri 2.13+ `profile_identifier([u8; 16])` (primary) with automatic `data_directory` fallback (`%LOCALAPPDATA%\...\profiles\<uuid>\`).
  2. Implement `windows.rs`: `async` window creation (deadlock-free), in-flight mutex guard against double-click races, side-by-side pop-up windows, focus/unhibernate, close handling, navigation guard (HTTPS only, official `muse.ai` flow), **zero IPC capabilities** assigned to remote windows.
  3. Implement inactivity hibernation timer (default 15 min, configurable, pinned accounts exempt) and soft max-open-window guardrail.
  4. Wire account switcher panel to live window status (`Closed`, `Open`, `Hibernated`, `Error`).
  5. Finalize full profile wipe sequence on remove (`close` -> retry on Windows file lock -> `remove_profile` / verified `remove_dir_all` -> DB delete).
- Tests / Gate (CRITICAL):
  - **Account Isolation Test:** Log into Account A on `muse.ai`. Open Account B. Verify Account A's login/cookies/localStorage never appear in Account B (also verify via automated local HTTP cookie/storage test server in integration tests so CI can run it deterministically!).
  - **Session Persistence Test:** Hibernate/close Account A and restart app; reopen Account A and verify session persists.
  - **Session-Expiry Test:** Confirm app behaves cleanly when a session expires (prompts manual re-login inside that account's browser, no crash or stale loops).
  - **Data-Wipe Test:** Remove Account A and verify its profile directory/identifier is completely gone from disk and WebView2 while Account B remains untouched.
  - **Side-by-side & Hibernation Test:** Multiple windows open concurrently; inactive window hibernates cleanly and frees RAM.

---

## Phase 5 — Task Board & Extras
**Goal:** Complete the per-account task board and desktop quality-of-life features.
- Tasks:
  1. Wire right-side task board (`To Do / Running / Done`) to SQLite (`tasks` table): add, edit, move status, reorder, delete.
  2. Implement `Ctrl+1..9` keyboard shortcuts to switch/open accounts 1–9.
  3. Complete system tray icon menu (Show/Hide Dashboard, quick switch to recent accounts, Hibernate All, Quit).
  4. Add single-instance plugin (`tauri-plugin-single-instance`) so launching a second time focuses the existing dashboard window.
  5. Add local desktop notifications (`tauri-plugin-notification`) with toggle in Settings (e.g., hibernation notice, task status reminder).
  6. Add minimal Settings modal: hibernate timeout, max open windows, tier status, notifications toggle, app version, manual check for updates.
- Tests / Gate:
  - Unit tests for task CRUD & status transitions; cascade delete check when account is removed.
  - Manual tests: `Ctrl+1..9` switches accounts, tray icon works, second launch focuses first window, notifications respect toggle, offline mode works smoothly.

---

## Phase 6 — Full Testing & Security Gate
**Goal:** Execute the **entire** Section 7 Verification & Release Gate suite. Fix every issue and re-run the full suite after any fix.
- Automated checks (also wired into `.github/workflows/ci.yml`):
  1. `cargo audit` (RustSec vulnerabilities)
  2. `cargo clippy --all-targets -- -D warnings`
  3. `cargo fmt --check`
  4. ESLint (zero errors, zero warnings)
  5. `tsc --noEmit` (strict mode)
  6. `npm audit` (no critical/high vulnerabilities)
  7. Static analysis (GitHub CodeQL for JS/TS + Rust or equivalent)
  8. Full unit + integration test suite (including isolation, session-expiry, and data-wipe tests)
- Manual / hardware checks:
  9. **Clean Windows 10 (no WebView2 preinstalled)** offline installer test
  10. **Clean Windows 11** installer + portable build test
  11. **8 GB RAM performance test** (our dev laptop has 7.34 GB usable RAM!): create 35–50 profiles, open 3–5 side by side, hibernate inactive ones, record idle/active/hibernated RAM and CPU numbers
  12. Manual security audit: verify CSP headers, verify pop-up windows cannot call Tauri IPC, scan logs for sensitive strings, verify no passwords/cookies in `manager.sqlite`
- Exit gate: **Zero** critical/high issues; every check PASS recorded.

---

## Phase 7 — GitHub Release
**Goal:** Build final signed artifacts and publish through GitHub Releases only.
- Tasks:
  1. Configure `tauri-plugin-updater` with Ed25519 signing key pair (public key in `tauri.conf.json`, private key in GitHub Secrets).
  2. Build **NSIS installer** (`offlineInstaller` mode, silent WebView2 install; document size and optionally add `embedBootstrapper` variant).
  3. Build **portable x64 zip** (`AI-Account-Manager_<ver>_x64-portable.zip`) with brief `README.txt`.
  4. Generate `SHA256SUMS.txt` for all release files.
  5. Create signed updater manifest (`latest.json` + `.sig`).
  6. Draft & publish GitHub Release with clear install steps (`download → double-click → run`), known limitations (no Win 7/8, x64 only), and complete verification checklist results.
  7. Final report to user.

---

## Release Gate Rule (Applies to All Releases)
- **ALL checks pass** → Release is allowed.
- **ANY check fails** → Fix it, then re-run the **FULL** suite.
- Never release with known critical or high-severity issues.
