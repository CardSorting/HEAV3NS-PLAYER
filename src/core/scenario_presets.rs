// [LAYER: CORE]
//! Authentic Elrios Town & Roleplay Room 2.5D LineMap Presets (Zero PvP Arenas, Zero Dungeons; 0% I/O).

use elsword_client_core::client_session::LineSegmentInput;

#[derive(Debug, Clone)]
pub struct WorldPreset {
    pub slug: &'static str,
    pub world_id: i32,
    pub display_name: &'static str,
    pub segments: Vec<LineSegmentInput>,
    pub spawn: [f32; 3],
}

/// Builds a peaceful Elrios town or Roleplay lounge 2.5D LineMap rail.
pub fn build_world_preset(slug: &str) -> WorldPreset {
    match slug.trim().to_ascii_lowercase().as_str() {
        "hamel_village" | "eleos_bay" => WorldPreset {
            slug: "hamel_village",
            world_id: 20006,
            display_name: "Hamel Canal & Eleos Bay",
            segments: vec![
                LineSegmentInput {
                    line_num: 0,
                    line_type: 0,
                    before_line: -1,
                    next_line: -1,
                    start: [-1500.0, 0.0, 0.0],
                    end: [1500.0, 0.0, 0.0],
                    can_down: false,
                    ..LineSegmentInput::default()
                },
                LineSegmentInput {
                    line_num: 1,
                    line_type: 0,
                    before_line: -1,
                    next_line: -1,
                    start: [-600.0, 140.0, 0.0],
                    end: [600.0, 140.0, 0.0],
                    can_down: true,
                    ..LineSegmentInput::default()
                },
            ],
            spawn: [-180.0, 0.0, 0.0],
        },
        "velder_rest" | "hope_bridge" => WorldPreset {
            slug: "velder_rest",
            world_id: 20005,
            display_name: "Velder Rest & Hope Bridge",
            segments: vec![LineSegmentInput {
                line_num: 0,
                line_type: 0,
                before_line: -1,
                next_line: -1,
                start: [-1300.0, 0.0, 0.0],
                end: [1300.0, 0.0, 0.0],
                can_down: false,
                ..LineSegmentInput::default()
            }],
            spawn: [-220.0, 0.0, 0.0],
        },
        "elder_village" | "elder_rest" => WorldPreset {
            slug: "elder_village",
            world_id: 20002,
            display_name: "Elder Village Square",
            segments: vec![LineSegmentInput {
                line_num: 0,
                line_type: 0,
                before_line: -1,
                next_line: -1,
                start: [-1400.0, 0.0, 0.0],
                end: [1400.0, 0.0, 0.0],
                can_down: false,
                ..LineSegmentInput::default()
            }],
            spawn: [-240.0, 0.0, 0.0],
        },
        "sander_rest" | "sander_village" => WorldPreset {
            slug: "sander_rest",
            world_id: 20007,
            display_name: "Mirage Oasis & Sander",
            segments: vec![LineSegmentInput {
                line_num: 0,
                line_type: 0,
                before_line: -1,
                next_line: -1,
                start: [-1400.0, 0.0, 0.0],
                end: [1400.0, 0.0, 0.0],
                can_down: false,
                ..LineSegmentInput::default()
            }],
            spawn: [-200.0, 0.0, 0.0],
        },
        _ => WorldPreset {
            slug: "ruben_village",
            world_id: 20001,
            display_name: "Ruben Village Courtyard",
            segments: vec![LineSegmentInput {
                line_num: 0,
                line_type: 0,
                before_line: -1,
                next_line: -1,
                start: [-1600.0, 0.0, 0.0],
                end: [1600.0, 0.0, 0.0],
                can_down: false,
                ..LineSegmentInput::default()
            }],
            spawn: [-220.0, 0.0, 0.0],
        },
    }
}
