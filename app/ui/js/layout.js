import { $, $$, invoke, toast } from "./core.js";

// [UI-157]
const PANELS = ["playlist", "queue", "history", "chat", "voicefx", "soundfx"];
const DESKS = ["A", "B", "C"];
const DESK_NAMES = { A: "Antenne", B: "Préparation", C: "Live" };
const MAX_COLS = 4;
const MIN_COL_PX = 220;
const MIN_GROUP_PX = 90;
const FX_COLUMN = { w: 0.95, groups: [{ h: 0, panels: ["voicefx"] }, { h: 1, panels: ["soundfx"] }] };
const PRESETS = {
  A: {
    cols: [
      { w: 1.05, groups: [{ h: 1, panels: ["queue"] }] },
      { w: 1.3, groups: [{ h: 1, panels: ["history", "playlist"] }] },
      FX_COLUMN,
    ],
  },
  B: {
    cols: [
      { w: 1.7, groups: [{ h: 1, panels: ["playlist"] }] },
      { w: 1, groups: [{ h: 1.2, panels: ["queue"] }, { h: 1, panels: ["history"] }] },
    ],
  },
  C: {
    cols: [
      { w: 0.9, groups: [{ h: 1, panels: ["queue"] }] },
      { w: 1.25, groups: [{ h: 1, panels: ["chat"] }] },
      FX_COLUMN,
    ],
  },
};

let state = { desk: "A", desks: {} };
let shown = new Map();
let drag = null;
let suppressClick = false;
let saveTimer = null;
const tools = new Map();

const el = (tag, cls) => {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  return e;
};
const clone = (o) => JSON.parse(JSON.stringify(o));
const num = (v, def, lo, hi) => (Number.isFinite(v) ? Math.min(hi, Math.max(lo, v)) : def);
const panelEl = (id) => document.querySelector(`.panel[data-panel="${id}"]`);
const title = (id) => panelEl(id)?.dataset.title || id;

// [UI-158]
function normalize(l) {
  const seen = new Set();
  const cols = [];
  for (const c of Array.isArray(l?.cols) ? l.cols : []) {
    const groups = [];
    for (const g of Array.isArray(c?.groups) ? c.groups : []) {
      const panels = (Array.isArray(g?.panels) ? g.panels : []).filter((p) => PANELS.includes(p) && !seen.has(p) && seen.add(p));
      if (!panels.length) continue;
      groups.push({ h: num(g.h, 1, 0, 50), panels, active: panels.includes(g.active) ? g.active : panels[0] });
    }
    if (groups.length) cols.push({ w: num(c.w, 1, 0.05, 50), groups });
  }
  return { cols: cols.slice(0, MAX_COLS) };
}

function current() {
  if (!state.desks[state.desk]) state.desks[state.desk] = normalize(clone(PRESETS[state.desk]));
  return state.desks[state.desk];
}

// [UI-159]
function save() {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => {
    invoke("save_layout", { layout: JSON.stringify(state) }).catch((e) => toast("error", String(e)));
  }, 400);
}

// [UI-160]
function park() {
  const lot = $("#panel-park");
  for (const [id, t] of tools) panelEl(id).prepend(t);
  for (const p of $$("#dock .panel")) lot.append(p);
}

// [UI-161]
function render() {
  park();
  const dock = $("#dock");
  dock.innerHTML = "";
  const L = current();
  L.cols.forEach((c, ci) => {
    if (ci) dock.append(splitter("v", ci));
    const col = el("div", "dcol");
    col.style.flex = `${c.w} 1 0`;
    c.groups.forEach((g, gi) => {
      if (gi) col.append(splitter("h", ci, gi));
      col.append(group(g, ci, gi));
    });
    dock.append(col);
  });
  if (!L.cols.length) {
    const hint = el("div", "dock-empty muted");
    hint.textContent = "Aucun panneau sur ce bureau : ouvre le menu Disposition pour en afficher.";
    dock.append(hint);
  }
  $$("#desks [data-desk]").forEach((b) => b.classList.toggle("active", b.dataset.desk === state.desk));
  announce();
}

// [UI-162]
function group(g, ci, gi) {
  const box = el("div", "pgroup");
  box.style.flex = g.h ? `${g.h} 1 0` : "0 0 auto";
  box.dataset.ci = ci;
  box.dataset.gi = gi;
  const head = el("div", "pg-head");
  const tabbed = g.panels.length > 1 || !panelEl(g.active).hasAttribute("data-selfhead");
  head.classList.toggle("tabbed", tabbed);
  head.addEventListener("pointerdown", (e) => {
    if (e.button !== 0 || e.target.closest("button:not(.pg-tab), select, input, label, a, .pad")) return;
    const t = e.target.closest(".pg-tab");
    armDrag(e, t ? t.dataset.panel : g.active);
  });
  const tabs = el("div", "fx-tabs pg-tabs");
  tabs.hidden = !tabbed;
  for (const id of g.panels) tabs.append(tab(id, id === g.active, ci, gi));
  const slot = el("div", "pg-tools");
  const t = tools.get(g.active);
  if (t) slot.append(t);
  head.append(tabs, slot);
  const body = el("div", "pg-body");
  body.append(panelEl(g.active));
  box.append(head, body);
  return box;
}

function tab(id, active, ci, gi) {
  const b = el("button", "fx-tab pg-tab");
  b.type = "button";
  b.textContent = title(id).toUpperCase();
  b.classList.toggle("active", active);
  b.dataset.panel = id;
  const badge = panelEl(id).dataset.badge;
  if (badge && $(`#${badge}`)) b.append($(`#${badge}`));
  b.addEventListener("click", () => {
    if (suppressClick) return;
    current().cols[ci].groups[gi].active = id;
    render();
    save();
  });
  return b;
}

// [UI-163]
function announce() {
  const next = new Map(PANELS.map((id) => [id, false]));
  for (const c of current().cols) for (const g of c.groups) next.set(g.active, true);
  for (const [id, on] of next) {
    if (shown.get(id) === on) continue;
    document.dispatchEvent(new CustomEvent("blast:panel", { detail: { id, shown: on } }));
  }
  shown = next;
  document.dispatchEvent(new CustomEvent("blast:layout"));
}

export const isShown = (id) => !!shown.get(id);

// [UI-164]
function splitter(kind, ci, gi) {
  const s = el("div", `dsplit ${kind}`);
  s.addEventListener("pointerdown", (e) => {
    e.preventDefault();
    s.setPointerCapture(e.pointerId);
    const L = current();
    const dock = $("#dock");
    if (kind === "v") {
      const cols = $$(":scope > .dcol", dock);
      const a = cols[ci - 1].getBoundingClientRect().width;
      const b = cols[ci].getBoundingClientRect().width;
      const total = L.cols[ci - 1].w + L.cols[ci].w;
      const x0 = e.clientX;
      const move = (ev) => {
        const pa = Math.min(a + b - MIN_COL_PX, Math.max(MIN_COL_PX, a + ev.clientX - x0));
        L.cols[ci - 1].w = (total * pa) / (a + b);
        L.cols[ci].w = total - L.cols[ci - 1].w;
        cols[ci - 1].style.flex = `${L.cols[ci - 1].w} 1 0`;
        cols[ci].style.flex = `${L.cols[ci].w} 1 0`;
      };
      track(s, move);
    } else {
      const col = $$(":scope > .dcol", dock)[ci];
      const boxes = $$(":scope > .pgroup", col);
      const groups = L.cols[ci].groups;
      boxes.forEach((bx, i) => (groups[i].h = bx.getBoundingClientRect().height / 100));
      boxes.forEach((bx, i) => (bx.style.flex = `${groups[i].h} 1 0`));
      const a = groups[gi - 1].h;
      const b = groups[gi].h;
      const y0 = e.clientY;
      const lo = MIN_GROUP_PX / 100;
      const move = (ev) => {
        const da = Math.min(a + b - lo, Math.max(lo, a + (ev.clientY - y0) / 100));
        groups[gi - 1].h = da;
        groups[gi].h = a + b - da;
        boxes[gi - 1].style.flex = `${groups[gi - 1].h} 1 0`;
        boxes[gi].style.flex = `${groups[gi].h} 1 0`;
      };
      track(s, move);
    }
  });
  return s;
}

function track(s, move) {
  document.body.classList.add(s.classList.contains("v") ? "resizing-v" : "resizing-h");
  const up = () => {
    s.removeEventListener("pointermove", move);
    s.removeEventListener("pointerup", up);
    s.removeEventListener("pointercancel", up);
    document.body.classList.remove("resizing-v", "resizing-h");
    document.dispatchEvent(new CustomEvent("blast:layout"));
    save();
  };
  s.addEventListener("pointermove", move);
  s.addEventListener("pointerup", up);
  s.addEventListener("pointercancel", up);
}

// [UI-165]
function armDrag(e, id) {
  e.preventDefault();
  drag = { id, x: e.clientX, y: e.clientY, active: false };
}

function moveDrag(e) {
  if (!drag) return;
  if (!drag.active) {
    if (Math.hypot(e.clientX - drag.x, e.clientY - drag.y) < 8) return;
    drag.active = true;
    document.body.classList.add("panel-dragging");
    const ghost = $("#ghost");
    ghost.textContent = title(drag.id);
    ghost.style.display = "block";
  }
  const ghost = $("#ghost");
  ghost.style.left = `${e.clientX + 14}px`;
  ghost.style.top = `${e.clientY + 10}px`;
  const z = dropZone(e);
  drag.zone = z;
  const hint = $("#dock-hint");
  if (!z) {
    hint.hidden = true;
    return;
  }
  Object.assign(hint.style, { left: `${z.rect.left}px`, top: `${z.rect.top}px`, width: `${z.rect.width}px`, height: `${z.rect.height}px` });
  hint.hidden = false;
}

function endDrag() {
  const d = drag;
  drag = null;
  if (!d || !d.active) return;
  suppressClick = true;
  setTimeout(() => (suppressClick = false), 0);
  document.body.classList.remove("panel-dragging");
  $("#ghost").style.display = "none";
  $("#dock-hint").hidden = true;
  if (d.zone) place(d.id, d.zone);
}

// [UI-166]
function dropZone(e) {
  const under = document.elementFromPoint(e.clientX, e.clientY);
  const box = under?.closest("#dock .pgroup");
  const dock = $("#dock");
  if (!box) {
    if (!current().cols.length && dock.contains(under)) {
      return { where: "first", rect: dock.getBoundingClientRect() };
    }
    return null;
  }
  const r = box.getBoundingClientRect();
  const ci = Number(box.dataset.ci);
  const gi = Number(box.dataset.gi);
  const fx = (e.clientX - r.left) / r.width;
  const fy = (e.clientY - r.top) / r.height;
  const inHead = !!under.closest(".pg-head");
  const cols = current().cols.length;
  if (!inHead && fx < 0.22 && cols < MAX_COLS) return { where: "left", ci, gi, rect: { left: r.left, top: r.top, width: r.width * 0.3, height: r.height } };
  if (!inHead && fx > 0.78 && cols < MAX_COLS) return { where: "right", ci, gi, rect: { left: r.right - r.width * 0.3, top: r.top, width: r.width * 0.3, height: r.height } };
  if (!inHead && fy > 0.7) return { where: "below", ci, gi, rect: { left: r.left, top: r.bottom - r.height * 0.35, width: r.width, height: r.height * 0.35 } };
  return { where: "merge", ci, gi, rect: r };
}

// [UI-167]
function place(id, z) {
  const L = current();
  const token = "__drop__";
  const neo = { h: 1, panels: [token], active: token };
  if (z.where === "first") L.cols.push({ w: 1, groups: [neo] });
  else if (z.where === "merge") {
    const g = L.cols[z.ci].groups[z.gi];
    g.panels.push(token);
    g.active = token;
  } else if (z.where === "below") L.cols[z.ci].groups.splice(z.gi + 1, 0, neo);
  else {
    const w = L.cols[z.ci].w;
    L.cols[z.ci].w = w / 2;
    L.cols.splice(z.where === "left" ? z.ci : z.ci + 1, 0, { w: w / 2, groups: [neo] });
  }
  for (const c of L.cols)
    for (const g of c.groups) {
      g.panels = g.panels.filter((p) => p !== id).map((p) => (p === token ? id : p));
      if (g.active === token) g.active = id;
      else if (g.active === id) g.active = g.panels[0];
    }
  state.desks[state.desk] = normalize(L);
  render();
  save();
}

// [UI-168]
function hide(id) {
  const L = current();
  for (const c of L.cols) for (const g of c.groups) g.panels = g.panels.filter((p) => p !== id);
  state.desks[state.desk] = normalize(L);
}

function reveal(id) {
  const L = current();
  if (L.cols.length < MAX_COLS) L.cols.push({ w: 1, groups: [{ h: 1, panels: [id], active: id }] });
  else {
    const g = L.cols.at(-1).groups.at(-1);
    g.panels.push(id);
    g.active = id;
  }
  state.desks[state.desk] = normalize(L);
}

// [UI-169]
export function switchDesk(desk) {
  if (!DESKS.includes(desk) || desk === state.desk) return;
  state.desk = desk;
  render();
  save();
}

// [UI-170]
function openMenu(anchor) {
  const menu = $("#layout-menu");
  const placed = new Set(current().cols.flatMap((c) => c.groups.flatMap((g) => g.panels)));
  menu.innerHTML = "";
  const head = el("div", "lm-title");
  head.textContent = `Bureau ${state.desk} · ${DESK_NAMES[state.desk]}`;
  menu.append(head);
  for (const id of PANELS) {
    const row = el("label", "lm-row");
    const box = el("input");
    box.type = "checkbox";
    box.checked = placed.has(id);
    box.addEventListener("change", () => {
      if (box.checked) reveal(id);
      else hide(id);
      render();
      save();
    });
    row.append(box, document.createTextNode(` ${title(id)}`));
    menu.append(row);
  }
  const reset = el("button", "btn small ghost lm-reset");
  reset.type = "button";
  reset.textContent = `Réinitialiser le bureau ${state.desk}`;
  reset.addEventListener("click", () => {
    state.desks[state.desk] = normalize(clone(PRESETS[state.desk]));
    render();
    save();
    closeMenu();
  });
  const tip = el("p", "muted lm-tip");
  tip.textContent = "Glisse un onglet sur un autre panneau pour les regrouper, ou sur son bord pour l'afficher à part. Les séparateurs se tirent à la souris.";
  menu.append(reset, tip);
  const r = anchor.getBoundingClientRect();
  menu.style.top = `${r.bottom + 6}px`;
  menu.style.left = `${Math.max(8, r.left)}px`;
  menu.hidden = false;
}

function closeMenu() {
  $("#layout-menu").hidden = true;
}

// [UI-171]
export function apply(saved) {
  try {
    const parsed = typeof saved === "string" ? JSON.parse(saved) : null;
    if (parsed && typeof parsed === "object") {
      state.desk = DESKS.includes(parsed.desk) ? parsed.desk : "A";
      state.desks = {};
      for (const d of DESKS) if (parsed.desks?.[d]) state.desks[d] = normalize(parsed.desks[d]);
    }
  } catch {
    state = { desk: "A", desks: {} };
  }
  render();
}

export function init() {
  for (const id of PANELS) {
    const t = panelEl(id)?.querySelector(":scope > .ptools");
    if (t) tools.set(id, t);
  }
  document.addEventListener("pointermove", moveDrag);
  document.addEventListener("pointerup", endDrag);
  document.addEventListener("pointercancel", () => {
    drag = null;
    document.body.classList.remove("panel-dragging");
    $("#ghost").style.display = "none";
    $("#dock-hint").hidden = true;
  });
  $$("#desks [data-desk]").forEach((b) => b.addEventListener("click", () => switchDesk(b.dataset.desk)));
  $("#layout-btn").addEventListener("click", (e) => {
    e.stopPropagation();
    if ($("#layout-menu").hidden) openMenu(e.currentTarget);
    else closeMenu();
  });
  document.addEventListener("pointerdown", (e) => {
    if (!e.target.closest("#layout-menu, #layout-btn")) closeMenu();
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") closeMenu();
    if ((e.ctrlKey || e.metaKey) && !e.shiftKey && !e.altKey && ["1", "2", "3"].includes(e.key)) {
      e.preventDefault();
      switchDesk(DESKS[Number(e.key) - 1]);
    }
  });
  render();
}
