import { $, $$, T, invoke, formValues, fillForm, AUDIO_EXT } from "./core.js";
import { saveForm, testForm, openSettings, fillDevices } from "./settings.js";

let lastView = null;

// [UI-199]
export function fillAntenna(view) {
  const f = $("#antenna-form");
  const { transmitter_device, ...rest } = view.antenna;
  fillForm(f, { ...rest, silence_file: view.antenna.silence_file || "", rds_baud: String(view.antenna.rds_baud) });
  const others = view.devices.filter((d) => d !== view.audio.device && d !== view.audio.cue_device);
  if (transmitter_device && !others.includes(transmitter_device)) others.unshift(transmitter_device);
  fillDevices(f.elements.transmitter_device, others, null, "Aucune (pas de sortie émetteur)", transmitter_device);
  toggleFields();
  showTransmitter();
}

// [UI-200]
function antennaValues() {
  const v = formValues($("#antenna-form"));
  return {
    antenna: {
      ...v,
      silence_file: v.silence_file.trim() || null,
      transmitter_device: v.transmitter_device || null,
      rds_baud: Number(v.rds_baud),
      rds_port: v.rds_port | 0,
      silence_secs: v.silence_secs | 0,
    },
  };
}

// [UI-201]
function toggleFields() {
  const f = $("#antenna-form").elements;
  $$("#antenna-form [data-rds]").forEach((el) => el.classList.toggle("hidden", el.dataset.rds !== f.rds_link.value));
  $$("#antenna-form [data-silence]").forEach((el) => el.classList.toggle("hidden", el.dataset.silence !== f.silence_action.value));
}

// [UI-202]
const SILENCE = { watching: ["Silence : surveillé", ""], silent: ["Silence", "warn"], alarm: ["SILENCE", "bad"] };
const RDS = { connecting: ["RDS…", "warn"], connected: ["RDS", "ok"], error: ["RDS : erreur", "bad"] };

// [UI-216]
function showTransmitter() {
  const el = $("#transmitter-status");
  if (!el || !lastView) return;
  el.textContent = lastView.transmitter_error
    ? `Erreur : ${lastView.transmitter_error}`
    : lastView.transmitter
      ? `En service : ${lastView.transmitter}.`
      : "";
  el.className = lastView.transmitter_error ? "bad" : "";
}

export function setAntenna(v) {
  lastView = v;
  showTransmitter();
  const sil = $("#antenna-silence");
  const s = SILENCE[v.silence];
  sil.classList.toggle("hidden", !s);
  if (s) {
    sil.className = `antenna-pill ${s[1]}`;
    sil.textContent = v.silent_secs > 0 && v.silence !== "watching" ? `${s[0]} ${v.silent_secs} s` : s[0];
    sil.title = "Alarme de silence (Réglages → Antenne FM)";
  }
  const rds = $("#antenna-rds");
  const r = RDS[v.rds];
  rds.classList.toggle("hidden", !r);
  if (r) {
    rds.className = `antenna-pill ${r[1]}`;
    rds.textContent = r[0];
    rds.title = v.rds === "error" ? v.rds_detail : v.rds_text ? `RadioText : ${v.rds_text}` : "Codeur RDS";
  }
}

// [UI-203]
export function init() {
  const form = $("#antenna-form");
  form.addEventListener("change", toggleFields);
  form.addEventListener("submit", (e) => {
    e.preventDefault();
    saveForm("#antenna-result", () => invoke("save_antenna", antennaValues()));
  });
  $("#antenna-test").addEventListener("click", () =>
    testForm("#antenna-result", "Envoi au codeur…", () => invoke("test_rds", antennaValues())));
  $("#antenna-pick").addEventListener("click", async () => {
    const file = await T.dialog.open({
      multiple: false,
      directory: false,
      title: "Secours en cas de silence",
      filters: [{ name: "Audio ou playlist", extensions: [...AUDIO_EXT, "m3u", "m3u8"] }],
    });
    if (file) form.elements.silence_file.value = file;
  });
  $("#antenna-silence").addEventListener("click", () => openSettings("antenna"));
  $("#antenna-rds").addEventListener("click", () => openSettings("antenna"));
}
