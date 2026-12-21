# AI ACCOUNT MANAGER — Phase 6 Security Audit Report

> **Audit Date:** 2026-12-21  
> **Audited Version:** `v0.5.3`  
> **Scope:** Windows x64 Tauri `2.13.1` + Rust + React/TypeScript + SQLite (Android notes included in Area O; Android & Phase 7 NOT started)  
> **Rule:** Evidence only. Zero app code modified during this audit.

---

## Executive Summary

| Severity | Count | Summary |
|---|---|---|
| **Critical** | 0 | No plaintext password/cookie storage in SQLite, no IPC granted to remote `muse.ai` webviews (`"webviews": ["main"]`), no `eval`/`dangerouslySetInnerHTML`, no SQL string interpolation |
| **High (Release Blockers)** | 4 | (1) Wildcard `https://` navigation allowlist + credential-in-URL phishing not blocked (`profiles.rs:55-62`); (2) `remove_account` does not wipe `chrome-profiles/<uuid>` fallback folder (`commands.rs:94-121`, `diagnostics.rs:230-233`); (3) Signed updater & Authenticode code signing not configured (`tauri.conf.json`, `Cargo.toml`); (4) CI & security scanners (`cargo-audit`, `cargo-deny`, `gitleaks`, `osv-scanner`, CodeQL) missing/not run |
| **Medium** | 5 | (5) Rust commands don't assert `webview.label() == "main"` defense-in-depth; (6) Backup restore lacks symlink/size/integrity/defensive hardening (`db.rs:693-723`); (7) Log redaction misses emails/query strings/paths & lacks rotation size cap (`security.rs:36-51`, `lib.rs:84-94`); (8) Release `[profile.release]` misses `strip = "symbols"` / `lto` (`Cargo.toml`); (9) Labels/tasks allow Unicode Bidi/control chars (`db.rs:230-241`, `565-576`) |
| **Low / Hygiene & Client Limits** | 3 | (10) `tier_mode` stored plaintext in SQLite — client-side speed bump only; (11) Stray untracked file `=ro` in repo root + no Git commits yet; (12) No optional app lock (PIN/Windows Hello) |

**Release Gate Decision:** **BLOCKED** — Cannot proceed to Phase 7 Release until High findings (#1–#4) and Phase 6 tests (`NOT TESTED` runtime/installer/8 GB RAM checks) pass.

---

## Automated Checks Run During This Audit

| Command / Tool | Result | Evidence |
|---|---|---|
| `npm run typecheck` (`tsc --noEmit`) | **PASS** (`exit 0`) | `task-736.log`: 0 errors (`strict: true`, `noUncheckedIndexedAccess: true`) |
| `npm run lint` (`eslint . --max-warnings 0`) | **PASS** (`exit 0`) | `task-736.log`: 0 errors, 0 warnings |
| `npm audit` | **PASS** (`exit 0`) | `task-725.log`: `found 0 vulnerabilities` |
| `cargo test --quiet` | **PASS** (`exit 0`) | `task-736.log`: `16 passed; 0 failed` (`0.08s`) |
| `cargo clippy --all-targets -- -D warnings` | **PASS** (`exit 0`) | `task-736.log`: 0 warnings, 0 errors |
| `cargo fmt --check` | **PASS** (`exit 0`) | `task-736.log`: exit 0 |
| Frontend dangerous-pattern grep | **PASS** | `task-725.log` & `href` scan: 0 hits for `dangerouslySetInnerHTML`, `eval(`, `new Function`, `innerHTML`, `outerHTML`, `document.write`, `window.open`, or `href=` in `src/` |
| `icacls %LOCALAPPDATA%\com.aiaccountmanager.desktop` | **PASS** | `SYSTEM`, `Administrators`, `HELO-BUDDY\Admin` only (no `Users`/`Everyone` read access) |
| `dist/` sourcemap inspection | **PASS** | Zero `.map` files in `dist/`; `vite.config.ts:27` `sourcemap: false` |
| Release binary scan (`ai-account-manager.exe`) | **PARTIAL FAIL** | `PDB reference in exe: True`; `Dev localhost:1420 in exe: True`; `Source path leak (OneDrive\Documents): False` |
| `cargo-audit` / `cargo-deny` / `cargo-nextest` / `gitleaks` / `osv-scanner` | **FAIL (NOT INSTALLED)** | All 5 returned `NOT INSTALLED`; `.github` directory `MISSING` |

---

## Detailed Checklist Audit (Areas A – O)

### A. Account & Session Isolation (Core Feature — Release Blocker)
| Item | Status | Evidence |
|---|---|---|
| A1. Account A cookies/storage/IndexedDB/cache never visible in Account B | **PASS (Dev Test)** / **NOT TESTED (UI App)** | `src-tauri/examples/isolation_test.rs` previously passed (`b_isolated=Some(true)`, `a_persisted=Some(true)`) using `profile_identifier`; live `v0.5.3` embedded `muse.ai` login stalled due to host WiFi port 443 timeout (`task-604.log`). |
| A2. Profile identifier/directory unique per account (UUID), never reused | **PASS** | `src-tauri/src/db.rs:321` generates `Uuid::new_v4()`, passed as `*uuid.as_bytes()` (`windows.rs:744`) or `profiles/<uuid>` (`windows.rs:748`). |
| A3. Removing an account wipes only that profile; no orphan session data remains | **FAIL (High)** | `wipe_account_profile` (`src-tauri/src/profiles.rs:248-266`) wipes `profiles/<uuid>` and `WV2Profile_<hex>`, **but does NOT wipe `chrome-profiles/<uuid>`** created by `launch_chrome_fallback` (`src-tauri/src/diagnostics.rs:230-233`). |
| A4. Rename/label changes cannot point one account at another account's profile | **PASS** | `rename_account` (`src-tauri/src/db.rs:384-420`) updates only `label` & `updated_at` keyed by UUID `id`; profile binding uses `id` only. |
| A5. Concurrent open/close/delete/rename races cannot mix profiles or corrupt DB | **PASS (Code)** / **NOT TESTED (Stress)** | `WindowManager` guards `opening` & `deleting` `HashSet<String>` under `Mutex` (`windows.rs:88-99`, `449-473`); SQLite uses `Mutex<Connection>` + `busy_timeout = 5000` + `BEGIN IMMEDIATE` (`db.rs:64`, `325`). |
| A6. Import/backup restore cannot overwrite or merge another account's session | **PASS** | Backups only copy SQLite (`accounts`, `tasks`, `settings`), never WebView2 profile folders (`db.rs:681-723`), and restore hibernates active WebViews first (`commands.rs:404`). |
| A7. No cookie export/import; no session data in backup, logs, or task board | **PASS** | `schema_has_no_forbidden_secret_columns` unit test passes (`db.rs:789-815`); `manager.sqlite` inspected (`TABLES: schema_migrations, accounts, tasks, settings`). |
| A8. Login only on official provider page; app never asks for or stores passwords | **PASS** | `MuseAdapter::entry_url()` is `Some("https://muse.ai")` (`providers/mod.rs:45`); zero password inputs in `src/`. |
| A9. Session expiry/logout in one account does not affect others | **NOT TESTED** | Architecture isolates storage per profile (`WV2Profile_*`), but real `muse.ai` expiry flow not yet manually tested. |

### B. Tauri IPC, Capabilities & Remote Web Content (Release Blocker)
| Item | Status | Evidence |
|---|---|---|
| B1. Provider/account webviews have zero Tauri IPC | **PASS** | `src-tauri/capabilities/main.json:5` scopes strictly to `"webviews": ["main"]`; embedded child webviews use labels `"acct-<hex>"` (`profiles.rs:32-35`). |
| B2. Only main control window can invoke commands; every command checks calling window | **PARTIAL FAIL (Medium)** | Capability restricts IPC to `"main"`, but `src-tauri/src/commands.rs:21-435` does not assert `webview.label() == "main"` inside Rust command handlers as defense-in-depth. |
| B3. No generic shell, FS, HTTP, process, or eval command exposed | **PASS** | Registered handlers (`lib.rs:117-149`) are strictly typed domain commands; `capabilities/main.json:6-16` grants only window controls, `notification:default`, `dialog:allow-save`, `dialog:allow-open`. |
| B4. Capability permissions least-privilege & scoped | **PASS** | `capabilities/main.json:5-16` — no `fs`, `shell`, `http`, or `opener` permissions granted. |
| B5. No remote capability for provider sites or arbitrary URLs | **PASS** | Only `"main"` local bundled `../dist` has capabilities (`tauri.conf.json:9`, `capabilities/main.json:5`). |
| B6. Strict CSP in production; no `unsafe-eval`; no remote scripts | **PASS** | `tauri.conf.json:29`: `default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self' data:; connect-src 'self' ipc: http://ipc.localhost; object-src 'none'; base-uri 'none'; frame-ancestors 'none'`. |
| B7. Devtools, dev server URLs, debug endpoints absent/disabled in release | **PARTIAL FAIL (Low)** | `vite.config.ts:27` `sourcemap: false`, no devtools feature enabled in `Cargo.toml`; however `localhost:1420` literal (`tauri.conf.json:8` `devUrl`) appears in `ai-account-manager.exe` (`task-725.log`) and `examples/isolation_test.rs` exists (not compiled into main binary). |
| B8. Frontend XSS review (`dangerouslySetInnerHTML`, `eval`, URL rendering) | **PASS** | Zero hits across `src/` (`task-725.log`); React escapes all account labels & task text. |
| B9. Compromised frontend blast-radius test | **NOT TESTED** | Frontend could still invoke `add_account`, `remove_account`, `backup_database`, `restore_database`, `open_account_in_chrome_fallback` (cannot read profile cookies or run arbitrary commands). |

### C. Navigation, Links, Downloads & Phishing
| Item | Status | Evidence |
|---|---|---|
| C1. Navigation allowlist uses exact scheme + host checks; blocks punycode/credentials-in-URL | **FAIL (High)** | `src-tauri/src/profiles.rs:55-62` (`is_allowed_navigation_url`) allows **any** `https://` host (`url.host_str().is_some()`), leaves `allowed_hosts()` (`providers/mod.rs:12,48`) unused, and does not reject `url.username()` / `url.password()` or punycode lookalikes. |
| C2. `javascript:`, `data:`, `file:`, `blob:` blocked | **PASS** | `profiles.rs:55-62` allows only `https` and exact `about:blank` (tested in `navigation_guard_allows_https_and_blocks_unsafe_schemes`). |
| C3. `window.open`/popups follow deny-or-allowlist policy | **PARTIAL FAIL (High)** | `windows.rs:733-740` returns `NewWindowResponse::Deny` (blocks external windows), **but** calls `wv.navigate(url)` for *any* `https://` popup URL due to C1 wildcard. |
| C4. Downloads: safe filename, no traversal, no auto-open | **NOT TESTED** | No custom WebView2 `DownloadStarting` handler implemented yet; uses default WebView2 download behavior. |
| C5. Upload/file picker cannot be tricked into sending profile/DB files | **NOT TESTED** | Main dashboard uses `tauri-plugin-dialog` only for SQLite backup/restore (`SettingsModal.tsx:78-115`); WebView2 file input inside remote pages uses standard Windows picker. |
| C6. Deep links / protocol handlers validated | **NOT APPLICABLE** | No custom URL scheme / deep-link plugin registered (`Cargo.toml`, `tauri.conf.json`). |
| C7. Clipboard actions do not leak session data | **PASS** | No clipboard plugin or clipboard read/write code in `src/` or `src-tauri/`. |

### D. Local Data: SQLite, Profiles, Backup, Logs
| Item | Status | Evidence |
|---|---|---|
| D1. Database contains no passwords, cookies, tokens, or session secrets | **PASS** | Verified by unit test (`db.rs:789-815`) and inspection of `%LOCALAPPDATA%\com.aiaccountmanager.desktop\data\manager.sqlite`. |
| D2. App data folders have current-user-only Windows ACLs | **PASS** | `icacls` (`task-725.log`) confirms inherited user-scoped permissions (`SYSTEM`, `Administrators`, `HELO-BUDDY\Admin` only). |
| D3. SQLite: WAL, migrations with pre-migration backup, corruption handling, FKs, transactions | **PARTIAL PASS** | WAL, `foreign_keys = ON`, `busy_timeout = 5000`, transactional migrations & `BEGIN IMMEDIATE` present (`db.rs:62-145`, `325`); **missing** automatic pre-migration backup before `version > 1` upgrades & graceful corrupt-DB recovery dialog. |
| D4. Backup export excludes sessions; encrypted backup with Argon2id + AEAD if supported | **PARTIAL PASS** | Backup uses `rusqlite::backup::Backup` (`db.rs:681-691`) and excludes all WebView2 cookies/sessions; **no** password-encrypted backup export implemented (plain SQLite file). |
| D5. Import validation: schema/version check, size limits, symlink/junction, malicious labels | **FAIL (Medium)** | `restore_from` (`db.rs:693-723`) checks `exists()` and 3 table names, **but** lacks symlink/junction check, max file size cap, `PRAGMA integrity_check`, and Bidi/control-char label validation. |
| D6. Logs/crash reports redact emails, tokens, cookies, URLs, paths; rotation & size caps | **FAIL (Medium)** | `redact_sensitive` (`security.rs:36-51`) checks only 9 keyword prefixes (`password=`, `token=`, etc.) — does **not** redact emails, query params, or user paths; `tauri-plugin-log` (`lib.rs:84-94`) sets no explicit file size cap or rotation count. |
| D7. Notifications, window titles, previews do not expose sensitive content | **PASS** | Notifications send only task title or session count (`App.tsx:480,554`); embedded webviews have no separate taskbar window title. |
| D8. Uninstall separates "remove app" vs "delete all account data" | **NOT TESTED / FAIL** | Default Tauri NSIS bundle (`tauri.conf.json:33-46`) has no custom NSIS uninstall hooks separating app removal from `%LOCALAPPDATA%` data retention. |
| D9. Temp files created safely and cleaned up | **PASS** | App runtime writes no temp secret files; only `examples/isolation_test.rs` & unit tests use `std::env::temp_dir()` and clean up. |

### E. Cryptography & Secrets
| Item | Status | Evidence |
|---|---|---|
| E1. No hardcoded secrets, API keys, private keys, or master passwords | **PASS (Code)** / **NOT TESTED (History)** | Manual review of `src/` & `src-tauri/` shows zero hardcoded secrets; `gitleaks` not installed and Git has zero commits yet (`task-725.log`). |
| E2. Local encryption key protected with Windows DPAPI (current-user scope) | **PASS** | `security.rs:54-164` uses `CryptProtectData` / `CryptUnprotectData` (`CRYPTPROTECT_UI_FORBIDDEN`) with `LocalFree`, verified by `dpapi_encrypted_setting_roundtrip` (`db.rs:942-971`). |
| E3. Correct crypto algorithms; no home-made crypto/ECB/MD5/SHA1 | **PASS** | Only OS DPAPI used; no custom crypto implemented. |
| E4. Random IDs use OS CSPRNG (`Uuid::new_v4()`) | **PASS** | `db.rs:321`, `580`, `App.tsx:522` use `Uuid::new_v4()` / `crypto.randomUUID()`. |
| E5. Secrets zeroized and never sent to frontend/logs/errors | **PASS** | `error.rs:64-117` returns generic messages for DB/Crypto/Internal errors; no secret columns exist. |
| E6. Key rotation/revocation plan for updater/license keys | **FAIL (Phase 7)** | Updater Ed25519 keys not yet generated or documented in an ops/rotation doc. |

### F. Input Injection & Parser Attacks
| Item | Status | Evidence |
|---|---|---|
| F1. SQL uses parameterized queries everywhere | **PASS** | `db.rs` uses `params![...]` everywhere; only `PRAGMA table_info({table})` in `#[cfg(test)]` (`db.rs:796`) interpolates a fixed literal array. |
| F2. No OS command execution with user input; fixed program + arg array | **PASS** | Only `diagnostics.rs:239` invokes `Command::new(&chrome_exe).args(&args)` with validated `Uuid` path and static `provider.entry_url()`, never a shell string. |
| F3. Paths canonicalized and confined (`..`, UNC, junctions/symlinks) | **PASS (Wipe)** / **FAIL (Restore)** | `profiles.rs:146-163` (`ensure_child_path` + `fs::canonicalize` prefix check) protects profile wipe; `restore_from` (`db.rs:693-700`) lacks symlink check. |
| F4. Payloads have strict schema, type, length, and count limits | **PASS** | `label` (`1..=60`), `title` (`1..=120`), `hibernate_minutes` (`0..=240`), `max_open_windows` (`1..=12`), allowlisted settings (`commands.rs:277-325`, `db.rs`). |
| F5. Untrusted deserialization cannot create accounts or elevate tier | **PASS** | `set_app_setting` (`commands.rs:277-325`) rejects `tier_mode` / `max_accounts_paid` / `license_blob`. |
| F6. Fuzz / property tests for parsers, URL validator, inputs | **NOT TESTED** | Unit tests cover happy/sad cases (`16 tests`), but no fuzz/property tests yet. |
| F7. Unicode/RTL/homograph labels blocked or mitigated | **FAIL (Medium)** | `validate_label` (`db.rs:230-241`) permits control & Bidi override chars (`U+202E`, zero-width chars). |

### G. Tier, License & Local Tampering (Honest Reality)
| Item | Status | Evidence |
|---|---|---|
| G1. Free/Paid limits enforced in Rust backend, not only UI | **PASS** | `add_account` (`db.rs:325-345`) enforces limits inside `BEGIN IMMEDIATE` transaction in Rust. |
| G2. Editing SQLite/config/clock cannot silently grant paid tier | **FAIL (Low — Honest Client Limit)** | `resolve_tier_limit` (`db.rs:193-228`) trusts plaintext `tier_mode` in `settings` (`manager.sqlite`); anyone editing SQLite locally can change `free` → `paid`. *(Honest note: any purely client-side check can eventually be patched; true paid enforcement requires a server issuing short-lived signed tokens.)* |
| G3. Server-side signed entitlement with short-lived tokens & revocation | **NOT APPLICABLE (v1 Free/No Platform Account)** | Per `PROJECT_PLAN.md`, v1 has no platform account/server; must be built before selling Paid licenses. |
| G4. License/tamper failure fails safely without deleting user data | **PASS** | Limit errors return typed `AccountLimitReached` (`error.rs:14-19`) and never delete existing accounts/tasks. |

### H. Network, Updater & Downloads
| Item | Status | Evidence |
|---|---|---|
| H1. All traffic uses HTTPS with cert validation; no TLS bypass | **PASS** | `profiles.rs:56` requires `https` in navigation; `diagnostics.rs` uses standard `TcpStream` only for preflight; zero custom root trust or TLS ignore flags (`diagnostics.rs:258-262`). |
| H2. Updater verifies signature before install; rollback considered | **FAIL (High — Phase 7)** | `tauri-plugin-updater` & `tauri-plugin-process` are **not** yet integrated in `Cargo.toml` or `tauri.conf.json`. |
| H3. Installer & portable builds Authenticode signed + SHA-256 published | **FAIL (High — Phase 7)** | No code-signing cert/timestamp config in `tauri.conf.json`, no NSIS installer or `SHA256SUMS.txt` generated yet. |
| H4. Proxy/VPN/system network respected; zero telemetry by default | **PASS** | No telemetry/analytics SDKs in `package.json` or `Cargo.toml`; WebView2 honors Windows system proxy/VPN automatically. |

### I. Supply Chain & Build Pipeline
| Item | Status | Evidence |
|---|---|---|
| I1. Lockfiles committed; `cargo audit`, `cargo-deny`, `npm audit`, `osv-scanner`, `gitleaks`, CodeQL in CI | **FAIL (High — Release Blocker)** | `package-lock.json` & `Cargo.lock` exist (`npm audit`: 0 vulns), **but** `.github/` does not exist yet and `cargo-audit`, `cargo-deny`, `osv-scanner`, `gitleaks`, `CodeQL` are not installed/run. |
| I2. GitHub Actions pinned by SHA, least-privilege `GITHUB_TOKEN`, protected releases, SBOM/provenance | **FAIL (Phase 6/7)** | No `.github/workflows/*.yml` files exist yet. |
| I3. Install scripts reviewed (`esbuild` postinstall warning) | **PARTIAL** | `npm install` flagged `esbuild@0.25.12` postinstall script (`task-492.log`); `vite` works cleanly. |

### J. Installer, Windows Integration & Privilege
| Item | Status | Evidence |
|---|---|---|
| J1. Least-privilege per-user installer (no unnecessary admin elevation/services) | **NOT TESTED** | `tauri.conf.json:31-47` configures NSIS `offlineInstaller`, `silent: true`; installer has not been built or run yet (`Phase 7`). |
| J2. DLL hijacking / search-order attacks checked | **NOT TESTED** | Pending Phase 6/7 testing on built NSIS/portable layout. |
| J3. Autostart OFF by default | **PASS** | `tauri-plugin-autostart` is not installed (`Cargo.toml`); zero registry Run keys added. |
| J4. Single-instance & IPC caller authentication | **PARTIAL PASS** | `tauri-plugin-single-instance` (`lib.rs:78-80`) passes args only to `show_main_window(app)` without executing commands from second-instance CLI args (good). |
| J5. Clean Windows 10 (no WebView2) & Windows 11 install/uninstall/low-RAM tests | **NOT TESTED** | Scheduled for Phase 6 release gate. |

### K. Reverse Engineering & Binary Hardening
| Item | Status | Evidence |
|---|---|---|
| K1. Debug symbols stripped, no PDB/source paths, no source maps, devtools off | **FAIL (Medium)** | `vite.config.ts:27` `sourcemap: false` (PASS); **but** `src-tauri/Cargo.toml` has no `[profile.release]` (`strip = "symbols"`, `lto`), and binary scan (`task-725.log`) found `PDB reference in exe: True` and `localhost:1420` (`True` from `tauri.conf.json` `devUrl`). |
| K2. Rust release profile reviewed & frontend minified | **PARTIAL PASS** | `vite.config.ts:26` `minify: "esbuild"` (PASS); Rust uses default release profile (`Cargo.toml`). |
| K3. Strings/resources review: no keys/tokens/test backdoors | **PASS** | `examples/isolation_test.rs` is dev-only example; zero hardcoded keys/tokens in `src/` or `src-tauri/src/`. |

### L. Runtime Attacks & Same-User Malware Limits
| Item | Status | Evidence |
|---|---|---|
| L1. No debug ports, remote debugging, or localhost APIs in release | **PASS** | `diagnostics.rs:193-201` passes no `--remote-debugging-port`; zero HTTP/WebSocket servers opened in `src-tauri/src/`. |
| L2. Optional app lock (PIN/Windows Hello) + emergency lock/hibernate all | **PARTIAL PASS** | `Hibernate All` exists in tray (`lib.rs:31-47`) & `Ctrl+K` (`CommandPalette.tsx`); no PIN/Windows Hello lock screen (Low priority; cannot stop same-user malware/admin). |
| L3. Crash dumps redacted | **NOT TESTED** | `tauri-plugin-log` redacts log messages, but OS/WebView2 Crashpad minidumps (`EBWebView/Crashpad`) are not inspected/filtered. |

### M. Availability, Corruption & Abuse Resistance
| Item | Status | Evidence |
|---|---|---|
| M1. Count & text-size limits prevent resource exhaustion | **PASS** | Hard design cap `50` accounts (`db.rs:11`), `label <= 60`, `title <= 120`, `hibernate_minutes <= 240`, `max_open_windows` adaptive `2–5` (`diagnostics.rs:64-92`). |
| M2. One hanging webview doesn't freeze manager; LRU & low-RAM protection | **PASS (Code)** / **NOT TESTED (8 GB/4 GB Stress)** | Async creation + `TrySuspend` + `20s` monitor + `450 MB` free-RAM emergency hibernate (`windows.rs`). |
| M3. Disk-full, read-only, AV lock recovery; atomic backup/restore | **PARTIAL PASS** | Bounded retry on profile delete (`profiles.rs:179-192`), WAL mode; corrupt-DB auto-recovery dialog not yet built. |

### N. Privacy & Provider-Policy Safety
| Item | Status | Evidence |
|---|---|---|
| N1. Own accounts, official login only; no proxy/IP rotation, quota switching, cookie import, or protocol bypass | **PASS** | Verified across all Rust & TS modules; zero proxy/cookie/automation code exists. |
| N2. No reading provider page DOM, injecting scripts, or harvesting tokens | **PASS** | `eval` used **only** for `window.history.back()` / `forward()` (`windows.rs:310-318`); zero DOM reading or script injection into `muse.ai`. |
| N3. Clear privacy / offline-first note | **PASS** | Shown in `AccountsView.tsx:222-227` and `SettingsModal.tsx:379-382`. |

### O. Android Future Threats (Informational — Android NOT Started)
| Item | Status | Evidence / Note |
|---|---|---|
| O1. Multi-account isolation proof on Android | **NOT APPLICABLE (Deferred)** | Tauri 2.13 `profile_identifier` is unsupported on Android; must document single-jar limit until native multi-process Kotlin WebView is built & proven with 2-account test. |
| O2. Signed release keystore, least-privilege permissions, backup exclusions, HTTPS config | **NOT APPLICABLE (Deferred)** | Not started in this phase. |

---

## Prioritized Fix List (Awaiting Your Approval Before Any Code Edits)

1. **[HIGH] Enforce strict URL/host allowlist + block credential-in-URL phishing (`profiles.rs`, `windows.rs`):**
   - Reject `url.username()` / `url.password()` non-empty URLs and enforce explicit host allowlist (official `muse.ai` + verified Meta/Google/Apple OAuth domains), routing non-allowlisted `target="_blank"` links safely to the default browser only after confirmation/validation (or denying).
2. **[HIGH] Wipe `chrome-profiles/<uuid>` during `remove_account` (`profiles.rs`, `commands.rs`):**
   - Ensure deleting an account completely removes Chrome fallback profile data (with canonical path-traversal check + lock retry) alongside WebView2 profiles.
3. **[HIGH] Configure CI & full security scanning (`.github/workflows/ci.yml` + local tools):**
   - Install & run `cargo-audit`, `cargo-deny`, `gitleaks`, `osv-scanner`, and configure SHA-pinned GitHub Actions CI + CodeQL.
4. **[HIGH — Phase 7 Gate] Add signed `tauri-plugin-updater` + `tauri-plugin-process` + Authenticode/NSIS uninstall separation.**
5. **[MEDIUM] Harden Rust IPC, Backup Restore, Log Redaction, Release Symbols & Bidi Labels:**
   - Assert `webview.label() == "main"` inside `commands.rs`.
   - Harden `restore_from` (`symlink_metadata` check, max size limit, `PRAGMA integrity_check`).
   - Expand `redact_sensitive` (emails, query strings, user paths) + add log size cap/rotation.
   - Add `[profile.release]` (`strip = "symbols"`, `lto = "thin"`) in `Cargo.toml`.
   - Reject control & Unicode Bidi override characters (`U+202A..=U+202E`, `U+2066..=U+2069`) in labels & tasks.
6. **[LOW / Hygiene]** Remove stray untracked `=ro` file in workspace root and create initial clean Git commit once approved.


---

## Addendum — Phase 6 Security Fixes Applied (`2026-12-21`)

All approved code & CI security fixes have been implemented and verified:

| Finding | Status | Verification Evidence |
|---|---|---|
| **#1 (High):** Wildcard `https://` allowlist & phishing URLs | **FIXED (PASS)** | `is_allowed_navigation_url` (`profiles.rs`, wired in `windows.rs`) enforces provider `allowed_hosts()` + verified OAuth domains (`meta.ai`, `meta.com`, `facebook.com`, `instagram.com`, `accounts.google.com`, `appleid.apple.com`, `challenges.cloudflare.com`, `hcaptcha.com`) and blocks userinfo (`@`), punycode (`xn--`), IPs, bare hosts, and unsafe schemes (`navigation_guard_allows_provider_and_oauth_and_blocks_phishing`). |
| **#2 (High):** `chrome-profiles/<uuid>` not wiped on delete | **FIXED (PASS)** | `wipe_account_profile` (`profiles.rs`) invokes `wipe_scoped_child_dir` on both `profiles/` and `chrome-profiles/` with `fs::canonicalize` containment & retry (`chrome_fallback_profile_wipe_deletes_target_and_blocks_traversal`). |
| **#4 (High):** Missing CI & security scanners | **FIXED (IN CI)** | Added `.github/workflows/ci.yml` using SHA-pinned Actions for `npm audit`, `tsc`, `eslint`, `cargo fmt`, `cargo clippy`, `cargo test`, `rustsec/audit-check`, `gitleaks`, and `CodeQL` (runs on Public repo). |
| **#5 (Medium):** Rust IPC missing calling-webview check | **FIXED (PASS)** | `commands.rs` enforces `require_main_webview` (`webview.label() == "main"`) and `require_main_and_unlocked` on every data/browser/backup command. |
| **#6 (Medium):** Backup restore validation | **FIXED (PASS)** | `restore_from` (`db.rs`) rejects symlinks/non-files, enforces 64 MB max size, opens read-only, verifies `PRAGMA integrity_check == ok`, and validates every restored account & task row (`rejects_bidi_override_and_corrupt_restore_files`). `open_at` also creates `pre-migration.sqlite` before future schema upgrades. |
| **#7 (Medium):** Log redaction & rotation | **FIXED (PASS)** | `redact_sensitive` (`security.rs`) masks secrets, URL query strings, emails, and Windows `Users\<name>` paths (`redact_sensitive_masks_emails_queries_and_user_paths`); `lib.rs` caps `app.log` at `2 MB` with `RotationStrategy::KeepOne`. |
| **#8 (Medium):** Unstripped release binary | **FIXED (PASS)** | `[profile.release]` (`Cargo.toml`) sets `strip = "symbols"`, `lto = "thin"`, `codegen-units = 1` (`ai-account-manager.exe` reduced to `12.22 MB`; zero source paths; `EXE_SECRET_LEAK=False`). |
| **#9 (Medium):** Unicode Bidi/control chars in labels & tasks | **FIXED (PASS)** | `validate_safe_text` (`db.rs`) rejects control & Bidi override chars (`U+202E`, zero-width chars, etc.). |
| **#11 (Low):** Stray `=ro` & Git repo | **FIXED (PASS)** | Removed empty `=ro` and pushed repo to `https://github.com/HACK-LOCK/ai-account-manager`. |
| **#3 (High — Phase 7):** Signed `tauri-plugin-updater` & Authenticode / installer tests | **REMAINING FOR PHASE 7** | Ready to implement when starting Phase 7 Windows release. |

**Latest Re-Verification Run (`task-1005`):** `tsc=0`, `eslint=0`, `vite build` ok, `npm audit` = `0 vulnerabilities`, `cargo test` = `22 passed; 0 failed`, `cargo clippy --all-targets -- -D warnings` = `0`, `cargo fmt --check` = `0`.

---

## Addendum 2 — Phase 7 Signed Updater & Key-Management Policy (`2026-12-22`)

- **Signed Updater:** Integrated `tauri-plugin-updater` (`2.14.1`) + `tauri-plugin-process` (`2.4.0`) with Ed25519 public key embedded in `src-tauri/tauri.conf.json` (`plugins.updater.pubkey`) and updates constrained to `https://github.com/hack-lock/ai-account-manager/releases/latest/download/latest.json`.
- **Private Key Handling:** Signing key generated outside the repository at `%USERPROFILE%\.tauri\ai-account-manager.key` (never committed to Git; stored only in local user storage / GitHub Actions Secrets `TAURI_SIGNING_PRIVATE_KEY` for release CI).
- **Rotation & Revocation Plan:** If the signing key is ever suspected compromised: (1) revoke/yank affected release assets on GitHub Releases, (2) generate a fresh Ed25519 keypair, (3) ship a release signed by the new key with manual download instructions and updated SHA-256 checksums, and (4) rotate GitHub Secrets immediately.
- **Authenticode Code Signing Disclosure:** No paid Windows Authenticode EV/OV certificate is attached to v1.0.0 binaries; Windows SmartScreen may warn on first download, so users should verify the published `SHA256SUMS.txt` hash before executing.
