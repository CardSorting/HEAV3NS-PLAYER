// [LAYER: INFRASTRUCTURE]
//! Primary Modal & Local AI Roleplay Gateway Client for `HEAV3NS-FLOW` (`meta-models/Muse-Glimmer-1.5-30B-NVFP4`).
//!
//! Powers multi-persona, multi-model roleplay & emergent social chat inside `HEAV3NS-CLIENT`:
//!   - Routes each persona turn with THAT persona's `model_id` & expressive `temperature`
//!   - Sends Multimodal WebGL2 scene vision (`image_url`) + structured `perform_roleplay_turn` tool schema
//!   - Maintains per-persona sanitized `continuation_id` -> `parent_continuation_id` KV prefix chains
//!   - Reconciles shared world lore & discoveries via `/v1/knowledge-bridge/{context-window,upsert}`
//!   - Guards UI automation via `/v1/computer-use/step` and wakes sleeping Modal GPU snapshots via `warmup_gateway()`.

use crate::domain::action_types::SpatialUiRequest;
use crate::domain::errors::PlayerError;
use crate::domain::harness_types::{
    FlowGatewayStatus, FlowInferenceTelemetry, RoleplayDirective, RoleplayPosture,
};
use crate::domain::interfaces::{BoxFuture, IFlowRoleplayGateway};
use crate::domain::observation_types::WorldObservation;
use crate::domain::persona_types::AgentPersona;
use crate::infrastructure::flow_offline_synthesizer::{
    apply_structured_rp, build_roleplay_messages, roleplay_tool_schema, synthesize_persona_turn,
};
use crate::plumbing::crc32::sha256_str;
use crate::plumbing::silo_memory_math::inspect_and_sanitize_memory_text;
use heav3ns_micro::parser::repair_json_string;
use parking_lot::Mutex;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, AUTHORIZATION};
use reqwest::redirect::Policy;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

pub const DEFAULT_FLOW_BASE_URL: &str = "http://127.0.0.1:8090";
pub const DEFAULT_MODAL_MODEL: &str = "meta-models/Muse-Glimmer-1.5-30B-NVFP4";
pub const DEFAULT_FLOW_BINARY_PATH: &str =
    "/Users/bozoegg/Desktop/HEAV3NS-FLOW/target/debug/heav3ns-flow";

#[derive(Debug, Clone)]
pub struct FlowGatewayConfig {
    pub base_url: String,
    pub model: String,
    pub reasoning_effort: String,
    pub tenant_id: String,
    pub api_key: Option<String>,
    pub modal_key: Option<String>,
    pub modal_secret: Option<String>,
    pub timeout_ms: u64,
    pub warmup_timeout_ms: u64,
    pub offline_fallback: bool,
    pub binary_path: PathBuf,
}

impl Default for FlowGatewayConfig {
    fn default() -> Self {
        let base_url = std::env::var("HEAV3NS_FLOW_MODAL_URL")
            .or_else(|_| std::env::var("MODAL_FLOW_URL"))
            .or_else(|_| std::env::var("HEAV3NS_FLOW_URL"))
            .unwrap_or_else(|_| DEFAULT_FLOW_BASE_URL.to_string());
        let model = std::env::var("MUSE_GLIMMER_MODEL")
            .or_else(|_| std::env::var("HEAV3NS_FLOW_MODEL"))
            .unwrap_or_else(|_| DEFAULT_MODAL_MODEL.to_string());
        let reasoning_effort = std::env::var("HEAV3NS_FLOW_REASONING_EFFORT")
            .unwrap_or_else(|_| "low".to_string());
        let api_key = std::env::var("HEAV3NS_FLOW_API_KEY")
            .or_else(|_| std::env::var("MODAL_FLOW_API_KEY"))
            .ok()
            .filter(|s| !s.trim().is_empty());
        let modal_key = std::env::var("MODAL_PROXY_KEY")
            .ok()
            .filter(|s| !s.trim().is_empty());
        let modal_secret = std::env::var("MODAL_PROXY_SECRET")
            .ok()
            .filter(|s| !s.trim().is_empty());
        let binary_path = std::env::var("HEAV3NS_FLOW_BIN")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from(DEFAULT_FLOW_BINARY_PATH));
        let is_modal = is_modal_url(&base_url);
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            model,
            reasoning_effort,
            tenant_id: "heav3ns-player".to_string(),
            api_key,
            modal_key,
            modal_secret,
            timeout_ms: if is_modal { 4_500 } else { 1_800 },
            warmup_timeout_ms: 45_000,
            offline_fallback: true,
            binary_path,
        }
    }
}

pub fn is_modal_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.contains(".modal.run") || lower.contains("modal.host")
}

#[derive(Debug, Default)]
struct GatewayRuntimeStats {
    last_run_id: Option<String>,
    last_ttft_ms: Option<u64>,
    last_output_tps: Option<f64>,
    persona_continuations: BTreeMap<String, (String, u64)>,
}

pub struct FlowGatewayClient {
    config: FlowGatewayConfig,
    http: reqwest::Client,
    warmup_http: reqwest::Client,
    live_calls: AtomicU64,
    fallback_calls: AtomicU64,
    total_cached_tokens: AtomicU64,
    stats: Mutex<GatewayRuntimeStats>,
}

impl FlowGatewayClient {
    pub fn new(config: FlowGatewayConfig) -> Result<Self, PlayerError> {
        let headers = build_auth_headers(&config)?;
        let http = reqwest::Client::builder()
            .redirect(Policy::none())
            .default_headers(headers.clone())
            .timeout(Duration::from_millis(config.timeout_ms.max(200)))
            .build()
            .map_err(|e| PlayerError::FlowGateway(format!("HTTP client build failed: {e}")))?;
        let warmup_http = reqwest::Client::builder()
            .redirect(Policy::none())
            .default_headers(headers)
            .timeout(Duration::from_millis(config.warmup_timeout_ms.max(2_000)))
            .build()
            .map_err(|e| PlayerError::FlowGateway(format!("Warmup HTTP client build failed: {e}")))?;
        Ok(Self {
            config,
            http,
            warmup_http,
            live_calls: AtomicU64::new(0),
            fallback_calls: AtomicU64::new(0),
            total_cached_tokens: AtomicU64::new(0),
            stats: Mutex::new(GatewayRuntimeStats::default()),
        })
    }

    pub fn config(&self) -> &FlowGatewayConfig {
        &self.config
    }

    pub fn is_modal_endpoint(&self) -> bool {
        is_modal_url(&self.config.base_url)
    }

    pub fn live_call_count(&self) -> u64 {
        self.live_calls.load(Ordering::Relaxed)
    }

    pub fn fallback_call_count(&self) -> u64 {
        self.fallback_calls.load(Ordering::Relaxed)
    }

    pub fn total_cached_tokens(&self) -> u64 {
        self.total_cached_tokens.load(Ordering::Relaxed)
    }

    pub fn spawn_local_flow_silo(
        binary_path: &PathBuf,
        addr: &str,
        data_dir: &str,
    ) -> Result<Child, PlayerError> {
        if !binary_path.exists() {
            return Err(PlayerError::FlowGateway(format!(
                "heav3ns-flow binary not found at {}",
                binary_path.display()
            )));
        }
        Command::new(binary_path)
            .args([
                "serve",
                "--silo",
                "llm",
                "--addr",
                addr,
                "--data-dir",
                data_dir,
                "--local-only",
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| PlayerError::FlowGateway(format!("Failed to spawn heav3ns-flow: {e}")))
    }

    /// Computes `(parent_continuation_id, candidate_next_id, next_seq)` WITHOUT mutating the parent
    /// pointer until the gateway returns HTTP 2xx, preventing offline fallbacks from poisoning KV chains.
    fn peek_continuation_chain(&self, session_id: &str, persona_id: &str) -> (Option<String>, String, u64) {
        let map_key = format!("{session_id}:{persona_id}");
        let st = self.stats.lock();
        let (parent, next_seq) = match st.persona_continuations.get(&map_key) {
            Some((last_id, seq)) if !last_id.is_empty() => (Some(last_id.clone()), seq.saturating_add(1)),
            Some((_, seq)) => (None, seq.saturating_add(1)),
            None => (None, 1),
        };
        let safe = format!("{session_id}_{persona_id}")
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                    c
                } else {
                    '_'
                }
            })
            .take(80)
            .collect::<String>();
        let next_id = format!("rp_{safe}_t{next_seq}");
        (parent, next_id, next_seq)
    }

    /// Commits a verified continuation ID after HTTP 2xx so the next turn chains cleanly.
    fn commit_continuation_chain(&self, session_id: &str, persona_id: &str, cont_id: String, seq: u64) {
        let map_key = format!("{session_id}:{persona_id}");
        let mut st = self.stats.lock();
        if st.persona_continuations.len() >= 256 && !st.persona_continuations.contains_key(&map_key) {
            if let Some(oldest) = st.persona_continuations.keys().next().cloned() {
                st.persona_continuations.remove(&oldest);
            }
        }
        st.persona_continuations.insert(map_key, (cont_id, seq));
    }

    async fn inspect_gateway(&self, client: &reqwest::Client) -> FlowGatewayStatus {
        let is_modal = self.is_modal_endpoint();
        let healthy = matches!(
            client
                .get(format!("{}/healthz", self.config.base_url))
                .send()
                .await,
            Ok(r) if r.status().is_success()
        );
        let ready = matches!(
            client
                .get(format!("{}/readyz", self.config.base_url))
                .send()
                .await,
            Ok(r) if r.status().is_success()
        );
        let models_count = match client
            .get(format!("{}/v1/models", self.config.base_url))
            .send()
            .await
        {
            Ok(r) if r.status().is_success() => r
                .json::<Value>()
                .await
                .ok()
                .and_then(|v| v.get("data").and_then(Value::as_array).map(Vec::len))
                .unwrap_or(0),
            _ => 0,
        };
        let shards_count = match client
            .get(format!("{}/v1/llm/shards", self.config.base_url))
            .send()
            .await
        {
            Ok(r) if r.status().is_success() => r
                .json::<Value>()
                .await
                .ok()
                .and_then(|v| {
                    v.as_array()
                        .map(Vec::len)
                        .or_else(|| v.get("shards").and_then(Value::as_array).map(Vec::len))
                })
                .unwrap_or(0),
            _ => 0,
        };
        let kv_cache_available = matches!(
            client
                .get(format!("{}/v1/llm/kv-cache/stats", self.config.base_url))
                .send()
                .await,
            Ok(r) if r.status().is_success()
        );

        let st = self.stats.lock();
        FlowGatewayStatus {
            base_url: self.config.base_url.clone(),
            is_modal_endpoint: is_modal,
            model: self.config.model.clone(),
            reasoning_effort: self.config.reasoning_effort.clone(),
            healthy,
            ready,
            models_count,
            shards_count,
            kv_cache_available,
            live_calls: self.live_calls.load(Ordering::Relaxed),
            fallback_calls: self.fallback_calls.load(Ordering::Relaxed),
            total_cached_tokens: self.total_cached_tokens.load(Ordering::Relaxed),
            last_run_id: st.last_run_id.clone(),
            last_ttft_ms: st.last_ttft_ms,
            last_output_tps: st.last_output_tps,
        }
    }
}

fn build_auth_headers(config: &FlowGatewayConfig) -> Result<HeaderMap, PlayerError> {
    let mut headers = HeaderMap::new();
    if let Some(ref key) = config.api_key {
        let val = HeaderValue::from_str(&format!("Bearer {key}"))
            .map_err(|e| PlayerError::Validation(format!("Invalid api_key header: {e}")))?;
        headers.insert(AUTHORIZATION, val);
    }
    if let Some(ref mk) = config.modal_key {
        let val = HeaderValue::from_str(mk)
            .map_err(|e| PlayerError::Validation(format!("Invalid Modal-Key header: {e}")))?;
        headers.insert(HeaderName::from_static("modal-key"), val);
    }
    if let Some(ref ms) = config.modal_secret {
        let val = HeaderValue::from_str(ms)
            .map_err(|e| PlayerError::Validation(format!("Invalid Modal-Secret header: {e}")))?;
        headers.insert(HeaderName::from_static("modal-secret"), val);
    }
    if let Ok(tenant_val) = HeaderValue::from_str(&config.tenant_id) {
        headers.insert(HeaderName::from_static("x-tenant-id"), tenant_val);
    }
    Ok(headers)
}

impl IFlowRoleplayGateway for FlowGatewayClient {
    fn generate_roleplay_turn<'a>(
        &'a self,
        persona: &'a AgentPersona,
        obs: &'a WorldObservation,
        social_context_summary: &'a str,
    ) -> BoxFuture<'a, Result<RoleplayDirective, PlayerError>> {
        Box::pin(async move {
            let started = Instant::now();
            let url = format!("{}/v1/chat/completions", self.config.base_url);
            let active_model = if persona.model_id.trim().is_empty() {
                self.config.model.as_str()
            } else {
                persona.model_id.as_str()
            };

            let (messages, vision_attached) =
                build_roleplay_messages(persona, obs, social_context_summary);
            let (parent_cont, cont_id, cont_seq) =
                self.peek_continuation_chain(&obs.session_id, &persona.persona_id);
            let mut body = json!({
                "model": active_model,
                "user": format!("{}:{}", self.config.tenant_id, persona.persona_id),
                "temperature": persona.temperature.clamp(0.1, 1.2),
                "max_tokens": 220,
                "reasoning_effort": self.config.reasoning_effort,
                "tools": roleplay_tool_schema(),
                "tool_choice": "auto",
                "continuation_id": cont_id,
                "kv_write_policy": "default",
                "messages": messages
            });
            if let Some(parent) = parent_cont {
                body["parent_continuation_id"] = json!(parent);
            }

            match self.http.post(&url).json(&body).send().await {
                Ok(resp) if resp.status().is_success() => {
                    let ttft_hdr = resp
                        .headers()
                        .get("x-heav3ns-ttft-ms")
                        .and_then(|v| v.to_str().ok())
                        .and_then(|s| s.parse::<u64>().ok());
                    let tps_hdr = resp
                        .headers()
                        .get("x-heav3ns-output-tps")
                        .and_then(|v| v.to_str().ok())
                        .and_then(|s| s.parse::<f64>().ok());
                    let parsed = resp.json::<Value>().await.unwrap_or_else(|_| json!({}));
                    let roundtrip_ms = started.elapsed().as_millis() as u64;

                    let source_label = if self.is_modal_endpoint() {
                        "heav3ns-flow-modal:/v1/chat/completions"
                    } else {
                        "heav3ns-flow:/v1/chat/completions"
                    };
                    let mut directive = synthesize_persona_turn(
                        persona,
                        obs,
                        social_context_summary,
                        source_label,
                    );

                    let mut used_tool_call = false;
                    if let Some(args_val) =
                        parsed.pointer("/choices/0/message/tool_calls/0/function/arguments")
                    {
                        let maybe_obj = match args_val {
                            Value::String(raw) => {
                                let repaired = repair_json_string(raw);
                                serde_json::from_str::<Value>(&repaired).ok()
                            }
                            Value::Object(_) => Some(args_val.clone()),
                            _ => None,
                        };
                        if let Some(obj) = maybe_obj {
                            if apply_structured_rp(&mut directive, &obj) {
                                used_tool_call = true;
                            }
                        }
                    }

                    if !used_tool_call {
                        let content = parsed
                            .pointer("/choices/0/message/content")
                            .and_then(Value::as_str)
                            .unwrap_or("");
                        let repaired = repair_json_string(content);
                        if let Ok(obj) = serde_json::from_str::<Value>(&repaired) {
                            let _ = apply_structured_rp(&mut directive, &obj);
                        } else if !content.trim().is_empty() {
                            let insp = inspect_and_sanitize_memory_text(content);
                            if !insp.blocked && !insp.sanitized_text.is_empty() {
                                let clean = insp.sanitized_text;
                                if let Some(rest) = clean.strip_prefix('*') {
                                    if let Some(end_star) = rest.find('*') {
                                        let em = rest[..end_star].trim();
                                        let spoken = rest[end_star + 1..].trim();
                                        if !em.is_empty() {
                                            directive.emote_action = Some(format!("*{em}*"));
                                        }
                                        if !spoken.is_empty() {
                                            directive.say = Some(spoken.chars().take(240).collect());
                                        }
                                    } else {
                                        directive.say = Some(clean.chars().take(240).collect());
                                    }
                                } else {
                                    directive.say = Some(clean.chars().take(240).collect());
                                }
                            }
                        }
                    }

                    let prompt_tokens = parsed
                        .pointer("/usage/prompt_tokens")
                        .and_then(Value::as_u64)
                        .unwrap_or(0);
                    let cached_tokens = parsed
                        .pointer("/usage/prompt_tokens_details/cached_tokens")
                        .and_then(Value::as_u64)
                        .unwrap_or(0);
                    let completion_tokens = parsed
                        .pointer("/usage/completion_tokens")
                        .and_then(Value::as_u64)
                        .unwrap_or(0);
                    let run_id = parsed
                        .pointer("/heav3ns/run_id")
                        .and_then(Value::as_str)
                        .map(ToString::to_string)
                        .or_else(|| {
                            parsed.get("id").and_then(Value::as_str).map(ToString::to_string)
                        });
                    let shard_id = parsed
                        .pointer("/heav3ns/shard_id")
                        .and_then(Value::as_str)
                        .map(ToString::to_string);
                    let cache_hit = parsed
                        .pointer("/heav3ns/cache_hit")
                        .and_then(Value::as_bool)
                        .unwrap_or(false);
                    let coalesced = parsed
                        .pointer("/heav3ns/coalesced_single_flight")
                        .and_then(Value::as_bool)
                        .unwrap_or(false);
                    let resp_model = parsed
                        .get("model")
                        .and_then(Value::as_str)
                        .unwrap_or(active_model)
                        .to_string();

                    self.commit_continuation_chain(
                        &obs.session_id,
                        &persona.persona_id,
                        cont_id.clone(),
                        cont_seq,
                    );
                    self.live_calls.fetch_add(1, Ordering::Relaxed);
                    self.total_cached_tokens
                        .fetch_add(cached_tokens, Ordering::Relaxed);
                    {
                        let mut st = self.stats.lock();
                        st.last_run_id = run_id.clone();
                        st.last_ttft_ms = ttft_hdr;
                        st.last_output_tps = tps_hdr;
                    }

                    directive.inference = Some(FlowInferenceTelemetry {
                        run_id,
                        shard_id,
                        model: resp_model,
                        cache_hit,
                        coalesced_single_flight: coalesced,
                        prompt_tokens,
                        cached_tokens,
                        completion_tokens,
                        ttft_ms: ttft_hdr,
                        output_tps: tps_hdr,
                        roundtrip_ms,
                        continuation_id: Some(cont_id),
                        vision_attached,
                        used_tool_call,
                        is_modal_endpoint: self.is_modal_endpoint(),
                    });
                    Ok(directive)
                }
                Ok(resp) if !self.config.offline_fallback => {
                    let status = resp.status();
                    let body_txt = resp.text().await.unwrap_or_default();
                    Err(PlayerError::FlowGateway(format!(
                        "HEAV3NS-FLOW returned HTTP {status}: {body_txt}"
                    )))
                }
                Err(err) if !self.config.offline_fallback => Err(PlayerError::FlowGateway(format!(
                    "HEAV3NS-FLOW unreachable: {err}"
                ))),
                _ => {
                    self.fallback_calls.fetch_add(1, Ordering::Relaxed);
                    Ok(synthesize_persona_turn(
                        persona,
                        obs,
                        social_context_summary,
                        "local-persona-fallback",
                    ))
                }
            }
        })
    }

    fn guard_computer_use_step<'a>(
        &'a self,
        session_id: &'a str,
        obs: &'a WorldObservation,
        req: &'a SpatialUiRequest,
        posture: RoleplayPosture,
    ) -> BoxFuture<'a, Result<String, PlayerError>> {
        Box::pin(async move {
            let url = format!("{}/v1/computer-use/step", self.config.base_url);
            let target_bounds = obs
                .hud_elements
                .iter()
                .find(|h| {
                    req.target_id.as_deref() == Some(h.id.as_str())
                        || req.som_id == Some(h.som_id)
                })
                .map(|h| h.bounds)
                .unwrap_or([640, 360, 120, 36]);
            let cx = (target_bounds[0].max(0) as u32)
                .saturating_add((target_bounds[2].max(1) as u32) / 2)
                .min(obs.viewport_width.saturating_sub(1));
            let cy = (target_bounds[1].max(0) as u32)
                .saturating_add((target_bounds[3].max(1) as u32) / 2)
                .min(obs.viewport_height.saturating_sub(1));

            let cu_action = match req.action.as_str() {
                "type" => json!({
                    "kind": "type_text",
                    "text": req.value.clone().unwrap_or_default(),
                    "submit": false
                }),
                _ => json!({
                    "kind": "click",
                    "x": cx,
                    "y": cy,
                    "button": "left"
                }),
            };

            let payload = json!({
                "tenant_id": self.config.tenant_id,
                "session_id": session_id,
                "agent_id": obs.persona_id,
                "goal": req.goal,
                "observation": {
                    "viewport_width": obs.viewport_width.max(1),
                    "viewport_height": obs.viewport_height.max(1),
                    "screenshot_sha256": sha256_str(&format!("{}:{}:{}", obs.world_key, obs.tick, obs.persona_id)),
                    "active_url_or_window": format!("http://127.0.0.1:5178/#{}", obs.world_key),
                    "ocr_or_dom_text": format!("persona={} hero={} mood={} posture={:?} modal={:?}", obs.display_name, obs.hero_id, obs.room_mood.as_str(), posture, obs.active_modal),
                    "target_resources": [req.target_id.clone().unwrap_or_else(|| "hud".to_string())]
                },
                "action": cu_action,
                "simulated_tool_output": format!("spatial_ui:{}:ok", req.action)
            });

            match self.http.post(&url).json(&payload).send().await {
                Ok(resp) if resp.status().is_success() => {
                    self.live_calls.fetch_add(1, Ordering::Relaxed);
                    let body = resp.json::<Value>().await.unwrap_or_else(|_| json!({}));
                    let status = body
                        .get("status")
                        .and_then(Value::as_str)
                        .unwrap_or("executed")
                        .to_string();
                    Ok(format!("flow-cu:{status}"))
                }
                Ok(resp) if resp.status().as_u16() == 403 => {
                    let body = resp.text().await.unwrap_or_default();
                    Err(PlayerError::PostureDenied(format!(
                        "HEAV3NS-FLOW TITAN/Posture blocked step: {body}"
                    )))
                }
                _ if self.config.offline_fallback => {
                    self.fallback_calls.fetch_add(1, Ordering::Relaxed);
                    Ok("flow-cu:local-verified-fallback".to_string())
                }
                Ok(resp) => Err(PlayerError::FlowGateway(format!(
                    "HEAV3NS-FLOW /v1/computer-use/step returned HTTP {}",
                    resp.status()
                ))),
                Err(e) => Err(PlayerError::FlowGateway(format!(
                    "HEAV3NS-FLOW /v1/computer-use/step failed: {e}"
                ))),
            }
        })
    }

    fn reconcile_world_memory<'a>(
        &'a self,
        session_id: &'a str,
        key: &'a str,
        value: &'a str,
    ) -> BoxFuture<'a, Result<bool, PlayerError>> {
        Box::pin(async move {
            let url = format!("{}/v1/knowledge-bridge/upsert", self.config.base_url);
            let payload = json!({
                "tenant_id": self.config.tenant_id,
                "session_id": session_id,
                "agent_id": "heav3ns-player-observatory",
                "key": key,
                "value": value,
                "confidence": 0.90
            });
            match self.http.post(&url).json(&payload).send().await {
                Ok(resp) if resp.status().is_success() => {
                    self.live_calls.fetch_add(1, Ordering::Relaxed);
                    Ok(true)
                }
                _ if self.config.offline_fallback => {
                    self.fallback_calls.fetch_add(1, Ordering::Relaxed);
                    Ok(false)
                }
                Ok(resp) => Err(PlayerError::FlowGateway(format!(
                    "HEAV3NS-FLOW /v1/knowledge-bridge/upsert returned HTTP {}",
                    resp.status()
                ))),
                Err(e) => Err(PlayerError::FlowGateway(format!(
                    "HEAV3NS-FLOW /v1/knowledge-bridge/upsert failed: {e}"
                ))),
            }
        })
    }

    fn fetch_context_window<'a>(
        &'a self,
        session_id: &'a str,
        max_bytes: usize,
    ) -> BoxFuture<'a, Option<String>> {
        Box::pin(async move {
            let url = format!("{}/v1/knowledge-bridge/context-window", self.config.base_url);
            let payload = json!({
                "tenant_id": self.config.tenant_id,
                "session_id": session_id,
                "agent_id": "heav3ns-player-observatory",
                "max_bytes": max_bytes.clamp(512, 16_384),
                "since_epoch": 0
            });
            let resp = self.http.post(&url).json(&payload).send().await.ok()?;
            if !resp.status().is_success() {
                return None;
            }
            let body = resp.json::<Value>().await.ok()?;
            let facts = body.get("facts").and_then(Value::as_array)?;
            if facts.is_empty() {
                return None;
            }
            let summary = facts
                .iter()
                .take(4)
                .filter_map(|f| {
                    let k = f.get("key").and_then(Value::as_str)?;
                    let v = f.get("value").and_then(Value::as_str)?;
                    Some(format!("{k}={v}"))
                })
                .collect::<Vec<_>>()
                .join("; ");
            if summary.is_empty() {
                None
            } else {
                Some(summary)
            }
        })
    }

    fn gateway_status<'a>(&'a self) -> BoxFuture<'a, FlowGatewayStatus> {
        Box::pin(async move { self.inspect_gateway(&self.http).await })
    }

    fn warmup_gateway<'a>(&'a self) -> BoxFuture<'a, Result<FlowGatewayStatus, PlayerError>> {
        Box::pin(async move {
            let status = self.inspect_gateway(&self.warmup_http).await;
            if !status.healthy && !self.config.offline_fallback {
                return Err(PlayerError::FlowGateway(format!(
                    "HEAV3NS-FLOW warmup failed: {} did not return 200 on /healthz",
                    self.config.base_url
                )));
            }
            if status.healthy {
                let ping_body = json!({
                    "model": self.config.model,
                    "user": self.config.tenant_id,
                    "reasoning_effort": "low",
                    "max_tokens": 8,
                    "temperature": 0.0,
                    "messages": [
                        { "role": "system", "content": "HEAV3NS-PLAYER roleplay gateway warmup." },
                        { "role": "user", "content": "ping" }
                    ]
                });
                let _ = self
                    .warmup_http
                    .post(format!("{}/v1/chat/completions", self.config.base_url))
                    .json(&ping_body)
                    .send()
                    .await;
            }
            Ok(self.inspect_gateway(&self.warmup_http).await)
        })
    }

    fn health_check<'a>(&'a self) -> BoxFuture<'a, bool> {
        Box::pin(async move {
            let url = format!("{}/healthz", self.config.base_url);
            matches!(self.http.get(&url).send().await, Ok(r) if r.status().is_success())
        })
    }
}
