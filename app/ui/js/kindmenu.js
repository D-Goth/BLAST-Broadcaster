import { $, send } from "./core.js";

// [UI-231]
let target = null;

// [UI-232]
export function tagRow(row, path, kind) {
  if (!path || /[\\/]voix[\\/][^\\/]+$/i.test(path)) return;
  row.dataset.kindPath = path;
  row.dataset.kindNow = kind || "morceau";
}

// [UI-233]
function open(e, row) {
  target = row.dataset.kindPath;
  const now = row.dataset.kindNow;
  const m = $("#kind-menu");
  m.querySelectorAll("[data-kind]").forEach((b) => {
    const on = b.dataset.kind === now;
    b.classList.toggle("on", on);
    b.setAttribute("aria-pressed", on ? "true" : "false");
  });
  m.classList.remove("hidden");
  const w = m.offsetWidth;
  const h = m.offsetHeight;
  m.style.left = `${Math.max(8, Math.min(window.innerWidth - w - 8, e.clientX))}px`;
  m.style.top = `${Math.max(8, Math.min(window.innerHeight - h - 8, e.clientY))}px`;
}

function close() {
  $("#kind-menu").classList.add("hidden");
  target = null;
}

export function init() {
  document.addEventListener("contextmenu", (e) => {
    const row = e.target.closest("[data-kind-path]");
    if (!row) return;
    e.preventDefault();
    e.stopPropagation();
    open(e, row);
  });
  document.addEventListener("pointerdown", (e) => {
    if (target !== null && !e.target.closest("#kind-menu")) close();
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && target !== null) close();
  });
  $("#kind-menu").addEventListener("click", (e) => {
    const b = e.target.closest("[data-kind]");
    if (!b || target === null) return;
    send({ type: "set_kind", path: target, kind: b.dataset.kind === "auto" ? null : b.dataset.kind });
    close();
  });
}
