use std::sync::Arc;

use portfolio_service::Services;

use crate::security::AdminAuth;

/// Shared state handed to every controller.
#[derive(Debug, Clone)]
pub struct AppState {
    pub services: Arc<Services>,
    pub auth: Arc<AdminAuth>,
}

impl AppState {
    pub fn new(services: Arc<Services>, auth: AdminAuth) -> Self {
        Self {
            services,
            auth: Arc::new(auth),
        }
    }
}
