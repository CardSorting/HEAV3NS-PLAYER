<!-- [LAYER: UI] -->
# PB-001: Modal `HEAV3NS-FLOW` Warmup, Auth & Offline Fallback Triage

## Trigger Conditions
- `GET /v1/player/flow-status` reports `healthy: false` or `ready: false`.
- `heav3ns-player` turns report `source: "local-persona-fallback"` when live Modal `Muse-Glimmer-1.5-30B-NVFP4` inference was expected.
- Modal returns HTTP `401`/`403` (auth mismatch) or `400` (`kv_write_policy` or `continuation_id` rejection).

## Diagnosis
1. Inspect live gateway status and environment variables:
   ```bash
   env | grep -E 'HEAV3NS_FLOW|MODAL|MUSE_GLIMMER'
   cargo run -- modal-status
   ```
2. Reproduce with strict error reporting (disabling silent offline synthesis):
   ```bash
   cargo run -- modal-warmup --strict-flow
   ```
3. Check Prometheus metrics on a running control plane (`heav3ns_player_flow_live_calls_total` vs `heav3ns_player_flow_cached_tokens_total`):
   ```bash
   curl -s http://127.0.0.1:8095/metrics | grep flow
   ```

## Recovery Procedure
1. **Sleeping Modal GPU Snapshot (Cold Timeout):**
   - Trigger the `45 s` warmup endpoint before starting a live scene or browser bridge:
     ```bash
     cargo run -- modal-warmup
     # Or via running HTTP control plane:
     curl -X POST http://127.0.0.1:8095/v1/player/modal-warmup
     ```
2. **Auth Header Mismatch (`401` / `403`):**
   - Verify `HEAV3NS_FLOW_API_KEY` (Bearer) and optional `MODAL_PROXY_KEY` + `MODAL_PROXY_SECRET` match your Modal sidecar deployment. Never pass credentials into URL query strings or redirect chains (`Policy::none()` rejects redirects by design).
3. **Wire Validation Error (`400`):**
   - Confirm `kv_write_policy` in [`flow_gateway_client.rs`](../../src/infrastructure/flow_gateway_client.rs) is `"default"` (never `"auto"`) and `continuation_id` contains only ASCII `[A-Za-z0-9_-]` (`<= 128` chars, zero `:`).
4. **Local Sidecar Failover (No Modal Network):**
   - Launch with `--spawn-flow` so `heav3ns-player serve` starts a local `heav3ns-flow serve --silo llm --local-only` gateway automatically:
     ```bash
     cargo run -- serve --addr 127.0.0.1:8095 --spawn-flow
     ```

## Verification
- `cargo run -- modal-status` exits `0` with `healthy: true`, `ready: true`, and `models_count >= 1`.
- `cargo test --test integration_harness test_modal_flow_multimodal_roleplay_tool_call_kv_chaining_and_auth_headers` passes.
