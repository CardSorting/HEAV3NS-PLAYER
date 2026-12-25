// [LAYER: PLUMBING]
//! Pure 2.5D Social Locomotion & Personal-Space Rail Math for Elrios Towns & Roleplay Rooms (0% I/O).

/// Comfortable conversational distance along the 2.5D town rail (cm).
pub const SOCIAL_CONVERSATION_MIN_CM: f32 = 125.0;
pub const SOCIAL_CONVERSATION_MAX_CM: f32 = 245.0;
/// Radius within which two inhabitants hear ambient whispers/emotes clearly.
pub const SOCIAL_HEARING_RADIUS_CM: f32 = 520.0;

/// Signed distance along the normalized XZ rail tangent from `self_pos` to `target_pos` (cm).
pub fn signed_rail_distance(self_pos: [f32; 3], target_pos: [f32; 3], tangent: [f32; 3]) -> f32 {
    let dx = target_pos[0] - self_pos[0];
    let dz = target_pos[2] - self_pos[2];
    let t_len = (tangent[0] * tangent[0] + tangent[2] * tangent[2]).sqrt();
    if t_len > 1e-4 {
        let tx = tangent[0] / t_len;
        let tz = tangent[2] / t_len;
        dx * tx + dz * tz
    } else {
        dx
    }
}

/// Vertical elevation delta (`target_y - self_y`).
pub fn vertical_delta(self_pos: [f32; 3], target_pos: [f32; 3]) -> f32 {
    target_pos[1] - self_pos[1]
}

/// Returns `-1`, `0`, or `+1` direction along the rail to face `target_pos`.
pub fn desired_facing_dir(signed_dist: f32, deadzone_cm: f32) -> i8 {
    if signed_dist > deadzone_cm {
        1
    } else if signed_dist < -deadzone_cm {
        -1
    } else {
        0
    }
}

/// Checks whether an inhabitant is facing their conversation partner.
pub fn is_facing_partner(is_right: bool, signed_dist: f32) -> bool {
    (is_right && signed_dist >= -15.0) || (!is_right && signed_dist <= 15.0)
}

/// Checks whether two inhabitants are standing at comfortable conversational spacing.
pub fn in_conversation_range(abs_rail_dist: f32, abs_dy: f32) -> bool {
    abs_rail_dist >= SOCIAL_CONVERSATION_MIN_CM
        && abs_rail_dist <= SOCIAL_CONVERSATION_MAX_CM
        && abs_dy <= 130.0
}
