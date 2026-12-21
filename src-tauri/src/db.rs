use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::Mutex;

use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::Serialize;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::providers::find_adapter;
use crate::security::{parse_account_uuid, protect_bytes, unprotect_bytes};

pub const FREE_TIER_LIMIT: i64 = 5;
pub const DEFAULT_PAID_TIER_LIMIT: i64 = 25;
pub const MIN_PAID_TIER_LIMIT: i64 = 20;
pub const DESIGN_CAPACITY_CAP: i64 = 50;
pub const MAX_LABEL_LEN: usize = 60;
pub const MAX_TASK_TITLE_LEN: usize = 120;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskRecord {
    pub id: String,
    pub account_id: String,
    pub title: String,
    pub note: String,
    pub status: String,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountRecord {
    pub id: String,
    pub provider_id: String,
    pub label: String,
    pub isolation_mode: String,
    pub sort_order: i64,
    pub is_pinned: bool,
    pub created_at: String,
    pub updated_at: String,
    pub last_opened_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TierInfo {
    pub tier_mode: String,
    pub name: String,
    pub current_count: i64,
    pub max_accounts: i64,
    pub design_cap: i64,
}

pub struct Database {
    conn: Mutex<Connection>,
}

const MAX_RESTORE_FILE_BYTES: u64 = 64 * 1024 * 1024;
const CURRENT_SCHEMA_VERSION: i64 = 1;

fn is_forbidden_text_char(ch: char) -> bool {
    ch.is_control()
        || matches!(
            ch,
            '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}'
        )
}

fn validate_safe_text(input: &str, field_name: &str, max_len: usize) -> AppResult<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation(format!(
            "{field_name} cannot be empty."
        )));
    }
    if trimmed.chars().count() > max_len {
        return Err(AppError::Validation(format!(
            "{field_name} must be {max_len} characters or fewer."
        )));
    }
    if trimmed.chars().any(is_forbidden_text_char) {
        return Err(AppError::Validation(format!(
            "{field_name} contains unsupported control or directional characters."
        )));
    }
    Ok(trimmed.to_string())
}

impl Database {
    pub fn open_at(db_path: &Path) -> AppResult<Self> {
        if let Some(parent) = db_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| AppError::Database(format!("Failed to create data directory: {e}")))?;
        }
        if db_path.exists() {
            if let Ok(check_conn) = Connection::open(db_path) {
                let existing_ver: i64 = check_conn
                    .query_row("PRAGMA user_version;", [], |row| row.get(0))
                    .unwrap_or(0);
                if existing_ver > 0 && existing_ver < CURRENT_SCHEMA_VERSION {
                    let pre_mig = db_path.with_extension("pre-migration.sqlite");
                    if let Ok(mut dst) = Connection::open(&pre_mig) {
                        if let Ok(backup) = rusqlite::backup::Backup::new(&check_conn, &mut dst) {
                            let _ = backup.run_to_completion(
                                5,
                                std::time::Duration::from_millis(20),
                                None,
                            );
                        }
                    }
                }
            }
        }
        let conn = Connection::open(db_path)?;
        Self::init(conn)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> AppResult<Self> {
        let conn = Connection::open_in_memory()?;
        Self::init(conn)
    }

    fn init(conn: Connection) -> AppResult<Self> {
        conn.execute_batch(
            "PRAGMA foreign_keys = ON;
             PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA busy_timeout = 5000;
             PRAGMA temp_store = MEMORY;",
        )?;

        Self::run_migrations(&conn)?;
        Self::seed_defaults(&conn)?;

        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    fn run_migrations(conn: &Connection) -> AppResult<()> {
        let version: i64 = conn.query_row("PRAGMA user_version;", [], |row| row.get(0))?;

        if version < 1 {
            let tx = conn.unchecked_transaction()?;
            tx.execute_batch(
                "CREATE TABLE IF NOT EXISTS schema_migrations (
                    version    INTEGER PRIMARY KEY,
                    applied_at TEXT    NOT NULL
                );

                CREATE TABLE IF NOT EXISTS accounts (
                    id              TEXT    PRIMARY KEY NOT NULL,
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

                CREATE TABLE IF NOT EXISTS tasks (
                    id          TEXT    PRIMARY KEY NOT NULL,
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

                INSERT OR IGNORE INTO schema_migrations (version, applied_at)
                    VALUES (1, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'));

                PRAGMA user_version = 1;",
            )?;
            tx.commit()?;
        }

        Ok(())
    }

    fn seed_defaults(conn: &Connection) -> AppResult<()> {
        let defaults = [
            ("tier_mode", "free"),
            ("max_accounts_paid", "25"),
            ("hibernate_minutes", "15"),
            ("max_open_windows", "6"),
            ("notifications_enabled", "true"),
            ("theme", "auto"),
            ("isolation_preference", "auto"),
        ];

        for (key, value) in defaults {
            conn.execute(
                "INSERT OR IGNORE INTO settings (key, value, encrypted_value, is_encrypted, updated_at)
                 VALUES (?1, ?2, NULL, 0, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'));",
                params![key, value],
            )?;
        }

        Ok(())
    }

    fn lock_conn(&self) -> AppResult<std::sync::MutexGuard<'_, Connection>> {
        self.conn
            .lock()
            .map_err(|_| AppError::Internal("Database lock poisoned.".to_string()))
    }

    fn resolve_tier_limit(conn: &Connection) -> (String, i64) {
        let tier_mode: String = conn
            .query_row(
                "SELECT value FROM settings WHERE key = 'tier_mode' AND is_encrypted = 0;",
                [],
                |row| row.get::<_, Option<String>>(0),
            )
            .optional()
            .ok()
            .flatten()
            .flatten()
            .unwrap_or_else(|| "free".to_string());

        if tier_mode.eq_ignore_ascii_case("paid") {
            let paid_cap: i64 = conn
                .query_row(
                    "SELECT value FROM settings WHERE key = 'max_accounts_paid' AND is_encrypted = 0;",
                    [],
                    |row| row.get::<_, Option<String>>(0),
                )
                .optional()
                .ok()
                .flatten()
                .flatten()
                .and_then(|v| v.parse::<i64>().ok())
                .unwrap_or(DEFAULT_PAID_TIER_LIMIT)
                .clamp(MIN_PAID_TIER_LIMIT, DESIGN_CAPACITY_CAP);

            ("paid".to_string(), paid_cap)
        } else {
            ("free".to_string(), FREE_TIER_LIMIT)
        }
    }

    fn validate_label(label: &str) -> AppResult<String> {
        validate_safe_text(label, "Account name", MAX_LABEL_LEN)
    }

    fn validate_enabled_provider(provider_id: &str) -> AppResult<()> {
        let adapter = find_adapter(provider_id)
            .ok_or_else(|| AppError::Validation("Unknown AI provider.".to_string()))?;
        if !adapter.is_enabled() {
            return Err(AppError::ProviderDisabled(
                adapter.display_name().to_string(),
            ));
        }
        Ok(())
    }

    pub fn get_tier_info(&self, provider_id: &str) -> AppResult<TierInfo> {
        let conn = self.lock_conn()?;
        let (tier_mode, max_accounts) = Self::resolve_tier_limit(&conn);
        let current_count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM accounts WHERE provider_id = ?1;",
            params![provider_id],
            |row| row.get(0),
        )?;

        Ok(TierInfo {
            name: if tier_mode == "paid" {
                "Paid".to_string()
            } else {
                "Free".to_string()
            },
            tier_mode,
            current_count,
            max_accounts,
            design_cap: DESIGN_CAPACITY_CAP,
        })
    }

    pub fn list_accounts(&self, provider_id: &str) -> AppResult<Vec<AccountRecord>> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, provider_id, label, isolation_mode, sort_order, is_pinned,
                    created_at, updated_at, last_opened_at
             FROM accounts
             WHERE provider_id = ?1
             ORDER BY sort_order ASC, created_at ASC;",
        )?;

        let rows = stmt.query_map(params![provider_id], |row| {
            let pinned_int: i64 = row.get(5)?;
            Ok(AccountRecord {
                id: row.get(0)?,
                provider_id: row.get(1)?,
                label: row.get(2)?,
                isolation_mode: row.get(3)?,
                sort_order: row.get(4)?,
                is_pinned: pinned_int != 0,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
                last_opened_at: row.get(8)?,
            })
        })?;

        let mut accounts = Vec::new();
        for row in rows {
            accounts.push(row?);
        }
        Ok(accounts)
    }

    pub fn add_account(&self, provider_id: &str, label: &str) -> AppResult<AccountRecord> {
        Self::validate_enabled_provider(provider_id)?;
        let clean_label = Self::validate_label(label)?;
        let new_id = Uuid::new_v4().to_string();

        let mut conn = self.lock_conn()?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;

        let (tier_mode, max_accounts) = Self::resolve_tier_limit(&tx);
        let current_count: i64 = tx.query_row(
            "SELECT COUNT(*) FROM accounts WHERE provider_id = ?1;",
            params![provider_id],
            |row| row.get(0),
        )?;

        if current_count >= max_accounts {
            return Err(AppError::AccountLimitReached {
                tier: if tier_mode == "paid" {
                    "Paid".to_string()
                } else {
                    "Free".to_string()
                },
                current: current_count,
                max: max_accounts,
            });
        }

        let next_order: i64 = tx.query_row(
            "SELECT COALESCE(MAX(sort_order) + 1, 0) FROM accounts WHERE provider_id = ?1;",
            params![provider_id],
            |row| row.get(0),
        )?;

        tx.execute(
            "INSERT INTO accounts (id, provider_id, label, isolation_mode, sort_order, is_pinned, created_at, updated_at)
             VALUES (?1, ?2, ?3, 'named_profile', ?4, 0,
                     strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
                     strftime('%Y-%m-%dT%H:%M:%fZ', 'now'));",
            params![new_id, provider_id, clean_label, next_order],
        )?;

        let record = tx.query_row(
            "SELECT id, provider_id, label, isolation_mode, sort_order, is_pinned,
                    created_at, updated_at, last_opened_at
             FROM accounts WHERE id = ?1;",
            params![new_id],
            |row| {
                let pinned_int: i64 = row.get(5)?;
                Ok(AccountRecord {
                    id: row.get(0)?,
                    provider_id: row.get(1)?,
                    label: row.get(2)?,
                    isolation_mode: row.get(3)?,
                    sort_order: row.get(4)?,
                    is_pinned: pinned_int != 0,
                    created_at: row.get(6)?,
                    updated_at: row.get(7)?,
                    last_opened_at: row.get(8)?,
                })
            },
        )?;

        tx.commit()?;
        Ok(record)
    }

    pub fn rename_account(&self, id: &str, label: &str) -> AppResult<AccountRecord> {
        let uuid = parse_account_uuid(id)?.to_string();
        let clean_label = Self::validate_label(label)?;
        let conn = self.lock_conn()?;

        let updated = conn.execute(
            "UPDATE accounts
             SET label = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE id = ?2;",
            params![clean_label, uuid],
        )?;

        if updated == 0 {
            return Err(AppError::NotFound);
        }

        let record = conn.query_row(
            "SELECT id, provider_id, label, isolation_mode, sort_order, is_pinned,
                    created_at, updated_at, last_opened_at
             FROM accounts WHERE id = ?1;",
            params![uuid],
            |row| {
                let pinned_int: i64 = row.get(5)?;
                Ok(AccountRecord {
                    id: row.get(0)?,
                    provider_id: row.get(1)?,
                    label: row.get(2)?,
                    isolation_mode: row.get(3)?,
                    sort_order: row.get(4)?,
                    is_pinned: pinned_int != 0,
                    created_at: row.get(6)?,
                    updated_at: row.get(7)?,
                    last_opened_at: row.get(8)?,
                })
            },
        )?;

        Ok(record)
    }

    pub fn set_account_pinned(&self, id: &str, is_pinned: bool) -> AppResult<AccountRecord> {
        let uuid = parse_account_uuid(id)?.to_string();
        let conn = self.lock_conn()?;

        let updated = conn.execute(
            "UPDATE accounts
             SET is_pinned = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE id = ?2;",
            params![i64::from(is_pinned), uuid],
        )?;

        if updated == 0 {
            return Err(AppError::NotFound);
        }

        let record = conn.query_row(
            "SELECT id, provider_id, label, isolation_mode, sort_order, is_pinned,
                    created_at, updated_at, last_opened_at
             FROM accounts WHERE id = ?1;",
            params![uuid],
            |row| {
                let pinned_int: i64 = row.get(5)?;
                Ok(AccountRecord {
                    id: row.get(0)?,
                    provider_id: row.get(1)?,
                    label: row.get(2)?,
                    isolation_mode: row.get(3)?,
                    sort_order: row.get(4)?,
                    is_pinned: pinned_int != 0,
                    created_at: row.get(6)?,
                    updated_at: row.get(7)?,
                    last_opened_at: row.get(8)?,
                })
            },
        )?;

        Ok(record)
    }

    #[allow(dead_code)]
    pub fn reorder_accounts(&self, provider_id: &str, ordered_ids: &[String]) -> AppResult<()> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        for (idx, id) in ordered_ids.iter().enumerate() {
            let uuid = parse_account_uuid(id)?.to_string();
            let order = i64::try_from(idx)
                .map_err(|_| AppError::Validation("Invalid account order.".to_string()))?;
            tx.execute(
                "UPDATE accounts
                 SET sort_order = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                 WHERE id = ?2 AND provider_id = ?3;",
                params![order, uuid, provider_id],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn get_account(&self, id: &str) -> AppResult<AccountRecord> {
        let uuid = parse_account_uuid(id)?.to_string();
        let conn = self.lock_conn()?;
        conn.query_row(
            "SELECT id, provider_id, label, isolation_mode, sort_order, is_pinned,
                    created_at, updated_at, last_opened_at
             FROM accounts WHERE id = ?1;",
            params![uuid],
            |row| {
                let pinned_int: i64 = row.get(5)?;
                Ok(AccountRecord {
                    id: row.get(0)?,
                    provider_id: row.get(1)?,
                    label: row.get(2)?,
                    isolation_mode: row.get(3)?,
                    sort_order: row.get(4)?,
                    is_pinned: pinned_int != 0,
                    created_at: row.get(6)?,
                    updated_at: row.get(7)?,
                    last_opened_at: row.get(8)?,
                })
            },
        )
        .optional()?
        .ok_or(AppError::NotFound)
    }

    pub fn update_account_isolation_mode(&self, id: &str, mode: &str) -> AppResult<()> {
        if mode != "named_profile" && mode != "data_directory" {
            return Err(AppError::Validation("Invalid isolation mode.".to_string()));
        }
        let uuid = parse_account_uuid(id)?.to_string();
        let conn = self.lock_conn()?;
        conn.execute(
            "UPDATE accounts
             SET isolation_mode = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE id = ?2;",
            params![mode, uuid],
        )?;
        Ok(())
    }

    pub fn touch_account_last_opened(&self, id: &str) -> AppResult<()> {
        let uuid = parse_account_uuid(id)?.to_string();
        let conn = self.lock_conn()?;
        conn.execute(
            "UPDATE accounts
             SET last_opened_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE id = ?1;",
            params![uuid],
        )?;
        Ok(())
    }

    /// Remove account row (cascading tasks). Caller must complete profile wipe first.
    pub fn delete_account_row(&self, id: &str) -> AppResult<()> {
        let uuid = parse_account_uuid(id)?.to_string();
        let conn = self.lock_conn()?;
        let deleted = conn.execute("DELETE FROM accounts WHERE id = ?1;", params![uuid])?;
        if deleted == 0 {
            return Err(AppError::NotFound);
        }
        Ok(())
    }

    // ------------------------------------------------------------------------
    // Task Board CRUD (persisted locally in SQLite)
    // ------------------------------------------------------------------------

    pub fn list_tasks_for_provider(&self, provider_id: &str) -> AppResult<Vec<TaskRecord>> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT t.id, t.account_id, t.title, t.note, t.status, t.sort_order,
                    t.created_at, t.updated_at
             FROM tasks t
             INNER JOIN accounts a ON a.id = t.account_id
             WHERE a.provider_id = ?1
             ORDER BY t.sort_order ASC, t.created_at ASC;",
        )?;

        let rows = stmt.query_map(params![provider_id], |row| {
            Ok(TaskRecord {
                id: row.get(0)?,
                account_id: row.get(1)?,
                title: row.get(2)?,
                note: row.get(3)?,
                status: row.get(4)?,
                sort_order: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        })?;

        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn add_task(&self, account_id: &str, title: &str) -> AppResult<TaskRecord> {
        let acct_uuid = parse_account_uuid(account_id)?.to_string();
        let clean_title = validate_safe_text(title, "Task title", MAX_TASK_TITLE_LEN)?;

        let task_id = Uuid::new_v4().to_string();
        let conn = self.lock_conn()?;

        let exists: bool = conn
            .query_row(
                "SELECT 1 FROM accounts WHERE id = ?1;",
                params![acct_uuid],
                |_| Ok(true),
            )
            .optional()?
            .unwrap_or(false);
        if !exists {
            return Err(AppError::NotFound);
        }

        let next_order: i64 = conn.query_row(
            "SELECT COALESCE(MAX(sort_order) + 1, 0) FROM tasks WHERE account_id = ?1;",
            params![acct_uuid],
            |row| row.get(0),
        )?;

        conn.execute(
            "INSERT INTO tasks (id, account_id, title, note, status, sort_order, created_at, updated_at)
             VALUES (?1, ?2, ?3, '', 'waiting', ?4,
                     strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
                     strftime('%Y-%m-%dT%H:%M:%fZ', 'now'));",
            params![task_id, acct_uuid, clean_title, next_order],
        )?;

        let record = conn.query_row(
            "SELECT id, account_id, title, note, status, sort_order, created_at, updated_at
             FROM tasks WHERE id = ?1;",
            params![task_id],
            |row| {
                Ok(TaskRecord {
                    id: row.get(0)?,
                    account_id: row.get(1)?,
                    title: row.get(2)?,
                    note: row.get(3)?,
                    status: row.get(4)?,
                    sort_order: row.get(5)?,
                    created_at: row.get(6)?,
                    updated_at: row.get(7)?,
                })
            },
        )?;
        Ok(record)
    }

    pub fn update_task_status(&self, task_id: &str, status: &str) -> AppResult<TaskRecord> {
        let uuid = parse_account_uuid(task_id)?.to_string();
        if !matches!(status, "waiting" | "running" | "done") {
            return Err(AppError::Validation("Invalid task status.".to_string()));
        }
        let conn = self.lock_conn()?;
        let updated = conn.execute(
            "UPDATE tasks
             SET status = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE id = ?2;",
            params![status, uuid],
        )?;
        if updated == 0 {
            return Err(AppError::NotFound);
        }

        let record = conn.query_row(
            "SELECT id, account_id, title, note, status, sort_order, created_at, updated_at
             FROM tasks WHERE id = ?1;",
            params![uuid],
            |row| {
                Ok(TaskRecord {
                    id: row.get(0)?,
                    account_id: row.get(1)?,
                    title: row.get(2)?,
                    note: row.get(3)?,
                    status: row.get(4)?,
                    sort_order: row.get(5)?,
                    created_at: row.get(6)?,
                    updated_at: row.get(7)?,
                })
            },
        )?;
        Ok(record)
    }

    pub fn delete_task(&self, task_id: &str) -> AppResult<()> {
        let uuid = parse_account_uuid(task_id)?.to_string();
        let conn = self.lock_conn()?;
        let deleted = conn.execute("DELETE FROM tasks WHERE id = ?1;", params![uuid])?;
        if deleted == 0 {
            return Err(AppError::NotFound);
        }
        Ok(())
    }

    // ------------------------------------------------------------------------
    // Online Backup / Safe Restore (`rusqlite::backup`)
    // ------------------------------------------------------------------------

    pub fn backup_to(&self, dest_path: &Path) -> AppResult<()> {
        if let Some(parent) = dest_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| AppError::Database(format!("Cannot create backup folder: {e}")))?;
        }
        let src = self.lock_conn()?;
        let mut dst = Connection::open(dest_path)?;
        let backup = rusqlite::backup::Backup::new(&src, &mut dst)?;
        backup.run_to_completion(5, std::time::Duration::from_millis(20), None)?;
        Ok(())
    }

    pub fn restore_from(&self, src_path: &Path) -> AppResult<()> {
        let meta = fs::symlink_metadata(src_path)
            .map_err(|_| AppError::Validation("Backup file not found.".to_string()))?;
        if meta.file_type().is_symlink() || !meta.is_file() {
            return Err(AppError::Validation(
                "Backup source must be a regular local file.".to_string(),
            ));
        }
        if meta.len() == 0 || meta.len() > MAX_RESTORE_FILE_BYTES {
            return Err(AppError::Validation(
                "Backup file size is invalid or exceeds 64 MB limit.".to_string(),
            ));
        }

        let src =
            Connection::open_with_flags(src_path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;

        let integrity: String = src
            .query_row("PRAGMA integrity_check;", [], |row| row.get(0))
            .map_err(|_| {
                AppError::Validation("Backup file failed SQLite integrity check.".to_string())
            })?;
        if !integrity.eq_ignore_ascii_case("ok") {
            return Err(AppError::Validation(
                "Backup database integrity check failed.".to_string(),
            ));
        }

        // Validate required tables exist before overwriting live database.
        for table in ["accounts", "tasks", "settings"] {
            let ok: bool = src
                .query_row(
                    "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1;",
                    params![table],
                    |_| Ok(true),
                )
                .optional()?
                .unwrap_or(false);
            if !ok {
                return Err(AppError::Validation(format!(
                    "Backup file is missing required table '{table}'."
                )));
            }
        }

        // Validate restored account and task payloads before copying into live DB.
        {
            let mut stmt = src.prepare("SELECT id, provider_id, label FROM accounts;")?;
            let rows = stmt.query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })?;
            let mut count = 0usize;
            for row in rows {
                let (id, provider_id, label) = row?;
                count += 1;
                if count > DESIGN_CAPACITY_CAP as usize {
                    return Err(AppError::Validation(
                        "Backup exceeds maximum supported account count.".to_string(),
                    ));
                }
                parse_account_uuid(&id)?;
                if find_adapter(&provider_id).is_none() {
                    return Err(AppError::Validation(
                        "Backup contains an unsupported AI provider.".to_string(),
                    ));
                }
                validate_safe_text(&label, "Account name", MAX_LABEL_LEN)?;
            }
        }
        {
            let mut stmt = src.prepare("SELECT title FROM tasks;")?;
            let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
            for row in rows {
                let title = row?;
                validate_safe_text(&title, "Task title", MAX_TASK_TITLE_LEN)?;
            }
        }

        let mut dst = self.lock_conn()?;
        {
            let backup = rusqlite::backup::Backup::new(&src, &mut dst)?;
            backup.run_to_completion(5, std::time::Duration::from_millis(20), None)?;
        }
        Self::run_migrations(&dst)?;
        Self::seed_defaults(&dst)?;
        Ok(())
    }

    pub fn get_setting(&self, key: &str) -> AppResult<Option<String>> {
        let conn = self.lock_conn()?;
        let value = conn
            .query_row(
                "SELECT value FROM settings WHERE key = ?1 AND is_encrypted = 0;",
                params![key],
                |row| row.get::<_, Option<String>>(0),
            )
            .optional()?
            .flatten();
        Ok(value)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> AppResult<()> {
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO settings (key, value, encrypted_value, is_encrypted, updated_at)
             VALUES (?1, ?2, NULL, 0, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
             ON CONFLICT(key) DO UPDATE SET
                value = excluded.value,
                encrypted_value = NULL,
                is_encrypted = 0,
                updated_at = excluded.updated_at;",
            params![key, value],
        )?;
        Ok(())
    }

    #[allow(dead_code)]
    pub fn set_encrypted_setting(&self, key: &str, plaintext: &str) -> AppResult<()> {
        let ciphertext = protect_bytes(plaintext.as_bytes())?;
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO settings (key, value, encrypted_value, is_encrypted, updated_at)
             VALUES (?1, NULL, ?2, 1, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
             ON CONFLICT(key) DO UPDATE SET
                value = NULL,
                encrypted_value = excluded.encrypted_value,
                is_encrypted = 1,
                updated_at = excluded.updated_at;",
            params![key, ciphertext],
        )?;
        Ok(())
    }

    #[allow(dead_code)]
    pub fn get_encrypted_setting(&self, key: &str) -> AppResult<Option<String>> {
        let conn = self.lock_conn()?;
        let blob: Option<Vec<u8>> = conn
            .query_row(
                "SELECT encrypted_value FROM settings WHERE key = ?1 AND is_encrypted = 1;",
                params![key],
                |row| row.get::<_, Option<Vec<u8>>>(0),
            )
            .optional()?
            .flatten();

        match blob {
            Some(bytes) => {
                let decrypted = unprotect_bytes(&bytes)?;
                let text = String::from_utf8(decrypted).map_err(|_| {
                    AppError::Crypto("Decrypted setting is not valid UTF-8.".to_string())
                })?;
                Ok(Some(text))
            }
            None => Ok(None),
        }
    }

    pub fn get_plain_settings(&self) -> AppResult<HashMap<String, String>> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT key, value FROM settings WHERE is_encrypted = 0 AND value IS NOT NULL;",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        let mut map = HashMap::new();
        for row in rows {
            let (k, v) = row?;
            map.insert(k, v);
        }
        Ok(map)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::{profiles_root, wipe_fallback_profile_dir};
    use crate::security::redact_sensitive;

    #[test]
    fn schema_has_no_forbidden_secret_columns() {
        let db = Database::open_in_memory().expect("open db");
        let conn = db.lock_conn().expect("lock");
        let forbidden = ["password", "cookie", "token", "session", "secret"];

        for table in ["accounts", "tasks", "settings"] {
            let mut stmt = conn
                .prepare(&format!("PRAGMA table_info({table});"))
                .expect("pragma");
            let cols: Vec<String> = stmt
                .query_map([], |row| row.get::<_, String>(1))
                .expect("map")
                .map(|r| r.expect("col").to_ascii_lowercase())
                .collect();

            for col in &cols {
                for bad in forbidden {
                    assert!(
                        !col.contains(bad),
                        "Forbidden column '{col}' found in table '{table}'"
                    );
                }
            }
        }
    }

    #[test]
    fn migration_is_idempotent() {
        let db = Database::open_in_memory().expect("open db");
        let conn = db.lock_conn().expect("lock");
        Database::run_migrations(&conn).expect("rerun migrations");
        Database::seed_defaults(&conn).expect("rerun seed");
        let version: i64 = conn
            .query_row("PRAGMA user_version;", [], |row| row.get(0))
            .expect("version");
        assert_eq!(version, 1);
    }

    #[test]
    fn account_crud_and_validation() {
        let db = Database::open_in_memory().expect("open db");

        // Reject invalid labels & disabled providers
        assert!(db.add_account("muse", "   ").is_err());
        assert!(db.add_account("muse", &"a".repeat(61)).is_err());
        assert!(db.add_account("claude", "My Claude").is_err());

        let a1 = db.add_account("muse", "  Work Muse  ").expect("add a1");
        assert_eq!(a1.label, "Work Muse");
        assert_eq!(a1.sort_order, 0);

        let a2 = db.add_account("muse", "Personal").expect("add a2");
        assert_eq!(a2.sort_order, 1);

        let list = db.list_accounts("muse").expect("list");
        assert_eq!(list.len(), 2);

        let renamed = db.rename_account(&a1.id, "Client Work").expect("rename");
        assert_eq!(renamed.label, "Client Work");

        let pinned = db.set_account_pinned(&a1.id, true).expect("pin");
        assert!(pinned.is_pinned);

        db.reorder_accounts("muse", &[a2.id.clone(), a1.id.clone()])
            .expect("reorder");
        let reordered = db.list_accounts("muse").expect("list reordered");
        assert_eq!(reordered[0].id, a2.id);

        db.delete_account_row(&a1.id).expect("delete");
        assert_eq!(db.list_accounts("muse").expect("list").len(), 1);
    }

    #[test]
    fn free_and_paid_tier_limits_enforced() {
        let db = Database::open_in_memory().expect("open db");

        // Free tier allows 5, rejects 6th
        for i in 1..=5 {
            db.add_account("muse", &format!("Account {i}"))
                .expect("free account");
        }
        let err = db
            .add_account("muse", "Account 6")
            .expect_err("6th must fail");
        assert!(matches!(
            err,
            AppError::AccountLimitReached {
                current: 5,
                max: 5,
                ..
            }
        ));

        // Paid tier defaults to 25, supports 20+ up to design cap 50
        db.set_setting("tier_mode", "paid").expect("set paid");
        let info = db.get_tier_info("muse").expect("tier info");
        assert_eq!(info.max_accounts, 25);

        for i in 6..=25 {
            db.add_account("muse", &format!("Account {i}"))
                .expect("paid account");
        }
        assert!(matches!(
            db.add_account("muse", "Account 26"),
            Err(AppError::AccountLimitReached {
                current: 25,
                max: 25,
                ..
            })
        ));

        // Even if configured above 50, hard design cap clamps at 50
        db.set_setting("max_accounts_paid", "999")
            .expect("set high cap");
        let clamped = db.get_tier_info("muse").expect("clamped info");
        assert_eq!(clamped.max_accounts, 50);
    }

    #[test]
    fn deleting_account_cascades_tasks() {
        let db = Database::open_in_memory().expect("open db");
        let a = db.add_account("muse", "Cascade Test").expect("add");
        {
            let conn = db.lock_conn().expect("lock");
            conn.execute(
                "INSERT INTO tasks (id, account_id, title, status, sort_order, created_at, updated_at)
                 VALUES (?1, ?2, 'Test task', 'waiting', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z');",
                params![Uuid::new_v4().to_string(), a.id],
            )
            .expect("insert task");
        }
        db.delete_account_row(&a.id).expect("delete");
        let conn = db.lock_conn().expect("lock");
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM tasks;", [], |r| r.get(0))
            .expect("count");
        assert_eq!(count, 0);
    }

    #[cfg(windows)]
    #[test]
    fn dpapi_encrypted_setting_roundtrip() {
        let db = Database::open_in_memory().expect("open db");
        let secret = "offline-license-sample-value";
        db.set_encrypted_setting("license_blob", secret)
            .expect("encrypt setting");

        // Plain getter must NOT expose encrypted setting
        assert_eq!(db.get_setting("license_blob").expect("plain"), None);

        // Verify raw DB blob is not plaintext
        {
            let conn = db.lock_conn().expect("lock");
            let raw: Vec<u8> = conn
                .query_row(
                    "SELECT encrypted_value FROM settings WHERE key = 'license_blob';",
                    [],
                    |r| r.get(0),
                )
                .expect("raw blob");
            assert_ne!(raw, secret.as_bytes());
        }

        let roundtrip = db
            .get_encrypted_setting("license_blob")
            .expect("decrypt")
            .expect("some");
        assert_eq!(roundtrip, secret);
    }

    #[test]
    fn profile_wipe_blocks_traversal_and_deletes_valid_folder() {
        let temp_base = std::env::temp_dir().join(format!("aam-wipe-test-{}", Uuid::new_v4()));
        let valid_id = Uuid::new_v4().to_string();
        let target = profiles_root(&temp_base).join(&valid_id);
        fs::create_dir_all(&target).expect("create dir");
        fs::write(target.join("session.bin"), b"dummy").expect("write dummy");

        // Traversal & malformed IDs rejected
        assert!(wipe_fallback_profile_dir(&temp_base, "../escape").is_err());
        assert!(wipe_fallback_profile_dir(&temp_base, "not-a-uuid").is_err());
        assert!(target.exists());

        // Valid UUID wiped cleanly
        wipe_fallback_profile_dir(&temp_base, &valid_id).expect("wipe ok");
        assert!(!target.exists());

        let _ = fs::remove_dir_all(&temp_base);
    }

    #[test]
    fn log_redaction_strips_sensitive_markers() {
        assert_eq!(
            redact_sensitive("Authorization: Bearer abc123"),
            "[REDACTED_SENSITIVE_CONTENT]"
        );
        assert_eq!(
            redact_sensitive("Set-Cookie: session=xyz"),
            "[REDACTED_SENSITIVE_CONTENT]"
        );
        assert_eq!(
            redact_sensitive("Account opened successfully"),
            "Account opened successfully"
        );
    }

    #[test]
    fn task_crud_and_validation() {
        let db = Database::open_in_memory().expect("open db");
        let a = db.add_account("muse", "Task Owner").expect("add account");

        assert!(db.add_task(&a.id, "   ").is_err());
        assert!(db.add_task(&a.id, &"x".repeat(121)).is_err());

        let t = db.add_task(&a.id, "  Draft prompt  ").expect("add task");
        assert_eq!(t.title, "Draft prompt");
        assert_eq!(t.status, "waiting");

        let running = db.update_task_status(&t.id, "running").expect("to running");
        assert_eq!(running.status, "running");
        assert!(db.update_task_status(&t.id, "invalid").is_err());

        let list = db.list_tasks_for_provider("muse").expect("list");
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, t.id);

        db.delete_task(&t.id).expect("delete task");
        assert!(db
            .list_tasks_for_provider("muse")
            .expect("empty")
            .is_empty());
    }

    #[test]
    fn sqlite_online_backup_and_restore_roundtrip() {
        let temp_dir = std::env::temp_dir().join(format!("aam-backup-test-{}", Uuid::new_v4()));
        fs::create_dir_all(&temp_dir).expect("mkdir");
        let backup_file = temp_dir.join("backup.sqlite");

        let db = Database::open_in_memory().expect("open db");
        let a = db.add_account("muse", "Backup Account").expect("add");
        db.add_task(&a.id, "Keep this task").expect("add task");
        db.backup_to(&backup_file).expect("backup ok");
        assert!(backup_file.exists());

        // Restore into a fresh empty DB and verify data matches.
        let restored = Database::open_in_memory().expect("open fresh");
        restored.restore_from(&backup_file).expect("restore ok");
        let accounts = restored.list_accounts("muse").expect("accounts");
        assert_eq!(accounts.len(), 1);
        assert_eq!(accounts[0].label, "Backup Account");
        let tasks = restored.list_tasks_for_provider("muse").expect("tasks");
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].title, "Keep this task");

        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn rejects_bidi_override_and_corrupt_restore_files() {
        let db = Database::open_in_memory().expect("open db");
        assert!(db.add_account("muse", "Admin\u{202E}Fake").is_err());

        let acct = db.add_account("muse", "Safe Account").expect("add");
        assert!(db.add_task(&acct.id, "Run\u{202E}Evil").is_err());

        let temp_dir = std::env::temp_dir().join(format!("aam-corrupt-test-{}", Uuid::new_v4()));
        fs::create_dir_all(&temp_dir).expect("mkdir");
        let corrupt = temp_dir.join("corrupt.sqlite");
        fs::write(&corrupt, b"not a valid sqlite file").expect("write");
        assert!(db.restore_from(&corrupt).is_err());

        let empty = temp_dir.join("empty.sqlite");
        fs::write(&empty, b"").expect("write");
        assert!(db.restore_from(&empty).is_err());

        let _ = fs::remove_dir_all(&temp_dir);
    }
}
