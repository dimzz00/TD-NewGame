//! RON content loader implementing the domain [`ContentRepository`] port.

use std::fs;
use std::path::{Path, PathBuf};

use dp_domain::content::{
    Balance, Content, ContentRepository, SkillCatalog, StageCatalog, TowerCatalog, ZombieCatalog,
};
use dp_domain::error::{DomainError, DomainResult};
use serde::de::DeserializeOwned;

/// Loads every catalog from a directory of RON files.
#[derive(Debug, Clone)]
pub struct RonContentLoader {
    data_dir: PathBuf,
}

impl RonContentLoader {
    /// Creates a loader rooted at `data_dir`.
    pub fn new(data_dir: impl Into<PathBuf>) -> Self {
        Self {
            data_dir: data_dir.into(),
        }
    }

    /// Directory the loader reads from.
    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    fn parse<T: DeserializeOwned>(&self, file: &str) -> DomainResult<T> {
        let path = self.data_dir.join(file);
        let text = fs::read_to_string(&path).map_err(|error| {
            DomainError::Content(format!("failed to read {}: {error}", path.display()))
        })?;
        ron::from_str(&text).map_err(|error| {
            DomainError::Content(format!("failed to parse {}: {error}", path.display()))
        })
    }
}

impl ContentRepository for RonContentLoader {
    fn load(&self) -> DomainResult<Content> {
        let balance: Balance = self.parse("balance.ron")?;
        let towers: TowerCatalog = self.parse("towers.ron")?;
        let zombies: ZombieCatalog = self.parse("zombies.ron")?;
        let skills: SkillCatalog = self.parse("skills.ron")?;
        let stages: StageCatalog = self.parse("stages.ron")?;

        let content = Content {
            balance,
            towers: towers.towers,
            zombies: zombies.zombies,
            skills: skills.skills,
            stages: stages.stages,
        };
        content.validate()?;
        Ok(content)
    }
}
