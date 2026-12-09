// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
use std::path::Path;
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
#[error(
    "failed to initialize sqlite local db at {}: {detail}",
    database_path.display()
)]
pub struct LocalStateDbStartupError {
    database_path: PathBuf,
    detail: String,
    #[source]
    source: anyhow::Error,
}

impl LocalStateDbStartupError {
    pub fn new(database_path: PathBuf, source: anyhow::Error) -> Self {
        Self {
            database_path,
            detail: format!("{source:#}"),
            source,
        }
    }

    pub fn is_corruption(&self) -> bool {
        codex_state::is_sqlite_corruption_error(&self.source)
    }

    pub fn database_path(&self) -> &Path {
        self.database_path.as_path()
    }

    pub fn state_db_path(&self) -> &Path {
        self.database_path()
    }

    pub fn detail(&self) -> &str {
        self.detail.as_str()
    }
}
