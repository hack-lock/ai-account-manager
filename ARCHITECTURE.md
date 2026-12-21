# AI ACCOUNT MANAGER — System Architecture

> **Status:** Phase 0 — Architecture (Documents Only, No Code)  
> **Framework:** Tauri 2 (2.13+) | Rust | React + TypeScript + Vite | Tailwind CSS | Lucide | SQLite  
> **Target:** Windows 10 & Windows 11 (x64)

---

## 1. High-Level Architecture

The application keeps moving parts minimal: **one main dashboard window** running bundled local UI assets, **one Rust backend core** managing SQLite and window lifecycles, and **isolated pop-up WebView2 windows** loading only the official `https://muse.ai` origin with zero IPC privileges.

```mermaid
flowchart LR
    subgraph UI["Main Dashboard Window (Local Bundled Assets Only)"]
        L["Left Rail\nAI List\n(Muse active,\nothers Coming later)"]
        C["Center Panel\nAccounts View +\nLogo/Account Switcher"]
        R["Right Panel\nPer-Account Task Board\n(To Do / Running / Done)"]
    end

    subgraph Core["Rust Backend Core (Tauri 2.13+)"]
        CMD["Async Tauri Commands\n(Typed IPC Bridge)"]
        ADAPT["Provider Adapter Layer\n(MuseAdapter active;\nfuture stubs disabled)"]
        WM["Profile & Window Manager\n(Lazy Open, Hibernate,\nAsync Spawn, File Wipe)"]
        DB["SQLite Store\n(Labels, Tasks, Settings)\n%LOCALAPPDATA%"]
        SEC["Security Layer\n(Least-Privilege Caps,\nLog Redaction, DPAPI)"]
        TRAY["Tray Icon, Shortcuts\n(Ctrl+1..9), Single Instance"]
    end

    subgraph WV["Isolated Pop-Up Virtual Browser Windows"]
        A["Account A Window\nprofile_identifier: UUID_A\n(No IPC / No Capabilities)"]
        B["Account B Window\nprofile_identifier: UUID_B\n(No IPC / No Capabilities)"]
        N["Account N...\n(Lazy / Hibernated)"]
    end

    UI <-->|"Validated IPC Commands"| CMD
    CMD --> ADAPT
    CMD --> DB
    CMD --> WM
    SEC -.->|"Enforces"| CMD
    SEC -.->|"Encrypts Sensitive Settings"| DB
    TRAY --> WM
    TRAY --> UI
    WM -->|"Shared WebView2 Process\n(or data_directory fallback)"| A
    WM --> B
    WM --> N
    A -.->|"Official HTTPS only"| MUSE["https://muse.ai"]
    B -.->|"Official HTTPS only"| MUSE
```

---

## 2. Technology Stack & Minimal Dependency Policy

| Layer | Technology | Rationale |
|---|---|---|
| Desktop shell | Tauri `2.13+` | Native WebView2 on Windows, small binary, native `profile_identifier` & `remove_profile` APIs |
| Backend | Rust (stable toolchain) | Memory safety, zero runtime required on user PC, strong concurrency |
| Frontend | React + TypeScript (strict) + Vite | Fast, standard, strongly typed UI |
| Styling & icons | Tailwind CSS + `lucide-react` | Simple, clean dark theme with minimal bundle footprint |
| Local database | SQLite via `rusqlite` (`bundled` feature) | Embedded, zero external DLL dependency, offline-first |
| IDs | `uuid` (`v4`) | 16-byte UUIDs directly usable as `profile_identifier: [u8; 16]` |
| Tauri plugins (minimal set) | `single-instance`, `notification`, `global-shortcut` (or in-app shortcuts), `updater` | Only plugins strictly needed by v1 features |
| OS encryption | Windows DPAPI (`windows-sys` / minimal wrapper) | Encrypts sensitive local settings at rest without hardcoded keys |

---

## 3. User Interface Layout (Section 3 Design)

Dark, professional theme. Big, clear labels. Minimal screens. No clutter.

```text
+------------------------------------------------------------------------------+
| [App Logo] AI ACCOUNT MANAGER          [Active: Muse]    [ _ ] [ □ ] [ X ]   |
+------------------+--------------------------------+--------------------------+
| LEFT: AI LIST    | CENTER: ACCOUNTS VIEW          | RIGHT: TASK BOARD        |
|                  |                                | Active: Account 1        |
| [*] Muse         |  + Add Account   (2 / 5 Free)  |                          |
|     (Active)     |                                |  [To Do / Waiting]       |
|                  |  [A1] Account 1   [Open] [...] |  - Draft prompt          |
| [ ] Claude       |       Status: Active / Open    |                          |
|     Coming later |                                |  [Running]               |
|                  |  [A2] Account 2   [Open] [...] |  - Generating layout     |
| [ ] Antigravity  |       Status: Hibernated       |                          |
|     Coming later |                                |  [Done]                  |
|                  |  Click an account to open its  |  - Review notes          |
| [ ] Other AIs    |  isolated pop-up browser.      |                          |
|     Coming later |                                |  + Add Task              |
|                  |  i System-wide Windows VPN     |                          |
|                  |    works automatically.        |                          |
+------------------+--------------------------------+--------------------------+
  Clicking top-left logo OR active account header opens the
  Multiple-Account Login Switcher Panel (overlay/popover with all accounts,
  live status, Ctrl+1..9 shortcut badges, and "+ Add Account").
```

### UI Rules
- **Window controls:** Minimize, maximize/restore, close work natively (or via clean custom titlebar wired to least-privilege window permissions).
- **Keyboard shortcuts:** `Ctrl+1` through `Ctrl+9` switch focus to accounts 1–9 (and open/unhibernate if closed).
- **VPN note:** One short informational line noting that a system-wide Windows VPN works automatically. Zero VPN controls.
- **Tier limit feedback:** When the user reaches the tier limit (5 on Free, 20+ on Paid), show a clear, friendly message explaining the limit — never fail silently.
- **Empty & offline states:** Accounts list, switcher, task board, and settings work offline with clear status indicators.

---

## 4. Provider Adapter Architecture

To add Claude, Antigravity, or other browser-based AIs later without rewriting the app core, every AI provider implements a small Rust trait + frontend metadata descriptor:

```rust
pub trait AiProviderAdapter: Send + Sync {
    /// Stable identifier stored in SQLite (e.g., "muse", "claude", "antigravity")
    fn id(&self) -> &'static str;
    /// Display label in the left rail
    fn display_name(&self) -> &'static str;
    /// Whether enabled in this release
    fn is_enabled(&self) -> bool;
    /// Official entry URL loaded inside the isolated pop-up window
    fn entry_url(&self) -> &'static str;
    /// Allowed HTTPS hostnames for navigation guard
    fn allowed_hosts(&self) -> &'static [&'static str];
    /// Default window title prefix
    fn window_title(&self, account_label: &str) -> String;
}
```

### v1 Provider Registry
- `muse` — **Enabled** (`https://muse.ai`, official hosts allowlisted — verify exact auth/SSO redirect domains during Phase 4 testing before finalizing strict navigation allowlist).
- `claude` — **Disabled (`Coming later`)** — metadata only; no code paths launch it.
- `antigravity` — **Disabled (`Coming later`)** — metadata only.
- `others` — **Disabled (`Coming later`)** — metadata only.

The frontend renders the left AI list directly from the registry returned by Rust, so future providers drop in as new adapter modules with zero changes to the window manager, database schema, or task board.

---

## 5. Backend Flow (Exact 10-Step Lifecycle)

1. User clicks the **app logo / Muse logo** or an **account icon**.
2. The **multiple-account switcher panel** opens showing all accounts, their status (`Closed`, `Open`, `Hibernated`, `Error`), and `+ Add Account`.
3. User picks an existing account or creates a new one (validated against tier limit: 5 Free / 20+ Paid; 35–50 design cap).
4. Rust invokes an **`async` command** (avoiding WebView2 Win32 message-loop deadlocks) to launch that account's isolated pop-up WebView window (`acct-<uuid>`) with its own 16-byte `profile_identifier` (or per-account `data_directory` fallback).
5. The user logs in **manually** on the official `muse.ai` page inside that virtual browser window. The app never reads, intercepts, or stores the password.
6. The login session (cookies, IndexedDB, LocalStorage, cache) is stored **solely inside that account's browser profile** managed by WebView2.
7. The main dashboard displays that account's locally managed task board (`To Do / Running / Done`) and window status.
8. Switching between accounts (via UI click or `Ctrl+1..9`) focuses/opens only that account's window and profile; sessions never mix.
9. Removing an account closes any open window for that account, waits for WebView2 to release file locks (with bounded retry), invokes `remove_profile(uuid)` (or deletes the fallback `data_directory`), verifies removal on disk, and then deletes the account row (cascading its tasks) from SQLite.
10. Inactive account windows **hibernate** after an idle timeout (or via manual Hibernate action): the WebView2 window is closed to release RAM, status becomes `Hibernated`, and reopening restores the session directly from the persisted profile.

---

## 6. Isolated Virtual Browser Strategy (Windows WebView2)

### Primary Strategy: Tauri 2.13+ `profile_identifier`
- Each account receives a random UUIDv4 generated on creation and stored as a canonical 36-char string (parsed to `[u8; 16]`).
- On launch, Rust passes `.profile_identifier(uuid_bytes)` to `WebviewWindowBuilder`.
- On Windows WebView2 Runtime **101+**, this creates an isolated named profile stored as the lowercase hex representation inside the app's local data directory (`%LOCALAPPDATA%\<bundle_id>\EBWebView\...`).
- **Why this is ideal for 8 GB RAM:** Multiple named profiles share **one underlying WebView2 browser process**, dramatically reducing baseline RAM overhead compared to launching N separate Chromium processes.

### Fallback Strategy: Per-Account `data_directory`
- Detected automatically if:
  - Installed WebView2 runtime reports version `< 101`, OR
  - `profile_identifier` API returns an initialization error or fails our startup isolation self-check.
- Fallback path: `%LOCALAPPDATA%\<bundle_id>\profiles\<account_uuid>\`.
- Passed via `.data_directory(path)` on `WebviewWindowBuilder`.
- Mode used (`named_profile` vs `data_directory`) is recorded per account in SQLite so cleanup (`remove_profile` vs recursive directory wipe) always targets the exact storage location.
- **Note:** Never mix both modes for the same account without migrating/wiping cleanly.

### Deadlock Prevention (Windows WebView2)
- **Never** build a `WebviewWindow` from a synchronous `#[tauri::command]`.
- Always create pop-up windows inside `async` commands (and if testing reveals any WebView2 Win32 pump stall during multi-window stress tests, offload creation via `std::thread::spawn` / `app.run_on_main_thread` according to Tauri 2 guidance).
- Track in-flight window creation per account ID (`Mutex<HashSet<Uuid>>`) so rapid double-clicks never race to open duplicate windows.

### Hibernation & Memory Budget (8 GB RAM Target)
- **Lazy open:** Startup loads only the main dashboard + SQLite metadata. **Zero** Muse WebViews open on launch.
- **Hibernation:** An idle monitor checks open account windows every 60 seconds. Windows unfocused longer than the configurable `hibernate_minutes` threshold (default: 15 minutes; pinned windows optional exemption) are closed cleanly while keeping their persisted session intact.
- **Max active window soft cap:** Configurable (default e.g. 6 simultaneously active windows) with clear notice prompting hibernation of an idle window if exceeded on low-RAM devices.
- **Design capacity:** 35–50 saved account profiles on disk, only active ones resident in RAM.

---

## 7. Security Architecture (Priority #1)

| Threat / Requirement | Mitigation |
|---|---|
| Remote page attacking local PC | **Strict capability split:** Pop-up `muse.ai` windows receive **no** Tauri capability file (zero IPC commands, zero FS/shell/notification access). Only the `main` window (local bundled assets) holds least-privilege permissions. |
| XSS / code injection in dashboard | Strict CSP in `tauri.conf.json`: `default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'self' ipc: http://ipc.localhost; object-src 'none'; base-uri 'none'; frame-ancestors 'none';` — no remote code, no `eval`, no external CDNs. |
| Credential / cookie leakage | Passwords, cookies, and session tokens are **never** read by Rust/JS and **never** written to SQLite. They exist strictly inside WebView2's OS-managed profile storage. |
| Sensitive local settings exposure | Sensitive settings (e.g., future license token or user-flagged values) encrypted at rest with **Windows DPAPI** (`CryptProtectData` / `CryptUnprotectData`, scoped to the current Windows user, zero hardcoded keys). |
| Log leakage | Structured logger with explicit redaction rules: log only account UUIDs/status codes/error classes — never URL query strings, cookies, headers, tokens, or form data. |
| Residual data after account removal | Removal sequence: (1) close window, (2) wait for WebView2 handle release with bounded retry (e.g. 5 retries over ~2.5s), (3) call `app.remove_profile(id)` (or `remove_dir_all` for fallback `data_directory`), (4) verify path no longer exists before marking deleted, (5) cascade-delete SQLite rows. |
| Tampered updates | Tauri signed updater (`tauri-plugin-updater`) with embedded Ed25519 public key; unsigned or mismatched artifacts are rejected. Private signing key stored only in GitHub Actions Secrets, never committed. |
| Unintended window navigation | Pop-up navigation handler blocks non-HTTPS schemes (e.g. `file:`, `javascript:`, `data:`) and prevents opening arbitrary local files. Official `muse.ai` auth/OAuth redirects handled carefully inside the isolated profile. |
| Supply chain risk | Minimal crates & npm packages, committed `Cargo.lock` & `package-lock.json`, `cargo audit`, `npm audit`, and CodeQL in CI. |
| Telemetry | **None** by default. Zero analytics SDKs or phone-home endpoints. |

---

## 8. File & Directory Structure (Planned for Phase 1+)

```text
ai-account-manager/
├── PROJECT_PLAN.md
├── ARCHITECTURE.md
├── DATABASE_SCHEMA.md
├── DEVELOPMENT_ROADMAP.md
├── TASK_TRACKER.md
├── .github/
│   └── workflows/
│       └── ci.yml                 # Audit, clippy, fmt, eslint, tsc, tests, CodeQL, build
├── package.json
├── package-lock.json
├── tsconfig.json                  # strict: true
├── eslint.config.js
├── vite.config.ts
├── tailwind.config.js
├── index.html
├── src/                           # React + TypeScript frontend (offline bundled)
│   ├── main.tsx
│   ├── App.tsx
│   ├── components/
│   │   ├── TitleBar.tsx           # Logo, active AI indicator, min/max/close
│   │   ├── AiSidebar.tsx          # Left rail: Muse active, others Coming later
│   │   ├── AccountsView.tsx       # Center: list, + Add Account, tier banner, VPN note
│   │   ├── AccountSwitcher.tsx    # Popover/modal triggered by logo or account click
│   │   ├── TaskBoard.tsx          # Right rail: To Do / Running / Done per account
│   │   └── SettingsModal.tsx      # Minimal: hibernate timeout, tier status, about/version
│   ├── lib/
│   │   ├── ipc.ts                 # Typed wrappers around Tauri invoke()
│   │   ├── types.ts               # Shared interfaces (Provider, Account, Task, Settings)
│   │   └── shortcuts.ts           # Ctrl+1..9 switcher hook
│   └── styles/
│       └── index.css
└── src-tauri/
    ├── Cargo.toml
    ├── Cargo.lock
    ├── tauri.conf.json            # CSP, bundle, NSIS offlineInstaller, updater pubkey
    ├── capabilities/
    │   └── main.json              # Least-privilege permissions scoped ONLY to window "main"
    ├── icons/                     # Generated app icons (.ico, .png)
    └── src/
        ├── main.rs
        ├── lib.rs                 # App builder, plugins, commands registration
        ├── error.rs               # Safe serializable errors (no sensitive details)
        ├── db.rs                  # SQLite init, migrations, CRUD, tier checks
        ├── security.rs            # DPAPI helper, log redaction helpers
        ├── providers/
        │   ├── mod.rs             # AiProviderAdapter trait + registry
        │   ├── muse.rs            # Active Muse adapter
        │   └── stubs.rs           # Claude, Antigravity, Other ("Coming later")
        ├── profiles.rs            # profile_identifier + data_directory fallback + wipe
        ├── windows.rs             # Async pop-up creation, focus, hibernate timer, tracking
        ├── tray.rs                # System tray menu (Show, Switch Account, Quit)
        └── commands.rs            # Thin typed Tauri IPC command handlers
```

---

## 9. Runtime Data Locations (Windows)

All runtime state is stored **outside** the install directory and **outside** OneDrive:

```text
%LOCALAPPDATA%\com.aiaccountmanager.desktop\
├── data\
│   └── manager.sqlite             # Accounts metadata, tasks, settings (NO secrets/cookies)
├── logs\
│   └── app.log                    # Redacted operational logs (size-rotated)
├── EBWebView\                     # Tauri default WebView2 user data root (named profiles)
│   └── <hex-profile-uuid>\        # Isolated Muse session per account (primary mode)
└── profiles\
    └── <account-uuid>\            # Isolated Muse session per account (fallback mode only)
```

---

## 10. Distribution & Updater Architecture

- **Primary release channel:** GitHub Releases only.
- **Release artifacts:**
  1. `AI-Account-Manager_<version>_x64-setup.exe` — NSIS installer with WebView2 `offlineInstaller` (works with zero internet during install on clean Windows 10/11).
  2. `AI-Account-Manager_<version>_x64-portable.zip` — Portable x64 executable + `README.txt` noting Windows 10/11 x64 + WebView2 requirement.
  3. `SHA256SUMS.txt` — SHA-256 checksums for every uploaded release artifact.
  4. `latest.json` + `.sig` — Signed Tauri updater manifest for signature-verified updates.
- **Release notes:** Include the full Section 7 verification checklist with pass/fail results.
