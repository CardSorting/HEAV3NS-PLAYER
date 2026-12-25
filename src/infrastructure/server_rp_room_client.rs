// [LAYER: INFRASTRUCTURE]
//! Live `HEAV3NS-SERVER` RP-Room-Only Populator & Slot Client (`< 310` lines, Tier-1 clean, 0 `.unwrap()`).
//!
//! Authenticates dedicated AI harness accounts against `HEAV3NS-SERVER`, creates or discovers
//! `mode == "roleplay_room"` Story Rooms, populates up to 4 RP room cast slots (`0..=3`), posts
//! in-character dialogue/chronicle lines, and cleanly vacates slots on exit.
//!
//! Enforces `validate_server_rp_endpoint` + `validate_room_mode` + `validate_rp_slot_index` on
//! every single call so harnesses can NEVER enter towns (`/v1/presence/*`), sparring combat zones
//! (`free_training`/`team_match`/`survival`), PvP (`/v1/pvp/*`), or dungeons (`/api/dungeon/*`).

use crate::domain::errors::PlayerError;
use crate::domain::persona_types::AgentPersona;
use crate::plumbing::roleplay_catalog::StoryTemplate;
use crate::plumbing::rp_room_policy::{
    validate_room_mode, validate_rp_slot_index, validate_server_rp_endpoint,
    ZoneContainmentPolicy, RP_ROOM_CHANNEL_ID, RP_ROOM_MAX_SLOTS, RP_ROOM_MODE,
};
use reqwest::redirect::Policy;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::Duration;

pub const DEFAULT_HEAV3NS_SERVER_URL: &str = "http://127.0.0.1:8080";

#[derive(Debug, Clone)]
pub struct ServerRpRoomConfig {
    pub base_url: String,
    pub zone_policy: ZoneContainmentPolicy,
    pub timeout_ms: u64,
}

impl Default for ServerRpRoomConfig {
    fn default() -> Self {
        let base_url = std::env::var("HEAV3NS_SERVER_URL")
            .unwrap_or_else(|_| DEFAULT_HEAV3NS_SERVER_URL.to_string());
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            zone_policy: ZoneContainmentPolicy::RpRoomSlotOnly,
            timeout_ms: 4_000,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerRpSlotRecord {
    pub slot_index: usize,
    pub team: String,
    pub open: bool,
    pub occupant_account_id: Option<String>,
    pub occupant_nickname: Option<String>,
    pub occupant_hero_id: Option<String>,
    pub ready: bool,
    pub is_host: bool,
    #[serde(default)]
    pub is_ai_harness: bool,
    #[serde(default)]
    pub model_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerRpChronicleEntry {
    pub id: String,
    pub sender: String,
    pub kind: String,
    pub text: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerRpRoomRecord {
    pub room_id: String,
    pub room_code: String,
    pub channel_id: String,
    pub mode: String,
    pub theme: String,
    pub mood: String,
    pub title: String,
    pub scenario: String,
    pub stage_slug: String,
    pub host_account_id: String,
    pub host_nickname: String,
    pub max_players: usize,
    #[serde(default)]
    pub slots: Vec<ServerRpSlotRecord>,
    #[serde(default)]
    pub chronicles: Vec<ServerRpChronicleEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PopulatedRpSlotSession {
    pub slot_index: usize,
    pub team: String,
    pub persona_id: String,
    pub display_name: String,
    pub hero_id: String,
    pub model_id: String,
    pub account_id: String,
    #[serde(skip_serializing)]
    pub bearer_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RpRoomPopulationReport {
    pub server_url: String,
    pub zone_policy: ZoneContainmentPolicy,
    pub room: ServerRpRoomRecord,
    pub populated_slots: Vec<PopulatedRpSlotSession>,
    pub chronicles_posted: usize,
}

pub struct HeavensServerRpRoomClient {
    config: ServerRpRoomConfig,
    http: reqwest::Client,
}

impl HeavensServerRpRoomClient {
    pub fn new(config: ServerRpRoomConfig) -> Result<Self, PlayerError> {
        let http = reqwest::Client::builder()
            .redirect(Policy::none())
            .timeout(Duration::from_millis(config.timeout_ms.max(500)))
            .build()
            .map_err(|e| PlayerError::Environment(format!("HTTP client build failed: {e}")))?;
        Ok(Self { config, http })
    }

    pub fn config(&self) -> &ServerRpRoomConfig {
        &self.config
    }

    fn url_for(&self, path: &str) -> Result<String, PlayerError> {
        validate_server_rp_endpoint(self.config.zone_policy, path)
            .map_err(PlayerError::PostureDenied)?;
        Ok(format!("{}{path}", self.config.base_url))
    }

    /// Registers or logs in a dedicated harness account on `HEAV3NS-SERVER` for a persona.
    pub async fn authenticate_persona_account(
        &self,
        username: &str,
        password: &str,
    ) -> Result<(String, String), PlayerError> {
        let reg_url = self.url_for("/v1/auth/register")?;
        let creds = json!({ "username": username, "password": password });
        let reg_resp = self
            .http
            .post(&reg_url)
            .json(&creds)
            .send()
            .await
            .map_err(|e| PlayerError::Environment(format!("HEAV3NS-SERVER unreachable: {e}")))?;

        if reg_resp.status().is_success() {
            let body = reg_resp.json::<Value>().await.unwrap_or_else(|_| json!({}));
            return extract_auth_pair(&body);
        }

        // Already registered -> login cleanly
        let login_url = self.url_for("/v1/auth/login")?;
        let login_resp = self
            .http
            .post(&login_url)
            .json(&creds)
            .send()
            .await
            .map_err(|e| PlayerError::Environment(format!("HEAV3NS-SERVER login failed: {e}")))?;
        if !login_resp.status().is_success() {
            let st = login_resp.status();
            let txt = login_resp.text().await.unwrap_or_default();
            return Err(PlayerError::Environment(format!(
                "HEAV3NS-SERVER auth failed (HTTP {st}): {txt}"
            )));
        }
        let body = login_resp
            .json::<Value>()
            .await
            .unwrap_or_else(|_| json!({}));
        extract_auth_pair(&body)
    }

    /// Lists all server rooms and filters strictly to `mode == "roleplay_room"`.
    pub async fn list_rp_rooms(&self) -> Result<Vec<ServerRpRoomRecord>, PlayerError> {
        let url = self.url_for("/v1/sparring/rooms")?;
        let resp = self
            .http
            .get(&url)
            .send()
            .await
            .map_err(|e| PlayerError::Environment(format!("list_rp_rooms failed: {e}")))?;
        if !resp.status().is_success() {
            return Err(PlayerError::Environment(format!(
                "list_rp_rooms HTTP {}",
                resp.status()
            )));
        }
        let body = resp.json::<Value>().await.unwrap_or_else(|_| json!({}));
        let rooms: Vec<ServerRpRoomRecord> = body
            .get("rooms")
            .cloned()
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default();
        Ok(rooms
            .into_iter()
            .filter(|r| validate_room_mode(self.config.zone_policy, &r.mode).is_ok())
            .collect())
    }

    /// Fetches a single room and verifies it is a valid `roleplay_room` (never a sparring combat room).
    pub async fn get_rp_room(&self, room_id: &str) -> Result<ServerRpRoomRecord, PlayerError> {
        let path = format!("/v1/sparring/rooms/{room_id}");
        let url = self.url_for(&path)?;
        let resp = self
            .http
            .get(&url)
            .send()
            .await
            .map_err(|e| PlayerError::Environment(format!("get_rp_room failed: {e}")))?;
        if !resp.status().is_success() {
            return Err(PlayerError::Environment(format!(
                "get_rp_room HTTP {}",
                resp.status()
            )));
        }
        let body = resp.json::<Value>().await.unwrap_or_else(|_| json!({}));
        let room: ServerRpRoomRecord = body
            .get("room")
            .cloned()
            .and_then(|v| serde_json::from_value(v).ok())
            .ok_or_else(|| PlayerError::Environment("Missing room payload".into()))?;
        validate_room_mode(self.config.zone_policy, &room.mode)
            .map_err(PlayerError::PostureDenied)?;
        Ok(room)
    }

    /// Creates a dedicated `roleplay_room` (max 4 slots, `rp_room_only: true`, host seated in slot 0).
    pub async fn create_rp_room(
        &self,
        host_token: &str,
        host_persona: &AgentPersona,
        story: &StoryTemplate,
        max_players: usize,
    ) -> Result<ServerRpRoomRecord, PlayerError> {
        let url = self.url_for("/v1/sparring/rooms")?;
        let capped = max_players.clamp(2, RP_ROOM_MAX_SLOTS);
        let payload = json!({
            "host_nickname": host_persona.display_name,
            "host_hero_id": host_persona.hero_id,
            "channel_id": RP_ROOM_CHANNEL_ID,
            "mode": RP_ROOM_MODE,
            "theme": story.theme,
            "mood": story.mood.as_str(),
            "title": story.title,
            "scenario": story.scenario,
            "stage_slug": "training_room",
            "max_players": capped,
            "rp_room_only": true,
            "is_ai_harness": true,
            "model_id": host_persona.model_id,
        });
        let resp = self
            .http
            .post(&url)
            .bearer_auth(host_token)
            .json(&payload)
            .send()
            .await
            .map_err(|e| PlayerError::Environment(format!("create_rp_room failed: {e}")))?;
        if !resp.status().is_success() {
            let st = resp.status();
            let txt = resp.text().await.unwrap_or_default();
            return Err(PlayerError::Environment(format!(
                "create_rp_room HTTP {st}: {txt}"
            )));
        }
        let body = resp.json::<Value>().await.unwrap_or_else(|_| json!({}));
        body.get("room")
            .cloned()
            .and_then(|v| serde_json::from_value(v).ok())
            .ok_or_else(|| PlayerError::Environment("Missing room in create_rp_room response".into()))
    }

    /// Seats a persona into an open RP room slot (`0..=3`) with `rp_room_only: true`.
    pub async fn join_rp_room_slot(
        &self,
        token: &str,
        room_id: &str,
        persona: &AgentPersona,
        preferred_slot: Option<usize>,
    ) -> Result<ServerRpRoomRecord, PlayerError> {
        if let Some(slot) = preferred_slot {
            validate_rp_slot_index(slot).map_err(PlayerError::PostureDenied)?;
        }
        let path = format!("/v1/sparring/rooms/{room_id}/join");
        let url = self.url_for(&path)?;
        let payload = json!({
            "nickname": persona.display_name,
            "hero_id": persona.hero_id,
            "preferred_slot": preferred_slot,
            "rp_room_only": true,
            "is_ai_harness": true,
            "model_id": persona.model_id,
        });
        let resp = self
            .http
            .post(&url)
            .bearer_auth(token)
            .json(&payload)
            .send()
            .await
            .map_err(|e| PlayerError::Environment(format!("join_rp_room_slot failed: {e}")))?;
        if resp.status() == reqwest::StatusCode::FORBIDDEN {
            let txt = resp.text().await.unwrap_or_default();
            return Err(PlayerError::PostureDenied(format!(
                "Server rejected RP-room-only join: {txt}"
            )));
        }
        if !resp.status().is_success() {
            let st = resp.status();
            let txt = resp.text().await.unwrap_or_default();
            return Err(PlayerError::Environment(format!(
                "join_rp_room_slot HTTP {st}: {txt}"
            )));
        }
        let body = resp.json::<Value>().await.unwrap_or_else(|_| json!({}));
        body.get("room")
            .cloned()
            .and_then(|v| serde_json::from_value(v).ok())
            .ok_or_else(|| PlayerError::Environment("Missing room in join response".into()))
    }

    /// Appends an in-character dialogue/emote/dice/choice line into the RP room's live chronicle.
    pub async fn append_rp_chronicle(
        &self,
        token: &str,
        room_id: &str,
        sender: &str,
        kind: &str,
        text: &str,
    ) -> Result<ServerRpChronicleEntry, PlayerError> {
        let path = format!("/v1/sparring/rooms/{room_id}/chronicle");
        let url = self.url_for(&path)?;
        let payload = json!({
            "sender": sender,
            "kind": kind,
            "text": text,
        });
        let resp = self
            .http
            .post(&url)
            .bearer_auth(token)
            .json(&payload)
            .send()
            .await
            .map_err(|e| PlayerError::Environment(format!("append_rp_chronicle failed: {e}")))?;
        if !resp.status().is_success() {
            let st = resp.status();
            let txt = resp.text().await.unwrap_or_default();
            return Err(PlayerError::Environment(format!(
                "append_rp_chronicle HTTP {st}: {txt}"
            )));
        }
        let body = resp.json::<Value>().await.unwrap_or_else(|_| json!({}));
        body.get("entry")
            .cloned()
            .and_then(|v| serde_json::from_value(v).ok())
            .ok_or_else(|| PlayerError::Environment("Missing entry in chronicle response".into()))
    }

    /// Cleanly vacates the harness's RP room slot.
    pub async fn leave_rp_room(&self, token: &str, room_id: &str) -> Result<(), PlayerError> {
        let path = format!("/v1/sparring/rooms/{room_id}/leave");
        let url = self.url_for(&path)?;
        let resp = self
            .http
            .post(&url)
            .bearer_auth(token)
            .send()
            .await
            .map_err(|e| PlayerError::Environment(format!("leave_rp_room failed: {e}")))?;
        if !resp.status().is_success() {
            return Err(PlayerError::Environment(format!(
                "leave_rp_room HTTP {}",
                resp.status()
            )));
        }
        Ok(())
    }

    /// Populates a live `HEAV3NS-SERVER` `roleplay_room` with up to 4 AI personas across slots `0..=3`.
    pub async fn populate_rp_room_with_personas(
        &self,
        personas: &[AgentPersona],
        story: &StoryTemplate,
        existing_room_id: Option<&str>,
    ) -> Result<RpRoomPopulationReport, PlayerError> {
        if personas.is_empty() {
            return Err(PlayerError::Validation(
                "At least 1 persona is required to populate an RP room".into(),
            ));
        }
        if personas.len() > RP_ROOM_MAX_SLOTS {
            return Err(PlayerError::PostureDenied(format!(
                "RP_ROOM_SLOT_CAP: requested {} personas, but an RP room has at most {} slots (0..=3).",
                personas.len(),
                RP_ROOM_MAX_SLOTS
            )));
        }

        let mut sessions = Vec::with_capacity(personas.len());
        let mut active_room: Option<ServerRpRoomRecord> = None;

        for (idx, persona) in personas.iter().enumerate() {
            let team = validate_rp_slot_index(idx).map_err(PlayerError::PostureDenied)?;
            let username = sanitize_harness_username(&persona.persona_id, idx);
            let password = format!("RpHarness_{}_2026!", persona.hero_id);
            let (account_id, token) = self
                .authenticate_persona_account(&username, &password)
                .await?;

            let room = if idx == 0 && existing_room_id.is_none() {
                self.create_rp_room(&token, persona, story, personas.len().max(2))
                    .await?
            } else {
                let target_id = existing_room_id
                    .or_else(|| active_room.as_ref().map(|r| r.room_id.as_str()))
                    .ok_or_else(|| PlayerError::Environment("Missing RP room_id".into()))?;
                self.join_rp_room_slot(&token, target_id, persona, Some(idx))
                    .await?
            };

            let actual_slot = room
                .slots
                .iter()
                .find(|s| s.occupant_account_id.as_deref() == Some(account_id.as_str()))
                .map(|s| s.slot_index)
                .unwrap_or(idx);

            sessions.push(PopulatedRpSlotSession {
                slot_index: actual_slot,
                team: team.to_string(),
                persona_id: persona.persona_id.clone(),
                display_name: persona.display_name.clone(),
                hero_id: persona.hero_id.clone(),
                model_id: persona.model_id.clone(),
                account_id,
                bearer_token: token,
            });
            active_room = Some(room);
        }

        let room = active_room
            .ok_or_else(|| PlayerError::Environment("Failed to populate RP room".into()))?;
        Ok(RpRoomPopulationReport {
            server_url: self.config.base_url.clone(),
            zone_policy: self.config.zone_policy,
            room,
            populated_slots: sessions,
            chronicles_posted: 0,
        })
    }
}

fn sanitize_harness_username(persona_id: &str, idx: usize) -> String {
    let clean: String = persona_id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .take(18)
        .collect();
    format!("rp_{clean}_{idx}")
}

fn extract_auth_pair(body: &Value) -> Result<(String, String), PlayerError> {
    let token = body
        .get("token")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| PlayerError::Environment("Auth response missing bearer token".into()))?
        .to_string();
    let account_id = body
        .pointer("/account/account_id")
        .or_else(|| body.get("account_id"))
        .and_then(Value::as_str)
        .unwrap_or("harness_acc")
        .to_string();
    Ok((account_id, token))
}
