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
    tabSaves: "Saves",
    tabPlayers: "Jogadores",
    playersSource: (name) => `A consultar: ${name}. Mostra o que está gravado no save, sem o alterar.`,
    playersNoSave: "Escolhe primeiro um save reconhecido em Saves.",
    playersLoading: "A ler jogadores…",
    playersLoaded: (count) => `${count.toLocaleString("pt-PT")} jogadores. A mostrar os 100 melhores resultados.`,
    searchPlaceholder: "Pesquisar jogador",
    noPlayers: "Nenhum jogador com esse nome.",
    born: (year) => `Nascido em ${year}`,
    current: "Capacidade atual",
    potential: "Potencial",
    groups: { technical: "Técnicos", mental: "Mentais", physical: "Físicos", goalkeeping: "Guarda-redes", feet: "Pés", hidden: "Ocultos", personality: "Personalidade" },
    likelyNote: "Identificados por estatística, não confirmados no jogo.",
    unavailable: "sem dados",
    positions: ["GR", "L", "D (E)", "D (C)", "D (D)", "MDC", "M (E)", "M (C)", "M (D)", "MO (E)", "MO (C)", "MO (D)", "PL", "DA (E)", "DA (D)"],
    attributes: { 0: "Cruzamentos", 1: "Finta", 2: "Finalização", 3: "Cabeceamento", 4: "Remates de Longe", 5: "Marcação", 6: "Sem Bola", 7: "Passe", 8: "Marcação de Penáltis", 9: "Desarme", 10: "Visão de Jogo", 11: "Jogo de Mãos", 12: "Alcance Aéreo", 13: "Comando de Área", 14: "Comunicação", 15: "Pontapé", 16: "Lançamentos", 17: "Antecipação", 18: "Decisões", 19: "Um Para Um", 20: "Posicionamento", 21: "Reflexos", 22: "Primeiro Toque", 23: "Técnica", 24: "Pé Esquerdo", 25: "Pé Direito", 26: "Imprevisibilidade", 27: "Cantos", 28: "Trabalho de Equipa", 29: "Índice de Trabalho", 30: "Lançamentos Longos", 31: "Excentricidade", 32: "Tendência para Saídas*", 33: "Tendência para Socar*", 34: "Aceleração", 35: "Livres", 36: "Força", 37: "Resistência", 38: "Velocidade", 39: "Impulsão", 40: "Liderança", 41: "Jogo Sujo", 42: "Equilíbrio", 43: "Bravura", 44: "Consistência", 45: "Agressividade", 46: "Agilidade", 47: "Jogos Importantes", 48: "Propensão a Lesões", 49: "Versatilidade", 50: "Aptidão Física", 51: "Determinação", 52: "Compostura", 53: "Concentração" },
    personality: ["Adaptabilidade", "Ambição", "Lealdade", "Pressão", "Profissionalismo", "Desportivismo", "Temperamento", "Controvérsia"],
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
    tabSaves: "Saves",
    tabPlayers: "Players",
    playersSource: (name) => `Viewing: ${name}. Shows what is stored in the save, without changing it.`,
    playersNoSave: "First choose a recognised save under Saves.",
    playersLoading: "Reading players…",
    playersLoaded: (count) => `${count.toLocaleString("en-GB")} players. Showing the top 100 results.`,
    searchPlaceholder: "Search for a player",
    noPlayers: "No player with that name.",
    born: (year) => `Born in ${year}`,
    current: "Current ability",
    potential: "Potential",
    groups: { technical: "Technical", mental: "Mental", physical: "Physical", goalkeeping: "Goalkeeping", feet: "Feet", hidden: "Hidden", personality: "Personality" },
    likelyNote: "Identified statistically, not confirmed in the game.",
    unavailable: "no data",
    positions: ["GK", "SW", "D (L)", "D (C)", "D (R)", "DM", "M (L)", "M (C)", "M (R)", "AM (L)", "AM (C)", "AM (R)", "ST", "WB (L)", "WB (R)"],
    attributes: { 0: "Crossing", 1: "Dribbling", 2: "Finishing", 3: "Heading", 4: "Long Shots", 5: "Marking", 6: "Off the Ball", 7: "Passing", 8: "Penalty Taking", 9: "Tackling", 10: "Vision", 11: "Handling", 12: "Aerial Reach", 13: "Command of Area", 14: "Communication", 15: "Kicking", 16: "Throwing", 17: "Anticipation", 18: "Decisions", 19: "One on Ones", 20: "Positioning", 21: "Reflexes", 22: "First Touch", 23: "Technique", 24: "Left Foot", 25: "Right Foot", 26: "Flair", 27: "Corners", 28: "Teamwork", 29: "Work Rate", 30: "Long Throws", 31: "Eccentricity", 32: "Rushing Out*", 33: "Punching*", 34: "Acceleration", 35: "Free Kicks", 36: "Strength", 37: "Stamina", 38: "Pace", 39: "Jumping Reach", 40: "Leadership", 41: "Dirtiness", 42: "Balance", 43: "Bravery", 44: "Consistency", 45: "Aggression", 46: "Agility", 47: "Important Matches", 48: "Injury Proneness", 49: "Versatility", 50: "Natural Fitness", 51: "Determination", 52: "Composure", 53: "Concentration" },
    personality: ["Adaptability", "Ambition", "Loyalty", "Pressure", "Professionalism", "Sportsmanship", "Temperament", "Controversy"],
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
const SEARCH_DELAY_MS = 150;
const NATURAL_POSITION = 15;
const HIGH_VALUE = 15;
const MAX_VALUE = 20;
const ATTRIBUTE_SCALE = 5;
const ATTRIBUTE_GROUPS = {
  technical: [0, 1, 2, 3, 4, 5, 7, 8, 9, 22, 23, 27, 30, 35],
  mental: [6, 10, 17, 18, 20, 26, 28, 29, 40, 43, 45, 51, 52, 53],
  physical: [34, 36, 37, 38, 39, 42, 46, 50],
  goalkeeping: [11, 12, 13, 14, 15, 16, 19, 21, 31, 32, 33],
  feet: [24, 25],
  hidden: [41, 44, 47, 48, 49],
};
const lang = navigator.language.toLowerCase().startsWith("pt") ? "pt" : "en";
const text = TEXT[lang];
const { invoke } = window.__TAURI__.core;
const el = (id) => document.getElementById(id);
const dateFormat = new Intl.DateTimeFormat(navigator.language, { dateStyle: "medium", timeStyle: "short" });

let saves = [];
let selected = null;
let busy = false;
let playersPath = null;
let playersCount = 0;
let searchTimer = null;
let openPlayer = null;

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
  return save.state !== "unknown";
}

function canCreate(save) {
  return save?.state === "hidden";
}

function updateControls() {
  const save = saves.find((item) => item.path === selected);
  el("create").disabled = busy || !canCreate(save);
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

function showView(players) {
  el("view-saves").hidden = players;
  el("view-players").hidden = !players;
  el("tab-saves").setAttribute("aria-pressed", String(!players));
  el("tab-players").setAttribute("aria-pressed", String(players));
  if (players) openPlayers().catch((error) => playersMessage(errorMessage(error)));
}

function playersMessage(message) {
  el("players-status").hidden = !message;
  el("players-status").textContent = message ?? "";
}

function shownValue(attribute) {
  return Math.round(attribute / ATTRIBUTE_SCALE);
}

function positionsText(player) {
  return text.positions.filter((_, i) => player.positions[i] >= NATURAL_POSITION).join(", ");
}

function statRow(label, value) {
  const row = document.createElement("div");
  row.className = "stat";
  const name = document.createElement("span");
  name.textContent = label;
  const number = document.createElement("b");
  const known = value >= 1 && value <= MAX_VALUE;
  number.textContent = known ? value : text.unavailable;
  if (known && value >= HIGH_VALUE) number.className = "high";
  row.append(name, number);
  return row;
}

function statGroup(title, stats, note) {
  const group = document.createElement("section");
  group.className = "group";
  const heading = document.createElement("h3");
  heading.textContent = title;
  group.append(heading);
  if (note) {
    const small = document.createElement("p");
    small.textContent = note;
    group.append(small);
  }
  const sorted = [...stats].sort((a, b) => a[0].localeCompare(b[0], lang));
  group.append(...sorted.map(([label, value]) => statRow(label, value)));
  return group;
}

function ability(label, value) {
  const box = document.createElement("div");
  const number = document.createElement("strong");
  number.textContent = value;
  const name = document.createElement("span");
  name.textContent = label;
  box.append(number, name);
  return box;
}

function attributeStats(player, indexes) {
  return indexes.map((i) => [text.attributes[i], shownValue(player.attributes[i])]);
}

function renderPlayer(player) {
  const detail = el("player-detail");
  const title = document.createElement("h2");
  title.textContent = player.name;
  const meta = document.createElement("p");
  meta.className = "player-meta";
  meta.textContent = `${text.born(player.birthYear)}, ${positionsText(player)}`;
  const abilities = document.createElement("div");
  abilities.className = "abilities";
  abilities.append(ability(text.current, player.currentAbility), ability(text.potential, player.potentialAbility));

  const groups = document.createElement("div");
  groups.className = "groups";
  const hasGoalkeeping = player.positions[0] >= NATURAL_POSITION;
  const order = hasGoalkeeping
    ? ["goalkeeping", "mental", "physical", "technical", "feet"]
    : ["technical", "mental", "physical", "feet", "goalkeeping"];
  groups.append(...order.map((key) => statGroup(text.groups[key], attributeStats(player, ATTRIBUTE_GROUPS[key]))));
  groups.append(statGroup(text.groups.hidden, attributeStats(player, ATTRIBUTE_GROUPS.hidden), text.likelyNote));
  groups.append(statGroup(text.groups.personality, player.personality.map((value, i) => [text.personality[i], value]), text.likelyNote));

  detail.replaceChildren(title, meta, abilities, groups);
  detail.hidden = false;
}

function playerRow(player) {
  const row = document.createElement("button");
  row.type = "button";
  row.className = "player-row";
  const name = document.createElement("b");
  name.textContent = player.name;
  const scores = document.createElement("span");
  scores.textContent = `${player.currentAbility} / ${player.potentialAbility}`;
  const details = document.createElement("small");
  details.textContent = `${player.birthYear}, ${positionsText(player)}`;
  row.append(name, scores, details);
  row.addEventListener("click", () => {
    openPlayer = player;
    document.querySelectorAll(".player-row").forEach((item) => item.removeAttribute("aria-current"));
    row.setAttribute("aria-current", "true");
    renderPlayer(player);
  });
  return row;
}

async function runSearch() {
  const players = await invoke("search_players", { query: el("player-search").value });
  el("player-results").replaceChildren(...players.map(playerRow));
  playersMessage(players.length ? text.playersLoaded(playersCount) : text.noPlayers);
  if (!openPlayer && players.length) renderPlayer(players[0]);
}

async function openPlayers() {
  const save = saves.find((item) => item.path === selected) ?? saves.find(selectable);
  el("players-source").textContent = save ? text.playersSource(save.name) : text.playersNoSave;
  el("player-search").disabled = !save;
  if (!save || save.path === playersPath) return;
  playersMessage(text.playersLoading);
  el("player-results").replaceChildren();
  el("player-detail").hidden = true;
  openPlayer = null;
  playersCount = await invoke("load_players", { path: save.path });
  playersPath = save.path;
  await runSearch();
}

function start() {
  document.documentElement.lang = lang;
  el("intro").textContent = text.intro;
  el("saves-title").textContent = text.savesTitle;
  el("pick").textContent = text.pick;
  el("reveal").textContent = text.reveal;
  el("disclaimer").textContent = text.disclaimer;
  el("game-warning").textContent = text.gameOpen;
  el("tab-saves").textContent = text.tabSaves;
  el("tab-players").textContent = text.tabPlayers;
  el("player-search").placeholder = text.searchPlaceholder;
  el("player-search").setAttribute("aria-label", text.searchPlaceholder);
  updateControls();

  el("tab-saves").addEventListener("click", () => showView(false));
  el("tab-players").addEventListener("click", () => showView(true));
  el("player-search").addEventListener("input", () => {
    clearTimeout(searchTimer);
    searchTimer = setTimeout(() => runSearch().catch((error) => playersMessage(errorMessage(error))), SEARCH_DELAY_MS);
  });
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
