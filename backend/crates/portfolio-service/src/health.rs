use std::sync::Arc;

use portfolio_domain::repository::MaintenanceRepository;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealthStatus {
    Up,
    Down,
}

/// Liveness / readiness checks, like Spring Boot Actuator's health endpoint.
pub struct HealthService {
    maintenance: Arc<dyn MaintenanceRepository>,
}

impl std::fmt::Debug for HealthService {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HealthService").finish_non_exhaustive()
    }
}

impl HealthService {
    pub fn new(maintenance: Arc<dyn MaintenanceRepository>) -> Self {
        Self { maintenance }
    }

    /// Ready means the database answers.
    pub async fn readiness(&self) -> HealthStatus {
        match self.maintenance.ping().await {
            Ok(()) => HealthStatus::Up,
            Err(error) => {
                tracing::warn!(%error, "readiness check failed");
                HealthStatus::Down
            }
        }
    }
}
