import { $, invoke, listen, toast, send } from "./core.js";
import { obsState } from "./obs.js";
import { settingsOpen } from "./settings.js";
import { closePadMenu, playPad, releasePad, currentPage, PADS_PER_PAGE, padList } from "./pads.js";
import { pttDown, pttUp, toggleLock } from "./voice.js";
import { playJingle, jingleList } from "./jingles.js";
import { switchDesk } from "./layout.js";

let bindings = [];
let status = { errors: [], wayland: false };
let held = null;
let capturing = null;

const MOD_CODES = new Set(["ControlLeft", "ControlRight", "AltLeft", "AltRight", "ShiftLeft", "ShiftRight", "MetaLeft", "MetaRight", "OSLeft", "OSRight", "AltGraph"]);

const typing = (e) => {
  const t = e.target;
  return t && (t.tagName === "INPUT" || t.tagName === "SELECT" || t.tagName === "TEXTAREA");
};

// [UI-174]
const ACTIONS = [
  ["Antenne", [
    ["ptt", "Parler (maintenir)"],
    ["lock", "Verrou du micro"],
    ["fade", "Fondu vers l'autre platine"],
    ["automix", "Auto-mix marche / arrêt"],
    ["deck:A:play", "Platine A : lecture"],
    ["deck:A:pause", "Platine A : pause"],
    ["deck:B:play", "Platine B : lecture"],
    ["deck:B:pause", "Platine B : pause"],
    ["stop_sfx", "Couper tous les sons"],
  ]],
  ["Bureaux", [
    ["desk:A", "Bureau A · Antenne"],
    ["desk:B", "Bureau B · Préparation"],
    ["desk:C", "Bureau C · Live"],
  ]],
  ["Sound FX : emplacements de la page affichée", Array.from({ length: 12 }, (_, i) => [`slot:${i + 1}`, `Emplacement ${i + 1}`])],
  // [UI-218]
  ["OBS / LENS", [
    ["obs:stream", "Stream : lancer / arrêter"],
    ["obs:record", "Enregistrement : lancer / arrêter"],
    ["obs:record_pause", "Enregistrement : pause"],
    ["obs:replay", "Sauver le replay"],
    ["obs:snap", "Capture d'écran"],
    ...Array.from({ length: 9 }, (_, i) => [`obs:scene:${i + 1}`, `Scène ${i + 1} (dans l'ordre de l'onglet AURA)`]),
  ]],
  // [UI-242]
  ["Blind test", [
    ["blind:start", "Lancer"],
    ["blind:reveal", "Révéler maintenant"],
    ["blind:next", "Extrait suivant"],
    ["blind:stop", "Arrêter"],
  ]],
];

// [UI-175]
function keyName(e) {
  const c = e.code;
  if (/^Key[A-Z]$/.test(c)) return /^[a-z]$/i.test(e.key) ? e.key.toUpperCase() : c.slice(3);
  if (/^Digit\d$/.test(c)) return c.slice(5);
  if (/^Numpad/.test(c)) return `Pavé ${c.slice(6)}`;
  if (c === "Space") return "Espace";
  if (/^Arrow/.test(c)) return { ArrowUp: "↑", ArrowDown: "↓", ArrowLeft: "←", ArrowRight: "→" }[c];
  return c;
}

export function comboOf(e) {
  if (MOD_CODES.has(e.code) || !e.code) return null;
  const mods = [];
  const labels = [];
  if (e.ctrlKey) mods.push("Control"), labels.push("Ctrl");
  if (e.altKey) mods.push("Alt"), labels.push("Alt");
  if (e.shiftKey) mods.push("Shift"), labels.push("Maj");
  if (e.metaKey) mods.push("Super"), labels.push("Super");
  return { code: [...mods, e.code].join("+"), label: [...labels, keyName(e)].join("+") };
}

const matches = (b, combo) => (b.code ? b.code === combo.code : b.label === combo.label);

// [UI-176]
export function keyLabel(action) {
  const b = bindings.find((x) => x.action === action);
  return b ? b.label : "";
}

export function padKeyLabel(index) {
  return keyLabel(`pad:${index}`) || (Math.floor(index / PADS_PER_PAGE) === currentPage() ? keyLabel(`slot:${(index % PADS_PER_PAGE) + 1}`) : "");
}

// [UI-177]
export function run(action, pressed) {
  if (action === "ptt") return pressed ? pttDown() : pttUp();
  let m;
  if (!pressed) {
    if ((m = /^slot:(\d+)$/.exec(action))) releasePad(currentPage() * PADS_PER_PAGE + Number(m[1]) - 1);
    else if ((m = /^pad:(\d+)$/.exec(action))) releasePad(Number(m[1]));
    return;
  }
  const click = (sel) => {
    const el = $(sel);
    if (el && !el.disabled) el.click();
  };
  if ((m = /^slot:(\d+)$/.exec(action))) playPad(currentPage() * PADS_PER_PAGE + Number(m[1]) - 1);
  else if ((m = /^pad:(\d+)$/.exec(action))) playPad(Number(m[1]));
  else if (action.startsWith("jingle:")) playJingle(action.slice(7));
  else if (action === "lock") toggleLock();
  else if (action === "fade") click("#fade-btn");
  else if (action === "automix") click("#automix");
  else if (action === "stop_sfx") click("#sfx-stop");
  else if ((m = /^desk:([ABC])$/.exec(action))) switchDesk(m[1]);
  else if ((m = /^deck:([AB]):(play|pause)$/.exec(action))) click(`.deck[data-deck="${m[1]}"] [data-action="${m[2]}"]`);
  else if ((m = /^obs:scene:([1-9])$/.exec(action))) {
    const name = obsState().scenes[Number(m[1]) - 1];
    if (name) send({ type: "obs", action: "scene", name });
  } else if ((m = /^obs:(stream|record|record_pause|replay|snap)$/.exec(action))) send({ type: "obs", action: m[1] });
  else if ((m = /^blind:(start|reveal|next|stop)$/.exec(action))) send({ type: "blind", do: m[1] });
}

// [UI-178]
export function setBindings(list) {
  bindings = Array.isArray(list) ? list : [];
  document.dispatchEvent(new CustomEvent("blast:shortcuts"));
  if (settingsOpen()) renderShortcuts();
}

async function persist(reset = false) {
  try {
    const v = await invoke("save_shortcuts", { bindings: reset ? null : bindings });
    bindings = v.bindings;
    status = v;
  } catch (e) {
    toast("error", String(e));
  }
  document.dispatchEvent(new CustomEvent("blast:shortcuts"));
  renderShortcuts();
}

// [UI-179]
function bind(action, combo) {
  const prev = bindings.find((b) => b.action !== action && matches(b, combo));
  if (prev) {
    toast("warn", `${combo.label} retiré de « ${actionTitle(prev.action)} ».`);
    bindings = bindings.filter((b) => b !== prev);
  }
  const old = bindings.find((b) => b.action === action);
  bindings = bindings.filter((b) => b.action !== action);
  bindings.push({ action, code: combo.code, label: combo.label, global: !!old && old.global });
  persist();
}

function unbind(action) {
  bindings = bindings.filter((b) => b.action !== action);
  persist();
}

function actionTitle(action) {
  for (const [, list] of sections()) for (const [a, t] of list) if (a === action) return t;
  return action;
}

export function sections() {
  const pads = padList().map((p) => [`pad:${p.index}`, `Pad ${p.index + 1} · ${p.name}`]);
  const jingles = jingleList().map((j) => [`jingle:${j.path}`, j.name]);
  return [...ACTIONS, ["Sound FX : pads", pads], ["Jingles", jingles]];
}

// [UI-180]
export function startCapture(action, reveal = false) {
  capturing = action;
  renderShortcuts();
  const row = document.querySelector(`#shortcut-list [data-action="${CSS.escape(action)}"]`);
  if (row && reveal) row.scrollIntoView({ block: "center" });
}

function onCaptureKey(e) {
  if (!capturing) return false;
  e.preventDefault();
  e.stopImmediatePropagation();
  const action = capturing;
  if (e.key === "Escape") {
    capturing = null;
    renderShortcuts();
    return true;
  }
  if ((e.key === "Backspace" || e.key === "Delete") && !e.ctrlKey && !e.altKey && !e.shiftKey) {
    capturing = null;
    unbind(action);
    return true;
  }
  const combo = comboOf(e);
  if (!combo) return true;
  capturing = null;
  bind(action, combo);
  return true;
}

// [UI-181]
export function renderShortcuts() {
  const box = $("#shortcut-list");
  if (!box) return;
  box.innerHTML = "";
  for (const [title, list] of sections()) {
    const h = document.createElement("h4");
    h.className = "sc-section";
    h.textContent = title;
    box.append(h);
    if (!list.length) {
      const p = document.createElement("p");
      p.className = "muted sc-empty";
      p.textContent = title === "Jingles" ? "Aucun jingle : choisis leur dossier dans l'onglet Jingles." : "Aucun pad rempli pour l'instant.";
      box.append(p);
      continue;
    }
    for (const [action, label] of list) box.append(shortcutRow(action, label));
  }
  const st = $("#shortcut-status");
  const lines = [];
  if (status.wayland) lines.push("Session Wayland : les raccourcis globaux peuvent ne pas répondre quand une autre application a le focus. Les raccourcis dans BLAST fonctionnent toujours.");
  for (const err of status.errors) lines.push(`Raccourci global refusé (déjà pris par le système ou un autre logiciel ?) : ${err}`);
  st.textContent = lines.join("\n");
  st.classList.toggle("hidden", !lines.length);
}

function shortcutRow(action, label) {
  const b = bindings.find((x) => x.action === action);
  const row = document.createElement("div");
  row.className = "sc-row";
  row.dataset.action = action;
  const name = document.createElement("span");
  name.className = "sc-name";
  name.textContent = label;
  const key = document.createElement("button");
  key.type = "button";
  key.className = "btn small sc-key" + (capturing === action ? " capturing" : "");
  key.textContent = capturing === action ? "Appuie sur une touche…" : b ? b.label : "—";
  key.title = "Cliquer puis appuyer sur la touche ou la combinaison. Échap : annuler, Retour arrière : effacer.";
  key.addEventListener("click", () => startCapture(action));
  const glob = document.createElement("label");
  glob.className = "sc-global";
  const box = document.createElement("input");
  box.type = "checkbox";
  box.checked = !!b && b.global;
  box.disabled = !b || !b.code;
  box.title = !b ? "Choisis d'abord une touche" : !b.code ? "Refais la capture de cette touche pour pouvoir la rendre globale" : "Fonctionne même quand BLAST n'est pas la fenêtre active";
  box.addEventListener("change", () => {
    b.global = box.checked;
    persist();
  });
  glob.append(box, document.createTextNode(" global"));
  const clear = document.createElement("button");
  clear.type = "button";
  clear.className = "btn ghost small";
  clear.textContent = "✕";
  clear.title = "Retirer le raccourci";
  clear.disabled = !b;
  clear.addEventListener("click", () => unbind(action));
  row.append(name, key, glob, clear);
  return row;
}

// [UI-73]
export function init() {
  window.addEventListener("keydown", onCaptureKey, true);
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") closePadMenu();
    if (settingsOpen() || typing(e)) return;
    const combo = comboOf(e);
    if (!combo) return;
    const b = bindings.find((x) => !x.global && matches(x, combo));
    if (!b) return;
    e.preventDefault();
    if (e.repeat) return;
    held = { code: e.code, action: b.action };
    run(b.action, true);
  });
  document.addEventListener("keyup", (e) => {
    if (held && e.code === held.code) {
      const { action } = held;
      held = null;
      e.preventDefault();
      run(action, false);
    }
  });
  window.addEventListener("blur", () => {
    if (held) {
      const { action } = held;
      held = null;
      run(action, false);
    }
  });
  listen("blast://hotkey", (e) => run(e.payload.action, e.payload.pressed));
  invoke("hotkey_status").then((s) => (status = s)).catch(() => {});
  $("#shortcut-reset").addEventListener("click", () => persist(true));
  document.addEventListener("blast:settings-tab", (e) => {
    if (e.detail === "shortcuts") renderShortcuts();
    else if (capturing) capturing = null;
  });
  window.addEventListener("contextmenu", (e) => e.preventDefault());
}

