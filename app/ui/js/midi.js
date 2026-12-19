import { $, S, invoke, listen, toast } from "./core.js";
import { run, sections } from "./shortcuts.js";
import { obsState } from "./obs.js";

let cfg = { input: null, output: null, leds: true, bindings: [] };
let learning = null;
const ccDown = new Map();
const changeTimers = new Map();
let leds = new Map();

// [UI-204]
const CONTINUOUS = [
  ["fader:A", "Volume platine A", '.deck[data-deck="A"] .deck-vol'],
  ["fader:B", "Volume platine B", '.deck[data-deck="B"] .deck-vol'],
  ["xfader", "Crossfader", "#crossfader"],
  ["level:mic", "Niveau du micro", "#mic-gain"],
  ["level:music", "Niveau de la musique (Voice FX)", "#music-gain"],
  ["level:sfx", "Volume des sons", "#sfx-vol"],
  ["level:jingle", "Volume des jingles", "#jingle-vol"],
];
const SLIDER = Object.fromEntries(CONTINUOUS.map(([a, , sel]) => [a, sel]));

const keyOf = (m) => `${m.kind}:${m.channel}:${m.number}`;
const label = (b) => `${b.kind === "cc" ? "CC" : "Note"} ${b.number} · canal ${b.channel + 1}`;

// [UI-205]
function allSections() {
  return [["Faders et potards", CONTINUOUS.map(([a, t]) => [a, t])], ...sections()];
}

function titleOf(action) {
  for (const [, list] of allSections()) for (const [a, t] of list) if (a === action) return t;
  return action;
}

// [UI-206]
function moveSlider(sel, value) {
  const el = $(sel);
  if (!el || el.disabled) return;
  const min = Number(el.min), max = Number(el.max), step = Number(el.step) || 1;
  const v = min + ((max - min) * value) / 127;
  el.value = String(Math.round(v / step) * step);
  el.dispatchEvent(new Event("input", { bubbles: true }));
  clearTimeout(changeTimers.get(sel));
  changeTimers.set(sel, setTimeout(() => el.dispatchEvent(new Event("change", { bubbles: true })), 400));
}

// [UI-207]
function onMessage(m) {
  if (learning) {
    if (m.kind === "note" && m.value === 0) return;
    learn(learning, m);
    return;
  }
  const b = cfg.bindings.find((x) => keyOf(x) === keyOf(m));
  if (!b) return;
  if (SLIDER[b.action]) {
    if (m.kind === "cc") moveSlider(SLIDER[b.action], m.value);
    return;
  }
  let pressed = m.value > 0;
  if (m.kind === "cc") {
    pressed = m.value >= 64;
    if (ccDown.get(keyOf(m)) === pressed) return;
    ccDown.set(keyOf(m), pressed);
  }
  if (!pressed && !/^(ptt|pad:|slot:)/.test(b.action)) return;
  run(b.action, pressed);
}

// [UI-208]
function learn(action, m) {
  learning = null;
  const key = keyOf(m);
  const prev = cfg.bindings.find((b) => keyOf(b) === key && b.action !== action);
  if (prev) toast("warn", `${label(prev)} retiré de « ${titleOf(prev.action)} ».`);
  cfg.bindings = cfg.bindings.filter((b) => b.action !== action && keyOf(b) !== key);
  cfg.bindings.push({ action, kind: m.kind, channel: m.channel, number: m.number });
  save();
}

async function save() {
  try {
    const view = await invoke("save_midi", { settings: cfg });
    cfg = view.midi;
    if (view.warning) setResult("err", view.warning);
    else setResult("ok", "Enregistré.");
  } catch (e) {
    setResult("err", String(e));
  }
  leds = new Map();
  syncLeds();
  render();
}

function setResult(kind, text) {
  const el = $("#midi-result");
  el.className = `form-result ${kind}`;
  el.textContent = text;
}

// [UI-209]
function ledStates() {
  const st = S.state;
  if (!st) return {};
  const playing = (i) => st.decks[i] && st.decks[i].state === "playing";
  const mic = !!(st.mic && st.mic.open);
  return {
    "deck:A:play": playing(0),
    "deck:B:play": playing(1),
    "deck:A:pause": st.decks[0] && st.decks[0].state === "paused",
    "deck:B:pause": st.decks[1] && st.decks[1].state === "paused",
    ptt: mic,
    lock: mic,
    automix: !!st.automix,
    "obs:stream": !!obsState().stream,
    "obs:record": !!obsState().record,
    "obs:record_pause": !!obsState().record_paused,
  };
}

export function syncLeds() {
  if (!cfg.leds || !cfg.output) return;
  const states = ledStates();
  const msgs = [];
  for (const b of cfg.bindings) {
    if (!(b.action in states)) continue;
    const on = !!states[b.action];
    const key = keyOf(b);
    if (leds.get(key) === on) continue;
    leds.set(key, on);
    msgs.push({ kind: b.kind, channel: b.channel, number: b.number, value: on ? 127 : 0 });
  }
  if (msgs.length) invoke("midi_send", { msgs }).catch(() => {});
}

// [UI-210]
function fillPorts(sel, list, current, none) {
  sel.innerHTML = "";
  const names = [...list];
  if (current && !names.includes(current)) names.unshift(current);
  sel.append(new Option(none, ""));
  for (const n of names) sel.append(new Option(n === current && !list.includes(n) ? `${n} (débranché)` : n, n));
  sel.value = current || "";
}

async function refreshPorts() {
  try {
    const p = await invoke("midi_ports");
    fillPorts($("#midi-input"), p.inputs, cfg.input, "Aucun contrôleur");
    fillPorts($("#midi-output"), p.outputs, cfg.output, "Pas de voyants");
    if (p.error) setResult("err", p.error);
    else if (!p.inputs.length) setResult("", "Aucun appareil MIDI détecté.");
  } catch (e) {
    setResult("err", String(e));
  }
}

// [UI-211]
function render() {
  const box = $("#midi-list");
  if (!box || box.closest(".tab-page").classList.contains("hidden")) return;
  $("#midi-leds").checked = !!cfg.leds;
  box.innerHTML = "";
  for (const [title, list] of allSections()) {
    if (!list.length) continue;
    const h = document.createElement("h4");
    h.className = "sc-section";
    h.textContent = title;
    box.append(h);
    for (const [action, name] of list) {
      const b = cfg.bindings.find((x) => x.action === action);
      const row = document.createElement("div");
      row.className = "sc-row midi-row";
      const n = document.createElement("span");
      n.className = "sc-name";
      n.textContent = name;
      const cur = document.createElement("span");
      cur.className = "sc-key midi-key" + (learning === action ? " capturing" : "");
      cur.textContent = learning === action ? "Bouge le contrôle…" : b ? label(b) : "—";
      const learnBtn = document.createElement("button");
      learnBtn.type = "button";
      learnBtn.className = "btn small";
      learnBtn.textContent = learning === action ? "Annuler" : "Apprendre";
      learnBtn.addEventListener("click", () => {
        learning = learning === action ? null : action;
        if (learning && !cfg.input) setResult("err", "Choisis d'abord le contrôleur.");
        render();
      });
      const clear = document.createElement("button");
      clear.type = "button";
      clear.className = "btn ghost small";
      clear.textContent = "✕";
      clear.title = "Retirer";
      clear.disabled = !b;
      clear.addEventListener("click", () => {
        cfg.bindings = cfg.bindings.filter((x) => x.action !== action);
        save();
      });
      row.append(n, cur, learnBtn, clear);
      box.append(row);
    }
  }
}

// [UI-212]
export function applySettings(view) {
  if (view.midi) cfg = view.midi;
}

// [UI-213]
export async function init() {
  await listen("blast://midi", (e) => onMessage(e.payload));
  document.addEventListener("blast:settings-tab", (e) => {
    learning = null;
    if (e.detail === "studio") {
      refreshPorts();
      render();
    }
  });
  const pick = () => {
    cfg.input = $("#midi-input").value || null;
    cfg.output = $("#midi-output").value || null;
    save();
  };
  $("#midi-input").addEventListener("change", pick);
  $("#midi-output").addEventListener("change", pick);
  $("#midi-leds").addEventListener("change", () => {
    cfg.leds = $("#midi-leds").checked;
    save();
  });
  $("#midi-refresh").addEventListener("click", refreshPorts);
  $("#midi-clear").addEventListener("click", () => {
    cfg.bindings = [];
    save();
  });
}
