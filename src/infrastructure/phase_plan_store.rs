// [LAYER: INFRASTRUCTURE]
//! Binary `.jsonb` Persistence Adapter for Auto-Rolling Narrative Phase Plans (`INarrativePhaseStore`,
//! `< 80` lines, `0` plain `.json`, atomic temp-rename writes + `.corrupt.<ts>` quarantine).

use crate::domain::errors::PlayerError;
use crate::domain::interfaces::INarrativePhaseStore;
use crate::domain::narrative_phase_types::NarrativePhasePlan;
use crate::plumbing::crc32::now_ms;
use meow_joy::plumbing::jsonb::{decode_jsonb_or_json, encode_jsonb_document};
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
        let bytes = fs::read(path).ok()?;
        match decode_jsonb_or_json::<NarrativePhasePlan>(&bytes) {
            Ok(plan) => Some(plan),
            Err(_) => {
                let q = path.with_extension(format!("jsonb.corrupt.{}", now_ms()));
                let _ = fs::rename(path, q);
                None
            }
        }
    }

    fn save_plan(&self, plan: &NarrativePhasePlan) -> Result<(), PlayerError> {
        let Some(ref path) = self.path else {
            return Ok(());
        };
        let (bytes, _) = encode_jsonb_document(plan)
            .map_err(|e| PlayerError::StorageIo(format!("phase plan JSONB encode failed: {e}")))?;
        let tmp = path.with_extension(format!("jsonb.tmp.{}", now_ms()));
        fs::write(&tmp, &bytes)
            .map_err(|e| PlayerError::StorageIo(format!("phase plan tmp write failed: {e}")))?;
        fs::rename(&tmp, path)
            .map_err(|e| PlayerError::StorageIo(format!("phase plan rename failed: {e}")))?;
        Ok(())
    }
}
