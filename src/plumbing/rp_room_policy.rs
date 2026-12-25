// [LAYER: PLUMBING]
//! Pure RP-Room-Only Zone Containment Policy & Endpoint/UI Allowlists (0% I/O, 0 `.unwrap()`).
//!
//! For the initial multi-agent roleplay test, AI harnesses are strictly restricted to occupying
//! the **4 RP Room Cast Slots (`0..=3`)** inside dedicated `roleplay_room` rooms:
//!   - ALLOWED : `ZoneKind::RpRoomSlot` (slots `0..3` in `mode == "roleplay_room"`)
//!   - BLOCKED : `TownVillage` (towns, `/v1/presence/heartbeat`, `EnterVillage`, `btn-world-map`),
//!               `SparringZone` (sparring combat stages, `data-spar-launch`, `free_training`/`team_match`/`survival`),
//!               `PvpArena` (`/v1/pvp/arena/*`), and `DungeonInstance` (`/api/dungeon/queue*`).

use serde::{Deserialize, Serialize};

/// Exact cast slot cap displayed by `HEAV3NS-CLIENT` (`sparringRoomState.ts` `SPARRING_MAX_SLOTS = 4`).
pub const RP_ROOM_MAX_SLOTS: usize = 4;

/// Canonical `HEAV3NS-SERVER` room mode reserved exclusively for non-combat Roleplay Story Rooms.
pub const RP_ROOM_MODE: &str = "roleplay_room";

/// Canonical `HEAV3NS-SERVER` channel identifier for dedicated Roleplay Rooms.
pub const RP_ROOM_CHANNEL_ID: &str = "PCC_ROLEPLAY";

/// Game zone classification used to enforce initial-test harness containment boundaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ZoneKind {
    RpRoomSlot,
    TownVillage,
    SparringZone,
    PvpArena,
    DungeonInstance,
}

/// Active zone-containment policy governing where AI harnesses may enter and act.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ZoneContainmentPolicy {
    /// Strict initial-test policy: harnesses may ONLY occupy RP Room cast slots (`0..3`)
    /// and are blocked from towns, sparring combat stages, PvP arenas, and dungeons.
    #[default]
    RpRoomSlotOnly,
    /// Peaceful town & Story Room observatory mode (still strictly zero PvP, zero sparring combat, zero dungeons).
    PeacefulTownObservatory,
}

impl ZoneContainmentPolicy {
    pub fn is_rp_room_only(self) -> bool {
        matches!(self, Self::RpRoomSlotOnly)
    }

    pub fn allows_town_movement(self) -> bool {
        matches!(self, Self::PeacefulTownObservatory)
    }
}

/// Validates whether a harness operating under `policy` is permitted to enter `zone`.
pub fn validate_zone_entry(policy: ZoneContainmentPolicy, zone: ZoneKind) -> Result<(), String> {
    match (policy, zone) {
        (_, ZoneKind::RpRoomSlot) => Ok(()),
        (ZoneContainmentPolicy::PeacefulTownObservatory, ZoneKind::TownVillage) => Ok(()),
        (ZoneContainmentPolicy::RpRoomSlotOnly, ZoneKind::TownVillage) => Err(
            "RP_ROOM_ONLY_BLOCKED: harnesses are restricted to RP room slots and cannot enter towns/villages."
                .to_string(),
        ),
        (_, ZoneKind::SparringZone) => Err(
            "RP_ROOM_ONLY_BLOCKED: harnesses cannot enter sparring combat zones or launch sparring stages."
                .to_string(),
        ),
        (_, ZoneKind::PvpArena) => Err(
            "RP_ROOM_ONLY_BLOCKED: harnesses are strictly forbidden from entering PvP arenas."
                .to_string(),
        ),
        (_, ZoneKind::DungeonInstance) => Err(
            "RP_ROOM_ONLY_BLOCKED: harnesses are strictly forbidden from entering dungeon instances."
                .to_string(),
        ),
    }
}

/// Validates a `HEAV3NS-SERVER` room `mode` before allowing a harness to create or join a slot.
pub fn validate_room_mode(policy: ZoneContainmentPolicy, mode: &str) -> Result<(), String> {
    let norm = mode.trim().to_ascii_lowercase();
    if norm == RP_ROOM_MODE {
        return Ok(());
    }
    match policy {
        ZoneContainmentPolicy::RpRoomSlotOnly | ZoneContainmentPolicy::PeacefulTownObservatory => {
            Err(format!(
                "RP_ROOM_ONLY_BLOCKED: room mode '{mode}' is not '{RP_ROOM_MODE}' (sparring/PvP rooms are forbidden)."
            ))
        }
    }
}

/// Validates that a requested RP room slot index fits inside `HEAV3NS-CLIENT`'s 4-slot cast stage (`0..=3`).
pub fn validate_rp_slot_index(slot_index: usize) -> Result<&'static str, String> {
    match slot_index {
        0 | 1 => Ok("red"),
        2 | 3 => Ok("blue"),
        other => Err(format!(
            "RP_ROOM_SLOT_OUT_OF_RANGE: slot {other} exceeds 4-slot RP room cast stage (0..=3)."
        )),
    }
}

/// Screens a Spatial UI target & goal so `RpRoomSlotOnly` harnesses can NEVER click world maps,
/// town portals, sparring combat stage launches (`data-spar-launch`), PvP, or dungeons.
pub fn validate_spatial_ui_target(
    policy: ZoneContainmentPolicy,
    target_id: Option<&str>,
    goal: &str,
) -> Result<(), String> {
    let tid = target_id.unwrap_or("").to_ascii_lowercase();
    let g = goal.to_ascii_lowercase();
    let combined = format!("{tid} {g}");

    // Always block combat/sparring/PvP/dungeon launches regardless of policy
    const ALWAYS_BLOCKED: &[(&str, &str)] = &[
        ("spar-launch", "sparring combat stage launch"),
        ("enter 3d scene", "sparring combat stage launch"),
        ("sparring_stage", "sparring combat stage"),
        ("free_training", "sparring free training zone"),
        ("pvp", "PvP arena"),
        ("arena", "PvP arena"),
        ("dungeon", "dungeon queue"),
    ];
    for (needle, label) in ALWAYS_BLOCKED {
        if combined.contains(needle) {
            return Err(format!(
                "RP_ROOM_ONLY_BLOCKED: spatial UI target '{tid}' / goal '{goal}' attempts to enter {label}."
            ));
        }
    }

    if policy.is_rp_room_only() {
        const TOWN_BLOCKED: &[(&str, &str)] = &[
            ("world-map", "town world map"),
            ("world_map", "town world map"),
            ("portal", "town portal travel"),
            ("return_to_town", "returning to town"),
            ("enter_village", "entering a village/town"),
        ];
        for (needle, label) in TOWN_BLOCKED {
            if combined.contains(needle) {
                return Err(format!(
                    "RP_ROOM_ONLY_BLOCKED: spatial UI target '{tid}' / goal '{goal}' attempts {label} while restricted to RP room slots."
                ));
            }
        }
    }
    Ok(())
}

/// Hard endpoint allowlist for `HEAV3NS-SERVER` HTTP calls under `RpRoomSlotOnly`:
/// blocks `/v1/presence*` (towns), `/v1/pvp/*`, `/api/dungeon/*`, `/v1/dungeon/*`, and `/v1/chat/send` (village chat).
pub fn validate_server_rp_endpoint(
    policy: ZoneContainmentPolicy,
    path: &str,
) -> Result<(), String> {
    let clean = path.trim();
    let lower = clean.to_ascii_lowercase();

    if lower.starts_with("/v1/pvp") || lower.starts_with("/api/dungeon") || lower.starts_with("/v1/dungeon") {
        return Err(format!(
            "RP_ROOM_ONLY_BLOCKED: endpoint '{clean}' targets PvP or dungeon matchmaking."
        ));
    }

    if policy.is_rp_room_only() {
        if lower.starts_with("/v1/presence") || lower.starts_with("/v1/chat") {
            return Err(format!(
                "RP_ROOM_ONLY_BLOCKED: endpoint '{clean}' targets town/village presence or town chat (harnesses are restricted to RP room slots)."
            ));
        }
        let allowed = lower.starts_with("/v1/auth/")
            || lower.starts_with("/v1/login/register")
            || lower.starts_with("/v1/sparring/rooms")
            || lower.starts_with("/v1/events/stream?topic=sparring:");
        if !allowed {
            return Err(format!(
                "RP_ROOM_ONLY_BLOCKED: endpoint '{clean}' is outside the RP-room-only allowlist."
            ));
        }
    }
    Ok(())
}
