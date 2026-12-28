import { $, send, invoke, fmt, formValues, fillForm, setResult, pickAudio, confirmClick } from "./core.js";

// [UI-243]
const PHASE = {
  arret: "Arrêté",
  chargement: "Chargement de l'extrait…",
  extrait: "Extrait en cours",
  attente: "Attente de la réponse",
  reponse: "Réponse donnée",
};
let view = { items: [], running: false, idx: null, phase: "arret", extract_s: 25 };
let settings = {};

const cmd = (c) => send({ type: "blind", ...c });

// [UI-244]
function parseStart(v) {
  const t = String(v || "").trim().toLowerCase();
  if (!t || t === "hasard") return null;
  const parts = t.split(":").map(Number);
  if (parts.some((p) => !Number.isFinite(p) || p < 0)) return undefined;
  return parts.length === 1 ? parts[0] : parts[0] * 60 + parts[1];
}

// [UI-245]
function row(item, i) {
  const r = document.createElement("div");
  r.className = "bt-row";
  if (view.running && view.idx === i) r.classList.add("now");
  else if (view.running && view.idx !== null && i < view.idx) r.classList.add("done");
  const num = document.createElement("span");
  num.className = "muted";
  num.textContent = i + 1;
  const name = document.createElement("span");
  name.className = "bt-name";
  const label = document.createElement("span");
  label.className = "ellipsis";
  label.textContent = item.artist ? `${item.artist} — ${item.title}` : item.title;
  label.title = item.path;
  name.append(label);
  const warn = (view.warnings || [])[i];
  if (warn) {
    const w = document.createElement("span");
    w.className = "bt-warn";
    w.textContent = `⚠ ${warn}`;
    w.title = "Ce morceau sera retiré de la liste au lancement.";
    name.append(w);
  }
  // [UI-249]
  const guess = document.createElement("div");
  guess.className = "seg";
  for (const [g, text] of [["artiste", "Artiste"], ["titre", "Titre"]]) {
    const b = document.createElement("button");
    b.type = "button";
    b.textContent = text;
    b.title = g === "artiste" ? "Faire deviner l'artiste" : "Faire deviner le titre";
    b.classList.toggle("active", (item.guess || "artiste") === g);
    b.disabled = view.running && view.idx === i;
    b.addEventListener("click", () => cmd({ do: "set_guess", id: item.id, guess: g }));
    guess.append(b);
  }
  const start = document.createElement("input");
  start.className = "bt-start";
  start.value = item.start == null ? "" : fmt(Math.round(item.start));
  start.placeholder = "hasard";
  start.title = "Départ de l'extrait (m:ss), vide = au hasard";
  start.addEventListener("change", () => {
    const s = parseStart(start.value);
    if (s === undefined) {
      start.value = item.start == null ? "" : fmt(Math.round(item.start));
      return;
    }
    cmd({ do: "set_start", id: item.id, start: s });
  });
  const del = document.createElement("button");
  del.className = "btn ghost small";
  del.type = "button";
  del.textContent = "✕";
  del.title = "Retirer";
  del.disabled = view.running && view.idx === i;
  del.addEventListener("click", () => cmd({ do: "remove", id: item.id }));
  r.append(num, name, guess, start, del);
  return r;
}

// [UI-246]
export function render(v) {
  view = v;
  const rows = $("#bt-rows");
  rows.replaceChildren(...v.items.map(row));
  $("#bt-empty").hidden = v.items.length > 0;
  $("#bt-info").textContent = v.items.length ? `${v.items.length} extrait${v.items.length > 1 ? "s" : ""}` : "Glissez des titres ici";
  const manche = v.running && v.idx !== null ? `Manche ${v.idx + 1} / ${v.items.length} · ` : "";
  $("#bt-phase").textContent = manche + (PHASE[v.phase] || "");
  let time = "";
  let pct = 0;
  if (v.phase === "extrait") {
    time = `${fmt(Math.floor(v.elapsed))} / ${fmt(v.extract_s)}`;
    pct = Math.min(100, (v.elapsed / v.extract_s) * 100);
  } else if (v.phase === "attente" && v.reveal_in != null) {
    time = `réponse dans ${Math.ceil(v.reveal_in)} s`;
    pct = 100;
  } else if (v.phase === "reponse") {
    time = v.next_in != null ? `extrait suivant dans ${Math.ceil(v.next_in)} s` : "";
    pct = 100;
  }
  $("#bt-time").textContent = time;
  $("#bt-bar").style.width = `${pct}%`;
  const out = $("#bt-out");
  out.hidden = !v.running;
  const item = v.idx !== null ? v.items[v.idx] : null;
  const mask = item && item.guess === "titre" ? settings.mask_title || "Quel est ce titre ?" : settings.mask || "Qui chante ?";
  out.textContent = v.phase === "reponse" && item ? `Sorties : ${item.artist ? `${item.artist} - ${item.title}` : item.title}` : `Sorties : « ${mask} »`;
  // [UI-250]
  const eva = $("#bt-eva");
  eva.hidden = !v.eva_on || (!v.running && !v.eva);
  eva.classList.toggle("ok", !!(v.eva && v.eva.ok));
  eva.classList.toggle("err", !!(v.eva && !v.eva.ok));
  eva.textContent = v.eva ? `Eva · ${v.eva.text}` : "Eva · en attente";
  $("#bt-start").disabled = v.running || !v.items.length;
  for (const id of ["#bt-reveal", "#bt-next", "#bt-stop"]) $(id).disabled = !v.running;
  $("#bt-clear").disabled = v.running || !v.items.length;
}

// [UI-247]
export function fill(s) {
  settings = s || {};
  fillForm($("#bt-form"), {
    extract_s: settings.extract_s ?? 25,
    reveal_delay_s: settings.reveal_delay_s ?? 15,
    mask: settings.mask || "Qui chante ?",
    mask_title: settings.mask_title || "Quel est ce titre ?",
    next_after_s: settings.next_after_s ?? "",
    wait_jingle: settings.wait_jingle || "",
  });
}

export function init() {
  $("#bt-start").addEventListener("click", () => cmd({ do: "start" }));
  $("#bt-reveal").addEventListener("click", () => cmd({ do: "reveal" }));
  $("#bt-next").addEventListener("click", () => cmd({ do: "next" }));
  $("#bt-stop").addEventListener("click", () => cmd({ do: "stop" }));
  $("#bt-add").addEventListener("click", async () => {
    const paths = await pickAudio(true, "Extraits du blind test");
    if (paths.length) cmd({ do: "add", paths });
  });
  $("#bt-clear").addEventListener("click", (e) => confirmClick(e.currentTarget, "Vider", "Confirmer ?", () => cmd({ do: "clear" })));
  $("#bt-jingle-pick").addEventListener("click", async () => {
    const [f] = await pickAudio(false, "Jingle d'attente");
    if (f) $("#bt-form").elements.wait_jingle.value = f;
  });
  // [UI-248]
  $("#bt-form").addEventListener("submit", (e) => {
    e.preventDefault();
    const v = formValues($("#bt-form"));
    const next = String(v.next_after_s).trim();
    const blind_test = {
      extract_s: Number(v.extract_s) || 25,
      reveal_delay_s: Math.max(0, Number(v.reveal_delay_s) || 0),
      mask: v.mask,
      mask_title: v.mask_title,
      next_after_s: next === "" ? null : Number(next),
      wait_jingle: v.wait_jingle,
    };
    invoke("save_blind_test", { blindTest: blind_test })
      .then((view) => {
        fill(view.blind_test);
        setResult("#bt-result", "ok", "Enregistré.");
      })
      .catch((err) => setResult("#bt-result", "err", String(err)));
  });
}
