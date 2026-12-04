//! Platform-independent Project Nurture domain foundation.
//! No networking, inference runtime, UI, or platform APIs belong here.

mod persistence;

pub use persistence::{CompanionRepository, PersistenceError};

use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LifecycleStage {
    Infant,
    Child,
    Adolescent,
    Adult,
}

impl LifecycleStage {
    pub(crate) fn as_db_value(&self) -> &'static str {
        match self {
            Self::Infant => "infant",
            Self::Child => "child",
            Self::Adolescent => "adolescent",
            Self::Adult => "adult",
        }
    }

    pub(crate) fn from_db_value(value: &str) -> Result<Self, PersistenceError> {
        match value {
            "infant" => Ok(Self::Infant),
            "child" => Ok(Self::Child),
            "adolescent" => Ok(Self::Adolescent),
            "adult" => Ok(Self::Adult),
            other => Err(PersistenceError::InvalidStoredValue(format!(
                "unknown lifecycle stage: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DevelopmentProfile {
    pub experience: u64,
    pub curiosity: u8,
    pub creativity: u8,
    pub social_development: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Companion {
    pub id: String,
    pub name: String,
    pub born_at_unix_seconds: u64,
    pub lifecycle_stage: LifecycleStage,
    pub development: DevelopmentProfile,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BirthError {
    EmptyId,
    EmptyName,
    CompanionAlreadyExists,
    ClockUnavailable,
}

/// Installation-level in-memory slot, retained for lightweight domain use and tests.
/// Production persistence uses CompanionRepository and its SQLite singleton constraint.
#[derive(Debug, Default)]
pub struct CompanionSlot {
    companion: Option<Companion>,
}

impl CompanionSlot {
    pub fn create(&mut self, id: String, name: String) -> Result<&Companion, BirthError> {
        if self.companion.is_some() {
            return Err(BirthError::CompanionAlreadyExists);
        }
        if id.trim().is_empty() {
            return Err(BirthError::EmptyId);
        }
        if name.trim().is_empty() {
            return Err(BirthError::EmptyName);
        }

        let born_at_unix_seconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| BirthError::ClockUnavailable)?
            .as_secs();

        self.companion = Some(Companion {
            id,
            name,
            born_at_unix_seconds,
            lifecycle_stage: LifecycleStage::Infant,
            development: DevelopmentProfile::default(),
        });

        Ok(self.companion.as_ref().expect("companion was just created"))
    }

    pub fn get(&self) -> Option<&Companion> {
        self.companion.as_ref()
    }

    pub fn is_empty(&self) -> bool {
        self.companion.is_none()
    }
}

/// Owner-specific memories start empty, independently of pretrained model knowledge.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PersonalMemoryStore {
    memories: Vec<String>,
}

impl PersonalMemoryStore {
    pub fn is_empty(&self) -> bool {
        self.memories.is_empty()
    }

    pub fn len(&self) -> usize {
        self.memories.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installation_starts_without_companion_or_personal_memories() {
        let slot = CompanionSlot::default();
        let memories = PersonalMemoryStore::default();
        assert!(slot.is_empty());
        assert!(memories.is_empty());
        assert_eq!(memories.len(), 0);
    }

    #[test]
    fn birth_creates_infant_with_zeroed_development() {
        let mut slot = CompanionSlot::default();
        let companion = slot
            .create("companion-1".into(), "Nurtureling".into())
            .unwrap();
        assert_eq!(companion.lifecycle_stage, LifecycleStage::Infant);
        assert_eq!(companion.development, DevelopmentProfile::default());
        assert!(companion.born_at_unix_seconds > 0);
    }

    #[test]
    fn second_companion_is_rejected() {
        let mut slot = CompanionSlot::default();
        slot.create("one".into(), "First".into()).unwrap();
        assert_eq!(
            slot.create("two".into(), "Second".into()),
            Err(BirthError::CompanionAlreadyExists)
        );
        assert_eq!(slot.get().unwrap().id, "one");
    }

    #[test]
    fn blank_identity_fields_are_rejected() {
        let mut slot = CompanionSlot::default();
        assert_eq!(
            slot.create(" ".into(), "Name".into()),
            Err(BirthError::EmptyId)
        );
        assert_eq!(
            slot.create("id".into(), " ".into()),
            Err(BirthError::EmptyName)
        );
        assert!(slot.is_empty());
    }
}
