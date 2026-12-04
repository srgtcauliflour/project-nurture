use crate::{Companion, DevelopmentProfile, LifecycleStage};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug)]
pub enum PersistenceError {
    Database(rusqlite::Error),
    EmptyId,
    EmptyName,
    CompanionAlreadyExists,
    ClockUnavailable,
    InvalidStoredValue(String),
}

impl std::fmt::Display for PersistenceError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Database(error) => write!(formatter, "database error: {error}"),
            Self::EmptyId => write!(formatter, "companion ID cannot be empty"),
            Self::EmptyName => write!(formatter, "companion name cannot be empty"),
            Self::CompanionAlreadyExists => {
                write!(formatter, "this installation already has a companion")
            }
            Self::ClockUnavailable => write!(formatter, "system clock is before the Unix epoch"),
            Self::InvalidStoredValue(value) => write!(formatter, "invalid stored value: {value}"),
        }
    }
}

impl std::error::Error for PersistenceError {}

impl From<rusqlite::Error> for PersistenceError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Database(error)
    }
}

/// SQLite-backed installation repository. The database itself enforces one companion.
pub struct CompanionRepository {
    connection: Connection,
}

impl CompanionRepository {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, PersistenceError> {
        let connection = Connection::open(path)?;
        Self::from_connection(connection)
    }

    pub fn in_memory() -> Result<Self, PersistenceError> {
        let connection = Connection::open_in_memory()?;
        Self::from_connection(connection)
    }

    fn from_connection(connection: Connection) -> Result<Self, PersistenceError> {
        connection.execute_batch("PRAGMA foreign_keys = ON;")?;
        let repository = Self { connection };
        repository.migrate()?;
        Ok(repository)
    }

    fn migrate(&self) -> Result<(), PersistenceError> {
        let version: i64 = self
            .connection
            .query_row("PRAGMA user_version", [], |row| row.get(0))?;

        if version < 1 {
            let transaction = self.connection.unchecked_transaction()?;
            transaction.execute_batch(
                "CREATE TABLE companion (
                    singleton INTEGER PRIMARY KEY NOT NULL CHECK (singleton = 1),
                    id TEXT NOT NULL UNIQUE CHECK (length(trim(id)) > 0),
                    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
                    born_at_unix_seconds INTEGER NOT NULL CHECK (born_at_unix_seconds >= 0),
                    lifecycle_stage TEXT NOT NULL CHECK (
                        lifecycle_stage IN ('infant', 'child', 'adolescent', 'adult')
                    ),
                    experience INTEGER NOT NULL DEFAULT 0 CHECK (experience >= 0),
                    curiosity INTEGER NOT NULL DEFAULT 0 CHECK (curiosity BETWEEN 0 AND 100),
                    creativity INTEGER NOT NULL DEFAULT 0 CHECK (creativity BETWEEN 0 AND 100),
                    social_development INTEGER NOT NULL DEFAULT 0
                        CHECK (social_development BETWEEN 0 AND 100)
                );
                PRAGMA user_version = 1;",
            )?;
            transaction.commit()?;
        }

        Ok(())
    }

    pub fn create(&self, id: &str, name: &str) -> Result<Companion, PersistenceError> {
        if id.trim().is_empty() {
            return Err(PersistenceError::EmptyId);
        }
        if name.trim().is_empty() {
            return Err(PersistenceError::EmptyName);
        }

        let born_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| PersistenceError::ClockUnavailable)?
            .as_secs();

        let transaction = rusqlite::Transaction::new_unchecked(
            &self.connection,
            TransactionBehavior::Immediate,
        )?;

        let insert = transaction.execute(
            "INSERT INTO companion (
                singleton, id, name, born_at_unix_seconds, lifecycle_stage
             ) VALUES (1, ?1, ?2, ?3, 'infant')",
            params![id, name, born_at as i64],
        );

        match insert {
            Ok(_) => {}
            Err(rusqlite::Error::SqliteFailure(error, _))
                if error.code == rusqlite::ErrorCode::ConstraintViolation =>
            {
                return Err(PersistenceError::CompanionAlreadyExists);
            }
            Err(error) => return Err(PersistenceError::Database(error)),
        }

        transaction.commit()?;
        self.get()?.ok_or_else(|| {
            PersistenceError::InvalidStoredValue(
                "companion insert committed but row could not be read".into(),
            )
        })
    }

    pub fn get(&self) -> Result<Option<Companion>, PersistenceError> {
        self.connection
            .query_row(
                "SELECT id, name, born_at_unix_seconds, lifecycle_stage,
                        experience, curiosity, creativity, social_development
                 FROM companion WHERE singleton = 1",
                [],
                |row| {
                    let stage: String = row.get(3)?;
                    let experience: i64 = row.get(4)?;
                    let curiosity: i64 = row.get(5)?;
                    let creativity: i64 = row.get(6)?;
                    let social_development: i64 = row.get(7)?;
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, i64>(2)?,
                        stage,
                        experience,
                        curiosity,
                        creativity,
                        social_development,
                    ))
                },
            )
            .optional()?
            .map(
                |(id, name, born, stage, experience, curiosity, creativity, social)| {
                    Ok(Companion {
                        id,
                        name,
                        born_at_unix_seconds: born as u64,
                        lifecycle_stage: LifecycleStage::from_db_value(&stage)?,
                        development: DevelopmentProfile {
                            experience: experience as u64,
                            curiosity: curiosity as u8,
                            creativity: creativity as u8,
                            social_development: social as u8,
                        },
                    })
                },
            )
            .transpose()
    }

    /// Explicit reset primitive. UI must require a deliberate confirmation before calling.
    pub fn reset(&self) -> Result<bool, PersistenceError> {
        Ok(self
            .connection
            .execute("DELETE FROM companion WHERE singleton = 1", [])?
            > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn database_starts_empty_and_creates_only_one_companion() {
        let repository = CompanionRepository::in_memory().unwrap();
        assert!(repository.get().unwrap().is_none());

        let created = repository.create("first", "Sprout").unwrap();
        assert_eq!(created.lifecycle_stage, LifecycleStage::Infant);
        assert_eq!(created.development, DevelopmentProfile::default());

        assert!(matches!(
            repository.create("second", "Another"),
            Err(PersistenceError::CompanionAlreadyExists)
        ));
        assert_eq!(repository.get().unwrap().unwrap().id, "first");
    }

    #[test]
    fn companion_survives_repository_reopen() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("nurture.sqlite");

        let original = {
            let repository = CompanionRepository::open(&path).unwrap();
            repository.create("persistent-id", "Moss").unwrap()
        };

        let reopened = CompanionRepository::open(&path).unwrap();
        assert_eq!(reopened.get().unwrap(), Some(original));
    }

    #[test]
    fn reset_is_explicit_and_allows_replacement() {
        let repository = CompanionRepository::in_memory().unwrap();
        repository.create("one", "One").unwrap();
        assert!(repository.reset().unwrap());
        assert!(repository.get().unwrap().is_none());
        assert!(!repository.reset().unwrap());
        assert_eq!(repository.create("two", "Two").unwrap().id, "two");
    }

    #[test]
    fn blank_identity_fields_are_rejected_without_writing() {
        let repository = CompanionRepository::in_memory().unwrap();
        assert!(matches!(
            repository.create(" ", "Name"),
            Err(PersistenceError::EmptyId)
        ));
        assert!(matches!(
            repository.create("id", " "),
            Err(PersistenceError::EmptyName)
        ));
        assert!(repository.get().unwrap().is_none());
    }
}
