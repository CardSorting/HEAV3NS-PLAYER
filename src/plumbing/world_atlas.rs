// [LAYER: PLUMBING]
//! Authentic 15-World Elrios Continent Graph (`ELRIOS_WORLD_CHAIN`) & Portal Hysteresis Math
//! mirroring `HEAV3NS-CLIENT/web/src/worlds/worldGraph.ts` (0% I/O).

use serde::{Deserialize, Serialize};

/// Canonical continuous West <-> East Elrios progression across all restored worlds.
pub const ELRIOS_WORLD_CHAIN: [&str; 15] = [
    "ruben_village",
    "elder_village",
    "elder_rest",
    "besma_village",
    "besma_rest",
    "altera_village",
    "altera_rest",
    "feita_village",
    "velder_village",
    "velder_rest",
    "velder_ship_to_hamel",
    "hamel_village",
    "hamel_rest",
    "sander_village",
    "sander_rest",
];

pub const PORTAL_PROMPT_RADIUS_CM: f32 = 360.0;
pub const PORTAL_TRIGGER_RADIUS_CM: f32 = 145.0;
pub const PORTAL_SAFE_INSET_CM: f32 = 260.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PortalDirection {
    West,
    East,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldHop {
    pub from: String,
    pub to: String,
    pub direction: PortalDirection,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldRoutePlan {
    pub from: String,
    pub to: String,
    pub reachable: bool,
    pub total_hops: usize,
    pub hops: Vec<WorldHop>,
    pub requires_ship_crossing: bool,
}

pub fn world_chain_index(slug: &str) -> Option<usize> {
    let norm = slug.trim().to_ascii_lowercase();
    ELRIOS_WORLD_CHAIN.iter().position(|&w| w == norm)
}

pub fn adjacent_worlds(slug: &str) -> (Option<&'static str>, Option<&'static str>) {
    let Some(idx) = world_chain_index(slug) else {
        return (None, None);
    };
    let west = if idx > 0 {
        Some(ELRIOS_WORLD_CHAIN[idx - 1])
    } else {
        None
    };
    let east = if idx + 1 < ELRIOS_WORLD_CHAIN.len() {
        Some(ELRIOS_WORLD_CHAIN[idx + 1])
    } else {
        None
    };
    (west, east)
}

/// Computes the exact West <-> East portal hop sequence between any two Elrios towns/rest areas.
pub fn plan_world_route(from: &str, to: &str) -> WorldRoutePlan {
    let from_norm = from.trim().to_ascii_lowercase();
    let to_norm = to.trim().to_ascii_lowercase();
    let (Some(start), Some(goal)) = (world_chain_index(&from_norm), world_chain_index(&to_norm))
    else {
        return WorldRoutePlan {
            from: from_norm,
            to: to_norm,
            reachable: false,
            total_hops: 0,
            hops: Vec::new(),
            requires_ship_crossing: false,
        };
    };

    let mut hops = Vec::new();
    let mut cur = start;
    while cur != goal {
        let (next, dir) = if cur < goal {
            (cur + 1, PortalDirection::East)
        } else {
            (cur - 1, PortalDirection::West)
        };
        hops.push(WorldHop {
            from: ELRIOS_WORLD_CHAIN[cur].to_string(),
            to: ELRIOS_WORLD_CHAIN[next].to_string(),
            direction: dir,
        });
        cur = next;
    }

    let requires_ship_crossing = hops
        .iter()
        .any(|h| h.to == "velder_ship_to_hamel" || h.from == "velder_ship_to_hamel");

    WorldRoutePlan {
        from: ELRIOS_WORLD_CHAIN[start].to_string(),
        to: ELRIOS_WORLD_CHAIN[goal].to_string(),
        reachable: true,
        total_hops: hops.len(),
        hops,
        requires_ship_crossing,
    }
}

/// Evaluates whether a player at `player_x` is inside the East or West portal trigger band.
pub fn evaluate_edge_portal_proximity(
    player_x: f32,
    stage_min_x: f32,
    stage_max_x: f32,
) -> Option<(PortalDirection, bool)> {
    let dist_west = (player_x - stage_min_x).abs();
    let dist_east = (stage_max_x - player_x).abs();
    if dist_west <= PORTAL_PROMPT_RADIUS_CM {
        Some((PortalDirection::West, dist_west <= PORTAL_TRIGGER_RADIUS_CM))
    } else if dist_east <= PORTAL_PROMPT_RADIUS_CM {
        Some((PortalDirection::East, dist_east <= PORTAL_TRIGGER_RADIUS_CM))
    } else {
        None
    }
}
