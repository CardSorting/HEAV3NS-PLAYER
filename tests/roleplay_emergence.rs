use heav3ns_player::domain::harness_types::RoleplayPosture;
use heav3ns_player::domain::interfaces::ILivingWorldEnv;
use heav3ns_player::domain::native_types::RoleplayPencilDraft;
use heav3ns_player::infrastructure::flow_gateway_client::{FlowGatewayConfig, DEFAULT_MODAL_MODEL};
use heav3ns_player::infrastructure::knc_protocol_driver::KncProtocolDriver;
use heav3ns_player::plumbing::context_hysteresis::TacticalContextHysteresis;
use heav3ns_player::personas::builtin_persona_cast;
use heav3ns_player::plumbing::world_atlas::{plan_world_route, ELRIOS_WORLD_CHAIN};
use heav3ns_player::ui::mcp_server::{handle_mcp_request, mcp_tool_catalog};
use heav3ns_player::{build_harness_stack, build_living_world, spawn_persona_cohort};
use serde_json::{json, Value};
use tempfile::TempDir;

fn offline_flow_cfg() -> FlowGatewayConfig {
    let mut cfg = FlowGatewayConfig::default();
    cfg.base_url = "http://127.0.0.1:19999".to_string();
    cfg.timeout_ms = 200;
    cfg
}

#[tokio::test]
async fn test_all_eight_heroes_inhabit_peacefully_with_zero_combat_keys() {
    let tmp = TempDir::new().expect("tempdir");
    let mut stack = build_harness_stack(
        tmp.path(),
        RoleplayPosture::WorldAutonomous,
        offline_flow_cfg(),
    )
    .expect("stack");
    let mut world = build_living_world("all-eight-heroes", "tpl_ruben_festival").expect("world");

    let cast = builtin_persona_cast(DEFAULT_MODAL_MODEL);
    assert_eq!(cast.len(), 8);
    let specs: Vec<(String, Option<String>)> = cast
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let model = match i % 3 {
                0 => DEFAULT_MODAL_MODEL.to_string(),
                1 => "claude-sonnet-4".to_string(),
                _ => "gpt-4o".to_string(),
            };
            (p.hero_id.clone(), Some(model))
        })
        .collect();

    let spawned = spawn_persona_cohort(&mut world, &specs, DEFAULT_MODAL_MODEL).expect("spawn");
    assert_eq!(spawned.len(), 8);

    // Step every single hero and verify 0 combat inputs + 0 combat keys!
    for p in &spawned {
        let obs = world.observe_as(&p.persona_id).expect("obs");
        let frame = stack
            .harness
            .process_observation(&obs, 1.0 / 60.0, true)
            .await
            .expect("tick");
        assert!(!frame.input.attack_z, "{} emitted attack_z!", p.display_name);
        assert!(!frame.input.attack_x, "{} emitted attack_x!", p.display_name);
        assert_eq!(
            frame.input.skill_slot, 0,
            "{} emitted skill_slot!",
            p.display_name
        );
        assert!(!frame.input.awake, "{} emitted awake!", p.display_name);
        for key in frame
            .social
            .hold_codes
            .iter()
            .chain(frame.social.tap_codes.iter())
        {
            assert!(
                !matches!(
                    key.as_str(),
                    "KeyZ" | "KeyX" | "KeyA" | "KeyS" | "KeyD" | "KeyC" | "ControlLeft"
                ),
                "Forbidden combat key '{}' emitted by {}",
                key,
                p.display_name
            );
        }
    }

    let summary = stack
        .harness
        .run_social_scene(&mut world, 10, 4, 1.0 / 60.0)
        .await
        .expect("scene");
    assert_eq!(summary.emergence.model_fingerprints.len(), 3);
    assert!(summary.emergence.total_messages >= 8);
    assert!(summary.emergence.public_messages >= 4);
    assert!(summary.emergence.emergence_index > 0.1);
}

#[tokio::test]
async fn test_pencil_first_draft_preview_guards_repetition_and_invalid_poses() {
    let tmp = TempDir::new().expect("tempdir");
    let mut stack = build_harness_stack(
        tmp.path(),
        RoleplayPosture::RoleplayActive,
        offline_flow_cfg(),
    )
    .expect("stack");
    let persona = stack.harness.resolve_persona("persona_aisha", "aisha");

    let fresh = stack
        .harness
        .preview_roleplay_draft(
            &persona,
            "hamel_village",
            &RoleplayPencilDraft {
                persona_id: persona.persona_id.clone(),
                say: Some(
                    "The marble aqueducts of Hamel resonate like tuning forks at midnight.".into(),
                ),
                emote_action: Some("sketches a glowing rune in the mist".into()),
                whisper_to: None,
                whisper_text: None,
                pose_id: Some("stargaze".into()),
                move_x: 1,
                walk_ticks: 15,
            },
            &["Hello everyone in Ruben village!".to_string()],
            1.0 / 60.0,
        )
        .expect("fresh preview");
    assert!(fresh.safe_to_speak);
    assert!(!fresh.repetition_risk);
    assert!(fresh.lexical_novelty >= 0.6);
    assert!(fresh.pose_valid);
    assert_eq!(fresh.preview_sha256.len(), 64);

    let duplicate = stack
        .harness
        .preview_roleplay_draft(
            &persona,
            "hamel_village",
            &RoleplayPencilDraft {
                persona_id: persona.persona_id.clone(),
                say: Some("Hello everyone in Ruben village!".into()),
                emote_action: None,
                whisper_to: None,
                whisper_text: None,
                pose_id: Some("stargaze".into()),
                move_x: 0,
                walk_ticks: 5,
            },
            &["Hello everyone in Ruben village!".to_string()],
            1.0 / 60.0,
        )
        .expect("dup preview");
    assert!(!duplicate.safe_to_speak);
    assert!(duplicate.repetition_risk);

    let bad_pose = stack
        .harness
        .preview_roleplay_draft(
            &persona,
            "hamel_village",
            &RoleplayPencilDraft {
                persona_id: persona.persona_id.clone(),
                say: Some("A completely unique remark about Elrios starlight.".into()),
                emote_action: None,
                whisper_to: None,
                whisper_text: None,
                pose_id: Some("hyper_meteor_attack".into()),
                move_x: 0,
                walk_ticks: 5,
            },
            &[],
            1.0 / 60.0,
        )
        .expect("bad pose");
    assert!(!bad_pose.safe_to_speak);
    assert!(!bad_pose.pose_valid);
}

#[tokio::test]
async fn test_branchable_sha256_rewind_restore_and_social_legion() {
    let tmp = TempDir::new().expect("tempdir");
    let mut stack = build_harness_stack(
        tmp.path(),
        RoleplayPosture::RoleplayActive,
        offline_flow_cfg(),
    )
    .expect("stack");
    let mut world = build_living_world("branch-timeline", "tpl_velder_shadows").expect("world");
    let spawned = spawn_persona_cohort(
        &mut world,
        &[
            ("elesis".to_string(), Some(DEFAULT_MODAL_MODEL.to_string())),
            ("raven".to_string(), Some("claude-sonnet-4".to_string())),
            ("ara".to_string(), Some("gpt-4o".to_string())),
        ],
        DEFAULT_MODAL_MODEL,
    )
    .expect("spawn");

    // Run 4-Scout Social Legion
    let obs0 = world.observe_as(&spawned[0].persona_id).expect("obs0");
    let brief = stack.harness.consult_social_legion(&obs0).expect("legion");
    assert_eq!(brief.specialist_insights.len(), 4);
    assert!(brief.elapsed_us < 10_000);

    // Save canonical SHA-256 rewind checkpoint
    let raw_blob = world.snapshot_state_bytes().expect("snapshot");
    let snap = stack
        .harness
        .save_rewind_checkpoint(&obs0, "before_velder_twist", raw_blob)
        .expect("save");
    let chat_len_before = obs0.recent_chat.len();

    // Diverge timeline with 3 rounds of emergent roleplay
    let _ = stack
        .harness
        .run_social_scene(&mut world, 3, 4, 1.0 / 60.0)
        .await
        .expect("diverge");
    let obs_diverged = world.observe_as(&spawned[0].persona_id).expect("diverged");
    assert!(obs_diverged.recent_chat.len() > chat_len_before);
    assert!(obs_diverged.tick > obs0.tick);

    // Rewind back to exact SHA-256 branch point!
    let restored = stack
        .harness
        .restore_rewind_checkpoint(&snap.snapshot_id, Some(&mut world))
        .expect("restore");
    assert_eq!(restored.snapshot_id, snap.snapshot_id);
    assert_eq!(restored.state_sha256, snap.state_sha256);

    let obs_rewound = world.observe_as(&spawned[0].persona_id).expect("rewound");
    assert_eq!(obs_rewound.tick, obs0.tick);
    assert_eq!(obs_rewound.recent_chat.len(), chat_len_before);
}

#[test]
fn test_four_breakpoint_hysteresis_kv_folding_and_elrios_atlas_and_knc_wire() {
    // 1. 4-Breakpoint Hysteresis KV folding
    let mut hyst = TacticalContextHysteresis::new(512);
    hyst.push_and_maybe_fold(
        1,
        "Aisha — Dramatic Arcanist decoding hidden Elrios lantern runes".to_string(),
        true,
    );
    for i in 2..=30 {
        hyst.push_and_maybe_fold(
            i,
            format!("Turn {i}: Aisha debates with Eve over whether the El Shard hums in B-flat minor under Velder rain."),
            false,
        );
    }
    assert!(hyst.fold_count() >= 1, "Expected hysteresis KV fold to fire");
    let preview = hyst.render_stable_context();
    assert!(preview.contains("Aisha"));

    // 2. 15-World Elrios Atlas Route
    assert_eq!(ELRIOS_WORLD_CHAIN.len(), 15);
    let route = plan_world_route("ruben_village", "sander_rest");
    assert!(route.reachable);
    assert_eq!(route.total_hops, 14);
    assert!(route.requires_ship_crossing);
    assert_eq!(route.hops.first().map(|h| h.from.as_str()), Some("ruben_village"));
    assert_eq!(route.hops.last().map(|h| h.to.as_str()), Some("sander_rest"));

    // 3. KNC Social Wire Parity (SA Handshake + EnterVillage + Public Chat + Whisper + UDP Pose)
    let knc = KncProtocolDriver::verify_social_wire_parity().expect("knc");
    assert!(knc.all_checks_passed, "KNC social wire failed: {knc:?}");
    assert!(knc.sa_handshake_spi.is_some());
    assert!(knc.tcp_public_chat_bytes > 0);
    assert!(knc.tcp_whisper_chat_bytes > 0);
    assert!(knc.udp_town_pose_broadcast_bytes > 0);
    assert_eq!(knc.udp_loopback_decoded_unit_uid, Some(777));
}

#[tokio::test]
async fn test_native_mcp_jsonrpc_server_all_roleplay_tools() {
    let tmp = TempDir::new().expect("tempdir");
    let mut stack = build_harness_stack(
        tmp.path(),
        RoleplayPosture::RoleplayActive,
        offline_flow_cfg(),
    )
    .expect("stack");

    // 1. initialize
    let init = handle_mcp_request(
        &mut stack.harness,
        &json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} }),
    )
    .await
    .expect("init");
    assert_eq!(init["result"]["serverInfo"]["name"], "heav3ns-player");

    // 2. tools/list
    let list = handle_mcp_request(
        &mut stack.harness,
        &json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }),
    )
    .await
    .expect("list");
    let tools = list["result"]["tools"].as_array().expect("tools");
    assert_eq!(tools.len(), mcp_tool_catalog().len());
    assert_eq!(tools.len(), 19);

    // 2b. Verify new inspect_persona_dossier & set_zone_policy MCP tools + bidirectional relationship friction
    let dossier_reply = handle_mcp_request(
        &mut stack.harness,
        &json!({
            "jsonrpc": "2.0",
            "id": 21,
            "method": "tools/call",
            "params": { "name": "inspect_persona_dossier", "arguments": { "persona_id": "persona_aisha" } }
        }),
    )
    .await
    .expect("dossier reply");
    assert!(dossier_reply["result"]["structuredContent"]["affective_state"]["dominant_emotion"].is_string());

    let policy_reply = handle_mcp_request(
        &mut stack.harness,
        &json!({
            "jsonrpc": "2.0",
            "id": 22,
            "method": "tools/call",
            "params": { "name": "set_zone_policy", "arguments": { "policy": "rp_room_slot_only" } }
        }),
    )
    .await
    .expect("policy reply");
    assert_eq!(policy_reply["result"]["structuredContent"]["is_rp_room_only"], true);

    let (frict_aff, frict_trust) = heav3ns_player::plumbing::emergence_math::compute_relationship_delta(
        "guarded",
        0.7,
        false,
        "I doubt you are telling the whole truth about what you are hiding.",
    );
    assert!(frict_aff < 0.0, "Expected guarded friction to cool affinity");
    assert!(frict_trust > 0.0, "Expected candid debate to still build respect/trust");

    // 3. tools/call -> run_emergent_scene
    let scene = handle_mcp_request(
        &mut stack.harness,
        &json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "run_emergent_scene",
                "arguments": {
                    "story": "tpl_velder_shadows",
                    "personas": ["aisha", "raven", "eve"],
                    "models": [DEFAULT_MODAL_MODEL, "claude-sonnet-4", "gpt-4o"],
                    "rounds": 4
                }
            }
        }),
    )
    .await
    .expect("scene");
    assert_eq!(scene["result"]["isError"], false);
    assert_eq!(
        scene["result"]["structuredContent"]["emergence"]["model_fingerprints"]
            .as_object()
            .map(|m| m.len()),
        Some(3)
    );

    // 4. tools/call -> roll_fate_dice, verify_knc_social_wire, plan_world_route
    for (id, name, args) in [
        (
            4,
            "roll_fate_dice",
            json!({ "roller": "Elesis", "sides": 20, "seed": 19 }),
        ),
        (5, "verify_knc_social_wire", json!({})),
        (
            6,
            "plan_world_route",
            json!({ "from": "elder_village", "to": "hamel_village" }),
        ),
        (
            7,
            "query_character_context_pool",
            json!({ "persona_id": "persona_aisha", "query": "phase", "limit": 4 }),
        ),
        (
            8,
            "govern_silo_containment",
            json!({ "persona_id": "persona_aisha", "action": "status" }),
        ),
        (
            9,
            "auto_roll_narrative_phases",
            json!({ "action": "status" }),
        ),
        (
            10,
            "world_chronicle_blackboard",
            json!({ "action": "post", "title": "Festival Bell", "summary": "Lanterns lit in Ruben." }),
        ),
        (
            11,
            "silo_disaster_recovery",
            json!({ "action": "snapshot", "label": "mcp_test" }),
        ),
    ] {
        let resp: Value = handle_mcp_request(
            &mut stack.harness,
            &json!({
                "jsonrpc": "2.0",
                "id": id,
                "method": "tools/call",
                "params": { "name": name, "arguments": args }
            }),
        )
        .await
        .expect("tool call");
        assert_eq!(
            resp["result"]["isError"], false,
            "Tool {name} failed: {resp}"
        );
    }
}

#[tokio::test]
async fn test_persona_factory_registry_builder_and_model_mirror_cohort() {
    use heav3ns_player::domain::persona_types::AgentPersona;
    use heav3ns_player::personas::blueprint::{BehavioralPriors, PersonaSpawnOptions, SpeechRegister};
    use heav3ns_player::personas::factory::{CohortFactory, PersonaBuilder, PersonaFactoryRegistry};
    use heav3ns_player::spawn_cohort_preset;

    // 1. Built-in 8-hero factory registry resolves by ID, alias, and class title
    let mut reg = PersonaFactoryRegistry::with_builtin_heroes();
    assert_eq!(reg.len(), 8);
    let aisha_bp = reg
        .create("violet mage", DEFAULT_MODAL_MODEL, &PersonaSpawnOptions::default())
        .expect("aisha alias");
    assert_eq!(aisha_bp.factory_id, "aisha");
    assert!(aisha_bp.behavioral_priors.talkativeness > 0.7);
    assert!(!aisha_bp.speech_register.signature_expressions.is_empty());

    // 2. Extend the world with a custom OC factory using PersonaBuilder
    let bard_factory = PersonaBuilder::new("bard_lumen", "Lumen", "rena")
        .class_title("Lantern Chronicler")
        .archetype("Wandering Balladeer")
        .voice_style("melodic, whimsical, speaks in rhymes about Elrios moonlight")
        .traits(["whimsical", "observant", "generous"])
        .secret_agenda("Collecting one secret confession per village to compose a lost ballad.")
        .favorite_world("hamel_village")
        .temperature(0.91)
        .behavioral_priors(BehavioralPriors {
            talkativeness: 0.77,
            whisper_tendency: 0.55,
            emote_expressiveness: 0.85,
            dice_curiosity: 0.62,
            wanderlust: 0.90,
            personal_space_cm: 170.0,
        })
        .speech_register(SpeechRegister {
            signature_expressions: vec!["Every lantern keeps a verse waiting to be sung.".into()],
            topic_affinities: vec!["folklore".into(), "travel ballads".into()],
            social_triggers: vec!["quiet laughter".into()],
        })
        .add_alias("chronicler")
        .build_factory();

    reg.register(Box::new(bard_factory.clone()));
    assert_eq!(reg.len(), 9);
    let lumen_bp = reg
        .create(
            "chronicler",
            DEFAULT_MODAL_MODEL,
            &PersonaSpawnOptions::with_model("gpt-4o").with_temperature(0.95),
        )
        .expect("custom bard");
    assert_eq!(lumen_bp.display_name, "Lumen");
    assert_eq!(lumen_bp.default_model, "gpt-4o");
    assert!((lumen_bp.temperature - 0.95).abs() < 0.001);

    // 3. Register custom factory into live PlayerHarness and spawn with overrides
    let tmp = TempDir::new().expect("tempdir");
    let mut stack = build_harness_stack(
        tmp.path(),
        RoleplayPosture::RoleplayActive,
        offline_flow_cfg(),
    )
    .expect("stack");
    stack
        .harness
        .register_persona_factory(Box::new(bard_factory));
    assert_eq!(stack.harness.list_persona_factories().len(), 9);
    let spawned_lumen = stack
        .harness
        .spawn_from_factory(
            "bard_lumen",
            &PersonaSpawnOptions::with_model("claude-sonnet-4")
                .with_identity("persona_lumen_alt", "Lumen (Midnight)"),
        )
        .expect("spawn_from_factory");
    assert_eq!(spawned_lumen.persona_id, "persona_lumen_alt");
    assert_eq!(spawned_lumen.model_id, "claude-sonnet-4");

    // 4. Model-Mirror Emergence Cohort: same Aisha & Raven DNA under two distinct LLMs!
    let presets = CohortFactory::list_presets();
    assert_eq!(presets.len(), 4);
    let mut world = build_living_world("mirror-exp", "tpl_hamel_fountain").expect("world");
    let mirror_cast = spawn_cohort_preset(
        &mut world,
        "model_mirror_experiment",
        DEFAULT_MODAL_MODEL,
        &["claude-sonnet-4".to_string()],
    )
    .expect("mirror cohort");
    assert_eq!(mirror_cast.len(), 4);
    assert_eq!(mirror_cast[0].display_name, "Aisha (Glimmer)");
    assert_eq!(mirror_cast[1].display_name, "Aisha (Mirror)");
    assert_ne!(mirror_cast[0].model_id, mirror_cast[1].model_id);
    // Also spawn our custom OC Lumen into the same scene!
    world
        .spawn_persona(AgentPersona::from(lumen_bp), 380.0)
        .expect("spawn lumen");

    let summary = stack
        .harness
        .run_social_scene(&mut world, 6, 4, 1.0 / 60.0)
        .await
        .expect("mirror scene");
    assert!(summary
        .emergence
        .model_fingerprints
        .contains_key(DEFAULT_MODAL_MODEL));
    assert!(summary
        .emergence
        .model_fingerprints
        .contains_key("claude-sonnet-4"));
    assert!(summary.emergence.emergence_index > 0.2);
}

#[tokio::test]
async fn test_pairwise_bond_seeding_conversational_gravity_and_personalized_body_language() {
    use heav3ns_player::core::social_reflex::SocialReflexController;
    use heav3ns_player::domain::harness_types::{RoleplayDirective, SocialStance};
    use heav3ns_player::domain::persona_types::AgentPersona;
    use heav3ns_player::plumbing::social_initiative::{
        select_next_emergent_speaker, InitiativeCandidate, LastUtteranceCue,
    };
    use heav3ns_player::{PersonaFactoryRegistry, PersonaSpawnOptions};

    // 1. Pairwise bond seeding on spawn: Aisha + Raven + Eve automatically initialize lore bonds!
    let mut world = build_living_world("bonds-test", "tpl_velder_shadows").expect("world");
    let cast = spawn_persona_cohort(
        &mut world,
        &[
            ("aisha".to_string(), None),
            ("raven".to_string(), Some("claude-sonnet-4".to_string())),
            ("eve".to_string(), Some("gpt-4o".to_string())),
        ],
        DEFAULT_MODAL_MODEL,
    )
    .expect("spawn trio");
    assert_eq!(cast.len(), 3);

    let initial_report = world.build_emergence_report();
    assert!(
        initial_report.relationships.iter().any(|r| {
            r.from_persona == "Aisha"
                && r.to_persona == "Raven"
                && r.relationship_label.contains("Curious Investigator")
                && r.last_note.contains("Velder")
        }),
        "Expected Aisha->Raven seeded bond, got: {:?}",
        initial_report.relationships
    );
    assert!(
        initial_report.relationships.iter().any(|r| {
            r.from_persona == "Aisha" && r.to_persona == "Eve" && r.affinity > 0.2
        }),
        "Expected Aisha->Eve seeded bond"
    );

    // 2. Conversational Gravity: direct mention & trigger pulls Raven to the spotlight over round-robin
    let aisha = &cast[0];
    let raven = &cast[1];
    let eve = &cast[2];
    let a_bonds: Vec<&str> = aisha
        .bond_seeds
        .iter()
        .map(|b| b.partner_hero_id.as_str())
        .collect();
    let r_bonds: Vec<&str> = raven
        .bond_seeds
        .iter()
        .map(|b| b.partner_hero_id.as_str())
        .collect();
    let e_bonds: Vec<&str> = eve
        .bond_seeds
        .iter()
        .map(|b| b.partner_hero_id.as_str())
        .collect();
    let cands = vec![
        InitiativeCandidate {
            persona_id: &aisha.persona_id,
            display_name: &aisha.display_name,
            hero_id: &aisha.hero_id,
            talkativeness: aisha.behavioral_priors.talkativeness,
            social_triggers: &aisha.speech_register.social_triggers,
            bonded_hero_ids: &a_bonds,
            turns_spoken_recently: 1,
            spoke_last_turn: true,
        },
        InitiativeCandidate {
            persona_id: &raven.persona_id,
            display_name: &raven.display_name,
            hero_id: &raven.hero_id,
            talkativeness: raven.behavioral_priors.talkativeness,
            social_triggers: &raven.speech_register.social_triggers,
            bonded_hero_ids: &r_bonds,
            turns_spoken_recently: 0,
            spoke_last_turn: false,
        },
        InitiativeCandidate {
            persona_id: &eve.persona_id,
            display_name: &eve.display_name,
            hero_id: &eve.hero_id,
            talkativeness: eve.behavioral_priors.talkativeness,
            social_triggers: &eve.speech_register.social_triggers,
            bonded_hero_ids: &e_bonds,
            turns_spoken_recently: 0,
            spoke_last_turn: false,
        },
    ];
    let cue = LastUtteranceCue {
        speaker_id: &aisha.persona_id,
        speaker_hero_id: "aisha",
        recipient_name: Some("Raven"),
        text: "Raven, that Velder courier cipher matches the seal you keep hiding!",
        is_whisper: true,
    };
    let picked = select_next_emergent_speaker(&cands, &cue, 1);
    assert_eq!(picked, 1, "Whisper + direct address should pull Raven next");

    // 3. Personalized 2.5D body language: Raven (personal_space_cm=225) steps back at 160 cm
    //    while Elsword (personal_space_cm=145) stays comfortably in conversation circle at 160 cm!
    let mut space_world = build_living_world("space-test", "tpl_courtyard_tea").expect("world");
    let reg = PersonaFactoryRegistry::with_builtin_heroes();
    let raven_p = AgentPersona::from(
        reg.create("raven", DEFAULT_MODAL_MODEL, &PersonaSpawnOptions::default())
            .expect("raven"),
    );
    let elsword_p = AgentPersona::from(
        reg.create("elsword", DEFAULT_MODAL_MODEL, &PersonaSpawnOptions::default())
            .expect("elsword"),
    );
    space_world.spawn_persona(raven_p.clone(), 0.0).expect("spawn raven");
    space_world
        .spawn_persona(elsword_p.clone(), 160.0)
        .expect("spawn elsword");

    let mut reflex = SocialReflexController::new();
    let raven_obs = space_world.observe_as(&raven_p.persona_id).expect("obs raven");
    let elsword_obs = space_world
        .observe_as(&elsword_p.persona_id)
        .expect("obs elsword");

    let banter_dir = RoleplayDirective {
        persona_id: raven_p.persona_id.clone(),
        model_id: DEFAULT_MODAL_MODEL.to_string(),
        stance: SocialStance::ActiveBanter,
        emotion: "watchful".to_string(),
        say: None,
        emote_action: None,
        whisper_to: None,
        whisper_text: None,
        pose_id: None,
        approach_target: Some("Elsword".to_string()),
        roll_fate_dice: false,
        pick_story_choice: None,
        change_mood: None,
        travel_to_world: None,
        internal_thought: "check spacing".to_string(),
        source: "test".to_string(),
        issued_at_ms: 0,
        ttl_ms: 2000,
        inference: None,
    };
    let raven_frame = reflex.decide_with_priors(
        &raven_obs,
        &banter_dir,
        RoleplayPosture::RoleplayActive,
        1.0 / 60.0,
        raven_p.behavioral_priors.personal_space_cm,
        raven_p.behavioral_priors.wanderlust,
    );
    assert_eq!(
        raven_frame.reflex_reason, "respect_personal_space",
        "Raven (personal_space=225cm) should step back at 160cm"
    );
    assert_eq!(raven_frame.input.move_x, -1);

    let mut elsword_dir = banter_dir;
    elsword_dir.persona_id = elsword_p.persona_id.clone();
    elsword_dir.approach_target = Some("Raven".to_string());
    let mut elsword_obs_facing = elsword_obs;
    elsword_obs_facing.pose.is_right = false; // facing Raven at x=0
    let elsword_frame = reflex.decide_with_priors(
        &elsword_obs_facing,
        &elsword_dir,
        RoleplayPosture::RoleplayActive,
        1.0 / 60.0,
        elsword_p.behavioral_priors.personal_space_cm,
        elsword_p.behavioral_priors.wanderlust,
    );
    assert_eq!(
        elsword_frame.reflex_reason, "in_social_conversation_circle",
        "Elsword (personal_space=145cm) should be comfortable at 160cm"
    );
    assert_eq!(elsword_frame.input.move_x, 0);
}

#[tokio::test]
async fn test_rich_cross_model_emergence_fingerprints_and_unique_persona_voices() {
    use heav3ns_player::spawn_cohort_preset;
    let tmp = TempDir::new().expect("tempdir");
    let mut stack = build_harness_stack(
        tmp.path(),
        RoleplayPosture::RoleplayActive,
        offline_flow_cfg(),
    )
    .expect("stack");

    let mut world = build_living_world("voice-divergence", "tpl_velder_shadows").expect("world");
    let _ = spawn_cohort_preset(
        &mut world,
        "velder_mystery_salon",
        DEFAULT_MODAL_MODEL,
        &["claude-sonnet-4".to_string(), "gpt-4o".to_string()],
    )
    .expect("spawn velder salon");
    world.inject_human_chat(
        "Traveler",
        "Aisha, Raven, Eve — did anyone see the cipher lantern blink over Velder?",
    );

    let summary = stack
        .harness
        .run_social_scene(&mut world, 8, 5, 1.0 / 60.0)
        .await
        .expect("scene");

    let report = &summary.emergence;
    assert!(
        report.transcript.len() >= 8,
        "Expected rich scene transcript, got {} entries",
        report.transcript.len()
    );
    assert!(
        !report.model_divergence_notes.is_empty(),
        "Expected cross-model divergence notes"
    );

    let mut checked_models = 0usize;
    for (model_id, fp) in &report.model_fingerprints {
        if model_id == "human" {
            continue;
        }
        checked_models += 1;
        assert!(
            fp.vocabulary_richness > 0.30,
            "Model {model_id} vocabulary_richness too low: {}",
            fp.vocabulary_richness
        );
        assert!(
            fp.social_reciprocity_score > 0.0,
            "Model {model_id} should address/interact with other inhabitants"
        );
    }
    assert!(
        checked_models >= 2,
        "Expected at least 2 distinct AI models fingerprinted, got {checked_models}"
    );

    // Verify authentic character voices appear in the transcript (not generic boilerplate!)
    let combined_text: String = report
        .transcript
        .iter()
        .map(|m| m.text.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let has_distinct_voice = combined_text.contains("Hmmph")
        || combined_text.contains("Fascinating")
        || combined_text.contains("Velder")
        || combined_text.contains("Nasod")
        || combined_text.contains("curious")
        || combined_text.contains("lantern")
        || combined_text.contains("cipher");
    assert!(
        has_distinct_voice,
        "Expected character-specific expressions/hooks in transcript: {combined_text}"
    );
}

#[tokio::test]
async fn test_rp_room_slot_only_policy_blocks_towns_sparring_pvp_and_dungeons() {
    use heav3ns_player::domain::action_types::SpatialUiRequest;
    use heav3ns_player::{
        validate_room_mode, validate_rp_slot_index, validate_server_rp_endpoint,
        validate_zone_entry, ZoneContainmentPolicy, ZoneKind,
    };

    let policy = ZoneContainmentPolicy::RpRoomSlotOnly;
    assert!(validate_zone_entry(policy, ZoneKind::RpRoomSlot).is_ok());
    assert!(validate_zone_entry(policy, ZoneKind::TownVillage).is_err());
    assert!(validate_zone_entry(policy, ZoneKind::SparringZone).is_err());
    assert!(validate_zone_entry(policy, ZoneKind::PvpArena).is_err());
    assert!(validate_zone_entry(policy, ZoneKind::DungeonInstance).is_err());

    assert!(validate_room_mode(policy, "roleplay_room").is_ok());
    assert!(validate_room_mode(policy, "free_training").is_err());
    assert!(validate_room_mode(policy, "team_match").is_err());
    assert!(validate_room_mode(policy, "survival").is_err());

    assert_eq!(validate_rp_slot_index(0).expect("slot 0"), "red");
    assert_eq!(validate_rp_slot_index(3).expect("slot 3"), "blue");
    assert!(validate_rp_slot_index(4).is_err());

    // Server endpoint allowlist blocks towns (/v1/presence, /v1/chat), PvP, and dungeons!
    assert!(validate_server_rp_endpoint(policy, "/v1/auth/register").is_ok());
    assert!(validate_server_rp_endpoint(policy, "/v1/sparring/rooms").is_ok());
    assert!(validate_server_rp_endpoint(policy, "/v1/sparring/rooms/spr_1/join").is_ok());
    assert!(validate_server_rp_endpoint(policy, "/v1/presence/heartbeat").is_err());
    assert!(validate_server_rp_endpoint(policy, "/v1/chat/send").is_err());
    assert!(validate_server_rp_endpoint(policy, "/v1/pvp/arena/enqueue").is_err());
    assert!(validate_server_rp_endpoint(policy, "/api/dungeon/queue").is_err());

    // PlayerHarness defaults to RpRoomSlotOnly: stays seated (move_x=0, no world travel) & blocks town/sparring/PvP UI clicks
    let tmp = TempDir::new().expect("tempdir");
    let mut stack = build_harness_stack(
        tmp.path(),
        RoleplayPosture::WorldAutonomous,
        offline_flow_cfg(),
    )
    .expect("stack");
    assert_eq!(stack.harness.zone_policy(), ZoneContainmentPolicy::RpRoomSlotOnly);

    let mut world = build_living_world("rp-only-test", "tpl_velder_shadows").expect("world");
    let cast = spawn_persona_cohort(
        &mut world,
        &[("aisha".to_string(), None), ("raven".to_string(), None)],
        DEFAULT_MODAL_MODEL,
    )
    .expect("spawn");
    let obs = world.observe_as(&cast[0].persona_id).expect("obs");

    let frame = stack
        .harness
        .process_observation(&obs, 1.0 / 60.0, true)
        .await
        .expect("tick");
    assert_eq!(frame.reflex_reason, "rp_room_slot_seated");
    assert_eq!(frame.input.move_x, 0);
    assert!(!frame.input.jump);
    assert!(!frame.input.sprint);
    assert!(frame.social.travel_world_slug.is_none());

    // Town map, sparring combat stage launch, and PvP UI clicks MUST be denied!
    for (tid, goal) in [
        ("btn-world-map", "Open Elrios World Map"),
        ("data-spar-launch", "Enter 3D Scene sparring stage"),
        ("btn-pvp-arena", "Queue PvP Arena"),
        ("btn-dungeon-queue", "Enter Dungeon"),
    ] {
        let res = stack
            .harness
            .execute_spatial_ui_action(
                &obs,
                &SpatialUiRequest {
                    target_id: Some(tid.to_string()),
                    som_id: None,
                    action: "click".to_string(),
                    value: None,
                    goal: goal.to_string(),
                },
            )
            .await;
        assert!(
            res.is_err(),
            "Expected RpRoomSlotOnly to block spatial UI '{tid}' ({goal})"
        );
    }

    // Opening Roleplay Rooms remains allowed
    let allowed = stack
        .harness
        .execute_spatial_ui_action(
            &obs,
            &SpatialUiRequest {
                target_id: Some("btn-roleplay-room".to_string()),
                som_id: Some(1),
                action: "click".to_string(),
                value: None,
                goal: "Open Roleplay Rooms".to_string(),
            },
        )
        .await;
    assert!(allowed.is_ok(), "Opening RP room UI must be allowed");
}

#[tokio::test]
async fn test_live_server_rp_room_population_enforces_four_slots_and_blocks_sparring_rooms() {
    use axum::extract::{Path, State};
    use axum::http::StatusCode;
    use axum::routing::{get, post};
    use axum::{Json, Router};
    use heav3ns_player::plumbing::roleplay_catalog::find_story_template;
    use heav3ns_player::{
        spawn_cohort_preset, HeavensServerRpRoomClient, ServerRpRoomConfig, ServerRpRoomRecord,
        ServerRpSlotRecord, ZoneContainmentPolicy,
    };
    use serde_json::{json, Value};
    use std::collections::BTreeMap;
    use std::sync::{Arc, Mutex};
    use tokio::net::TcpListener;

    #[derive(Default)]
    struct MockServerState {
        rooms: BTreeMap<String, ServerRpRoomRecord>,
        chronicles: usize,
        leaves: usize,
    }

    let state = Arc::new(Mutex::new(MockServerState::default()));
    {
        // Pre-seed a combat sparring room (free_training) that harnesses MUST NOT join!
        let mut st = state.lock().expect("lock");
        st.rooms.insert(
            "spr_combat_1".to_string(),
            ServerRpRoomRecord {
                room_id: "spr_combat_1".to_string(),
                room_code: "HV-COMBAT".to_string(),
                channel_id: "PCC_RECRUIT".to_string(),
                mode: "free_training".to_string(),
                theme: "fantasy".to_string(),
                mood: "twilight".to_string(),
                title: "Combat Sparring Zone".to_string(),
                scenario: "No harnesses allowed".to_string(),
                stage_slug: "training_room".to_string(),
                host_account_id: "host_1".to_string(),
                host_nickname: "Camilla".to_string(),
                max_players: 4,
                slots: vec![],
                chronicles: vec![],
            },
        );
    }

    let app = Router::new()
        .route(
            "/v1/auth/register",
            post(|Json(body): Json<Value>| async move {
                let u = body
                    .get("username")
                    .and_then(Value::as_str)
                    .unwrap_or("bot");
                (
                    StatusCode::CREATED,
                    Json(json!({
                        "ok": true,
                        "token": format!("tok_{u}"),
                        "account": { "account_id": format!("acc_{u}"), "username": u }
                    })),
                )
            }),
        )
        .route(
            "/v1/sparring/rooms",
            get(|State(st): State<Arc<Mutex<MockServerState>>>| async move {
                let rooms: Vec<ServerRpRoomRecord> =
                    st.lock().expect("lock").rooms.values().cloned().collect();
                Json(json!({ "ok": true, "rooms": rooms }))
            })
            .post(
                |State(st): State<Arc<Mutex<MockServerState>>>, Json(body): Json<Value>| async move {
                    let host_nick = body
                        .get("host_nickname")
                        .and_then(Value::as_str)
                        .unwrap_or("Host")
                        .to_string();
                    let host_hero = body
                        .get("host_hero_id")
                        .and_then(Value::as_str)
                        .unwrap_or("aisha")
                        .to_string();
                    let model_id = body
                        .get("model_id")
                        .and_then(Value::as_str)
                        .map(ToString::to_string);
                    let mut slots = Vec::new();
                    for idx in 0..4 {
                        slots.push(ServerRpSlotRecord {
                            slot_index: idx,
                            team: if idx < 2 { "red" } else { "blue" }.to_string(),
                            open: true,
                            occupant_account_id: if idx == 0 {
                                Some("acc_rp_persona_aisha_0".to_string())
                            } else {
                                None
                            },
                            occupant_nickname: if idx == 0 { Some(host_nick.clone()) } else { None },
                            occupant_hero_id: if idx == 0 { Some(host_hero.clone()) } else { None },
                            ready: idx == 0,
                            is_host: idx == 0,
                            is_ai_harness: idx == 0,
                            model_id: if idx == 0 { model_id.clone() } else { None },
                        });
                    }
                    let room = ServerRpRoomRecord {
                        room_id: "spr_rp_live_1".to_string(),
                        room_code: "HV-RP0001".to_string(),
                        channel_id: "PCC_ROLEPLAY".to_string(),
                        mode: body
                            .get("mode")
                            .and_then(Value::as_str)
                            .unwrap_or("roleplay_room")
                            .to_string(),
                        theme: body
                            .get("theme")
                            .and_then(Value::as_str)
                            .unwrap_or("drama")
                            .to_string(),
                        mood: body
                            .get("mood")
                            .and_then(Value::as_str)
                            .unwrap_or("midnight")
                            .to_string(),
                        title: body
                            .get("title")
                            .and_then(Value::as_str)
                            .unwrap_or("RP Room")
                            .to_string(),
                        scenario: body
                            .get("scenario")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                        stage_slug: "training_room".to_string(),
                        host_account_id: "acc_rp_persona_aisha_0".to_string(),
                        host_nickname: host_nick,
                        max_players: 4,
                        slots,
                        chronicles: vec![],
                    };
                    st.lock()
                        .expect("lock")
                        .rooms
                        .insert(room.room_id.clone(), room.clone());
                    Json(json!({ "ok": true, "room": room }))
                },
            ),
        )
        .route(
            "/v1/sparring/rooms/:room_id/join",
            post(
                |State(st): State<Arc<Mutex<MockServerState>>>,
                 Path(room_id): Path<String>,
                 Json(body): Json<Value>| async move {
                    let mut guard = st.lock().expect("lock");
                    let Some(room) = guard.rooms.get_mut(&room_id) else {
                        return (StatusCode::NOT_FOUND, Json(json!({ "ok": false })));
                    };
                    if body.get("rp_room_only").and_then(Value::as_bool).unwrap_or(false)
                        && room.mode != "roleplay_room"
                    {
                        return (
                            StatusCode::FORBIDDEN,
                            Json(json!({ "ok": false, "error": "RP_ROOM_ONLY_POLICY" })),
                        );
                    }
                    let pref = body
                        .get("preferred_slot")
                        .and_then(Value::as_u64)
                        .map(|n| n as usize);
                    let nick = body
                        .get("nickname")
                        .and_then(Value::as_str)
                        .unwrap_or("Guest")
                        .to_string();
                    let hero = body
                        .get("hero_id")
                        .and_then(Value::as_str)
                        .unwrap_or("elsword")
                        .to_string();
                    let model = body
                        .get("model_id")
                        .and_then(Value::as_str)
                        .map(ToString::to_string);
                    if let Some(slot) = room.slots.iter_mut().find(|s| {
                        pref.map(|p| s.slot_index == p).unwrap_or(true)
                            && s.occupant_account_id.is_none()
                    }) {
                        slot.occupant_account_id = Some(format!("acc_{}", slot.slot_index));
                        slot.occupant_nickname = Some(nick);
                        slot.occupant_hero_id = Some(hero);
                        slot.is_ai_harness = true;
                        slot.model_id = model;
                        slot.ready = true;
                    }
                    (StatusCode::OK, Json(json!({ "ok": true, "room": room.clone() })))
                },
            ),
        )
        .route(
            "/v1/sparring/rooms/:room_id/chronicle",
            post(
                |State(st): State<Arc<Mutex<MockServerState>>>,
                 Path(_room_id): Path<String>,
                 Json(body): Json<Value>| async move {
                    st.lock().expect("lock").chronicles += 1;
                    Json(json!({
                        "ok": true,
                        "entry": {
                            "id": "chr_1",
                            "sender": body.get("sender").and_then(Value::as_str).unwrap_or("Aisha"),
                            "kind": body.get("kind").and_then(Value::as_str).unwrap_or("dialogue"),
                            "text": body.get("text").and_then(Value::as_str).unwrap_or(""),
                            "created_at": "2026-12-25T00:00:00Z"
                        }
                    }))
                },
            ),
        )
        .route(
            "/v1/sparring/rooms/:room_id/leave",
            post(
                |State(st): State<Arc<Mutex<MockServerState>>>, Path(_room_id): Path<String>| async move {
                    st.lock().expect("lock").leaves += 1;
                    Json(json!({ "ok": true }))
                },
            ),
        )
        .with_state(Arc::clone(&state));

    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    let server_task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    let client = HeavensServerRpRoomClient::new(ServerRpRoomConfig {
        base_url: format!("http://{addr}"),
        zone_policy: ZoneContainmentPolicy::RpRoomSlotOnly,
        timeout_ms: 3_000,
    })
    .expect("client");

    let mut world = build_living_world("pop-test", "tpl_velder_shadows").expect("world");
    let cast = spawn_cohort_preset(
        &mut world,
        "velder_mystery_salon",
        DEFAULT_MODAL_MODEL,
        &["claude-sonnet-4".to_string(), "gpt-4o".to_string()],
    )
    .expect("cast");
    assert_eq!(cast.len(), 4);

    let story = find_story_template("tpl_velder_shadows");
    let pop = client
        .populate_rp_room_with_personas(&cast, &story, None)
        .await
        .expect("populate 4 RP slots");
    assert_eq!(pop.room.mode, "roleplay_room");
    assert_eq!(pop.populated_slots.len(), 4);
    assert!(pop.room.slots.iter().all(|s| s.is_ai_harness && s.occupant_nickname.is_some()));

    // Attempting to populate > 4 slots MUST fail
    let mut five = cast.clone();
    five.push(cast[0].clone());
    assert!(client
        .populate_rp_room_with_personas(&five, &story, None)
        .await
        .is_err());

    // Attempting to join a combat sparring room (`free_training`) MUST be rejected (403 -> PostureDenied)!
    let bad_join = client
        .join_rp_room_slot(
            &pop.populated_slots[0].bearer_token,
            "spr_combat_1",
            &cast[0],
            Some(0),
        )
        .await;
    assert!(bad_join.is_err(), "Joining a free_training sparring room must fail!");

    // Listing RP rooms filters out combat sparring rooms automatically
    let rp_only_list = client.list_rp_rooms().await.expect("list");
    assert_eq!(rp_only_list.len(), 1);
    assert_eq!(rp_only_list[0].room_id, "spr_rp_live_1");

    // Post in-character chronicle & cleanly leave all 4 slots
    let entry = client
        .append_rp_chronicle(
            &pop.populated_slots[0].bearer_token,
            &pop.room.room_id,
            "Aisha",
            "dialogue",
            "Honestly, does nobody read the footnotes on Velder's twilight ciphers?",
        )
        .await
        .expect("chronicle");
    assert_eq!(entry.sender, "Aisha");

    for sess in &pop.populated_slots {
        client
            .leave_rp_room(&sess.bearer_token, &pop.room.room_id)
            .await
            .expect("leave");
    }
    assert_eq!(state.lock().expect("lock").chronicles, 1);
    assert_eq!(state.lock().expect("lock").leaves, 4);

    server_task.abort();
}

#[tokio::test]
async fn test_zenith_role_alternation_kv_chain_safety_and_cli_ergonomics() {
    use axum::extract::State;
    use axum::http::StatusCode;
    use axum::routing::post;
    use axum::{Json, Router};
    use heav3ns_player::domain::interfaces::IFlowRoleplayGateway;
    use heav3ns_player::ui::cli::run_cli;
    use heav3ns_player::FlowGatewayClient;
    use std::sync::{Arc, Mutex};
    use tokio::net::TcpListener;

    #[derive(Default)]
    struct MockFlowLog {
        calls: usize,
        received_roles: Vec<Vec<String>>,
        received_parents: Vec<Option<String>>,
    }

    let log = Arc::new(Mutex::new(MockFlowLog::default()));
    let app = Router::new()
        .route(
            "/v1/chat/completions",
            post(
                |State(log): State<Arc<Mutex<MockFlowLog>>>, Json(body): Json<serde_json::Value>| async move {
                    let mut st = log.lock().expect("lock");
                    st.calls += 1;
                    let roles: Vec<String> = body["messages"]
                        .as_array()
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|m| m["role"].as_str().map(ToString::to_string))
                                .collect()
                        })
                        .unwrap_or_default();
                    st.received_roles.push(roles);
                    st.received_parents.push(
                        body.get("parent_continuation_id")
                            .and_then(|v| v.as_str())
                            .map(ToString::to_string),
                    );
                    if st.calls == 1 {
                        return (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            Json(serde_json::json!({ "error": "transient gpu warmup hiccup" })),
                        );
                    }
                    (
                        StatusCode::OK,
                        Json(serde_json::json!({
                            "id": "run_ok",
                            "model": DEFAULT_MODAL_MODEL,
                            "choices": [{
                                "message": {
                                    "content": "*smiles warmly* The lanterns look brighter already!"
                                }
                            }]
                        })),
                    )
                },
            ),
        )
        .with_state(Arc::clone(&log));

    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    let srv = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    let cfg = FlowGatewayConfig {
        base_url: format!("http://{addr}"),
        offline_fallback: true,
        timeout_ms: 2_000,
        ..FlowGatewayConfig::default()
    };
    let client = FlowGatewayClient::new(cfg).expect("client");

    let mut world = build_living_world("alt-test", "tpl_velder_shadows").expect("world");
    let cast = spawn_persona_cohort(
        &mut world,
        &[("aisha".to_string(), None), ("raven".to_string(), None)],
        DEFAULT_MODAL_MODEL,
    )
    .expect("spawn");
    // Inject 3 consecutive companion/human messages to stress role alternation!
    world.inject_human_chat("Traveler", "First ambient note.");
    world.inject_human_chat("Traveler", "Second ambient note.");
    world.inject_human_chat("Traveler", "Third ambient note.");
    let obs = world.observe_as(&cast[0].persona_id).expect("obs");

    // Call 1 returns HTTP 500 -> offline fallback, MUST NOT poison parent_continuation_id!
    let _ = client
        .generate_roleplay_turn(&cast[0], &obs, "[AFFECTIVE_STATE: emotion=theatrical valence=+0.40 arousal=+0.35 dominance=+0.45 social_energy=0.80 arc=theatrical]")
        .await
        .expect("turn1 fallback");
    // Call 2 returns HTTP 200 -> MUST have parent_continuation_id == None AND strict role alternation!
    let d2 = client
        .generate_roleplay_turn(&cast[0], &obs, "")
        .await
        .expect("turn2 live");
    assert_eq!(d2.emote_action.as_deref(), Some("*smiles warmly*"));
    assert_eq!(d2.say.as_deref(), Some("The lanterns look brighter already!"));
    // Call 3 returns HTTP 200 -> NOW parent_continuation_id MUST be Some(...)!
    let _ = client
        .generate_roleplay_turn(&cast[0], &obs, "")
        .await
        .expect("turn3 live");

    {
        let st = log.lock().expect("lock");
        assert_eq!(st.received_parents[0], None);
        assert_eq!(
            st.received_parents[1], None,
            "Failed HTTP 500 call must NOT poison parent_continuation_id!"
        );
        assert!(
            st.received_parents[2].is_some(),
            "Successful HTTP 200 call MUST advance parent_continuation_id!"
        );
        for roles in &st.received_roles {
            assert_eq!(roles.first().map(String::as_str), Some("system"));
            assert_eq!(roles.last().map(String::as_str), Some("user"));
            for pair in roles.windows(2) {
                assert_ne!(
                    pair[0], pair[1],
                    "Consecutive duplicate roles found in messages: {roles:?}"
                );
            }
        }
    }
    srv.abort();

    // CLI Ergonomics: typo suggestion, `status`, and `dossier --persona rena` auto-cohort routing!
    let typo_err = run_cli(vec!["heav3ns-player".into(), "scne".into()])
        .await
        .expect_err("unknown cmd");
    assert!(
        typo_err.to_string().contains("Did you mean `scene`?"),
        "Expected fuzzy typo hint, got: {typo_err}"
    );

    let tmp = tempfile::tempdir().expect("tmp");
    let data_dir = tmp.path().to_string_lossy().to_string();
    let status_code = run_cli(vec![
        "heav3ns-player".into(),
        "status".into(),
        "--data-dir".into(),
        data_dir.clone(),
        "--flow-url".into(),
        "http://127.0.0.1:9".into(),
    ])
    .await
    .expect("status ok");
    assert_eq!(status_code, 0);

    let dossier_code = run_cli(vec![
        "heav3ns-player".into(),
        "dossier".into(),
        "--persona".into(),
        "rena".into(),
        "--rounds".into(),
        "3".into(),
        "--data-dir".into(),
        data_dir,
        "--flow-url".into(),
        "http://127.0.0.1:9".into(),
    ])
    .await
    .expect("dossier rena ok");
    assert_eq!(dossier_code, 0);

    // Same-millisecond distinct directive dispatch (no silent drop!) + identical directive dedup
    use heav3ns_player::core::social_reflex::SocialReflexController;
    use heav3ns_player::domain::harness_types::{RoleplayDirective, RoleplayPosture, SocialStance};
    let mut reflex = SocialReflexController::new();
    let mut d_a = RoleplayDirective {
        persona_id: cast[0].persona_id.clone(),
        model_id: cast[0].model_id.clone(),
        stance: SocialStance::ActiveBanter,
        emotion: "intrigued".to_string(),
        say: Some("First distinct line in the same millisecond!".to_string()),
        issued_at_ms: 999_999,
        ..RoleplayDirective::default()
    };
    let f1 = reflex.decide(&obs, &d_a, RoleplayPosture::RoleplayActive, 1.0 / 60.0);
    assert!(f1.social.chat_line.is_some());
    let f1_dup = reflex.decide(&obs, &d_a, RoleplayPosture::RoleplayActive, 1.0 / 60.0);
    assert!(f1_dup.social.chat_line.is_none(), "Identical directive must still deduplicate");
    d_a.say = Some("Second distinct line issued in the exact same millisecond!".to_string());
    let f2 = reflex.decide(&obs, &d_a, RoleplayPosture::RoleplayActive, 1.0 / 60.0);
    assert!(
        f2.social.chat_line.is_some(),
        "Distinct directive within same millisecond must NOT be silently dropped!"
    );

    // Whisper reciprocity: Aisha whispering to Raven updates BOTH Aisha->Raven and Raven->Aisha
    let mut wh_social = heav3ns_player::domain::action_types::ElswordSocialDispatch::default();
    wh_social.whisper_to = Some("Raven".to_string());
    wh_social.whisper_text = Some("Keep the twilight seal hidden between us.".to_string());
    let _ = world
        .step_persona(
            &cast[0].persona_id,
            &elsword_client_core::client_session::PlayerInput::default(),
            &wh_social,
            "mischievous",
        )
        .expect("step whisper");
    let em = world.build_emergence_report();
    assert!(
        em.relationships
            .iter()
            .any(|r| r.from_persona == "Raven" && r.to_persona == "Aisha" && r.interactions >= 1),
        "Whispering to Raven must immediately record a reciprocal Raven->Aisha impression!"
    );

    // Interactive Observatory Cockpit UI served at GET /
    use axum::body::Body;
    use axum::http::Request;
    use heav3ns_player::build_harness_stack;
    use heav3ns_player::ui::http_api::{build_router, ApiState};
    use http_body_util::BodyExt;
    use std::sync::atomic::AtomicBool;
    use tokio::sync::Mutex as TokioMutex;
    use tower::ServiceExt;
    let cockpit_tmp = tempfile::tempdir().expect("cockpit tmp");
    let stack = build_harness_stack(
        cockpit_tmp.path(),
        RoleplayPosture::RoleplayActive,
        FlowGatewayConfig {
            base_url: "http://127.0.0.1:9".to_string(),
            offline_fallback: true,
            ..FlowGatewayConfig::default()
        },
    )
    .expect("stack");
    use heav3ns_player::domain::interfaces::{
        IMicroSpatialSubstrate, IPersonaSiloPool, IWorldChronicleBlackboard,
    };
    let router = build_router(ApiState {
        harness: Arc::new(TokioMutex::new(stack.harness)),
        flow: Arc::clone(&stack.flow) as Arc<dyn IFlowRoleplayGateway>,
        micro: Arc::clone(&stack.micro) as Arc<dyn IMicroSpatialSubstrate>,
        silos: Arc::clone(&stack.silos) as Arc<dyn IPersonaSiloPool>,
        chronicle: Arc::clone(&stack.chronicle) as Arc<dyn IWorldChronicleBlackboard>,
        refresh_in_flight: Arc::new(AtomicBool::new(false)),
    });
    let resp = router
        .oneshot(Request::builder().method("GET").uri("/").body(Body::empty()).expect("req"))
        .await
        .expect("resp");
    assert_eq!(resp.status(), StatusCode::OK);
    let html_bytes = resp.into_body().collect().await.expect("body").to_bytes();
    let html = String::from_utf8_lossy(&html_bytes);
    assert!(html.contains("HEAV3NS-PLAYER") && html.contains("Scene Director"));
}
