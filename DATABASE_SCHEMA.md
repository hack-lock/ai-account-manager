# AI ACCOUNT MANAGER — Database Schema

> **Status:** Phase 0 — Architecture (Documents Only, No Code)  
> **Engine:** SQLite 3 (embedded via `rusqlite` `bundled` feature)  
> **File Location:** `%LOCALAPPDATA%\com.aiaccountmanager.desktop\data\manager.sqlite`  
> **Security Rule:** **NEVER** store passwords, session cookies, auth headers, bearer tokens, or refresh tokens in this database. All login sessions reside exclusively inside each account's isolated WebView2 browser profile.

---

## 1. SQLite Configuration (Applied on Connection Open)

```sql
PRAGMA foreign_keys = ON;
PRAGMA journal_mode = WAL;          -- Safe crash recovery and low write contention
PRAGMA synchronous = NORMAL;        -- Balanced durability and speed on laptops
PRAGMA busy_timeout = 5000;         -- Avoid transient SQLITE_BUSY errors
PRAGMA temp_store = MEMORY;
```

Database versioning uses SQLite's built-in `PRAGMA user_version` with forward-only transactional migrations executed inside Rust on app startup.

---

## 2. Entity-Relationship Diagram

```mermaid
erDiagram
    ACCOUNTS ||--o{ TASKS : "owns (cascade delete)"
    SCHEMA_MIGRATIONS {
        integer version PK
        text applied_at
    }
    ACCOUNTS {
        text id PK "UUIDv4 string (maps to 16-byte profile_identifier)"
        text provider_id "e.g. muse"
        text label "User-friendly display name"
        text isolation_mode "named_profile or data_directory"
        integer sort_order "Determines Ctrl+1..9 slot"
        integer is_pinned "1 skips auto-hibernate"
        text created_at "ISO-8601 UTC"
        text updated_at "ISO-8601 UTC"
        text last_opened_at "ISO-8601 UTC nullable"
    }
    TASKS {
        text id PK "UUIDv4 string"
        text account_id FK "References accounts(id) ON DELETE CASCADE"
        text title "Short task label"
        text note "Optional plain-text note"
        text status "waiting | running | done"
        integer sort_order "Order within status column"
        text created_at "ISO-8601 UTC"
        text updated_at "ISO-8601 UTC"
    }
    SETTINGS {
        text key PK "Setting name"
        text value "Plain JSON/text value (non-sensitive)"
        blob encrypted_value "Windows DPAPI ciphertext (sensitive only)"
        integer is_encrypted "0 or 1"
        text updated_at "ISO-8601 UTC"
    }
```

---

## 3. Table Definitions (Initial Migration v1)

### 3.1 `schema_migrations`
Tracks applied SQL migrations cleanly.

```sql
CREATE TABLE IF NOT EXISTS schema_migrations (
    version    INTEGER PRIMARY KEY,
    applied_at TEXT    NOT NULL
);
```

### 3.2 `accounts`
Stores **only** account labels, provider binding, ordering, and profile isolation metadata. Zero credentials or session state.

```sql
CREATE TABLE IF NOT EXISTS accounts (
    id              TEXT    PRIMARY KEY NOT NULL, -- Canonical UUIDv4 (36 chars)
    provider_id     TEXT    NOT NULL DEFAULT 'muse',
    label           TEXT    NOT NULL CHECK (length(trim(label)) BETWEEN 1 AND 60),
    isolation_mode  TEXT    NOT NULL DEFAULT 'named_profile'
                            CHECK (isolation_mode IN ('named_profile', 'data_directory')),
    sort_order      INTEGER NOT NULL DEFAULT 0,
    is_pinned       INTEGER NOT NULL DEFAULT 0 CHECK (is_pinned IN (0, 1)),
    created_at      TEXT    NOT NULL,
    updated_at      TEXT    NOT NULL,
    last_opened_at  TEXT
);

CREATE INDEX IF NOT EXISTS idx_accounts_provider_order
    ON accounts (provider_id, sort_order, created_at);
```

**Design notes:**
- `id` is generated via UUIDv4 and converted to `[u8; 16]` for Tauri 2.13+ `profile_identifier`, or used as the directory name under `profiles/<id>/` in fallback mode.
- Runtime window state (`closed`, `open`, `hibernated`, `opening`, `error`) is **ephemeral in-memory state** owned by the Rust window manager — it is not persisted to SQLite so crashes never leave stale `"open"` flags.
- `sort_order` determines the account's `Ctrl+1..9` shortcut slot per active provider.

### 3.3 `tasks`
Simple local task board maintained per account. Zero cross-account API access.

```sql
CREATE TABLE IF NOT EXISTS tasks (
    id          TEXT    PRIMARY KEY NOT NULL, -- UUIDv4
    account_id  TEXT    NOT NULL,
    title       TEXT    NOT NULL CHECK (length(trim(title)) BETWEEN 1 AND 120),
    note        TEXT    NOT NULL DEFAULT '' CHECK (length(note) <= 1000),
    status      TEXT    NOT NULL DEFAULT 'waiting'
                        CHECK (status IN ('waiting', 'running', 'done')),
    sort_order  INTEGER NOT NULL DEFAULT 0,
    created_at  TEXT    NOT NULL,
    updated_at  TEXT    NOT NULL,
    FOREIGN KEY (account_id) REFERENCES accounts(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_tasks_account_status
    ON tasks (account_id, status, sort_order, created_at);
```

**Status label mapping:**
- `waiting` → displayed as **To Do** (or **Waiting** — confirmed before Phase 2)
- `running` → displayed as **Running**
- `done` → displayed as **Done**

### 3.4 `settings`
Key-value configuration table supporting optional Windows DPAPI encryption for any setting marked sensitive.

```sql
CREATE TABLE IF NOT EXISTS settings (
    key              TEXT    PRIMARY KEY NOT NULL,
    value            TEXT,
    encrypted_value  BLOB,
    is_encrypted     INTEGER NOT NULL DEFAULT 0 CHECK (is_encrypted IN (0, 1)),
    updated_at       TEXT    NOT NULL,
    CHECK (
        (is_encrypted = 0 AND encrypted_value IS NULL) OR
        (is_encrypted = 1 AND value IS NULL AND encrypted_value IS NOT NULL)
    )
);
```

### Default Seeded Settings

| `key` | Default `value` | Encrypted? | Description |
|---|---|---|---|
| `tier_mode` | `"free"` | No (or DPAPI if upgraded via license blob) | `"free"` (max 5) or `"paid"` (max 20+, up to design cap 50) |
| `max_accounts_paid` | `"25"` | No | Paid account cap (configurable 20–50) |
| `hibernate_minutes` | `"15"` | No | Auto-hibernate unfocused account windows after N minutes (`0` = manual only) |
| `max_open_windows` | `"6"` | No | Soft RAM guardrail for simultaneous open virtual browsers on 8 GB systems |
| `notifications_enabled` | `"true"` | No | Enable local desktop notifications (task completion, hibernate notice) |
| `theme` | `"dark"` | No | Dark professional theme (default) |
| `isolation_preference` | `"auto"` | No | `"auto"` (`named_profile` with `data_directory` fallback) or forced fallback for troubleshooting |
| `window_bounds_main` | `null` | No | Optional saved main window size/position |
| `license_blob` | (absent) | **Yes (DPAPI)** | Reserved for future offline signed tier activation if enabled |

---

## 4. Tier Enforcement Rules (Enforced in Rust Backend)

Enforcement happens atomically inside a SQLite transaction in Rust (never trusted solely to the frontend):

| Tier | Max Accounts per Active Provider | Design Capacity | Behavior at Limit |
|---|---|---|---|
| Free / Normal | **5** | 35–50 profiles supported | Reject insert with typed `AccountLimitReached { current, max, tier }`; UI displays clear message |
| Paid | **20+** (default 25, max 50) | 35–50 profiles supported | Reject insert if `>= max_accounts_paid` or hard design cap `50` with clear message |

```sql
-- Conceptual transactional check before INSERT INTO accounts:
SELECT COUNT(*) FROM accounts WHERE provider_id = ?1;
-- If count >= allowed_limit -> ROLLBACK and return AccountLimitReached error.
```

---

## 5. Account Removal & Complete Data Wipe Protocol

When the user deletes an account, Rust performs these ordered steps so neither orphaned browser data nor orphaned DB rows remain:

1. **Block new launches** for `account_id` (acquire per-account state lock).
2. **Close open WebView window** if active, and mark state as `deleting`.
3. **Wait for file-handle release** (WebView2 releases locks asynchronously on Windows): bounded retry loop (e.g., up to 5 attempts with 500 ms backoff).
4. **Wipe browser profile:**
   - If `isolation_mode == 'named_profile'`: call `app_handle.remove_profile(uuid_bytes).await`.
   - If `isolation_mode == 'data_directory'`: verify resolved path is strictly inside `%LOCALAPPDATA%\<bundle_id>\profiles\<account_uuid>` (canonical prefix check to prevent path traversal), then run `std::fs::remove_dir_all`.
5. **Verify wipe:** Confirm the target profile identifier is no longer returned by `fetch_profile_identifiers()` (or fallback directory no longer exists).
6. **Delete DB record:** `DELETE FROM accounts WHERE id = ?1;` (SQLite cascades deletion of all matching rows in `tasks`).
7. **If wipe fails** (e.g., OS still locking a file): abort step 6, restore UI status to `error` with actionable message ("Close all Muse windows and retry removal"), and never claim the data was wiped.

---

## 6. Explicitly Forbidden Data

The following columns or values must **never** exist in `manager.sqlite`:
- Passwords, password hashes, or login credentials
- Cookies, cookie jars, or exported session JSON
- OAuth/session/refresh tokens or API keys belonging to `muse.ai`
- Browsing history, page contents, or chat transcripts scraped from `muse.ai`
- Proxy lists, proxy credentials, or rotation logs
- Telemetry or user-identifying analytics

---

## 7. Backup & Reset Safety (Simple v1 Approach)

- Because sessions live only in WebView2 profiles, removing `manager.sqlite` resets labels/tasks/settings without touching cookies; conversely, wiping a profile resets only that account's login without affecting other accounts or tasks.
- A corrupted database is never silently overwritten — Rust surfaces a clear error and offers safe recovery (rename corrupt file to `manager.sqlite.bak-<timestamp>` only after explicit user confirmation).
