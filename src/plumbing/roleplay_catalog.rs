// [LAYER: PLUMBING]
//! Authentic `HEAV3NS-CLIENT` Roleplay Moods, 8 Curated Story Templates, Poses/Emotes,
//! and Tabletop d20 Fate Dice Roll Evaluator mirroring `web/src/sparring/roleplayEngine.ts`
//! and `web/src/poses/types.ts` (0% I/O).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoleplayMood {
    Twilight,
    Midnight,
    Rainy,
    Hearthfire,
    Arcane,
}

impl Default for RoleplayMood {
    fn default() -> Self {
        Self::Hearthfire
    }
}

impl RoleplayMood {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Twilight => "twilight",
            Self::Midnight => "midnight",
            Self::Rainy => "rainy",
            Self::Hearthfire => "hearthfire",
            Self::Arcane => "arcane",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "twilight" => Some(Self::Twilight),
            "midnight" => Some(Self::Midnight),
            "rainy" => Some(Self::Rainy),
            "hearthfire" => Some(Self::Hearthfire),
            "arcane" => Some(Self::Arcane),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoleplayTheme {
    Fantasy,
    Chill,
    Drama,
    SliceOfLife,
}

impl Default for RoleplayTheme {
    fn default() -> Self {
        Self::SliceOfLife
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoryTemplate {
    pub id: String,
    pub title: String,
    pub theme: RoleplayTheme,
    pub mood: RoleplayMood,
    pub world_slug: String,
    pub scenario: String,
    pub choices: Vec<String>,
}

/// Returns all 8 authentic `HEAV3NS-CLIENT` interactive storyline templates.
pub fn builtin_story_templates() -> Vec<StoryTemplate> {
    vec![
        StoryTemplate {
            id: "tpl_courtyard_tea".to_string(),
            title: "Astralyn Courtyard Tea & Banter".to_string(),
            theme: RoleplayTheme::SliceOfLife,
            mood: RoleplayMood::Hearthfire,
            world_slug: "ruben_village".to_string(),
            scenario: "Warm spiced tea and lighthearted banter fill the lantern-lit village plaza after a long journey.".to_string(),
            choices: vec![
                "Pour another round of Sylphwood tea".to_string(),
                "Tell an exaggerated adventure tale".to_string(),
                "Dare everyone to an emote-off".to_string(),
            ],
        },
        StoryTemplate {
            id: "tpl_garpai_council".to_string(),
            title: "Garpai Cliffside Council".to_string(),
            theme: RoleplayTheme::Fantasy,
            mood: RoleplayMood::Twilight,
            world_slug: "sander_village".to_string(),
            scenario: "Wind sweeps across Sander's sandstone cliffs as travelers convene at sunset with a sealed guild scroll.".to_string(),
            choices: vec![
                "Break the wax seal on the scroll".to_string(),
                "Scan the ridge for distant scouts".to_string(),
                "Swear an alliance before nightfall".to_string(),
            ],
        },
        StoryTemplate {
            id: "tpl_sander_oasis".to_string(),
            title: "Moonlit Mirage Oasis Camp".to_string(),
            theme: RoleplayTheme::Fantasy,
            mood: RoleplayMood::Midnight,
            world_slug: "sander_rest".to_string(),
            scenario: "Lanterns shimmer over Mirage Oasis while desert scouts swap legends and wait out the approaching sandstorm.".to_string(),
            choices: vec![
                "Light the silver signal lantern".to_string(),
                "Unroll the ancient Astral map".to_string(),
                "Share water and trade travel stories".to_string(),
            ],
        },
        StoryTemplate {
            id: "tpl_druid_glade".to_string(),
            title: "Druid Glade Whispering Ruins".to_string(),
            theme: RoleplayTheme::Fantasy,
            mood: RoleplayMood::Arcane,
            world_slug: "elder_village".to_string(),
            scenario: "Floating runes awaken beneath the canopy outside Elder, humming in sync with your Astral resonance.".to_string(),
            choices: vec![
                "Touch the glowing monolith".to_string(),
                "Listen to the forest spirits".to_string(),
                "Trace the runes in your journal".to_string(),
            ],
        },
        StoryTemplate {
            id: "tpl_hope_bridge".to_string(),
            title: "Hope Bridge Rainy Night".to_string(),
            theme: RoleplayTheme::Chill,
            mood: RoleplayMood::Rainy,
            world_slug: "velder_rest".to_string(),
            scenario: "Soft rain echoes along Hope Bridge — drop in to show off outfits, share roleplay actions, and unwind.".to_string(),
            choices: vec![
                "Share an umbrella by the railing".to_string(),
                "Strike a runway pose in the rain".to_string(),
                "Hum a quiet melody over the water".to_string(),
            ],
        },
        StoryTemplate {
            id: "tpl_castle_truce".to_string(),
            title: "Castle Rooftop Midnight Truce".to_string(),
            theme: RoleplayTheme::Drama,
            mood: RoleplayMood::Midnight,
            world_slug: "elder_rest".to_string(),
            scenario: "Under a silver moon above Elder's stone battlements, two old rivals call an uneasy truce before dawn breaks.".to_string(),
            choices: vec![
                "Offer an open hand in peace".to_string(),
                "Reveal the hidden informant's name".to_string(),
                "Question their real motive softly".to_string(),
            ],
        },
        StoryTemplate {
            id: "tpl_velder_shadows".to_string(),
            title: "Solstice Ember Pact".to_string(),
            theme: RoleplayTheme::Drama,
            mood: RoleplayMood::Hearthfire,
            world_slug: "velder_village".to_string(),
            scenario: "Torchlight flickers across Velder's snow-dusted plaza as an urgent courier arrives with half a burned letter.".to_string(),
            choices: vec![
                "Read the surviving lines aloud".to_string(),
                "Whisper a coded passphrase to the courier".to_string(),
                "Mask your true allegiance with a smile".to_string(),
            ],
        },
        StoryTemplate {
            id: "tpl_hamel_stargaze".to_string(),
            title: "Eleos Bay Stargazing Lounge".to_string(),
            theme: RoleplayTheme::Chill,
            mood: RoleplayMood::Arcane,
            world_slug: "hamel_village".to_string(),
            scenario: "Crystal reflections dance across Hamel's canals while friends gather for late-night confessions and chill vibes.".to_string(),
            choices: vec![
                "Make a wish on the canal lights".to_string(),
                "Ask a bold truth-or-dare question".to_string(),
                "Start an impromptu dockside dance".to_string(),
            ],
        },
    ]
}

pub fn find_story_template(id_or_slug: &str) -> StoryTemplate {
    let norm = id_or_slug.trim().to_ascii_lowercase();
    let templates = builtin_story_templates();
    templates
        .iter()
        .find(|t| t.id == norm || t.world_slug == norm || t.title.to_ascii_lowercase().contains(&norm))
        .cloned()
        .unwrap_or_else(|| templates[0].clone())
}

/// Canonical social poses & slash emotes mirroring `HEAV3NS-CLIENT/web/src/poses/types.ts`.
pub const SOCIAL_POSES: [&str; 8] = [
    "idle",
    "class_stance",
    "sit_emote",
    "wave",
    "laugh",
    "tea_sip",
    "stargaze",
    "dance",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiceRollTier {
    CriticalSuccess,
    Success,
    Complication,
    DramaticTwist,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiceRollOutcome {
    pub roller: String,
    pub roll: u32,
    pub sides: u32,
    pub tier: DiceRollTier,
    pub label: String,
    pub narration: String,
}

/// Deterministic tabletop d20 fate roll evaluator matching `roleplayEngine.ts:evaluateStoryDiceRoll`.
pub fn evaluate_story_dice_roll(roller: &str, sides: u32, seed: u64) -> DiceRollOutcome {
    let safe_sides = sides.clamp(2, 100);
    // SplitMix64 mixing for crisp deterministic rolls
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    let roll = 1 + ((z ^ (z >> 31)) % u64::from(safe_sides)) as u32;
    let ratio = (roll as f32) / (safe_sides as f32);

    let (tier, label, flavor) = if roll == safe_sides || ratio >= 0.9 {
        (
            DiceRollTier::CriticalSuccess,
            "Critical Success",
            "Fortune shines — the bold move succeeds beyond expectation!",
        )
    } else if ratio >= 0.55 {
        (
            DiceRollTier::Success,
            "Success",
            "The scene turns smoothly in your favor.",
        )
    } else if ratio >= 0.25 {
        (
            DiceRollTier::Complication,
            "Complication",
            "It almost works — but an unexpected hitch raises the stakes!",
        )
    } else {
        (
            DiceRollTier::DramaticTwist,
            "Dramatic Twist",
            "Fate intervenes with a sudden plot twist!",
        )
    };

    DiceRollOutcome {
        roller: roller.to_string(),
        roll,
        sides: safe_sides,
        tier,
        label: label.to_string(),
        narration: format!("*rolls d{safe_sides} -> {roll}/{safe_sides} ({label})* {flavor}"),
    }
}
