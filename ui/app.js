const TEXT = {
  pt: {
    intro: "Cria uma cópia do teu save com os atributos dos jogadores visíveis. O save original não é alterado.",
    savesTitle: "Os teus saves",
    empty: "Não encontrámos saves do FM27. Usa “Escolher outro ficheiro” para indicar onde está o teu save.",
    loading: "A procurar saves…",
    pick: "Escolher outro ficheiro",
    create: "Mostrar atributos",
    creating: "A criar cópia…",
    created: (name) => `Save criado: ${name}`,
    reveal: "Mostrar na pasta",
    hidden: "Atributos escondidos",
    visible: "Atributos visíveis",
    unknown: "Não reconhecido",
    gameOpen: "O FM27 está aberto. Grava e fecha o jogo antes de continuar. A cópia só inclui o que estiver gravado.",
    untested: (version) => `Esta versão do jogo (${version}) ainda não foi testada. O original fica intacto, mas a cópia pode não funcionar.`,
    versionUnknown: "Não foi possível identificar a versão do jogo. O original fica intacto, mas a cópia pode não funcionar.",
    disclaimer: "Ferramenta não oficial, sem ligação à Sports Interactive ou à SEGA.",
    errors: {
      not_a_save: "Este ficheiro não é um save do Football Manager. Escolhe um ficheiro .fm.",
      unknown_format: "Este save tem um formato que a app ainda não conhece. Não foi criada nenhuma cópia.",
      corrupted: "Este save está incompleto ou danificado. Grava de novo no jogo e tenta outra vez.",
      already_visible: "Este save já tem os atributos visíveis.",
      source_changed: "O save mudou durante o processo. Fecha o FM27 e tenta outra vez.",
      verification_failed: "A verificação da cópia falhou, por isso não foi criada nenhuma cópia.",
      io: "Não foi possível ler ou gravar o ficheiro. Confirma se há espaço em disco e tenta outra vez.",
    },
  },
  en: {
    intro: "Create a copy of your save with player attributes visible. Your original save stays unchanged.",
    savesTitle: "Your saves",
    empty: "No FM27 saves found. Use “Choose another file” to point to your save.",
    loading: "Looking for saves…",
    pick: "Choose another file",
    create: "Show attributes",
    creating: "Creating copy…",
    created: (name) => `Save created: ${name}`,
    reveal: "Show in folder",
    hidden: "Attributes hidden",
    visible: "Attributes visible",
    unknown: "Not recognised",
    gameOpen: "FM27 is open. Save and close the game before continuing. The copy only includes what has been saved.",
    untested: (version) => `This game version (${version}) has not been tested yet. Your original stays intact, but the copy may not work.`,
    versionUnknown: "The game version could not be identified. Your original stays intact, but the copy may not work.",
    disclaimer: "Unofficial tool, not affiliated with Sports Interactive or SEGA.",
    errors: {
      not_a_save: "This file is not a Football Manager save. Choose a .fm file.",
      unknown_format: "This save uses a format the app does not know yet. No copy was created.",
      corrupted: "This save is incomplete or damaged. Save again in the game and retry.",
      already_visible: "This save already has attributes visible.",
      source_changed: "The save changed during the process. Close FM27 and try again.",
      verification_failed: "The copy failed verification, so no copy was created.",
      io: "The file could not be read or written. Check your disk space and try again.",
    },
  },
};

const GAME_CHECK_MS = 5000;
const lang = navigator.language.toLowerCase().startsWith("pt") ? "pt" : "en";
const text = TEXT[lang];
const { invoke } = window.__TAURI__.core;
const el = (id) => document.getElementById(id);
const dateFormat = new Intl.DateTimeFormat(navigator.language, { dateStyle: "medium", timeStyle: "short" });

let saves = [];
let selected = null;
let busy = false;

function errorMessage(error) {
  return text.errors[error?.code] ?? text.errors.io;
}

function showResult(message, failed, path) {
  el("result").hidden = false;
  el("result").classList.toggle("failed", failed);
  el("result-text").textContent = message;
  el("reveal").hidden = !path;
  el("reveal").dataset.path = path ?? "";
}

function clearResult() {
  el("result").hidden = true;
}

function selectable(save) {
  return save.state === "hidden";
}

function updateControls() {
  const save = saves.find((item) => item.path === selected);
  el("create").disabled = busy || !save;
  el("pick").disabled = busy;
  el("create").textContent = busy ? text.creating : text.create;

  const warning = el("version-warning");
  warning.hidden = !save || save.versionTested;
  if (save && !save.versionTested) {
    warning.textContent = save.gameVersion ? text.untested(save.gameVersion) : text.versionUnknown;
  }
}

function saveRow(save) {
  const row = document.createElement("label");
  row.className = selectable(save) ? "save" : "save locked";

  const radio = document.createElement("input");
  radio.type = "radio";
  radio.name = "save";
  radio.disabled = !selectable(save);
  radio.checked = save.path === selected;
  radio.addEventListener("change", () => {
    selected = save.path;
    clearResult();
    updateControls();
  });

  const name = document.createElement("span");
  name.className = "save-name";
  name.textContent = save.name;
  name.title = save.path;

  const date = document.createElement("span");
  date.className = "save-date";
  date.textContent = dateFormat.format(new Date(save.modifiedMs));

  const state = document.createElement("span");
  state.className = `save-state state-${save.state}`;
  state.append(document.createElement("i"), text[save.state]);

  row.append(radio, name, date, state);
  return row;
}

function render() {
  el("saves").replaceChildren(...saves.map(saveRow));
  el("empty").textContent = text.empty;
  el("empty").hidden = saves.length > 0;
  updateControls();
}

function chooseDefault() {
  const current = saves.find((save) => save.path === selected && selectable(save));
  selected = current ? current.path : saves.find(selectable)?.path ?? null;
}

async function loadSaves() {
  el("empty").textContent = text.loading;
  el("empty").hidden = false;
  saves = await invoke("list_saves");
  chooseDefault();
  render();
}

function addSave(save) {
  saves = [save, ...saves.filter((item) => item.path !== save.path)];
  if (selectable(save)) selected = save.path;
  render();
}

async function pickSave() {
  clearResult();
  const save = await invoke("pick_save");
  if (!save) return;
  addSave(save);
  if (save.error) showResult(errorMessage({ code: save.error }), true);
  else if (save.state === "visible") showResult(text.errors.already_visible, false);
}

async function createCopy() {
  busy = true;
  clearResult();
  updateControls();
  try {
    const created = await invoke("create_visible", { path: selected, lang });
    addSave(created);
    chooseDefault();
    showResult(text.created(created.name), false, created.path);
  } catch (error) {
    showResult(errorMessage(error), true);
  } finally {
    busy = false;
    render();
  }
}

async function checkGame() {
  const running = await invoke("game_running").catch(() => false);
  el("game-warning").hidden = !running;
}

function start() {
  document.documentElement.lang = lang;
  el("intro").textContent = text.intro;
  el("saves-title").textContent = text.savesTitle;
  el("pick").textContent = text.pick;
  el("reveal").textContent = text.reveal;
  el("disclaimer").textContent = text.disclaimer;
  el("game-warning").textContent = text.gameOpen;
  updateControls();

  el("pick").addEventListener("click", () => pickSave().catch((error) => showResult(errorMessage(error), true)));
  el("create").addEventListener("click", createCopy);
  el("reveal").addEventListener("click", () =>
    invoke("show_in_folder", { path: el("reveal").dataset.path }).catch((error) => showResult(errorMessage(error), true))
  );

  loadSaves().catch((error) => showResult(errorMessage(error), true));
  checkGame();
  setInterval(checkGame, GAME_CHECK_MS);
}

start();
