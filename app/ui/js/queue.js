import { $, S, send, toast, fmt, confirmClick } from "./core.js";
import { freeDeck } from "./decks.js";
import { virtualList } from "./vlist.js";
import { tagRow } from "./kindmenu.js";

const KIND_LABEL = { jingle: "Jingle", pub: "Pub", voix: "Voix" };

// [UI-226]
const isVoice = (path) => /[\\/]voix[\\/][^\\/]+$/i.test(path || "");
let view = null;

// [UI-172]
function queueRow(i) {
  const e = S.upnext[i];
  const row = document.createElement("div");
  row.className = "row row-grid" + (e.error ? " error" : "") + (i === 0 ? " next-up" : "");
  row.dataset.id = e.id;
  row.dataset.index = i;
  row.title = e.error ? `${e.path}\n${e.error}` : e.path;
  row.innerHTML = `
    <span class="num">${i + 1}</span>
    <span class="title"></span>
    <span class="artist muted"></span>
    <span class="dur">${e.duration != null ? fmt(e.duration) : "--:--"}</span>
    <span class="actions">
      <button class="btn ghost a" data-load="A" title="Charger dans la platine A">A</button>
      <button class="btn ghost b" data-load="B" title="Charger dans la platine B">B</button>
      <button class="btn ghost" data-back title="Renvoyer en tête de la playlist">&#8617;</button>
      <button class="btn ghost" data-remove title="Retirer de la file">&#10005;</button>
    </span>`;
  $(".title", row).textContent = e.title;
  if (e.slot) {
    const tag = document.createElement("span");
    tag.className = "slot-tag";
    tag.style.setProperty("--slot-color", e.slot.color || "var(--accent)");
    tag.textContent = e.slot.name;
    tag.title = e.slot.fixed && e.slot.name === "Demande" ? "Demande d'un viewer" : "Ajouté par la grille";
    $(".title", row).prepend(tag);
  }
  const kind = isVoice(e.path) ? "voix" : e.kind;
  if (kind && KIND_LABEL[kind]) {
    const tag = document.createElement("span");
    tag.className = `kind-tag ${kind}`;
    tag.textContent = KIND_LABEL[kind];
    $(".title", row).prepend(tag);
  }
  $(".artist", row).textContent = e.artist;
  tagRow(row, e.path, e.kind);
  return row;
}

// [UI-173]
export function renderQueue(payload) {
  S.upnext = payload.entries;
  view.setCount(S.upnext.length);
  view.refresh();
  const n = S.upnext.length;
  $("#queue-info").textContent = n === 0 ? "vide" : `${n} titre${n > 1 ? "s" : ""} · ${fmt(payload.total || 0)}`;
  $("#queue-empty").classList.toggle("hidden", n > 0);
}

// [UI-227]
export function renderVoiceRec(st) {
  const btn = $("#voice-rec");
  const rec = st.voice_rec;
  const on = rec != null;
  btn.classList.toggle("recording", on);
  btn.lastChild.textContent = on ? ` ${fmt(Math.floor(rec))} · Stop` : " Voix";
  btn.title = on ? "Arrêter et placer la voix en tête de la file" : btn.dataset.idle;
  $("#voice-cancel").hidden = !on;
}

export function init() {
  S.upnext = [];
  const rec = $("#voice-rec");
  rec.dataset.idle = rec.title;
  rec.addEventListener("click", () => {
    if (S.state && S.state.voice_rec != null) send({ type: "voice_stop", keep: true });
    else send({ type: "voice_record" });
  });
  $("#voice-cancel").addEventListener("click", () => send({ type: "voice_stop", keep: false }));
  view = virtualList($("#qrows"), 36, queueRow);
  const rows = $("#qrows");
  rows.addEventListener("dblclick", (e) => {
    const row = e.target.closest(".row");
    if (!row || e.target.closest("button")) return;
    const deck = freeDeck();
    if (deck) send({ type: "load_entry", id: Number(row.dataset.id), deck });
    else toast("warn", "Aucune platine libre.");
  });
  rows.addEventListener("click", (e) => {
    const btn = e.target.closest("button");
    if (!btn) return;
    const id = Number(btn.closest(".row").dataset.id);
    if (btn.dataset.load) send({ type: "load_entry", id, deck: btn.dataset.load });
    else if ("back" in btn.dataset) send({ type: "transfer", id, to_queue: false, index: 0 });
    else if ("remove" in btn.dataset) send({ type: "remove", id });
  });
  $("#queue-clear").addEventListener("click", (e) => {
    if (!S.upnext.length) return;
    confirmClick(e.currentTarget, "Vider", "Confirmer", () => send({ type: "queue_clear" }));
  });
  document.addEventListener("blast:panel", (e) => {
    if (e.detail.id === "queue" && e.detail.shown) view.refresh();
  });
  document.addEventListener("blast:layout", () => view.refresh());
}
