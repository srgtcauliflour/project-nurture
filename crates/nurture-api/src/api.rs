//! Flutter-facing bridge functions. Keep all owner data local to this process.

use crate::CompanionService;
use nurture_core::Companion;
use std::sync::{Mutex, OnceLock};

static SERVICE: OnceLock<Mutex<Option<CompanionService>>> = OnceLock::new();

fn service_slot() -> &'static Mutex<Option<CompanionService>> {
    SERVICE.get_or_init(|| Mutex::new(None))
}

/// Stable, UI-safe representation of the companion's initial profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompanionDto {
    pub id: String,
    pub name: String,
    pub born_at_unix_seconds: u64,
    pub lifecycle_stage: String,
    pub experience: u64,
    pub curiosity: u8,
    pub creativity: u8,
    pub social_development: u8,
}

impl From<Companion> for CompanionDto {
    fn from(companion: Companion) -> Self {
        let lifecycle_stage = match companion.lifecycle_stage {
            nurture_core::LifecycleStage::Infant => "infant",
            nurture_core::LifecycleStage::Child => "child",
            nurture_core::LifecycleStage::Adolescent => "adolescent",
            nurture_core::LifecycleStage::Adult => "adult",
        }
        .to_owned();

        Self {
            id: companion.id,
            name: companion.name,
            born_at_unix_seconds: companion.born_at_unix_seconds,
            lifecycle_stage,
            experience: companion.development.experience,
            curiosity: companion.development.curiosity,
            creativity: companion.development.creativity,
            social_development: companion.development.social_development,
        }
    }
}

/// Opens the installation-local SQLite store. Call once during application startup.
pub fn initialise_store(database_path: String) -> Result<(), String> {
    let service =
        CompanionService::open(database_path).map_err(|error| error.to_string())?;
    let mut slot = service_slot()
        .lock()
        .map_err(|_| "companion service lock is unavailable".to_owned())?;
    *slot = Some(service);
    Ok(())
}

/// Returns the existing companion, or None on a first launch.
pub fn get_companion() -> Result<Option<CompanionDto>, String> {
    let slot = service_slot()
        .lock()
        .map_err(|_| "companion service lock is unavailable".to_owned())?;
    let service = slot
        .as_ref()
        .ok_or_else(|| "local store has not been initialised".to_owned())?;

    service
        .get_companion()
        .map(|value| value.map(CompanionDto::from))
        .map_err(|error| error.to_string())
}

/// Creates the installation's one companion. The database rejects duplicate births.
pub fn create_companion(name: String) -> Result<CompanionDto, String> {
    let slot = service_slot()
        .lock()
        .map_err(|_| "companion service lock is unavailable".to_owned())?;
    let service = slot
        .as_ref()
        .ok_or_else(|| "local store has not been initialised".to_owned())?;

    service
        .create_companion(&name)
        .map(CompanionDto::from)
        .map_err(|error| error.to_string())
}
