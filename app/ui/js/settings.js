import { $, $$, S, T, invoke, toast, formValues, fillForm, setResult } from "./core.js";

// [UI-238]
const VIRTUAL = "@virtuel";
import { cast, statusOf, STATUS_LABEL } from "./cast.js";
import { renderAbout } from "./update.js";
import { applySettingsView as applyRotation } from "./rotation.js";
import { fillAntenna } from "./antenna.js";
import { applySettings as applyMidi } from "./midi.js";

// [UI-41]
const BITRATES = {
  mp3: [32, 40, 48, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320],
  opus: [16, 24, 32, 48, 64, 96, 128, 160, 192, 256],
  vorbis: [48, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320],
};
const CODEC_LABEL = { mp3: "MP3", opus: "Opus", vorbis: "Vorbis" };
const KIND_LABEL = { icecast: "Icecast", shoutcast_v1: "Shoutcast v1", shoutcast_v2: "Shoutcast v2" };
const NEW_OUTPUT = {
  id: "", name: "Ma webradio", enabled: true, kind: "icecast", host: "localhost", port: 8000,
  mount: "/live", sid: 1, user: "source", codec: "mp3", bitrate: 128, mono: false, station: "BLAST Broadcaster",
  genre: "", description: "", url: "", public: false, has_password: false,
};
let selectedOut = null;

// [UI-42]
export function renderOutList() {
  const box = $("#out-items");
  box.innerHTML = "";
  for (const o of S.settings.outputs) {
    const co = cast.outputs.find((x) => x.id === o.id);
    const st = co ? co.status : null;
    const state = statusOf(co);
    const el = document.createElement("div");
    el.className = "out-item" + (o.id === selectedOut ? " active" : "") + (o.enabled ? "" : " disabled");
    el.innerHTML = `<div class="n"><span class="dot ${state}"></span><span></span></div><div class="t"></div><div class="s muted"></div>`;
    $(".n span:last-child", el).textContent = o.name;
    $(".t", el).textContent = `${KIND_LABEL[o.kind]} · ${o.host}:${o.port}${o.kind === "icecast" ? o.mount : ""} · ${CODEC_LABEL[o.codec || "mp3"]} ${o.bitrate} kb/s`;
    const count = co && co.listeners != null ? ` · ${co.listeners} auditeur${co.listeners > 1 ? "s" : ""} (max ${co.peak || co.listeners})` : "";
    $(".s", el).textContent = (o.enabled ? STATUS_LABEL[state] : "Désactivée") + count + (st && st.detail ? " — " + st.detail : "") + (o.has_password ? "" : " · mot de passe à saisir");
    el.addEventListener("click", () => selectOutput(o.id));
    box.appendChild(el);
  }
  const has = S.settings.outputs.length > 0 || selectedOut === "new";
  $("#out-empty").classList.toggle("hidden", has);
  $("#out-body").classList.toggle("hidden", !has);
}

function applyKindFields() {
  const f = $("#out-form").elements;
  const kind = f.kind.value;
  $$("#out-form [data-for]").forEach((el) => el.classList.toggle("hidden", el.dataset.for !== kind));
  const ogg = kind !== "icecast";
  for (const o of f.codec.options) o.disabled = ogg && o.value !== "mp3";
  if (ogg && f.codec.value !== "mp3") f.codec.value = "mp3";
  fillBitrates();
}

// [UI-217]
function fillBitrates(wanted) {
  const f = $("#out-form").elements;
  const list = BITRATES[f.codec.value] || BITRATES.mp3;
  const cur = Number(wanted ?? f.bitrate.value) || 128;
  f.bitrate.innerHTML = "";
  for (const b of list) f.bitrate.append(new Option(`${b} kb/s`, String(b)));
  const best = list.reduce((a, b) => (Math.abs(b - cur) < Math.abs(a - cur) ? b : a), list[0]);
  f.bitrate.value = String(best);
}

// [UI-43]
function selectOutput(id) {
  selectedOut = id;
  const form = $("#out-form");
  const o = S.settings.outputs.find((x) => x.id === id) || NEW_OUTPUT;
  fillForm(form, { ...o, codec: o.codec || "mp3", mono: String(o.mono) });
  fillBitrates(o.bitrate);
  form.elements.password.value = "";
  form.elements.password.placeholder = o.has_password ? "•••••• enregistré (laisser vide pour garder)" : "mot de passe de la source";
  $("#out-delete").disabled = !o.id;
  setResult("#out-result", "", "");
  applyKindFields();
  renderOutList();
}

// [UI-44]
function currentOutput() {
  const v = formValues($("#out-form"));
  const id = selectedOut && selectedOut !== "new" ? selectedOut : "";
  const out = {
    id, name: v.name, enabled: v.enabled, kind: v.kind, host: v.host.trim(), port: v.port,
    mount: v.mount, sid: v.sid || 1, user: v.user, codec: v.codec, bitrate: Number(v.bitrate), mono: v.mono === "true",
    station: v.station, genre: v.genre, description: v.description, url: v.url, public: v.public,
  };
  return { out, password: v.password || null };
}

// [UI-45]
export function fillDevices(sel, list, def, defLabel, value) {
  sel.innerHTML = "";
  const d = document.createElement("option");
  d.value = "";
  d.textContent = `${defLabel}${def ? " (" + def + ")" : ""}`;
  sel.appendChild(d);
  for (const name of list) {
    const o = document.createElement("option");
    o.value = name;
    o.textContent = name;
    sel.appendChild(o);
  }
  sel.value = value || "";
}

// [UI-148]
function cueStatus() {
  const c = S.state && S.state.cue;
  if (!c) return "";
  if (c.error) return `Sortie de pré-écoute indisponible (${c.error}) : pré-écoute sur la même sortie, gauche/droite.`;
  return c.device ? `Pré-écoute active sur : ${c.device}` : "Pré-écoute sur la même sortie (gauche : antenne, droite : CUE).";
}

function micStatus() {
  const m = S.state && S.state.mic;
  if (!m) return "";
  if (m.available) return `Micro actif : ${m.name}`;
  return m.error ? `Micro indisponible : ${m.error}` : "Aucun micro détecté.";
}

// [UI-46]
function applySettings(view, keepSelection = true) {
  S.settings = view;
  $("#store-info").textContent = `Mots de passe : ${view.secret_store}`;
  if (view.warning) toast("warn", view.warning);
  if (!keepSelection || !view.outputs.some((o) => o.id === selectedOut)) {
    selectedOut = view.outputs.length ? view.outputs[0].id : null;
  }
  if (selectedOut) selectOutput(selectedOut);
  else renderOutList();
  const chatForm = $("#chat-settings-form");
  fillForm(chatForm, view.chat);
  chatForm.elements.token.value = "";
  chatForm.elements.ssn_session.value = "";
  chatForm.elements.ssn_session.placeholder = view.ssn_has_session ? "•••••• enregistré" : "identifiant ou lien du dock (…dock.html?session=…)";
  chatForm.elements.token.placeholder = view.chat_has_token ? "•••••• enregistré" : "jeton avec les droits chat:read et chat:edit";
  $("#chat-forget").disabled = !view.chat_has_token;
  // [UI-251]
  const evaForm = $("#eva-form");
  fillForm(evaForm, view.eva || {});
  evaForm.elements.key.value = "";
  evaForm.elements.key.placeholder = view.eva_has_key ? "•••••• enregistrée" : "clé créée dans la page d'Eva, onglet « Blind test »";
  fillAntenna(view);
  applyMidi(view);
  const aura = $("#aura-form");
  fillForm(aura, view.aura);
  aura.elements.password.value = "";
  aura.elements.password.placeholder = view.aura_has_password ? "•••••• enregistré" : "vide si le logiciel n'en demande pas";
  fillDevices($("#audio-form").elements.device, view.devices, view.default_device, "Sortie par défaut du système", view.audio.device);
  fillDevices($("#audio-form").elements.cue_device, view.devices, null, "Même sortie : antenne à gauche, pré-écoute à droite", view.audio.cue_device);
  $("#cue-status").textContent = cueStatus();
  // [UI-220]
  const af2 = $("#audio-form").elements;
  const obsChoices = view.devices.filter((d) => d !== view.audio.device && d !== view.audio.cue_device);
  if (view.audio.obs_device && !obsChoices.includes(view.audio.obs_device)) obsChoices.unshift(view.audio.obs_device);
  const obsList = obsChoices.filter((d) => d !== VIRTUAL);
  fillDevices(af2.obs_device, obsList, null, "Aucune (OBS capture le bureau)", view.audio.obs_device);
  // [UI-237]
  if (view.virtual_mic || view.audio.obs_device === VIRTUAL) {
    const opt = document.createElement("option");
    opt.value = VIRTUAL;
    opt.textContent = "Entrée virtuelle « BLAST — antenne » (créée par BLAST)";
    af2.obs_device.insertBefore(opt, af2.obs_device.options[1] || null);
    if (view.audio.obs_device === VIRTUAL) af2.obs_device.value = VIRTUAL;
  }
  $("#obs-help-linux").hidden = !view.virtual_mic;
  $("#obs-help-other").hidden = !!view.virtual_mic;
  const o = S.state && S.state.obs_out;
  $("#obs-out-status").textContent = o && o.error ? `Sortie indisponible : ${o.error}.` : o && o.device ? `En service : ${o.device}.` : "";
  // [UI-189]
  const af = $("#audio-form").elements;
  af.normalize.checked = !!view.audio.normalize;
  af.normalize_lufs.value = String(Math.round(view.audio.normalize_lufs ?? -16));
  if (!af.normalize_lufs.value) af.normalize_lufs.value = "-16";
  fillForm($("#automation-form"), {
    ...view.automation.rules,
    history_days: view.automation.history_days,
    memory_size: view.automation.memory_size,
  });
  fillDatabase(view);
  fillAuraAudio(view.aura_audio || {});
  const vt = view.voicetrack || {};
  fillForm($("#voicetrack-form"), { lead_s: vt.lead_s ?? 3, next_s: vt.next_s ?? 2, dir: vt.dir || "" });
  fillForm($("#categories-form"), {
    jingle_keywords: view.categories.jingle_keywords.join(", "),
    pub_keywords: view.categories.pub_keywords.join(", "),
  });
  $("#library-info").textContent = view.library
    ? `Bibliothèque : ${view.library.tracks} titres connus, ${view.library.plays} diffusions enregistrées. Base : ${view.db_path}`
    : `Base : ${view.db_path}`;
  const mic = $("#mic-form").elements;
  fillDevices(mic.device, view.input_devices, view.default_input, "Micro par défaut du système", view.voice.input_device);
  mic.enabled.checked = !!view.voice.enabled;
  $("#mic-status").textContent = micStatus();
  applyRotation(view);
}

// [UI-47]
export async function saveForm(resultId, run) {
  try {
    const view = await run();
    if (view) applySettings(view);
    setResult(resultId, "ok", "Enregistré.");
  } catch (err) {
    setResult(resultId, "err", String(err));
  }
}

// [UI-239]
const AURA_FORMAT = { local: "Brut 32 bits flottant (sans perte)", network: "PCM 16 bits, environ 1,5 Mb/s" };

function setAuraMode(mode) {
  const form = $("#aura-audio-form");
  form.dataset.mode = mode;
  $$("#aura-audio-mode [data-mode]").forEach((b) => b.classList.toggle("active", b.dataset.mode === mode));
  $("#aura-audio-format").value = AURA_FORMAT[mode];
}

function fillAuraAudio(a) {
  fillForm($("#aura-audio-form"), { enabled: !!a.enabled, port: a.port || 4460 });
  setAuraMode(a.network ? "network" : "local");
}

// [UI-240]
export function renderAuraAudio(st) {
  const el = $("#aura-audio-status");
  const a = st.aura_audio;
  el.classList.remove("ok", "err");
  if (!a) {
    el.textContent = "";
  } else if (a.client) {
    el.classList.add("ok");
    el.textContent = `LENS connecté (${a.client}).`;
  } else if (a.listening) {
    el.textContent = `En attente de LENS sur ${a.listening}.${a.error ? ` Dernier refus : ${a.error}` : ""}`;
  } else {
    el.classList.add("err");
    el.textContent = a.error || "";
  }
}

// [UI-234]
function setBackend(backend) {
  const form = $("#database-form");
  form.dataset.backend = backend;
  $$("#db-backend [data-backend]").forEach((b) => b.classList.toggle("active", b.dataset.backend === backend));
}

function dbArgs() {
  const form = $("#database-form");
  const v = formValues(form);
  return {
    database: {
      backend: form.dataset.backend,
      host: v.host.trim(),
      port: Number(v.port) || 3306,
      database: v.database.trim(),
      user: v.user.trim(),
      tls: v.tls,
      accept_invalid_certs: v.accept_invalid_certs,
    },
    password: v.password || null,
  };
}

function fillDatabase(view) {
  const d = view.database || {};
  fillForm($("#database-form"), {
    host: d.host || "",
    port: d.port || 3306,
    database: d.database || "blast",
    user: d.user || "blast",
    password: "",
    tls: d.tls !== false,
    accept_invalid_certs: !!d.accept_invalid_certs,
  });
  $("#database-form").elements.password.placeholder = view.database_has_password ? "Enregistré (laisser vide pour le garder)" : "";
  setBackend(d.backend || "sqlite");
  const lib = view.library;
  const st = $("#db-status");
  st.classList.remove("ok", "err");
  if (!lib) {
    st.textContent = "";
  } else if (d.backend === "mysql") {
    st.classList.add(lib.shared ? "ok" : "err");
    st.textContent = lib.shared
      ? `En service : ${lib.backend} — ${lib.tracks} titres, ${lib.plays} diffusions.`
      : `${lib.backend}. BLAST continue avec l'historique local et réessaie chaque minute.`;
  } else {
    st.textContent = `En service : ${lib.backend} — ${lib.tracks} titres, ${lib.plays} diffusions.`;
  }
}

// [UI-48]
export async function testForm(resultId, busy, run) {
  setResult(resultId, "busy", busy);
  try {
    setResult(resultId, "ok", await run());
  } catch (err) {
    setResult(resultId, "err", String(err));
  }
}

// [UI-138]
function chatValues(forget) {
  const v = formValues($("#chat-settings-form"));
  return {
    chat: {
      twitch_enabled: v.twitch_enabled,
      ssn_enabled: v.ssn_enabled,
      channel: v.channel.trim(),
      bot_login: v.bot_login.trim(),
      autoconnect: v.autoconnect,
      announce: v.announce,
      cmd_np: v.cmd_np,
      cmd_request: v.cmd_request,
      cmd_sfx: v.cmd_sfx,
      request_limit: Math.max(1, Number(v.request_limit) || 2),
    },
    token: forget ? null : v.token || null,
    forgetToken: forget,
    ssnSession: v.ssn_session.trim() || null,
  };
}

// [UI-252]
function evaValues() {
  const v = formValues($("#eva-form"));
  return { eva: { enabled: v.enabled, url: v.url.trim() }, key: v.key.trim() || null };
}

function auraValues() {
  const v = formValues($("#aura-form"));
  return {
    aura: { host: v.host.trim(), port: v.port, auto_connect: v.auto_connect, now_playing_source: v.now_playing_source, target: v.target || "obs" },
    password: v.password || null,
  };
}

function automationValues() {
  const v = formValues($("#automation-form"));
  const n = (x) => Math.max(0, x | 0);
  return {
    rules: { enabled: v.enabled, artist_minutes: n(v.artist_minutes), title_minutes: n(v.title_minutes) },
    history_days: n(v.history_days),
    memory_size: n(v.memory_size),
  };
}

// [UI-84]
function categoryValues() {
  const v = formValues($("#categories-form"));
  const list = (text) => text.split(",").map((w) => w.trim()).filter(Boolean);
  return { jingle_keywords: list(v.jingle_keywords), pub_keywords: list(v.pub_keywords) };
}

// [UI-49]
export async function openSettings(tab) {
  try {
    applySettings(await invoke("get_settings"), false);
  } catch (e) {
    toast("error", String(e));
    return;
  }
  $("#settings").classList.remove("hidden");
  showTab(tab || $(".modal-tabs .tab.active").dataset.tab);
}

export const settingsOpen = () => !$("#settings").classList.contains("hidden");
const closeSettings = () => {
  $("#settings").classList.add("hidden");
  document.dispatchEvent(new CustomEvent("blast:settings-tab", { detail: null }));
};

// [UI-50]
function showTab(tab) {
  $$(".tab").forEach((t) => t.classList.toggle("active", t.dataset.tab === tab));
  $$(".tab-page").forEach((p) => p.classList.toggle("hidden", p.dataset.page !== tab));
  if (tab === "about") renderAbout();
  document.dispatchEvent(new CustomEvent("blast:settings-tab", { detail: tab }));
}

// [UI-51]
async function deleteOutput() {
  if (!selectedOut || selectedOut === "new") return;
  const btn = $("#out-delete");
  if (btn.dataset.confirm !== selectedOut) {
    btn.dataset.confirm = selectedOut;
    btn.textContent = "Confirmer la suppression";
    setTimeout(() => {
      btn.dataset.confirm = "";
      btn.textContent = "Supprimer";
    }, 4000);
    return;
  }
  btn.dataset.confirm = "";
  btn.textContent = "Supprimer";
  try {
    applySettings(await invoke("delete_output", { id: selectedOut }), false);
  } catch (err) {
    setResult("#out-result", "err", String(err));
  }
}

export function init() {
  $("#out-form").elements.codec.addEventListener("change", () => fillBitrates());
  $("#settings-btn").addEventListener("click", () => openSettings());
  $("#settings-close").addEventListener("click", closeSettings);
  $("#settings").addEventListener("pointerdown", (e) => {
    if (e.target.id === "settings") closeSettings();
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") closeSettings();
  });
  $$(".tab").forEach((t) => t.addEventListener("click", () => showTab(t.dataset.tab)));
  $("#out-form").elements.kind.addEventListener("change", applyKindFields);
  $("#out-add").addEventListener("click", () => selectOutput("new"));
  $("#out-form").addEventListener("submit", (e) => {
    e.preventDefault();
    const { out, password } = currentOutput();
    saveForm("#out-result", async () => {
      const view = await invoke("save_output", { output: out, password });
      selectedOut = out.id || (view.outputs.length ? view.outputs[view.outputs.length - 1].id : null);
      return view;
    });
  });
  $("#out-test").addEventListener("click", () => {
    const { out, password } = currentOutput();
    testForm("#out-result", "Connexion en cours…", () => invoke("test_output", { output: out, password }));
  });
  $("#out-delete").addEventListener("click", deleteOutput);
  $("#aura-form").addEventListener("submit", (e) => {
    e.preventDefault();
    saveForm("#aura-result", () => invoke("save_aura", auraValues()));
  });
  $("#chat-settings-form").addEventListener("submit", (e) => {
    e.preventDefault();
    saveForm("#chat-result", () => invoke("save_chat", chatValues(false)));
  });
  $("#chat-forget").addEventListener("click", () => saveForm("#chat-result", () => invoke("save_chat", chatValues(true))));
  $("#eva-form").addEventListener("submit", (e) => {
    e.preventDefault();
    saveForm("#eva-result", () => invoke("save_eva", evaValues()));
  });
  $("#eva-test").addEventListener("click", () => testForm("#eva-result", "Test en cours…", () => invoke("test_eva", evaValues())));
  // [UI-198]
  const auraForm = $("#aura-form").elements;
  auraForm.target.addEventListener("change", () => {
    const ports = { obs: "4455", lens: "4456" };
    if (Object.values(ports).includes(String(auraForm.port.value))) auraForm.port.value = ports[auraForm.target.value];
  });
  $("#aura-test").addEventListener("click", () => testForm("#aura-result", "Connexion…", () => invoke("test_aura", auraValues())));
  $("#audio-form").addEventListener("submit", (e) => {
    e.preventDefault();
    const f = $("#audio-form").elements;
    saveForm("#audio-result", () => invoke("save_audio", {
      device: f.device.value || null,
      cueDevice: f.cue_device.value || null,
      obsDevice: f.obs_device.value || null,
      normalize: f.normalize.checked,
      normalizeLufs: Number(f.normalize_lufs.value),
    }));
  });
  $("#mic-form").addEventListener("submit", (e) => {
    e.preventDefault();
    const f = $("#mic-form").elements;
    saveForm("#mic-result", () => invoke("save_input", { enabled: f.enabled.checked, device: f.device.value || null }));
  });
  $("#automation-form").addEventListener("submit", (e) => {
    e.preventDefault();
    saveForm("#automation-result", () => invoke("save_automation", { automation: automationValues() }));
  });
  // [UI-241]
  $$("#aura-audio-mode [data-mode]").forEach((b) =>
    b.addEventListener("click", () => setAuraMode(b.dataset.mode)),
  );
  $("#aura-audio-form").addEventListener("submit", (e) => {
    e.preventDefault();
    const form = $("#aura-audio-form");
    const v = formValues(form);
    const aura_audio = { enabled: v.enabled, network: form.dataset.mode === "network", port: Number(v.port) || 4460 };
    saveForm("#aura-audio-result", () => invoke("save_aura_audio", { auraAudio: aura_audio }));
  });
  // [UI-235]
  $$("#db-backend [data-backend]").forEach((b) =>
    b.addEventListener("click", () => setBackend(b.dataset.backend)),
  );
  $("#db-test").addEventListener("click", () => {
    testForm("#db-test-result", "Connexion…", () => invoke("test_database", dbArgs()));
  });
  $("#db-copy").addEventListener("click", () => {
    testForm("#db-copy-result", "Copie en cours…", () => invoke("copy_to_mysql", dbArgs()));
  });
  $("#db-script-btn").addEventListener("click", async () => {
    const pre = $("#db-script");
    if (!pre.hidden) {
      pre.hidden = true;
      return;
    }
    pre.textContent = await invoke("database_script");
    pre.hidden = false;
    try {
      await navigator.clipboard.writeText(pre.textContent);
      toast("info", "Script copié : remplace CHANGE_MOI par un vrai mot de passe avant de le lancer.");
    } catch {
      toast("info", "Remplace CHANGE_MOI par un vrai mot de passe avant de lancer le script.");
    }
  });
  $("#database-form").addEventListener("submit", (e) => {
    e.preventDefault();
    saveForm("#database-result", () => invoke("save_database", dbArgs()));
  });
  // [UI-230]
  $("#voicetrack-form").addEventListener("submit", (e) => {
    e.preventDefault();
    const v = formValues($("#voicetrack-form"));
    const dir = v.dir.trim();
    if (dir && !/(^|[\\/])voix[\\/]?$/i.test(dir)) {
      setResult("#voicetrack-result", "err", "Le dossier doit s'appeler VOIX : BLAST reconnaît les voix à leur dossier.");
      return;
    }
    saveForm("#voicetrack-result", () => invoke("save_voicetrack", { voicetrack: { lead_s: v.lead_s, next_s: v.next_s, dir: dir || null } }));
  });
  $("#voicetrack-dir").addEventListener("click", async () => {
    const picked = await T.dialog.open({ directory: true, multiple: false, title: "Dossier des voix (VOIX)" });
    if (picked) $("#voicetrack-form").elements.dir.value = picked;
  });
  $("#categories-form").addEventListener("submit", (e) => {
    e.preventDefault();
    saveForm("#categories-result", () => invoke("save_categories", { categories: categoryValues() }));
  });
}
