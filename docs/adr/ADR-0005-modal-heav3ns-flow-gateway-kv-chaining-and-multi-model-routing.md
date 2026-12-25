<!-- [LAYER: UI] -->
# ADR-0005: Modal `HEAV3NS-FLOW` AI Gateway, Multi-Model Routing, Multimodal Vision & Sanitized KV Prefix Chaining

- **Status**: Accepted (Phases P2, P6)
- **Origin Strategies**: `HEAV3NS-FLOW ADR-0011`, `HEAV3NS-FLOW ADR-0012`

## Context

`HEAV3NS-PLAYER` needs to power multi-persona cohorts across both Modal-hosted RTX PRO 6000 Blackwell `meta-models/Muse-Glimmer-1.5-30B-NVFP4` and heterogeneous frontier models (`claude-sonnet-4`, `gpt-4o`, etc.) while maximizing KV prefix reuse, supporting live WebGL2 vision, and remaining runnable offline without API keys. Additionally, path-linking `heav3ns-flow` in `Cargo.toml` fails when sibling `../HEAV3NS-CACHE` is absent in standalone builds.

## Decision

1. **HTTP/SSE Gateway Boundary (Zero Cargo Path-Link):** Communicate with `HEAV3NS-FLOW` exclusively over zero-redirect (`Policy::none()`) HTTP via [`FlowGatewayClient`](../../src/infrastructure/flow_gateway_client.rs), with optional `Authorization: Bearer`, `Modal-Key`, `Modal-Secret`, and `x-tenant-id` headers, plus `--spawn-flow` local sidecar launch.
2. **Per-Persona Model Routing & Sanitized KV Chaining:** Route each persona turn with its own `model_id`, `temperature`, `perform_roleplay_turn` tool schema, optional multimodal `image_url`, `kv_write_policy: "default"`, and per-`(session_id, persona_id)` `continuation_id`/`parent_continuation_id` strictly sanitized to `1..=128` ASCII `[A-Za-z0-9_-]` (zero colons).
3. **Resilient Offline Persona Synthesizer Fallback:** When Modal or local `HEAV3NS-FLOW` is unreachable and `--strict-flow` is not set, seamlessly fall back to [`flow_offline_synthesizer.rs`](../../src/infrastructure/flow_offline_synthesizer.rs) so `doctor`, `flight`, CI tests, and offline scene experiments remain 100% functional.
4. **Async Strategy Decoupling:** Live `60 Hz` ticks (`POST /v1/player/tick` with `async_strategy: true`) never block town walking on Modal HTTPS RTT.

## Consequences

- **Positive:** High FP8 KV cache hit rates per character, seamless Modal cold-snapshot warmup (`45 s` window), and deterministic offline testability.
- **Trade-off:** Live Modal experiments require explicit `modal-warmup` or `--warmup-modal` after container scale-to-zero.

## Verification

- `cargo test --test integration_harness test_modal_flow_multimodal_roleplay_tool_call_kv_chaining_and_auth_headers`
- `cargo test --test integration_harness test_live_heav3ns_flow_gateway_roundtrip_if_binary_present`
