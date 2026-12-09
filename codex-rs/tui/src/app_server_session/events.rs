// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
//! Retains the logical backend that produced a session event before UI dispatch.
//! Backend identity survives reconnects; it is not a transport generation or wire ID.

use crate::backend_id::BackendId;
use codex_app_server_client::AppServerEvent;

pub(crate) struct AppServerSessionEvent {
    pub(crate) backend_id: BackendId,
    pub(crate) event: AppServerEvent,
}
