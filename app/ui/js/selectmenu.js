// [UI-190]
let menu = null;
let owner = null;
let active = -1;
let hint = null;

// [UI-191]
function items() {
  return menu ? [...menu.querySelectorAll(".select-item:not(.disabled)")] : [];
}

function highlight(i) {
  const list = items();
  if (!list.length) return;
  active = (i + list.length) % list.length;
  list.forEach((el, k) => el.classList.toggle("active", k === active));
  list[active].scrollIntoView({ block: "nearest" });
}

// [UI-192]
function close(refocus = true) {
  if (!menu) return;
  menu.remove();
  menu = null;
  if (refocus && owner) owner.focus({ preventScroll: true });
  owner?.classList.remove("open");
  if (hint) hint.el.title = hint.text;
  hint = null;
  owner = null;
  active = -1;
}

// [UI-193]
function choose(value) {
  const sel = owner;
  close();
  if (!sel || sel.value === value) return;
  sel.value = value;
  sel.dispatchEvent(new Event("input", { bubbles: true }));
  sel.dispatchEvent(new Event("change", { bubbles: true }));
}

// [UI-194]
function addOption(parent, opt) {
  const b = document.createElement("div");
  b.className = "select-item";
  b.setAttribute("role", "option");
  b.textContent = opt.textContent;
  b.dataset.value = opt.value;
  if (opt.disabled) b.classList.add("disabled");
  if (opt.selected) {
    b.classList.add("selected");
    b.setAttribute("aria-selected", "true");
  }
  parent.append(b);
}

// [UI-195]
function open(sel) {
  close(false);
  owner = sel;
  sel.classList.add("open");
  const titled = sel.closest("[title]");
  if (titled) {
    hint = { el: titled, text: titled.title };
    titled.removeAttribute("title");
  }
  menu = document.createElement("div");
  menu.className = "select-menu";
  menu.setAttribute("role", "listbox");
  menu.tabIndex = -1;
  for (const child of sel.children) {
    if (child.tagName === "OPTGROUP") {
      const h = document.createElement("div");
      h.className = "select-group";
      h.textContent = child.label;
      menu.append(h);
      for (const o of child.children) addOption(menu, o);
    } else if (child.tagName === "OPTION" && !child.hidden) {
      addOption(menu, child);
    }
  }
  document.body.append(menu);
  const r = sel.getBoundingClientRect();
  menu.style.minWidth = `${r.width}px`;
  const below = window.innerHeight - r.bottom - 8;
  const above = r.top - 8;
  const h = menu.scrollHeight;
  const up = h > below && above > below;
  menu.style.maxHeight = `${Math.max(120, Math.min(360, up ? above : below))}px`;
  const w = menu.offsetWidth;
  menu.style.left = `${Math.max(4, Math.min(r.left, window.innerWidth - w - 4))}px`;
  if (up) menu.style.bottom = `${window.innerHeight - r.top + 2}px`;
  else menu.style.top = `${r.bottom + 2}px`;
  const list = items();
  highlight(Math.max(0, list.findIndex((el) => el.classList.contains("selected"))));
  menu.addEventListener("pointerdown", (e) => e.preventDefault());
  menu.addEventListener("click", (e) => {
    const it = e.target.closest(".select-item");
    if (it && !it.classList.contains("disabled")) choose(it.dataset.value);
  });
  menu.addEventListener("pointermove", (e) => {
    const it = e.target.closest(".select-item");
    const i = items().indexOf(it);
    if (i >= 0 && i !== active) highlight(i);
  });
  menu.focus({ preventScroll: true });
}

// [UI-196]
function usable(sel) {
  return sel instanceof HTMLSelectElement && !sel.multiple && !sel.disabled && sel.size <= 1;
}

// [UI-197]
export function init() {
  document.addEventListener("mousedown", (e) => {
    if (menu && !menu.contains(e.target)) {
      const same = e.target === owner;
      close(false);
      if (same) {
        e.preventDefault();
        return;
      }
    }
    if (e.button === 0 && usable(e.target)) {
      e.preventDefault();
      e.target.focus({ preventScroll: true });
      open(e.target);
    }
  }, true);
  document.addEventListener("keydown", (e) => {
    if (menu) {
      if (e.key === "ArrowDown") highlight(active + 1);
      else if (e.key === "ArrowUp") highlight(active - 1);
      else if (e.key === "Home") highlight(0);
      else if (e.key === "End") highlight(items().length - 1);
      else if (e.key === "Enter" || e.key === " ") {
        const it = items()[active];
        if (it) choose(it.dataset.value);
      } else if (e.key === "Escape" || e.key === "Tab") close(e.key === "Escape");
      else return;
      e.preventDefault();
      e.stopPropagation();
      return;
    }
    const sel = e.target;
    if (!usable(sel)) return;
    if (e.key === " " || e.key === "Enter" || e.key === "F4" || (e.altKey && (e.key === "ArrowDown" || e.key === "ArrowUp"))) {
      e.preventDefault();
      e.stopPropagation();
      open(sel);
    }
  }, true);
  window.addEventListener("blur", () => close(false));
  window.addEventListener("resize", () => close(false));
  document.addEventListener("scroll", (e) => {
    if (menu && !menu.contains(e.target)) close(false);
  }, true);
}
