import { $, S, send, ico, dbWidth, invoke, toast, fillSelect } from "./core.js";

// [UI-52]
const SIGNED = (v) => `${v > 0 ? "+" : ""}${v} dB`;
const SLIDERS = [
  ["#mic-gain", "mic_gain_db", SIGNED],
  ["#music-gain", "music_gain_db", SIGNED],
  ["#duck-db", "duck_db", (v) => `${v} dB`],
  ["#duck-attack", "duck_attack_ms", (v) => `${(v / 1000).toFixed(2)} s`],
  ["#duck-release", "duck_release_ms", (v) => `${(v / 1000).toFixed(2)} s`],
  ["#eq-low", "low_db", SIGNED],
  ["#eq-mid", "mid_db", SIGNED],
  ["#eq-high", "high_db", SIGNED],
];

// [UI-183]
const DYN = [
  ["#gate-db", "gate_db", (v) => (v <= -80 ? "Arrêt" : `${v} dB`)],
  ["#comp-amount", "comp_amount", (v) => (v <= 0 ? "Arrêt" : `${v} %`)],
];
const PERSO = "perso:";
let basePresets = [];

let voice = null;
let saveTimer = null;
const mic = { latched: false, held: false };

const setMic = (open) => send({ type: "mic_open", open });

// [UI-53]
export function renderVoice() {
  if (!S.state || !S.state.mic) return;
  const m = S.state.mic;
  const on = mic.latched && m.open;
  $("#voicefx").classList.toggle("disabled", !m.available);
  $("#mic-name").title = m.available ? `Micro : ${m.name || "par défaut"}` : m.error ? `Micro indisponible : ${m.error}` : "Aucun micro";
  $("#mic-toggle").classList.toggle("on", on);
  $("#mic-toggle").innerHTML = on ? `${ico("unlock")}<span>OUVERT</span>` : `${ico("lock")}<span>VERROU</span>`;
  $("#ptt").classList.toggle("active", m.open);
  $("#meter-mic").style.width = `${(dbWidth(m.peak) * 100).toFixed(1)}%`;
}

// [UI-54]
function saveSoon() {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => {
    invoke("save_voice", { voice }).catch((e) => toast("error", String(e)));
  }, 250);
}

function edit(change) {
  if (!voice) return;
  change(voice);
  saveSoon();
}

// [UI-55]
function applyVoice(v) {
  voice = { ...v };
  for (const [sel, key, label] of SLIDERS) {
    $(sel).value = voice[key];
    $(sel + "-v").textContent = label(voice[key]);
  }
  for (const [sel, key, label] of DYN) {
    $(sel).value = voice[key];
    $(sel + "-v").textContent = label(voice[key]);
    $(sel).disabled = !!voice.dyn_auto;
  }
  $("#dyn-auto").checked = !!voice.dyn_auto;
  $("#eq-hpf").checked = !!voice.highpass;
  fillPresets();
  $("#mic-monitor").checked = !!voice.monitor;
  $("#duck-toggle").classList.toggle("on", !!voice.duck);
}

// [UI-56]
export function toggleLock() {
  mic.latched = !(mic.latched && S.state && S.state.mic.open);
  setMic(mic.latched);
}

// [UI-57]
export function pttDown() {
  if (mic.held) return;
  mic.held = true;
  setMic(true);
}

// [UI-58]
export function pttUp() {
  if (!mic.held) return;
  mic.held = false;
  if (!mic.latched) setMic(false);
}

// [UI-59]
// [UI-184]
function fillPresets() {
  const sel = $("#voice-preset");
  sel.innerHTML = "";
  for (const [id, label] of basePresets) sel.append(new Option(label, id));
  const mine = voice.custom_presets || [];
  if (mine.length) {
    const g = document.createElement("optgroup");
    g.label = "Mes presets";
    for (const p of mine) g.append(new Option(p.name, PERSO + p.name));
    sel.append(g);
  }
  sel.value = voice.preset;
  $("#vpreset-delete").hidden = !voice.preset.startsWith(PERSO);
}

// [UI-185]
function choosePreset(id) {
  edit((v) => {
    v.preset = id;
    const p = id.startsWith(PERSO) && (v.custom_presets || []).find((x) => PERSO + x.name === id);
    if (p) for (const k of ["low_db", "mid_db", "high_db", "highpass", "dyn_auto", "gate_db", "comp_amount"]) v[k] = p[k];
  });
  applyVoice(voice);
}

// [UI-186]
function savePreset() {
  const box = $(".vfx-presets");
  if (box.querySelector("input")) return;
  const input = document.createElement("input");
  input.className = "vfx-name";
  input.placeholder = "Nom du preset";
  input.maxLength = 40;
  const ok = document.createElement("button");
  ok.type = "button";
  ok.className = "btn accent small";
  ok.textContent = "OK";
  const done = () => {
    input.remove();
    ok.remove();
  };
  const commit = () => {
    const name = input.value.trim();
    if (!name) return done();
    const cur = voice.preset;
    const base = cur.startsWith(PERSO) ? ((voice.custom_presets || []).find((p) => PERSO + p.name === cur) || {}).base || "naturel" : cur;
    const preset = { name, base };
    for (const k of ["low_db", "mid_db", "high_db", "highpass", "dyn_auto", "gate_db", "comp_amount"]) preset[k] = voice[k];
    edit((v) => {
      v.custom_presets = (v.custom_presets || []).filter((p) => p.name.toLowerCase() !== name.toLowerCase());
      v.custom_presets.push(preset);
      v.preset = PERSO + name;
    });
    done();
    applyVoice(voice);
    toast("info", `Preset « ${name} » enregistré.`);
  };
  input.addEventListener("keydown", (e) => {
    e.stopPropagation();
    if (e.key === "Enter") commit();
    if (e.key === "Escape") done();
  });
  ok.addEventListener("click", commit);
  box.prepend(input, ok);
  input.focus();
}

export function applySettings(view) {
  basePresets = view.voice_presets;
  fillSelect($("#master-preset"), view.master_presets, view.audio.master_preset);
  applyVoice(view.voice);
  $("#sfx-vol").value = view.soundboard.volume_db;
}

export function init() {
  for (const [sel, key, label] of SLIDERS) {
    $(sel).addEventListener("input", (e) =>
      edit((v) => {
        v[key] = Number(e.target.value);
        $(sel + "-v").textContent = label(v[key]);
      }),
    );
  }
  $("#eq-hpf").addEventListener("change", (e) => edit((v) => (v.highpass = e.target.checked)));
  $("#mic-monitor").addEventListener("change", (e) => edit((v) => (v.monitor = e.target.checked)));
  $("#duck-toggle").addEventListener("click", () =>
    edit((v) => {
      v.duck = !v.duck;
      $("#duck-toggle").classList.toggle("on", v.duck);
    }),
  );
  $("#voice-preset").addEventListener("change", (e) => choosePreset(e.target.value));
  for (const [sel, key, label] of DYN) {
    $(sel).addEventListener("input", (e) =>
      edit((v) => {
        v[key] = Number(e.target.value);
        $(sel + "-v").textContent = label(v[key]);
      }),
    );
  }
  $("#dyn-auto").addEventListener("change", (e) => {
    edit((v) => (v.dyn_auto = e.target.checked));
    applyVoice(voice);
  });
  $("#vpreset-save").addEventListener("click", savePreset);
  $("#vpreset-delete").addEventListener("click", () => {
    const name = voice.preset.slice(PERSO.length);
    const p = (voice.custom_presets || []).find((x) => x.name === name);
    edit((v) => {
      v.custom_presets = (v.custom_presets || []).filter((x) => x.name !== name);
      v.preset = p ? p.base : "naturel";
    });
    applyVoice(voice);
  });
  $("#master-preset").addEventListener("change", (e) => {
    invoke("save_master_preset", { preset: e.target.value }).catch((err) => toast("error", String(err)));
  });
  $("#mic-toggle").addEventListener("click", toggleLock);
  const ptt = $("#ptt");
  ptt.addEventListener("pointerdown", (e) => {
    e.preventDefault();
    ptt.setPointerCapture(e.pointerId);
    pttDown();
  });
  ptt.addEventListener("pointerup", pttUp);
  ptt.addEventListener("pointercancel", pttUp);
  window.addEventListener("blur", pttUp);
}
