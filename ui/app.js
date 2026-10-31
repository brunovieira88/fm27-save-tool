const TEXT = {
  pt: {
    search: "Pesquisar jogadores",
    change: "Trocar save",
    choose: "Escolher save",
    create: "Mostrar atributos",
    creating: "A criar cópia…",
    loading: "A ler jogadores…",
    noSave: "Escolhe um save do FM27.",
    noPlayers: "Nenhum jogador encontrado.",
    gameOpen: "Grava e fecha o FM27 primeiro.",
    untested: "Versão do jogo não testada.",
    current: "atual",
    potential: "potencial",
    groups: { technical: "Técnicos", goalkeeping: "Guarda-redes", mental: "Mentais", physical: "Físicos", hidden: "Ocultos (estimado)", personality: "Personalidade (estimado)", feet: "Pés" },
    positions: ["GR", "L", "D (E)", "D (C)", "D (D)", "MDC", "M (E)", "M (C)", "M (D)", "MO (E)", "MO (C)", "MO (D)", "PL", "DA (E)", "DA (D)"],
    attributes: { 0: "Cruzamentos", 1: "Finta", 2: "Finalização", 3: "Cabeceamento", 4: "Remates de Longe", 5: "Marcação", 6: "Sem Bola", 7: "Passe", 8: "Penáltis", 9: "Desarme", 10: "Visão de Jogo", 11: "Jogo de Mãos", 12: "Alcance Aéreo", 13: "Comando de Área", 14: "Comunicação", 15: "Pontapé", 16: "Lançamentos", 17: "Antecipação", 18: "Decisões", 19: "Um Para Um", 20: "Posicionamento", 21: "Reflexos", 22: "Primeiro Toque", 23: "Técnica", 24: "Esquerdo", 25: "Direito", 26: "Imprevisibilidade", 27: "Cantos", 28: "Trabalho de Equipa", 29: "Índice de Trabalho", 30: "Lançamentos Longos", 31: "Excentricidade", 32: "Saídas (estimado)", 33: "Socar (estimado)", 34: "Aceleração", 35: "Livres", 36: "Força", 37: "Resistência", 38: "Velocidade", 39: "Impulsão", 40: "Liderança", 41: "Jogo Sujo", 42: "Equilíbrio", 43: "Bravura", 44: "Consistência", 45: "Agressividade", 46: "Agilidade", 47: "Jogos Importantes", 48: "Propensão a Lesões", 49: "Versatilidade", 50: "Aptidão Física", 51: "Determinação", 52: "Compostura", 53: "Concentração" },
    personality: ["Adaptabilidade", "Ambição", "Lealdade", "Pressão", "Profissionalismo", "Desportivismo", "Temperamento", "Controvérsia"],
    errors: {
      not_a_save: "Este ficheiro não é um save do FM27.",
      unknown_format: "Formato de save desconhecido.",
      corrupted: "Save danificado. Grava de novo no jogo.",
      source_changed: "O save mudou. Fecha o FM27 e tenta outra vez.",
      verification_failed: "A verificação falhou. Nada foi criado.",
      io: "Não foi possível ler ou gravar o ficheiro.",
    },
  },
  en: {
    search: "Search players",
    change: "Change save",
    choose: "Choose save",
    create: "Show attributes",
    creating: "Creating copy…",
    loading: "Reading players…",
    noSave: "Choose an FM27 save.",
    noPlayers: "No players found.",
    gameOpen: "Save and close FM27 first.",
    untested: "Untested game version.",
    current: "current",
    potential: "potential",
    groups: { technical: "Technical", goalkeeping: "Goalkeeping", mental: "Mental", physical: "Physical", hidden: "Hidden (estimated)", personality: "Personality (estimated)", feet: "Feet" },
    positions: ["GK", "SW", "D (L)", "D (C)", "D (R)", "DM", "M (L)", "M (C)", "M (R)", "AM (L)", "AM (C)", "AM (R)", "ST", "WB (L)", "WB (R)"],
    attributes: { 0: "Crossing", 1: "Dribbling", 2: "Finishing", 3: "Heading", 4: "Long Shots", 5: "Marking", 6: "Off the Ball", 7: "Passing", 8: "Penalties", 9: "Tackling", 10: "Vision", 11: "Handling", 12: "Aerial Reach", 13: "Command of Area", 14: "Communication", 15: "Kicking", 16: "Throwing", 17: "Anticipation", 18: "Decisions", 19: "One on Ones", 20: "Positioning", 21: "Reflexes", 22: "First Touch", 23: "Technique", 24: "Left", 25: "Right", 26: "Flair", 27: "Corners", 28: "Teamwork", 29: "Work Rate", 30: "Long Throws", 31: "Eccentricity", 32: "Rushing Out (estimated)", 33: "Punching (estimated)", 34: "Acceleration", 35: "Free Kicks", 36: "Strength", 37: "Stamina", 38: "Pace", 39: "Jumping Reach", 40: "Leadership", 41: "Dirtiness", 42: "Balance", 43: "Bravery", 44: "Consistency", 45: "Aggression", 46: "Agility", 47: "Important Matches", 48: "Injury Proneness", 49: "Versatility", 50: "Natural Fitness", 51: "Determination", 52: "Composure", 53: "Concentration" },
    personality: ["Adaptability", "Ambition", "Loyalty", "Pressure", "Professionalism", "Sportsmanship", "Temperament", "Controversy"],
    errors: {
      not_a_save: "This file is not an FM27 save.",
      unknown_format: "Unknown save format.",
      corrupted: "Damaged save. Save again in the game.",
      source_changed: "The save changed. Close FM27 and try again.",
      verification_failed: "Verification failed. Nothing was created.",
      io: "The file could not be read or written.",
    },
  },
};

const NATURAL_POSITION = 15;
const HIGH_VALUE = 15;
const MAX_VALUE = 20;
const ATTRIBUTE_SCALE = 5;
const GROUPS = {
  technical: [0, 1, 2, 3, 4, 5, 7, 8, 9, 22, 23, 27, 30, 35],
  goalkeeping: [7, 8, 11, 12, 13, 14, 15, 16, 19, 21, 22, 23, 31, 32, 33, 35],
  mental: [6, 10, 17, 18, 20, 26, 28, 29, 40, 43, 45, 51, 52, 53],
  physical: [34, 36, 37, 38, 39, 42, 46, 50],
  hidden: [41, 44, 47, 48, 49],
  feet: [24, 25],
};

const lang = navigator.language.toLowerCase().startsWith("pt") ? "pt" : "en";
const text = TEXT[lang];
const { invoke } = window.__TAURI__.core;
const el = (id) => document.getElementById(id);

let save = null;
let searchFrame = 0;
let searchTurn = 0;

function make(tag, content, className) {
  const node = document.createElement(tag);
  if (content !== undefined) node.textContent = content;
  if (className) node.className = className;
  return node;
}

function errorMessage(error) {
  return text.errors[error?.code] ?? text.errors.io;
}

function stat(label, value) {
  const row = make("div", undefined, "stat");
  const known = value >= 1 && value <= MAX_VALUE;
  row.append(make("span", label), make("b", known ? value : "–", known && value >= HIGH_VALUE ? "high" : undefined));
  return row;
}

function group(title, stats) {
  const section = make("section");
  const sorted = [...stats].sort((a, b) => a[0].localeCompare(b[0], lang));
  section.append(make("h2", title), ...sorted.map(([label, value]) => stat(label, value)));
  return section;
}

function attributes(player, key) {
  const stats = GROUPS[key].map((i) => [text.attributes[i], Math.round(player.attributes[i] / ATTRIBUTE_SCALE)]);
  return group(text.groups[key], stats);
}

function showPlayer(player) {
  const isGoalkeeper = player.positions[0] >= NATURAL_POSITION;
  const positions = text.positions.filter((_, i) => player.positions[i] >= NATURAL_POSITION).join(", ");
  const groups = make("div", undefined, "groups");
  groups.append(
    attributes(player, isGoalkeeper ? "goalkeeping" : "technical"),
    attributes(player, "mental"),
    attributes(player, "physical"),
    attributes(player, "hidden"),
    group(text.groups.personality, player.personality.map((value, i) => [text.personality[i], value])),
    attributes(player, "feet")
  );
  el("detail").replaceChildren(
    make("h1", player.name),
    make("p", `${player.birthYear}, ${positions}`, "meta"),
    make("p", `${player.currentAbility} ${text.current}, ${player.potentialAbility} ${text.potential}`, "meta abilities"),
    groups
  );
}

function selectRow(row, player) {
  document.querySelector(".row[aria-current]")?.removeAttribute("aria-current");
  row.setAttribute("aria-current", "true");
  showPlayer(player);
}

function playerRow(player) {
  const row = make("button", undefined, "row");
  row.type = "button";
  row.append(make("span", player.name), make("span", player.currentAbility));
  row.addEventListener("click", () => selectRow(row, player));
  return row;
}

async function search() {
  const turn = ++searchTurn;
  const players = await invoke("search_players", { query: el("search").value });
  if (turn !== searchTurn) return;
  const rows = players.map(playerRow);
  el("results").replaceChildren(...rows);
  el("results").scrollTop = 0;
  if (rows.length) selectRow(rows[0], players[0]);
  else el("detail").replaceChildren(make("p", text.noPlayers, "meta"));
}

function notify(message) {
  el("status").textContent = message ?? "";
  el("status").hidden = !message;
}

function showSave() {
  invoke("show_save_name", { name: save.name }).catch(() => {});
  notify(save.state === "hidden" && !save.versionTested ? text.untested : null);
  el("change").textContent = text.change;
  el("create").hidden = save.state !== "hidden";
  el("create").textContent = text.create;
}

async function openSave(next) {
  save = next;
  showSave();
  el("detail").replaceChildren(make("p", text.loading, "meta"));
  await invoke("load_players", { path: save.path });
  await search();
}

function fail(error) {
  notify(errorMessage(error));
}

async function changeSave() {
  const next = await invoke("pick_save");
  if (!next) return;
  if (next.error) fail({ code: next.error });
  else await openSave(next);
}

async function createCopy() {
  if (await invoke("game_running")) {
    notify(text.gameOpen);
    return;
  }
  el("create").disabled = true;
  el("create").textContent = text.creating;
  try {
    await openSave(await invoke("create_visible", { path: save.path, lang }));
  } catch (error) {
    el("create").textContent = text.create;
    fail(error);
  }
  el("create").disabled = false;
}

async function start() {
  document.documentElement.lang = lang;
  el("search").placeholder = text.search;
  el("search").setAttribute("aria-label", text.search);
  el("change").textContent = text.choose;
  notify(text.noSave);

  el("change").addEventListener("click", () => changeSave().catch(fail));
  el("create").addEventListener("click", createCopy);
  el("search").addEventListener("input", () => {
    cancelAnimationFrame(searchFrame);
    searchFrame = requestAnimationFrame(() => search().catch(fail));
  });
  el("search").focus();

  const saves = await invoke("list_saves");
  const latest = saves.find((item) => item.state !== "unknown");
  if (latest) await openSave(latest);
}

start().catch(fail);
