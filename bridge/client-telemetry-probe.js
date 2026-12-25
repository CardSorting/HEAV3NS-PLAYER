/**
 * Deeply Native Browser-Side Roleplay & Living World Inhabitation Probe for `HEAV3NS-CLIENT`.
 *
 * Strictly peaceful (ZERO combat / PvP / dungeon keys!):
 *   - Reads live 2.5D town pose, remote players (`worldClient.getRemotePlayers()`), live chat log,
 *     active Roleplay Story Room (`sparring`), poses (`poseController`), and throttled WebGL2 canvas
 *     vision snapshots for Modal `HEAV3NS-FLOW` (`Muse-Glimmer-1.5-30B-NVFP4`).
 *   - Dispatches peaceful town locomotion (`ArrowLeft`/`ArrowRight`/`ArrowUp`), live public chat,
 *     `/w <nick> <msg>` whispers, `*emote*` actions, pose switches, and `travelToWorld(slug)`.
 *   - Renders an optional Surgical Persona & Emergence Cockpit HUD Pill with 0ms Human Override!
 */
(() => {
  if (window.__HEAV3NS_PLAYER_PROBE__) return;

  const state = {
    tick: 0,
    sessionId: `live-rp-${Date.now()}`,
    personaId: "persona_aisha",
    displayName: "Aisha",
    modelId: "meta-models/Muse-Glimmer-1.5-30B-NVFP4",
    rpRoomOnly: true,
    lastHumanInputAt: 0,
    humanHoldMs: 1400,
    manualPauseLatched: false,
    heldKeys: new Set(),
    syntheticDispatchDepth: 0,
    lastVisionAt: 0,
    visionCanvas: null,
    hudEl: null,
    chatSeq: 0,
  };

  const markHuman = (e) => {
    if (state.syntheticDispatchDepth > 0) return;
    if (e && e.isTrusted === false) return;
    if (state.hudEl && e?.target && state.hudEl.contains(e.target)) return;
    state.lastHumanInputAt = performance.now();
  };
  window.addEventListener("keydown", markHuman, true);
  window.addEventListener("pointerdown", markHuman, true);

  function configurePersona(opts = {}) {
    if (opts.personaId) state.personaId = String(opts.personaId);
    if (opts.displayName) state.displayName = String(opts.displayName);
    if (opts.modelId) state.modelId = String(opts.modelId);
    if (typeof opts.rpRoomOnly === "boolean") state.rpRoomOnly = opts.rpRoomOnly;
  }

  function releaseAllHeld() {
    state.syntheticDispatchDepth += 1;
    try {
      for (const code of state.heldKeys) {
        window.dispatchEvent(new KeyboardEvent("keyup", { code, key: code, bubbles: true }));
      }
      state.heldKeys.clear();
    } finally {
      state.syntheticDispatchDepth -= 1;
    }
  }

  function ensureCockpitHud() {
    if (state.hudEl || typeof document === "undefined") return state.hudEl;
    const pill = document.createElement("div");
    pill.id = "heav3ns-player-cockpit-pill";
    pill.style.cssText = [
      "position:fixed",
      "right:14px",
      "bottom:14px",
      "z-index:99999",
      "display:flex",
      "align-items:center",
      "gap:10px",
      "padding:7px 13px",
      "border-radius:999px",
      "background:rgba(12,15,28,0.86)",
      "border:1px solid rgba(192,132,252,0.52)",
      "backdrop-filter:blur(8px)",
      "color:#f1f5f9",
      "font:600 12px/1.2 -apple-system,BlinkMacSystemFont,Segoe UI,sans-serif",
      "box-shadow:0 6px 24px rgba(0,0,0,0.45)",
      "user-select:none",
    ].join(";");

    const label = document.createElement("span");
    label.id = "heav3ns-player-cockpit-label";
    label.textContent = `HEAV3NS-PLAYER · ${state.displayName}`;

    const btn = document.createElement("button");
    btn.type = "button";
    btn.id = "heav3ns-player-cockpit-pause";
    btn.textContent = "PAUSE";
    btn.style.cssText = [
      "border:0",
      "border-radius:999px",
      "padding:4px 10px",
      "cursor:pointer",
      "background:#ef4444",
      "color:#fff",
      "font:700 11px/1 -apple-system,BlinkMacSystemFont,Segoe UI,sans-serif",
    ].join(";");
    btn.addEventListener("click", () => {
      state.manualPauseLatched = !state.manualPauseLatched;
      if (state.manualPauseLatched) {
        releaseAllHeld();
        btn.textContent = "RESUME";
        btn.style.background = "#22c55e";
      } else {
        btn.textContent = "PAUSE";
        btn.style.background = "#ef4444";
      }
    });

    pill.appendChild(label);
    pill.appendChild(btn);
    document.body.appendChild(pill);
    state.hudEl = pill;
    return pill;
  }

  function updateCockpitHud(info) {
    const pill = ensureCockpitHud();
    if (!pill) return;
    const label = pill.querySelector("#heav3ns-player-cockpit-label");
    if (!label) return;
    const tag =
      state.manualPauseLatched || info.humanYielded
        ? "HUMAN OVERRIDE"
        : String(info.posture || "roleplay_active").toUpperCase();
    label.textContent = `${state.displayName} · ${tag} · ${info.emotion || "curious"} · ${info.stance || "banter"} · ${info.reflexUs ?? 0}µs`;
  }

  function captureVisionFrame(maxWidth = 512, quality = 0.62) {
    try {
      const src = document.querySelector("canvas");
      if (!src || src.width === 0 || src.height === 0) return null;
      const scale = Math.min(1, maxWidth / src.width);
      const w = Math.max(64, Math.round(src.width * scale));
      const h = Math.max(36, Math.round(src.height * scale));
      if (!state.visionCanvas) state.visionCanvas = document.createElement("canvas");
      state.visionCanvas.width = w;
      state.visionCanvas.height = h;
      const ctx = state.visionCanvas.getContext("2d");
      if (!ctx) return null;
      ctx.drawImage(src, 0, 0, w, h);
      return state.visionCanvas.toDataURL("image/jpeg", quality);
    } catch {
      return null;
    }
  }

  function readRecentChat() {
    const nodes = Array.from(document.querySelectorAll(".chat-line, .el-chat-line, #chat-log div")).slice(-10);
    return nodes.map((el, i) => ({
      seq: i + 1,
      tick: state.tick,
      timestamp_ms: Date.now(),
      channel: "public_town",
      speaker_id: "town_speaker",
      speaker_name: "Traveler",
      speaker_model: "unknown",
      recipient_name: null,
      text: String(el.textContent || "").trim().slice(0, 220),
      emotion: "engaged",
      novelty_score: 0.75,
    })).filter((m) => m.text.length > 0);
  }

  function submitChatText(rawText) {
    const clean = String(rawText || "").trim();
    if (!clean) return false;
    const inp = document.querySelector("#inp-chat, input[placeholder*='chat' i], input[placeholder*='Say' i]");
    if (!inp) return false;
    state.syntheticDispatchDepth += 1;
    try {
      inp.focus();
      inp.value = clean;
      inp.dispatchEvent(new Event("input", { bubbles: true }));
      inp.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", code: "Enter", bubbles: true }));
      inp.blur();
      return true;
    } finally {
      state.syntheticDispatchDepth -= 1;
    }
  }

  function collectSocialHudElements() {
    const selectors = [
      ["btn-roleplay-room", 1, "button", "[data-win='win-sparring'], #btn-sparring"],
      ["btn-poses", 2, "button", "#btn-poses, .pose-picker-btn"],
      ["btn-companions", 3, "button", "[data-win='win-companions'], #btn-companions"],
      ["btn-world-map", 4, "button", "[data-win='win-worlds'], #btn-worlds"],
      ["inp-chat", 5, "textbox", "#inp-chat, input[type='text']"],
    ];
    const out = [];
    for (const [id, som_id, role, sel] of selectors) {
      const el = document.querySelector(sel);
      if (!el) continue;
      const r = el.getBoundingClientRect();
      if (r.width <= 0 || r.height <= 0) continue;
      out.push({
        id,
        som_id,
        role,
        label: (el.getAttribute("aria-label") || el.textContent || id).trim().slice(0, 64),
        bounds: [Math.round(r.left), Math.round(r.top), Math.round(r.width), Math.round(r.height)],
        enabled: !el.hasAttribute("disabled"),
        focused: document.activeElement === el,
        visible: true,
      });
    }
    return out;
  }

  function sampleObservation(opts = {}) {
    const h = window.__HEAV3NS__;
    if (!h || typeof h.getPose !== "function") return null;
    const pose = h.getPose();
    if (!pose) return null;

    state.tick += 1;
    const worldKey = typeof h.getActiveWorldKey === "function" ? String(h.getActiveWorldKey() || "ruben_village") : "ruben_village";
    const activeHero = h.lobby?.getSelectedHeroId?.() || h.characterFactory?.activeHeroId || "aisha";
    const room = h.sparring?.state?.activeRoom || null;

    const inhabitants = [];
    const remotes = h.worldClient?.getRemotePlayers?.() || [];
    for (const rp of remotes) {
      if (!rp) continue;
      inhabitants.push({
        id: String(rp.peer_id || rp.nickname || "remote"),
        display_name: String(rp.nickname || "Traveler"),
        hero_id: String(rp.heroId || "elsword"),
        class_title: String(rp.classTitle || "Traveler"),
        model_id: "human",
        is_human: true,
        is_npc: false,
        pos: [Number(rp.pos?.[0] ?? 0), Number(rp.pos?.[1] ?? 0), Number(rp.pos?.[2] ?? 0)],
        is_right: Boolean(rp.isRight ?? true),
        active_pose: String(rp.poseId || "idle"),
        emotion: "engaged",
        last_bubble_text: rp.lastChat || null,
        affinity_toward_self: 0.25,
      });
    }

    const humanInputDetected =
      state.manualPauseLatched || performance.now() - state.lastHumanInputAt < state.humanHoldMs;
    if (humanInputDetected && state.heldKeys.size > 0) {
      releaseAllHeld();
    }

    let screenshotDataUrl = null;
    const visionIntervalMs = Number(opts.visionIntervalMs || 0);
    if (visionIntervalMs > 0) {
      const now = performance.now();
      if (now - state.lastVisionAt >= visionIntervalMs) {
        state.lastVisionAt = now;
        screenshotDataUrl = captureVisionFrame(Number(opts.visionWidth || 512));
      }
    }

    return {
      tick: state.tick,
      timestamp_ms: Date.now(),
      session_id: state.sessionId,
      persona_id: state.personaId,
      display_name: state.displayName,
      hero_id: String(activeHero),
      model_id: state.modelId,
      world_key: worldKey,
      story_title: String(room?.title || "Elrios Living Plaza"),
      story_scenario: String(room?.scenario || "Travelers gather beneath the lantern light across Elrios."),
      story_theme: String(room?.theme || "slice_of_life"),
      room_mood: String(room?.mood || "hearthfire"),
      story_chapter: Number(room?.chapter ?? 1),
      active_choices: Array.isArray(room?.choices) ? room.choices : [],
      viewport_width: window.innerWidth || 1280,
      viewport_height: window.innerHeight || 720,
      pose,
      active_pose_id: String(h.poseController?.getActivePoseId?.() || "idle"),
      current_emotion: "curious",
      inhabitants,
      recent_chat: readRecentChat(),
      hud_elements: collectSocialHudElements(),
      active_modal: document.querySelector(".els-modal.open, .modal-open")?.id || null,
      human_input_detected: humanInputDetected,
      stage_min_x: -1400,
      stage_max_x: 1400,
      nearby_portal_target: null,
      screenshot_data_url: screenshotDataUrl,
    };
  }

  function applySocialFrame(frame, showHud = false) {
    if (showHud && frame) {
      updateCockpitHud({
        posture: frame.posture,
        stance: frame.stance,
        emotion: frame.emotion,
        reflexUs: frame.reflex_latency_us,
        humanYielded: frame.human_yielded,
      });
    }
    if (!frame || frame.human_yielded || state.manualPauseLatched) {
      releaseAllHeld();
      return;
    }

    const social = frame.social || { hold_codes: [], tap_codes: [] };

    // Under RP-Room-Slot-Only initial-test containment: NEVER walk in towns, NEVER launch sparring stages, NEVER travel!
    if (state.rpRoomOnly) {
      releaseAllHeld();
    } else {
      const nextHold = new Set(social.hold_codes || []);
      state.syntheticDispatchDepth += 1;
      try {
        for (const oldCode of Array.from(state.heldKeys)) {
          if (!nextHold.has(oldCode)) {
            window.dispatchEvent(new KeyboardEvent("keyup", { code: oldCode, key: oldCode, bubbles: true }));
            state.heldKeys.delete(oldCode);
          }
        }
        for (const code of nextHold) {
          if (!state.heldKeys.has(code)) {
            window.dispatchEvent(new KeyboardEvent("keydown", { code, key: code, bubbles: true }));
            state.heldKeys.add(code);
          }
        }
        for (const code of social.tap_codes || []) {
          window.dispatchEvent(new KeyboardEvent("keydown", { code, key: code, bubbles: true }));
          window.dispatchEvent(new KeyboardEvent("keyup", { code, key: code, bubbles: true }));
        }
      } finally {
        state.syntheticDispatchDepth -= 1;
      }
    }

    // Dispatch live unique in-room chat, emotes, and whispers; block town portal travel when rpRoomOnly=true
    if (social.emote_action) submitChatText(social.emote_action);
    if (social.chat_line) submitChatText(social.chat_line);
    if (social.whisper_to && social.whisper_text) {
      submitChatText(`/w ${social.whisper_to} ${social.whisper_text}`);
    }
    if (!state.rpRoomOnly && social.travel_world_slug && typeof window.__HEAV3NS__?.travelToWorld === "function") {
      window.__HEAV3NS__.travelToWorld(String(social.travel_world_slug));
    }
  }

  window.__HEAV3NS_PLAYER_PROBE__ = {
    configurePersona,
    sampleObservation,
    applySocialFrame,
    releaseAllHeld,
    ensureCockpitHud,
  };
})();
