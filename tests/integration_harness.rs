use axum::body::Body;
use axum::extract::State;
use axum::http::{HeaderMap, HeaderValue, Request, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use heav3ns_player::domain::action_types::SpatialUiRequest;
use heav3ns_player::domain::harness_types::{RoleplayPosture, SocialStance};
use heav3ns_player::domain::interfaces::{
    IFlowRoleplayGateway, ILivingWorldEnv, IMicroSpatialSubstrate, IPersonaSiloPool, IReplayLedger,
    IWorldChronicleBlackboard,
};
use heav3ns_player::domain::native_types::CuaBatchStep;
use heav3ns_player::infrastructure::binary_replay_ledger::BinaryReplayLedger;
use heav3ns_player::infrastructure::flow_gateway_client::{
    FlowGatewayClient, FlowGatewayConfig, DEFAULT_FLOW_BINARY_PATH, DEFAULT_MODAL_MODEL,
};
use heav3ns_player::plumbing::binary_wal_codec::{
    decode_wal_stream, encode_wal_frame, WalReplayOutcome,
};
use heav3ns_player::ui::http_api::{build_router, ApiState};
use heav3ns_player::{
    build_harness_stack, build_living_world, run_default_flight_suite, run_preflight_doctor,
    spawn_persona_cohort,
};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use tempfile::TempDir;
use tokio::net::TcpListener;
use tokio::sync::Mutex;
use tower::ServiceExt;

#[tokio::test]
async fn test_preflight_doctor_and_flight_suite_zero_keys() {
    let tmp = TempDir::new().expect("tempdir");
    let mut cfg = FlowGatewayConfig::default();
    cfg.base_url = "http://127.0.0.1:19999".to_string(); // Force offline fallback deterministically
    cfg.timeout_ms = 250;

    let doc = run_preflight_doctor(tmp.path().join("doctor"), cfg.clone())
        .await
        .expect("doctor");
    assert!(doc.all_passed, "doctor failed: {:?}", doc.checks);
    assert_eq!(doc.checks.len(), 6);

    let flight = run_default_flight_suite(tmp.path().join("flight"), cfg)
        .await
        .expect("flight");
    assert_eq!(flight.failed, 0, "flight failures: {:?}", flight.scenarios);
    assert_eq!(flight.passed, 10);
}

#[test]
fn test_binary_wal_four_case_crash_recovery_and_zero_json_audit() {
    let tmp = TempDir::new().expect("tempdir");
    let (ledger, rec0) = BinaryReplayLedger::open(tmp.path()).expect("open");
    assert!(rec0.clean);
    ledger.append_event(1, b"scene-alpha").expect("append 1");
    ledger.append_event(1, b"scene-beta").expect("append 2");
    assert_eq!(ledger.audit_zero_plain_json().expect("audit"), 0);

    // Append truncated torn tail bytes (simulating power loss mid-write)
    {
        let mut f = OpenOptions::new()
            .append(true)
            .open(ledger.wal_path())
            .expect("open raw");
        f.write_all(b"HPLR\x01\x00\x01\x00trunc").expect("write torn");
    }

    // Reopen must snip torn tail cleanly and preserve both sealed frames
    let (ledger2, rec1) = BinaryReplayLedger::open(tmp.path()).expect("recover torn tail");
    assert!(!rec1.clean);
    assert_eq!(rec1.recovered_frames, 2);
    assert!(rec1.dropped_tail_bytes > 0);
    assert_eq!(ledger2.read_all_frames().expect("frames").len(), 2);

    // Mid-stream corruption must fail closed!
    let mut corrupted = encode_wal_frame(1, 1, 1000, b"first").expect("f1");
    let f2 = encode_wal_frame(1, 2, 2000, b"second").expect("f2");
    corrupted[32] ^= 0xFF;
    corrupted.extend_from_slice(&f2);
    match decode_wal_stream(&corrupted) {
        WalReplayOutcome::CorruptMidStream { offset, .. } => assert_eq!(offset, 0),
        other => panic!("expected CorruptMidStream, got {other:?}"),
    }
}

#[tokio::test]
async fn test_modal_flow_multimodal_roleplay_tool_call_kv_chaining_and_auth_headers() {
    #[derive(Default)]
    struct CapturedModalCalls {
        auth_ok: bool,
        modal_proxy_ok: bool,
        saw_vision_image_url: bool,
        saw_roleplay_tool_schema: bool,
        models_requested: Vec<String>,
        continuations: Vec<(Option<String>, String)>,
        kb_context_called: bool,
    }

    let captured = Arc::new(Mutex::new(CapturedModalCalls::default()));
    let cap_clone = Arc::clone(&captured);

    let mock_modal_router = Router::new()
        .route("/healthz", get(|| async { Json(json!({ "status": "ok" })) }))
        .route("/readyz", get(|| async { Json(json!({ "ready": true })) }))
        .route(
            "/v1/models",
            get(|| async {
                Json(json!({
                    "object": "list",
                    "data": [
                        { "id": DEFAULT_MODAL_MODEL },
                        { "id": "claude-sonnet-4" }
                    ]
                }))
            }),
        )
        .route(
            "/v1/llm/shards",
            get(|| async { Json(json!([{ "shard_id": "modal-rtx-pro-6000-01" }])) }),
        )
        .route(
            "/v1/llm/kv-cache/stats",
            get(|| async { Json(json!({ "profile": "blackwell", "gpu_pages": 4096 })) }),
        )
        .route(
            "/v1/knowledge-bridge/context-window",
            post(|State(cap): State<Arc<Mutex<CapturedModalCalls>>>| async move {
                cap.lock().await.kb_context_called = true;
                Json(json!({
                    "facts": [{ "key": "lore:velder_lanterns", "value": "Aisha hides an unsigned letter under her Grimoire" }]
                }))
            }),
        )
        .route(
            "/v1/knowledge-bridge/upsert",
            post(|| async { Json(json!({ "fact": { "key": "ok" }, "deduplicated": false })) }),
        )
        .route(
            "/v1/chat/completions",
            post(
                |State(cap): State<Arc<Mutex<CapturedModalCalls>>>,
                 headers: HeaderMap,
                 Json(body): Json<Value>| async move {
                    let mut st = cap.lock().await;
                    st.auth_ok = headers
                        .get("authorization")
                        .and_then(|v| v.to_str().ok())
                        == Some("Bearer modal-rp-token");
                    st.modal_proxy_ok = headers
                        .get("modal-key")
                        .and_then(|v| v.to_str().ok())
                        == Some("mk-rp-test")
                        && headers
                            .get("modal-secret")
                            .and_then(|v| v.to_str().ok())
                            == Some("ms-rp-test");
                    if let Some(m) = body.get("model").and_then(Value::as_str) {
                        st.models_requested.push(m.to_string());
                    }
                    if let Some(parts) = body
                        .pointer("/messages/1/content")
                        .and_then(Value::as_array)
                    {
                        st.saw_vision_image_url = parts
                            .iter()
                            .any(|p| p.get("type").and_then(Value::as_str) == Some("image_url"));
                    }
                    st.saw_roleplay_tool_schema = body
                        .get("tools")
                        .and_then(Value::as_array)
                        .map(|t| {
                            t.iter().any(|x| {
                                x.pointer("/function/name").and_then(Value::as_str)
                                    == Some("perform_roleplay_turn")
                            })
                        })
                        .unwrap_or(false);
                    if let Some(cid) = body.get("continuation_id").and_then(Value::as_str) {
                        let parent = body
                            .get("parent_continuation_id")
                            .and_then(Value::as_str)
                            .map(ToString::to_string);
                        st.continuations.push((parent, cid.to_string()));
                    }

                    let mut resp = Json(json!({
                        "id": "chatcmpl-modal-rp-01",
                        "model": DEFAULT_MODAL_MODEL,
                        "choices": [{
                            "index": 0,
                            "finish_reason": "tool_calls",
                            "message": {
                                "role": "assistant",
                                "content": "",
                                "tool_calls": [{
                                    "id": "call_rp_1",
                                    "type": "function",
                                    "function": {
                                        "name": "perform_roleplay_turn",
                                        "arguments": "{\"stance\":\"active_banter\",\"say\":\"The rain over Velder smells like wet iron and old library parchment. Did you hear the bell tower ring twice?\",\"emote_action\":\"taps the brass clasp of her grimoire\",\"pose_id\":\"stargaze\",\"emotion\":\"intrigued\",\"approach_target\":\"Raven\",\"internal_thought\":\"Modal Muse-Glimmer noticed twilight lantern reflections in viewport\"}"
                                    }
                                }]
                            }
                        }],
                        "usage": {
                            "prompt_tokens": 388,
                            "completion_tokens": 64,
                            "prompt_tokens_details": { "cached_tokens": 288 }
                        },
                        "heav3ns": {
                            "run_id": "run_modal_rp_01",
                            "shard_id": "modal-rtx-pro-6000-01",
                            "cache_hit": false,
                            "coalesced_single_flight": false
                        }
                    }))
                    .into_response();
                    resp.headers_mut()
                        .insert("x-heav3ns-ttft-ms", HeaderValue::from_static("31"));
                    resp.headers_mut()
                        .insert("x-heav3ns-output-tps", HeaderValue::from_static("148.6"));
                    resp
                },
            ),
        )
        .with_state(cap_clone);

    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    let server_task = tokio::spawn(async move {
        let _ = axum::serve(listener, mock_modal_router).await;
    });

    let tmp = TempDir::new().expect("tempdir");
    let mut cfg = FlowGatewayConfig::default();
    cfg.base_url = format!("http://{addr}");
    cfg.api_key = Some("modal-rp-token".to_string());
    cfg.modal_key = Some("mk-rp-test".to_string());
    cfg.modal_secret = Some("ms-rp-test".to_string());
    cfg.offline_fallback = false;
    cfg.timeout_ms = 5_000;

    let stack =
        build_harness_stack(tmp.path(), RoleplayPosture::RoleplayActive, cfg).expect("stack");
    let state = ApiState {
        harness: Arc::new(Mutex::new(stack.harness)),
        flow: Arc::clone(&stack.flow) as Arc<dyn IFlowRoleplayGateway>,
        micro: Arc::clone(&stack.micro) as Arc<dyn IMicroSpatialSubstrate>,
        silos: Arc::clone(&stack.silos) as Arc<dyn IPersonaSiloPool>,
        chronicle: Arc::clone(&stack.chronicle) as Arc<dyn IWorldChronicleBlackboard>,
        refresh_in_flight: Arc::new(AtomicBool::new(false)),
    };
    let app = build_router(state);

    // 1. Warmup Modal endpoint via HTTP API
    let warmup_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/player/modal-warmup")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(warmup_resp.status(), StatusCode::OK);
    let wbytes = warmup_resp.into_body().collect().await.expect("body").to_bytes();
    let wjson: Value = serde_json::from_slice(&wbytes).expect("json");
    assert_eq!(wjson["healthy"], true);
    assert_eq!(wjson["ready"], true);
    assert_eq!(wjson["models_count"], 2);
    assert_eq!(wjson["shards_count"], 1);
    assert_eq!(wjson["kv_cache_available"], true);

    // 2. Build a living world observation with multimodal screenshot_data_url
    let mut world = build_living_world("modal-rp-session", "tpl_velder_shadows").expect("world");
    let spawned = spawn_persona_cohort(
        &mut world,
        &[
            ("aisha".to_string(), Some(DEFAULT_MODAL_MODEL.to_string())),
            ("raven".to_string(), Some("claude-sonnet-4".to_string())),
        ],
        DEFAULT_MODAL_MODEL,
    )
    .expect("spawn");
    let mut obs = world.observe_as(&spawned[0].persona_id).expect("obs");
    obs.screenshot_data_url = Some("data:image/jpeg;base64,/9j/4AAQSkZJRgABAQAAAQABAAD/".into());

    // 3. Call /v1/player/roleplay/turn twice to verify KV continuation chaining!
    for turn in 1..=2 {
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/player/roleplay/turn")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::to_vec(&json!({ "observation": obs })).expect("ser"),
                    ))
                    .expect("req"),
            )
            .await
            .expect("resp");
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = resp.into_body().collect().await.expect("body").to_bytes();
        let d: Value = serde_json::from_slice(&bytes).expect("json");
        assert_eq!(d["stance"], "active_banter");
        assert_eq!(d["pose_id"], "stargaze");
        assert_eq!(d["emotion"], "intrigued");
        assert!(d["source"].as_str().unwrap_or("").contains("heav3ns-flow"));
        assert_eq!(d["inference"]["cached_tokens"], 288);
        assert_eq!(d["inference"]["ttft_ms"], 31);
        assert_eq!(d["inference"]["shard_id"], "modal-rtx-pro-6000-01");
        assert!(d["say"].as_str().unwrap_or("").contains("Velder"));
        if turn == 2 {
            assert!(d["inference"]["continuation_id"].is_string());
        }
    }

    // 4. Verify non-blocking async_strategy tick stays sub-millisecond in reflex loop
    let async_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/player/tick")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::to_vec(&json!({
                        "observation": obs,
                        "dt": 1.0 / 60.0,
                        "force_roleplay_refresh": true,
                        "async_strategy": true
                    }))
                    .expect("ser"),
                ))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(async_resp.status(), StatusCode::OK);
    let abytes = async_resp.into_body().collect().await.expect("body").to_bytes();
    let frame: Value = serde_json::from_slice(&abytes).expect("json");
    assert_eq!(frame["stance"], "active_banter");
    assert_eq!(frame["input"]["attack_z"], false);
    assert_eq!(frame["input"]["attack_x"], false);
    assert_eq!(frame["input"]["skill_slot"], 0);

    tokio::time::sleep(std::time::Duration::from_millis(80)).await;

    let cap = captured.lock().await;
    assert!(cap.auth_ok, "Authorization: Bearer header missing");
    assert!(cap.modal_proxy_ok, "Modal-Key / Modal-Secret headers missing");
    assert!(cap.saw_vision_image_url, "Multimodal image_url part missing");
    assert!(
        cap.saw_roleplay_tool_schema,
        "perform_roleplay_turn tool schema missing"
    );
    assert!(cap.kb_context_called, "Knowledge-bridge context-window not queried");
    assert!(
        cap.continuations.len() >= 2,
        "Expected >=2 KV chained turns, got {:?}",
        cap.continuations
    );
    assert!(cap.continuations[0].0.is_none());
    assert_eq!(
        cap.continuations[1].0.as_deref(),
        Some(cap.continuations[0].1.as_str())
    );
    assert!(
        !cap.continuations[0].1.contains(':'),
        "continuation_id must not contain colons"
    );
    assert_eq!(cap.models_requested[0], DEFAULT_MODAL_MODEL);

    server_task.abort();
}

#[tokio::test]
async fn test_http_control_plane_roleplay_end_to_end() {
    let tmp = TempDir::new().expect("tempdir");
    let mut cfg = FlowGatewayConfig::default();
    cfg.base_url = "http://127.0.0.1:19999".to_string();
    cfg.timeout_ms = 200;

    let stack =
        build_harness_stack(tmp.path(), RoleplayPosture::RoleplayActive, cfg).expect("stack");
    let state = ApiState {
        harness: Arc::new(Mutex::new(stack.harness)),
        flow: Arc::clone(&stack.flow) as Arc<dyn IFlowRoleplayGateway>,
        micro: Arc::clone(&stack.micro) as Arc<dyn IMicroSpatialSubstrate>,
        silos: Arc::clone(&stack.silos) as Arc<dyn IPersonaSiloPool>,
        chronicle: Arc::clone(&stack.chronicle) as Arc<dyn IWorldChronicleBlackboard>,
        refresh_in_flight: Arc::new(AtomicBool::new(false)),
    };
    let app = build_router(state);

    // 1. /healthz
    let resp = app
        .clone()
        .oneshot(Request::builder().uri("/healthz").body(Body::empty()).expect("req"))
        .await
        .expect("resp");
    assert_eq!(resp.status(), StatusCode::OK);
    let hbytes = resp.into_body().collect().await.expect("body").to_bytes();
    let hjson: Value = serde_json::from_slice(&hbytes).expect("json");
    assert_eq!(hjson["mode"], "roleplay_emergence_observatory");

    // 2. GET /v1/player/personas (all 8 heroes seeded!) + GET /v1/player/personas/factories + POST /v1/player/personas/spawn
    let presp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/v1/player/personas")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(presp.status(), StatusCode::OK);
    let pbytes = presp.into_body().collect().await.expect("body").to_bytes();
    let pjson: Value = serde_json::from_slice(&pbytes).expect("json");
    assert_eq!(pjson["personas"].as_array().map(Vec::len), Some(8));

    let fresp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/v1/player/personas/factories")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(fresp.status(), StatusCode::OK);
    let fbytes = fresp.into_body().collect().await.expect("body").to_bytes();
    let fjson: Value = serde_json::from_slice(&fbytes).expect("json");
    assert_eq!(fjson["factories"].as_array().map(Vec::len), Some(8));
    assert_eq!(fjson["cohort_presets"].as_array().map(Vec::len), Some(4));

    let sp_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/player/personas/spawn")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::to_vec(&json!({
                        "factory_id": "aisha",
                        "options": {
                            "model_id": "claude-sonnet-4",
                            "persona_id_override": "persona_aisha_mirror",
                            "display_name_override": "Aisha (Claude Mirror)"
                        }
                    }))
                    .expect("ser"),
                ))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(sp_resp.status(), StatusCode::OK);
    let sp_bytes = sp_resp.into_body().collect().await.expect("body").to_bytes();
    let sp_json: Value = serde_json::from_slice(&sp_bytes).expect("json");
    assert_eq!(sp_json["persona"]["persona_id"], "persona_aisha_mirror");
    assert_eq!(sp_json["persona"]["model_id"], "claude-sonnet-4");

    // 3. POST /v1/player/scene with heterogeneous models!
    let sresp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/player/scene")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::to_vec(&json!({
                        "story": "tpl_hamel_fountain",
                        "personas": [
                            { "hero": "chung", "model_id": DEFAULT_MODAL_MODEL },
                            { "hero": "eve", "model_id": "claude-sonnet-4" },
                            { "hero": "rena", "model_id": "gpt-4o" }
                        ],
                        "rounds": 5,
                        "ticks_per_round": 4,
                        "opening_human_chat": "What do you hear beneath the Hamel fountain tonight?"
                    }))
                    .expect("ser"),
                ))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(sresp.status(), StatusCode::OK);
    let sbytes = sresp.into_body().collect().await.expect("body").to_bytes();
    let sjson: Value = serde_json::from_slice(&sbytes).expect("json");
    assert!(sjson["emergence"]["public_messages"].as_u64().unwrap_or(0) >= 3);
    assert!(sjson["emergence"]["emergence_index"].as_f64().unwrap_or(0.0) > 0.0);
    let fps = sjson["emergence"]["model_fingerprints"]
        .as_object()
        .expect("model_fingerprints object");
    assert!(fps.contains_key(DEFAULT_MODAL_MODEL));
    assert!(fps.contains_key("claude-sonnet-4"));
    assert!(fps.contains_key("gpt-4o"));
    assert!(fps.contains_key("human"));

    // 4. GET /v1/player/world-route
    let rresp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/v1/player/world-route?from=ruben_village&to=hamel_village")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(rresp.status(), StatusCode::OK);
    let rbytes = rresp.into_body().collect().await.expect("body").to_bytes();
    let rjson: Value = serde_json::from_slice(&rbytes).expect("json");
    assert_eq!(rjson["reachable"], true);
    assert!(rjson["total_hops"].as_u64().unwrap_or(0) >= 5);
    assert_eq!(rjson["requires_ship_crossing"], true);

    // 5. POST /v1/player/knc/verify
    let kresp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/player/knc/verify")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(kresp.status(), StatusCode::OK);
    let kbytes = kresp.into_body().collect().await.expect("body").to_bytes();
    let kjson: Value = serde_json::from_slice(&kbytes).expect("json");
    assert_eq!(kjson["all_checks_passed"], true);

    // 6. POST /v1/player/override + 0ms yield check on /v1/player/tick
    let mut world = build_living_world("http-override", "tpl_courtyard_tea").expect("world");
    let spawned = spawn_persona_cohort(
        &mut world,
        &[("elsword".to_string(), None), ("aisha".to_string(), None)],
        DEFAULT_MODAL_MODEL,
    )
    .expect("spawn");
    let obs = world.observe_as(&spawned[0].persona_id).expect("obs");

    let ov_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/player/override")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"active":true}"#))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(ov_resp.status(), StatusCode::OK);

    let t_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/player/tick")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::to_vec(&json!({ "observation": obs })).expect("ser"),
                ))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(t_resp.status(), StatusCode::OK);
    let tbytes = t_resp.into_body().collect().await.expect("body").to_bytes();
    let tjson: Value = serde_json::from_slice(&tbytes).expect("json");
    assert_eq!(tjson["human_yielded"], true);

    // Release override and test Social Spatial UI Batch dedup + stale som_id halt
    let _ = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/player/override")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"active":false}"#))
                .expect("req"),
        )
        .await
        .expect("resp");

    let b_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/player/spatial-ui/batch")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::to_vec(&json!({
                        "observation": obs,
                        "steps": [
                            CuaBatchStep {
                                request: SpatialUiRequest {
                                    target_id: Some("btn-rp-open".into()),
                                    som_id: Some(1),
                                    action: "click".into(),
                                    value: None,
                                    goal: "Open Story Room".into(),
                                },
                                stop_on_noop: false,
                            },
                            CuaBatchStep {
                                request: SpatialUiRequest {
                                    target_id: Some("btn-rp-open".into()),
                                    som_id: Some(1),
                                    action: "click".into(),
                                    value: None,
                                    goal: "Duplicate click".into(),
                                },
                                stop_on_noop: false,
                            }
                        ]
                    }))
                    .expect("ser"),
                ))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(b_resp.status(), StatusCode::OK);
    let bbytes = b_resp.into_body().collect().await.expect("body").to_bytes();
    let bjson: Value = serde_json::from_slice(&bbytes).expect("json");
    assert_eq!(bjson["steps"][1]["deduplicated"], true);

    // 7. /metrics Prometheus output
    let mresp = app
        .clone()
        .oneshot(Request::builder().uri("/metrics").body(Body::empty()).expect("req"))
        .await
        .expect("resp");
    assert_eq!(mresp.status(), StatusCode::OK);
    let mbytes = mresp.into_body().collect().await.expect("body").to_bytes();
    let mtext = String::from_utf8(mbytes.to_vec()).expect("utf8");
    assert!(mtext.contains("heav3ns_player_public_messages_total"));
    assert!(mtext.contains("heav3ns_player_human_yields_total 1"));
}

#[tokio::test]
async fn test_live_heav3ns_flow_gateway_roundtrip_if_binary_present() {
    let bin = PathBuf::from(DEFAULT_FLOW_BINARY_PATH);
    if !bin.exists() {
        return;
    }

    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let port = listener.local_addr().expect("addr").port();
    drop(listener);

    let tmp = TempDir::new().expect("tempdir");
    let mut child = tokio::process::Command::new(&bin)
        .args([
            "serve",
            "--silo",
            "llm",
            "--local-only",
            "--addr",
            &format!("127.0.0.1:{port}"),
            "--data-dir",
            tmp.path().to_str().expect("utf8"),
        ])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("spawn heav3ns-flow");

    let mut cfg = FlowGatewayConfig::default();
    cfg.base_url = format!("http://127.0.0.1:{port}");
    cfg.offline_fallback = false;
    cfg.timeout_ms = 5_000;
    let client = FlowGatewayClient::new(cfg).expect("client");

    let mut ready = false;
    for _ in 0..40 {
        if client.health_check().await {
            ready = true;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }

    if !ready {
        let _ = child.kill().await;
        panic!("heav3ns-flow local gateway failed to become healthy on port {port}");
    }

    let status = client.warmup_gateway().await.expect("warmup");
    assert!(status.healthy);

    let mut world = build_living_world("live-flow-rp", "tpl_courtyard_tea").expect("world");
    let spawned = spawn_persona_cohort(
        &mut world,
        &[("aisha".to_string(), None), ("raven".to_string(), None)],
        DEFAULT_MODAL_MODEL,
    )
    .expect("spawn");
    let obs = world.observe_as(&spawned[0].persona_id).expect("obs");

    let directive = client
        .generate_roleplay_turn(
            &spawned[0],
            &obs,
            "Opening scene under Ruben lantern trees (warm twilight mood)",
        )
        .await
        .expect("live roleplay turn");
    assert!(
        matches!(
            directive.stance,
            SocialStance::GreetAndApproach
                | SocialStance::ActiveBanter
                | SocialStance::QuietListen
                | SocialStance::WhisperConspire
                | SocialStance::PerformEmote
                | SocialStance::WanderExplore
                | SocialStance::StoryNarrate
                | SocialStance::PortalTravel
                | SocialStance::IdleObserve
        ),
        "Unexpected stance: {:?}",
        directive.stance
    );
    assert!(
        directive.say.is_some()
            || directive.emote_action.is_some()
            || directive.whisper_text.is_some(),
        "Live roleplay turn should produce expressive output"
    );

    let guard = client
        .guard_computer_use_step(
            "live-flow-rp",
            &obs,
            &SpatialUiRequest {
                target_id: Some("btn-rp-open".to_string()),
                som_id: Some(1),
                action: "click".to_string(),
                value: None,
                goal: "Open Roleplay Story Room".to_string(),
            },
            RoleplayPosture::RoleplayActive,
        )
        .await
        .expect("live CUA guard");
    assert!(!guard.is_empty());

    let upsert_ok = client
        .reconcile_world_memory(
            "live-flow-rp",
            "rp:ruben_courtyard",
            "Aisha brewed spiced lantern tea for Raven",
        )
        .await
        .expect("kb upsert");
    assert!(upsert_ok);

    let final_status = client.gateway_status().await;
    assert!(final_status.live_calls >= 1);

    let _ = child.kill().await;
}
