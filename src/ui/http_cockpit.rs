// [LAYER: UI]
//! Zero-Dependency Live Roleplay & Emergence Observatory Cockpit HTML UI served at `GET /`
//! (`< 240` lines, Tier-1 clean, 0 `.unwrap()`, 0 external CDN assets).

use axum::response::Html;

pub(crate) async fn handle_cockpit_html() -> Html<&'static str> {
    Html(COCKPIT_HTML)
}

const COCKPIT_HTML: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width,initial-scale=1" />
<title>HEAV3NS-PLAYER · Live Roleplay &amp; Emergence Observatory</title>
<style>
  :root {
    --bg: #0b0e14; --panel: #131823; --panel-2: #182030; --border: #263147;
    --text: #e6ecf8; --muted: #93a3be; --accent: #7aa2ff; --ok: #4ade80;
    --warn: #fbbf24; --danger: #f87171; --whisper: #c084fc;
  }
  * { box-sizing: border-box; }
  body { margin: 0; font-family: ui-sans-serif, system-ui, -apple-system, sans-serif; background: var(--bg); color: var(--text); line-height: 1.45; }
  header { display: flex; align-items: center; justify-content: space-between; padding: 14px 20px; border-bottom: 1px solid var(--border); background: var(--panel); position: sticky; top: 0; z-index: 10; }
  header h1 { margin: 0; font-size: 16px; letter-spacing: 0.4px; }
  .badges { display: flex; gap: 8px; flex-wrap: wrap; align-items: center; }
  .badge { font-size: 12px; padding: 3px 9px; border-radius: 999px; border: 1px solid var(--border); background: var(--panel-2); color: var(--muted); }
  .badge.ok { border-color: rgba(74,222,128,.4); color: var(--ok); }
  .badge.warn { border-color: rgba(251,191,36,.45); color: var(--warn); }
  .badge.danger { border-color: rgba(248,113,113,.5); color: var(--danger); }
  main { display: grid; grid-template-columns: 320px 1fr; gap: 16px; padding: 16px 20px; max-width: 1440px; margin: 0 auto; }
  @media (max-width: 960px) { main { grid-template-columns: 1fr; } }
  .card { background: var(--panel); border: 1px solid var(--border); border-radius: 10px; padding: 14px; margin-bottom: 14px; }
  .card h2 { margin: 0 0 10px; font-size: 13px; text-transform: uppercase; letter-spacing: 0.8px; color: var(--muted); }
  label { display: block; font-size: 12px; color: var(--muted); margin: 8px 0 4px; }
  select, input, button { width: 100%; padding: 8px 10px; border-radius: 7px; border: 1px solid var(--border); background: var(--panel-2); color: var(--text); font-size: 13px; }
  button { cursor: pointer; font-weight: 600; transition: background .15s; }
  button.primary { background: #2d5bff; border-color: #4f77ff; }
  button.primary:hover { background: #3b67ff; }
  button.secondary:hover { background: #222d42; }
  button.danger { background: #4c1d24; border-color: var(--danger); color: #fecaca; }
  .row { display: flex; gap: 8px; margin-top: 8px; }
  .tabs { display: flex; gap: 6px; margin-bottom: 12px; border-bottom: 1px solid var(--border); padding-bottom: 8px; }
  .tab { width: auto; padding: 6px 12px; background: transparent; border-color: transparent; color: var(--muted); }
  .tab.active { background: var(--panel-2); border-color: var(--border); color: var(--text); }
  .line { padding: 8px 10px; border-radius: 7px; background: var(--panel-2); margin-bottom: 6px; border-left: 3px solid var(--accent); font-size: 13px; }
  .line.whisper { border-left-color: var(--whisper); background: rgba(192,132,252,.08); }
  .line.emote { border-left-color: var(--ok); font-style: italic; }
  .meta { font-size: 11px; color: var(--muted); margin-bottom: 2px; }
  .grid2 { display: grid; grid-template-columns: repeat(auto-fill, minmax(220px, 1fr)); gap: 10px; }
  .silo { background: var(--panel-2); border: 1px solid var(--border); border-radius: 8px; padding: 10px; cursor: pointer; }
  .silo:hover { border-color: var(--accent); }
  .meter { height: 6px; background: #0d121c; border-radius: 99px; overflow: hidden; margin-top: 4px; }
  .meter > span { display: block; height: 100%; background: var(--accent); }
  pre { background: #090c12; border: 1px solid var(--border); border-radius: 8px; padding: 10px; overflow: auto; font-size: 12px; max-height: 460px; }
  table { width: 100%; border-collapse: collapse; font-size: 12px; }
  th, td { text-align: left; padding: 6px 8px; border-bottom: 1px solid var(--border); }
  th { color: var(--muted); }
</style>
</head>
<body>
<header>
  <h1>HEAV3NS-PLAYER · Roleplay &amp; Emergence Observatory</h1>
  <div class="badges">
    <span id="b-policy" class="badge ok">Policy: …</span>
    <span id="b-posture" class="badge">Posture: …</span>
    <span id="b-override" class="badge ok">Override: OFF</span>
    <span id="b-flow" class="badge">Flow: …</span>
    <span id="b-audit" class="badge ok">Silos: …</span>
  </div>
</header>
<main>
  <aside>
    <div class="card">
      <h2>Scene Director</h2>
      <label for="cohort">Cohort Preset</label>
      <select id="cohort">
        <option value="velder_mystery_salon">Velder Mystery Salon (4 heroes)</option>
        <option value="hearthfire_storytellers">Hearthfire Storytellers (4 heroes)</option>
        <option value="model_mirror_experiment">Model-Mirror Experiment (A/B)</option>
        <option value="all_eight_festival">All-8 Elrios Lantern Festival</option>
      </select>
      <label for="story">Story Template</label>
      <select id="story">
        <option value="tpl_velder_shadows">Velder Twilight Shadows</option>
        <option value="tpl_courtyard_tea">Astralyn Courtyard Tea</option>
        <option value="tpl_hamel_fountain">Hamel Moonlit Fountain</option>
        <option value="tpl_ruben_festival">Ruben Lantern Festival</option>
      </select>
      <label for="rounds">Rounds</label>
      <input id="rounds" type="number" min="1" max="20" value="6" />
      <label for="say">Human Interjection (optional)</label>
      <input id="say" type="text" placeholder="e.g. Aisha, what did Raven hide?" />
      <div class="row">
        <button id="btn-run" class="primary" onclick="runScene()">Run Scene</button>
        <button class="secondary" onclick="refreshAll()">Refresh</button>
      </div>
    </div>
    <div class="card">
      <h2>Safety &amp; Override</h2>
      <div class="row">
        <button class="danger" onclick="toggleOverride(true)">0ms Override ON</button>
        <button class="secondary" onclick="toggleOverride(false)">Resume AI</button>
      </div>
      <div class="row">
        <button class="secondary" onclick="verifySilos()">Verify Silo Audit</button>
      </div>
    </div>
  </aside>
  <section>
    <div class="card">
      <div class="tabs">
        <button class="tab active" data-tab="transcript" onclick="switchTab('transcript')">Theater Transcript</button>
        <button class="tab" data-tab="silos" onclick="switchTab('silos')">Cognitive Silos &amp; Dossiers</button>
        <button class="tab" data-tab="routes" onclick="switchTab('routes')">API Route Catalog</button>
      </div>
      <div id="view-transcript"><p class="meta">Click <strong>Run Scene</strong> to launch an emergent multi-persona roleplay session.</p></div>
      <div id="view-silos" style="display:none"><div id="silo-grid" class="grid2"></div><pre id="dossier-json" style="margin-top:12px;display:none"></pre></div>
      <div id="view-routes" style="display:none"><table><thead><tr><th>Method</th><th>Path</th><th>Description</th></tr></thead><tbody id="routes-body"></tbody></table></div>
    </div>
  </section>
</main>
<script>
const $ = (id) => document.getElementById(id);
function esc(s) { return String(s ?? '').replace(/[&<>"]/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c])); }
function switchTab(name) {
  document.querySelectorAll('.tab').forEach(b => b.classList.toggle('active', b.dataset.tab === name));
  ['transcript','silos','routes'].forEach(v => $('view-'+v).style.display = v === name ? 'block' : 'none');
}
async function refreshAll() {
  const [st, zp, fl, si, rt] = await Promise.all([
    fetch('/v1/player/state').then(r => r.json()).catch(() => null),
    fetch('/v1/player/zone-policy').then(r => r.json()).catch(() => null),
    fetch('/v1/player/flow-status').then(r => r.json()).catch(() => null),
    fetch('/v1/player/silos').then(r => r.json()).catch(() => ({ silos: [] })),
    fetch('/v1/player/routes').then(r => r.json()).catch(() => ({ routes: [] })),
  ]);
  if (zp) $('b-policy').textContent = 'Policy: ' + (zp.policy || 'unknown');
  if (st) {
    $('b-posture').textContent = 'Posture: ' + st.posture;
    $('b-override').textContent = 'Override: ' + (st.human_override_latched ? 'ACTIVE' : 'OFF');
    $('b-override').className = 'badge ' + (st.human_override_latched ? 'danger' : 'ok');
  }
  if (fl) {
    $('b-flow').textContent = 'Flow: ' + (fl.healthy ? 'LIVE' : 'Offline-Fallback');
    $('b-flow').className = 'badge ' + (fl.healthy ? 'ok' : 'warn');
  }
  renderSilos(si.silos || []);
  $('routes-body').innerHTML = (rt.routes || []).map(r => `<tr><td><code>${esc(r.method)}</code></td><td><code>${esc(r.path)}</code></td><td>${esc(r.description)}</td></tr>`).join('');
}
function renderSilos(silos) {
  $('b-audit').textContent = 'Silos: ' + silos.length;
  $('silo-grid').innerHTML = silos.length ? silos.map(s => {
    const a = s.affective_state || {};
    const ePct = Math.round(((a.social_energy ?? 0.85) * 100));
    return `<div class="silo" onclick="loadDossier('${esc(s.persona_id)}')">
      <strong>${esc(s.display_name)}</strong> <span class="meta">(${esc(s.isolation_tier)})</span>
      <div class="meta">${esc(a.dominant_emotion || 'curious')} · threads=${s.open_threads_count || 0} · mems=${s.total_memories}</div>
      <div class="meter"><span style="width:${ePct}%"></span></div>
    </div>`;
  }).join('') : '<p class="meta">No active silos yet — run a scene to seed them.</p>';
}
async function loadDossier(pid) {
  const d = await fetch('/v1/player/silos/' + encodeURIComponent(pid) + '/dossier').then(r => r.json());
  $('dossier-json').style.display = 'block';
  $('dossier-json').textContent = JSON.stringify(d, null, 2);
}
async function runScene() {
  $('btn-run').disabled = true; $('btn-run').textContent = 'Running…';
  try {
    const body = { cohort: $('cohort').value, story: $('story').value, rounds: Number($('rounds').value) || 6 };
    if ($('say').value.trim()) body.opening_human_chat = $('say').value.trim();
    const res = await fetch('/v1/player/scene', { method: 'POST', headers: {'content-type':'application/json'}, body: JSON.stringify(body) }).then(r => r.json());
    const em = res.emergence || {};
    const head = `<div class="meta" style="margin-bottom:10px">Story: <strong>${esc(em.story_title)}</strong> · Emergence: <strong>${(em.emergence_index||0).toFixed(2)}</strong> · Msgs: ${em.total_messages||0} (Whispers: ${em.whispers_sent||0})</div>`;
    const lines = (em.transcript || []).map(m => {
      const cls = m.recipient_name ? 'line whisper' : (m.channel === 'emote_action' ? 'line emote' : 'line');
      const ch = m.recipient_name ? 'WHISPER -> ' + m.recipient_name : m.channel;
      return `<div class="${cls}"><div class="meta">[t${m.tick}] ${esc(m.speaker_name)} · ${esc(m.emotion)} · ${esc(ch)}</div>${esc(m.text)}</div>`;
    }).join('');
    $('view-transcript').innerHTML = head + lines;
    switchTab('transcript');
    await refreshAll();
  } finally { $('btn-run').disabled = false; $('btn-run').textContent = 'Run Scene'; }
}
async function toggleOverride(active) {
  await fetch('/v1/player/override', { method: 'POST', headers: {'content-type':'application/json'}, body: JSON.stringify({ active }) });
  await refreshAll();
}
async function verifySilos() {
  const rep = await fetch('/v1/player/silos/verify', { method: 'POST' }).then(r => r.json());
  $('b-audit').textContent = 'Audit: ' + (rep.all_chains_verified && rep.zero_cross_persona_leakage ? 'VERIFIED' : 'VIOLATION');
  $('dossier-json').style.display = 'block';
  $('dossier-json').textContent = JSON.stringify(rep, null, 2);
  switchTab('silos');
}
refreshAll();
</script>
</body>
</html>
"##;
