//! Application-facing service boundary between UI bindings and the domain core.
//! Keep platform UI dependencies out of this crate; this crate is the FFI boundary.

pub mod api;
mod frb_generated;

use nurture_core::{Companion, CompanionRepository, PersistenceError};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// Owns the local companion repository and exposes safe first-launch operations.
/// Destructive reset is deliberately not exposed through this application API.
pub struct CompanionService {
    repository: CompanionRepository,
}

impl CompanionService {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, PersistenceError> {
        Ok(Self {
            repository: CompanionRepository::open(path)?,
        })
    }

    pub fn in_memory() -> Result<Self, PersistenceError> {
        Ok(Self {
            repository: CompanionRepository::in_memory()?,
        })
    }

    pub fn get_companion(&self) -> Result<Option<Companion>, PersistenceError> {
        self.repository.get()
    }

    /// Creates the installation's only companion. The database enforces uniqueness.
    pub fn create_companion(&self, name: &str) -> Result<Companion, PersistenceError> {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| PersistenceError::ClockUnavailable)?
            .as_nanos();
        let sequence = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let id = format!("nurture-{timestamp}-{sequence}");
        self.repository.create(&id, name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_launch_has_no_companion_and_birth_creates_one() {
        let service = CompanionService::in_memory().unwrap();
        assert!(service.get_companion().unwrap().is_none());

        let companion = service.create_companion("Moss").unwrap();
        assert_eq!(companion.name, "Moss");
        assert!(service.get_companion().unwrap().is_some());
    }

    #[test]
    fn service_rejects_a_second_birth() {
        let service = CompanionService::in_memory().unwrap();
        service.create_companion("Moss").unwrap();

        assert!(matches!(
            service.create_companion("Fern"),
            Err(PersistenceError::CompanionAlreadyExists)
        ));
    }

    #[test]
    fn companion_is_restored_after_service_reopen() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("companion.sqlite");
        let created = {
            let service = CompanionService::open(&path).unwrap();
            service.create_companion("Clover").unwrap()
        };

        let reopened = CompanionService::open(&path).unwrap();
        assert_eq!(reopened.get_companion().unwrap(), Some(created));
    }

    #[test]
    fn blank_name_does_not_create_a_companion() {
        let service = CompanionService::in_memory().unwrap();
        assert!(matches!(
            service.create_companion("  "),
            Err(PersistenceError::EmptyName)
        ));
        assert!(service.get_companion().unwrap().is_none());
    }
}
