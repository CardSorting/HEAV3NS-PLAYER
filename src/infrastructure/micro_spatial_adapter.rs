// [LAYER: INFRASTRUCTURE]
//! Native `HEAV3NS-MICRO` Spatial Action Mediation, SPIDER Modal Detection, Behavioral
//! Knowledge, ToolLoopBreaker, and SHA-256 Content-Addressed Time-Machine Rewind CAS Adapter.

use crate::domain::action_types::{SpatialUiReceipt, SpatialUiRequest};
use crate::domain::errors::PlayerError;
use crate::domain::interfaces::IMicroSpatialSubstrate;
use crate::domain::native_types::RewindRestoreResult;
use crate::domain::observation_types::{HudElementObservation, WorldObservation};
use crate::domain::replay_types::RewindCheckpointSummary;
use crate::plumbing::crc32::{now_ms, sha256_hex};
use heav3ns_micro::computer_use::{
    BehavioralKnowledgeStore, ComputerUseOrchestrator, UiElement, VirtualDisplayState,
    VirtualWindow,
};
use heav3ns_micro::session::{ArenaAllocator, GameStateSnapshot, MemoryStore};
use heav3ns_micro::spatial::{SpatialActionContract, SpatialInteractionEngine};
use heav3ns_micro::tools::ToolLoopBreaker;
use parking_lot::Mutex;
use serde_json::{json, Map};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex as StdMutex};
use std::time::Instant;

struct StoredCheckpoint {
    game_snapshot: GameStateSnapshot,
    summary: RewindCheckpointSummary,
    state_sha256: String,
}

pub struct MicroSpatialAdapter {
    display: Arc<StdMutex<VirtualDisplayState>>,
    spatial_engine: Arc<SpatialInteractionEngine>,
    cua: ComputerUseOrchestrator,
    memory: Mutex<MemoryStore>,
    arena: Mutex<ArenaAllocator>,
    snapshots: Mutex<Vec<StoredCheckpoint>>,
    /// SHA-256 Content-Addressed State Vault (`WorkspaceSnapshotCas` pattern for O(1) Rewind!)
    cas_blobs: Mutex<BTreeMap<String, Vec<u8>>>,
    loop_breaker: Mutex<ToolLoopBreaker>,
}

impl MicroSpatialAdapter {
    pub fn new() -> Self {
        let display = Arc::new(StdMutex::new(VirtualDisplayState::new()));
        let spatial_engine = Arc::new(SpatialInteractionEngine::new(Arc::clone(&display)));
        let knowledge_store: Arc<
            StdMutex<Box<dyn heav3ns_micro::domain::interfaces::IBehavioralKnowledgeStore>>,
        > = Arc::new(StdMutex::new(Box::new(BehavioralKnowledgeStore::new(None))));
        let cua = ComputerUseOrchestrator::new(
            Arc::clone(&display),
            Arc::clone(&spatial_engine),
            knowledge_store,
        );
        Self {
            display,
            spatial_engine,
            cua,
            memory: Mutex::new(MemoryStore::new()),
            arena: Mutex::new(ArenaAllocator::default()),
            snapshots: Mutex::new(Vec::new()),
            cas_blobs: Mutex::new(BTreeMap::new()),
            loop_breaker: Mutex::new(ToolLoopBreaker::default()),
        }
    }

    pub fn observe_environment_region_count(&self) -> usize {
        self.cua.observe().regions.len()
    }
}

impl Default for MicroSpatialAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl IMicroSpatialSubstrate for MicroSpatialAdapter {
    fn sync_hud(
        &self,
        width: u32,
        height: u32,
        modal: Option<&str>,
        elements: &[HudElementObservation],
    ) {
        let mut disp = match self.display.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        disp.width = width.max(320);
        disp.height = height.max(240);
        disp.frame_seq = disp.frame_seq.saturating_add(1);
        disp.active_window_id = "heav3ns-client-main".to_string();

        let ui_elements: Vec<UiElement> = elements
            .iter()
            .filter(|e| e.visible)
            .map(|e| UiElement {
                id: e.id.clone(),
                som_id: e.som_id,
                role: e.role.clone(),
                label: e.label.clone(),
                value: String::new(),
                bounds: e.bounds,
                enabled: e.enabled,
                focused: e.focused,
            })
            .collect();

        let main_win = VirtualWindow {
            id: "heav3ns-client-main".to_string(),
            title: "HEAV3NS-CLIENT WebGL2".to_string(),
            app: "HEAV3NS-CLIENT".to_string(),
            bounds: [0, 0, disp.width as i32, disp.height as i32],
            focused: modal.is_none(),
            z_order: 1,
            url: "http://127.0.0.1:5178/".to_string(),
            html: String::new(),
            elements: ui_elements,
        };

        disp.windows = vec![main_win];
        if let Some(modal_title) = modal {
            let mw = (disp.width as i32 / 2).max(260);
            let mh = (disp.height as i32 / 2).max(180);
            let mx = ((disp.width as i32) - mw) / 2;
            let my = ((disp.height as i32) - mh) / 2;
            disp.windows.push(VirtualWindow {
                id: "heav3ns-client-modal".to_string(),
                title: format!("Modal Dialog: {modal_title}"),
                app: "HEAV3NS-CLIENT".to_string(),
                bounds: [mx, my, mw, mh],
                focused: true,
                z_order: 20,
                url: "http://127.0.0.1:5178/#modal".to_string(),
                html: String::new(),
                elements: vec![UiElement {
                    id: "btn-modal-close".to_string(),
                    som_id: 99,
                    role: "button".to_string(),
                    label: "Close Modal".to_string(),
                    value: String::new(),
                    bounds: [mx + mw - 120, my + 16, 104, 34],
                    enabled: true,
                    focused: true,
                }],
            });
        }
    }

    fn execute_spatial_ui(
        &self,
        req: &SpatialUiRequest,
        flow_guard_status: String,
    ) -> Result<SpatialUiReceipt, PlayerError> {
        let started = Instant::now();
        let mut contract = SpatialActionContract::default();
        contract.action_name = req.action.clone();
        contract.target_selector = req.target_id.clone();
        contract.som_id = req.som_id;
        contract.payload_text = req.value.clone();
        contract.delivery_mode = "background".to_string();

        match self
            .spatial_engine
            .execute_spatially_grounded_action(&contract)
        {
            Ok(receipt_val) => {
                let grounded_id = receipt_val
                    .pointer("/grounded/targetId")
                    .or_else(|| receipt_val.pointer("/targetId"))
                    .and_then(|v| v.as_str())
                    .map(ToString::to_string)
                    .or_else(|| req.target_id.clone());
                let verdict = receipt_val
                    .get("verdict")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Confirmed")
                    .to_string();
                let verified = receipt_val
                    .get("ok")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(true);
                Ok(SpatialUiReceipt {
                    allowed: true,
                    grounded_target_id: grounded_id,
                    micro_verdict: verdict,
                    flow_guard_status,
                    state_delta_verified: verified,
                    elapsed_ms: started.elapsed().as_millis() as u64,
                })
            }
            Err(err) => Err(PlayerError::SpatialMediationFailed(err)),
        }
    }

    fn save_rewind_checkpoint(
        &self,
        obs: &WorldObservation,
        label: &str,
        env_state_bytes: Vec<u8>,
    ) -> RewindCheckpointSummary {
        let ts = now_ms();
        let snap_id = format!("rewind-{}-{}", obs.tick, ts);
        let state_sha256 = sha256_hex(&env_state_bytes);

        {
            let mut cas = self.cas_blobs.lock();
            cas.insert(state_sha256.clone(), env_state_bytes);
        }

        let (slab_snapshot, arena_used_bytes) = {
            let mut arena = self.arena.lock();
            let _ = arena.allocate_node(obs.tick as u32, obs.recent_chat.len() as u32);
            let snap = arena.snapshot();
            let used = snap.allocated_bytes;
            (snap, used)
        };

        let memories = {
            let mut mem = self.memory.lock();
            mem.save_memory(
                format!("checkpoint:{label}:{}", obs.tick),
                format!(
                    "world={} persona={} mood={} inhabitants={} msgs={} sha={}",
                    obs.world_key,
                    obs.display_name,
                    obs.room_mood.as_str(),
                    obs.inhabitants.len(),
                    obs.recent_chat.len(),
                    &state_sha256[..12]
                ),
                "rewind_checkpoint",
            );
            mem.list_memories()
        };

        let game_snap = GameStateSnapshot {
            snapshot_id: snap_id.clone(),
            frame_index: obs.tick,
            timestamp: ts,
            messages: Vec::new(),
            transcript: Vec::new(),
            staged_files: Vec::new(),
            memories: memories.clone(),
            slab_snapshot,
        };

        let summary = RewindCheckpointSummary {
            snapshot_id: snap_id,
            frame_index: obs.tick,
            timestamp_ms: ts,
            world_key: obs.world_key.clone(),
            inhabitant_count: obs.inhabitants.len(),
            message_count: obs.recent_chat.len(),
            memory_count: memories.len(),
            arena_used_bytes,
            state_sha256: state_sha256.clone(),
        };

        let mut list = self.snapshots.lock();
        if list.len() >= 32 {
            list.remove(0);
        }
        list.push(StoredCheckpoint {
            game_snapshot: game_snap,
            summary: summary.clone(),
            state_sha256,
        });
        summary
    }

    fn restore_rewind_checkpoint(
        &self,
        snapshot_id: &str,
    ) -> Result<(RewindRestoreResult, Vec<u8>), PlayerError> {
        let (frame_index, memories, state_sha256, arena_bytes) = {
            let list = self.snapshots.lock();
            let found = list
                .iter()
                .find(|s| s.summary.snapshot_id == snapshot_id)
                .ok_or_else(|| {
                    PlayerError::Validation(format!(
                        "REWIND_SNAPSHOT_NOT_FOUND: '{snapshot_id}'"
                    ))
                })?;
            (
                found.game_snapshot.frame_index,
                found.game_snapshot.memories.clone(),
                found.state_sha256.clone(),
                found.game_snapshot.slab_snapshot.allocated_bytes,
            )
        };

        let blob = self
            .cas_blobs
            .lock()
            .get(&state_sha256)
            .cloned()
            .ok_or_else(|| {
                PlayerError::StorageIo(format!(
                    "REWIND_CAS_BLOB_MISSING: sha256={state_sha256}"
                ))
            })?;

        // Verify SHA-256 content-address integrity before restoring!
        let actual_sha = sha256_hex(&blob);
        if actual_sha != state_sha256 {
            return Err(PlayerError::WalCorruption(format!(
                "REWIND_CAS_SHA_MISMATCH: expected={state_sha256} actual={actual_sha}"
            )));
        }

        // Restore HEAV3NS-MICRO MemoryStore back to the exact checkpoint epoch
        let mem_count = memories.len();
        self.memory.lock().restore_memories(memories);

        Ok((
            RewindRestoreResult {
                snapshot_id: snapshot_id.to_string(),
                restored_frame_index: frame_index,
                state_sha256,
                restored_memory_count: mem_count,
                arena_allocated_bytes: arena_bytes,
            },
            blob,
        ))
    }

    fn list_rewind_checkpoints(&self) -> Vec<RewindCheckpointSummary> {
        self.snapshots
            .lock()
            .iter()
            .map(|s| s.summary.clone())
            .collect()
    }

    fn spider_modal_detected(&self) -> bool {
        self.cua.observe().modal_detected
    }

    fn record_memory(&self, key: &str, value: &str, category: &str) {
        self.memory.lock().save_memory(key, value, category);
    }

    fn search_memories(&self, query: &str) -> Vec<(String, String)> {
        self.memory
            .lock()
            .search_memories(query)
            .into_iter()
            .map(|m| (m.key, m.value))
            .collect()
    }

    fn learned_pattern_count(&self) -> usize {
        self.cua.observe().elements.len()
    }

    fn record_loop_signature(&self, signature: &str) -> bool {
        let mut args = Map::new();
        args.insert("sig".to_string(), json!(signature));
        self.loop_breaker
            .lock()
            .record_and_check("player.action", &args, false)
            .is_err()
    }
}
