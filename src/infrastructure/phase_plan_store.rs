// [LAYER: INFRASTRUCTURE]
//! Binary `.jsonb` Persistence Adapter for Auto-Rolling Narrative Phase Plans (`INarrativePhaseStore`,
//! `< 80` lines, `0` plain `.json`, atomic temp-rename writes + `.corrupt.<ts>` quarantine).

use crate::domain::errors::PlayerError;
use crate::domain::interfaces::INarrativePhaseStore;
use crate::domain::narrative_phase_types::NarrativePhasePlan;
use crate::infrastructure::silo_pool_support::{
    read_jsonb_with_bak_self_heal, write_atomic_jsonb_with_bak,
};
use std::fs;
use std::path::{Path, PathBuf};

const PHASE_PLAN_FILENAME: &str = "narrative_phases.jsonb";

pub struct FileNarrativePhaseStore {
    path: Option<PathBuf>,
}

impl FileNarrativePhaseStore {
    pub fn in_memory() -> Self {
        Self { path: None }
    }

    pub fn open_persistent(data_dir: impl AsRef<Path>) -> Result<Self, PlayerError> {
        let dir = data_dir.as_ref().join("silos");
        fs::create_dir_all(&dir)
            .map_err(|e| PlayerError::StorageIo(format!("create phase store dir failed: {e}")))?;
        Ok(Self {
            path: Some(dir.join(PHASE_PLAN_FILENAME)),
        })
    }
}

impl INarrativePhaseStore for FileNarrativePhaseStore {
    fn load_plan(&self) -> Option<NarrativePhasePlan> {
        let path = self.path.as_ref()?;
        read_jsonb_with_bak_self_heal::<NarrativePhasePlan>(path)
    }

    fn save_plan(&self, plan: &NarrativePhasePlan) -> Result<(), PlayerError> {
        let Some(ref path) = self.path else {
            return Ok(());
        };
        let _ = write_atomic_jsonb_with_bak(path, plan, "phase plan")?;
        Ok(())
    }
}
