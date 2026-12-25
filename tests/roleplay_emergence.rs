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
    assert_eq!(tools.len(), 17);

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
