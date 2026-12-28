// The form for clubs, national teams and competitions, with their records.
const CLUB_TEXT = {
  pt: {
    open: "Clubes e competições",
    subjects: { club: "Clube", nation: "Seleção", competition: "Competição" },
    wanted: { club: "Escreve o nome do clube", nation: "Escreve o nome do país", competition: "Escreve o nome da competição" },
    hints: {
      club: "Escolhe um clube para veres e mudares os valores dele.",
      nation: "Escolhe um país para veres e mudares a seleção dele.",
      competition: "Escolhe uma competição. As que não estão a ser jogadas na tua carreira não têm recordes.",
    },
    listing: "A procurar no jogo…",
    recordsNote: "Muda o valor do recorde. Quem o tem e a data ficam iguais, e o jogo volta a mudá-lo quando alguém o bater.",
    nationNote: "Os valores do país (economia, desenvolvimento e nacionalidade) estão na seleção masculina.",
    noCaptain: "Nenhum",
    outsideSquad: "Fora do plantel principal",
    order: "Os valores não batem certo: a assistência mínima não pode passar a média, nem a média a máxima. Os lugares não podem passar a lotação, nem a lotação a expansão máxima. O relvado tem de caber no estádio. Nada foi alterado.",
    sharedStadium: (names) => `Também jogam aqui: ${names}. O que mudares no estádio muda para todos.`,
    more: (count) => `mais ${count}`,
    yes: "Sim",
    no: "Não",
    groups: { general: "Geral", money: "Finanças", crowd: "Assistência em casa", facilities: "Instalações (1–20)", captains: "Capitães", stadium: "Estádio", pitch: "Relvado",
      country: "País", federation: "Federação", style: "Estilo de jogo (0–20)", rules: "Regras",
      seasons: "Recordes por época", crowds: "Recordes de assistência", results: "Recordes de resultados", runs: "Recordes de sequências", players: "Recordes de jogadores", transfers: "Recordes de transferências" },
    fields: {
      reputation: "Reputação", clubMorale: "Moral (0–20)", background: "Cor de fundo", foreground: "Cor do texto",
      balance: "Saldo", transferBudget: "Orçamento para transferências", wageBudget: "Orçamento salarial por semana", benefactor: "Benfeitor rico",
      crowdMin: "Mínima", crowdAverage: "Média", crowdMax: "Máxima",
      training: "Treino", youthFacilities: "Formação", youthCoaching: "Treino de jovens", youthRecruitment: "Recrutamento jovem", corporate: "Empresariais",
      capacity: "Lotação", seated: "Lugares sentados", usedCapacity: "Lotação usada (0 = toda)", allSeater: "Lotação só com lugares sentados", expansion: "Expansão máxima", seatColour: "Cor das cadeiras",
      stadiumState: "Estado", decay: "Degradação (0–20)", environment: "Ambiente", covered: "Coberto", retractableRoof: "Teto retrátil",
      pitchLength: "Comprimento (m)", pitchWidth: "Largura (m)", pitchCondition: "Condição (0–200)", surface: "Piso", undersoilHeating: "Aquecimento do relvado",
      economy: "Economia (1–20)", development: "Desenvolvimento", nationalityYears: "Anos para a nacionalidade", nationalityGain: "Contagem desses anos",
      youthRating: "Formação de jovens (0–200)", affiliation: "Ano de filiação na FIFA", fifaMember: "Membro da FIFA", gameImportance: "Importância do futebol", financialPower: "Poder financeiro (0–20)", patience: "Paciência da federação (0–20)", foreignManager: "Aceita treinador estrangeiro (0–20)",
      attackingStyle: "Ataque", depth: "Profundidade", directness: "Jogo direto", flamboyancy: "Criatividade", flexibility: "Flexibilidade", freeRoles: "Liberdade de funções", marking: "Marcação", offside: "Fora de jogo", pressing: "Pressão", sittingBack: "Recuar", tempo: "Ritmo", playmaker: "Organizador de jogo", width: "Largura",
      squadNumbers: "Números fixos nas camisolas", extraOfficials: "Árbitros adicionais", seatedOnly: "Só lugares sentados", minPitchLength: "Comprimento mínimo do relvado (m)", minPitchWidth: "Largura mínima do relvado (m)",
      record1: "Melhor posição no campeonato", record2: "Pior posição no campeonato", record3: "Mais pontos", record4: "Menos pontos", record5: "Mais vitórias na liga", record6: "Menos vitórias na liga", record7: "Mais golos marcados na liga", record8: "Menos golos marcados na liga", record9: "Mais derrotas na liga", record10: "Menos derrotas na liga", record11: "Mais empates na liga", record12: "Menos empates na liga",
      record13: "Maior assistência", record14: "Maior receita de bilheteira", record15: "Menor assistência", record16: "Maior assistência média", record59: "Maior média da competição", record60: "Menor média da competição",
      record17a: "Maior vitória: marcados", record17b: "Maior vitória: sofridos", record18a: "Maior derrota: marcados", record18b: "Maior derrota: sofridos", record19a: "Jogo com mais golos: 1.ª equipa", record19b: "Jogo com mais golos: 2.ª equipa", record20a: "Jogo da liga com mais golos: 1.ª equipa", record20b: "Jogo da liga com mais golos: 2.ª equipa",
      record21: "Vitórias seguidas", record22: "Derrotas seguidas", record23: "Jogos sem perder", record24: "Jogos sem ganhar", record25: "Jogos sem sofrer golos", record26: "Jogos sem marcar golos",
      record27: "Melhor ranking mundial", record28: "Pior ranking mundial", record29: "Golos numa época", record30: "Golos na liga numa época", record31: "Golos num jogo", record32: "Golos num jogo da liga", record33: "Assistências numa época", record34: "Jogos sem sofrer numa época", record35: "Melhor classificação média", record36: "Vezes melhor em campo numa época", record37a: "Pior disciplina: amarelos", record37b: "Pior disciplina: vermelhos", record38: "Jogos na liga pelo clube", record39: "Golos na liga pelo clube", record42: "Jogos pela seleção", record48: "Golos pela seleção", record49: "Golo mais rápido (segundos)",
      record43: "Maior transferência paga", record44: "Maior transferência recebida", record45: "Total gasto", record46: "Total recebido", record52: "Jogador mais caro do país", record53: "Maior transferência paga no país", record54: "Maior transferência recebida no país",
      record55: "Mais títulos", record56: "Mais golos marcados", record58: "Mais golos sofridos", record61a: "Pior disciplina da equipa: amarelos", record61b: "Pior disciplina da equipa: vermelhos",
    },
    options: {
      benefactor: ["Nenhum", "Em primeiro plano", "Nos bastidores", "Cobre prejuízos", "Cobre prejuízos (espera retorno)"],
      surface: ["Sem dados", "Relva", "Sintético novo (macio)", "Sintético antigo (duro)", "Gravilha, barro ou areia", "Gravilha", "Barro", "Areia", "Relva e sintético"],
      stadiumState: { 1: "Muito bom", 2: "Bom", 3: "Médio", 4: "Mau", 5: "Muito mau" },
      environment: ["Sem dados", "Básico", "Normal", "Muito bom", "Topo de gama"],
      development: ["Sem dados", "Desenvolvido", "Em desenvolvimento", "Pouco desenvolvido"],
      nationalityGain: { 1: "Seguidos", 2: "Somados" },
      gameImportance: ["Sem dados", "Muito importante", "Importante", "Pouco importante", "Sem importância"],
    },
    captains: ["Capitão", "Subcapitão"],
  },
  en: {
    open: "Clubs and competitions",
    subjects: { club: "Club", nation: "National team", competition: "Competition" },
    wanted: { club: "Type the club's name", nation: "Type the country's name", competition: "Type the competition's name" },
    hints: {
      club: "Choose a club to see and change its values.",
      nation: "Choose a country to see and change its national team.",
      competition: "Choose a competition. Those not being played in your career have no records.",
    },
    listing: "Searching the game…",
    recordsNote: "Changes the value of the record. Who holds it and the date stay the same, and the game changes it again when someone beats it.",
    nationNote: "The country's values (economy, development and nationality) are in the men's team.",
    noCaptain: "None",
    outsideSquad: "Outside the main squad",
    order: "The values do not agree: the lowest attendance cannot be above the average, nor the average above the highest. The seats cannot be above the capacity, nor the capacity above the expansion limit. The pitch must fit in the stadium. Nothing was changed.",
    sharedStadium: (names) => `Also played in by: ${names}. What you change in the stadium changes for everyone.`,
    more: (count) => `${count} more`,
    yes: "Yes",
    no: "No",
    groups: { general: "General", money: "Finances", crowd: "Home attendance", facilities: "Facilities (1–20)", captains: "Captains", stadium: "Stadium", pitch: "Pitch",
      country: "Country", federation: "Federation", style: "Playing style (0–20)", rules: "Rules",
      seasons: "Season records", crowds: "Attendance records", results: "Result records", runs: "Streak records", players: "Player records", transfers: "Transfer records" },
    fields: {
      reputation: "Reputation", clubMorale: "Morale (0–20)", background: "Background colour", foreground: "Text colour",
      balance: "Balance", transferBudget: "Transfer budget", wageBudget: "Weekly wage budget", benefactor: "Rich benefactor",
      crowdMin: "Lowest", crowdAverage: "Average", crowdMax: "Highest",
      training: "Training", youthFacilities: "Youth", youthCoaching: "Youth coaching", youthRecruitment: "Youth recruitment", corporate: "Corporate",
      capacity: "Capacity", seated: "Seats", usedCapacity: "Used capacity (0 = all)", allSeater: "All-seater capacity", expansion: "Expansion limit", seatColour: "Seat colour",
      stadiumState: "State", decay: "Decay (0–20)", environment: "Environment", covered: "Covered", retractableRoof: "Retractable roof",
      pitchLength: "Length (m)", pitchWidth: "Width (m)", pitchCondition: "Condition (0–200)", surface: "Surface", undersoilHeating: "Undersoil heating",
      economy: "Economy (1–20)", development: "State of development", nationalityYears: "Years to gain nationality", nationalityGain: "How those years count",
      youthRating: "Youth rating (0–200)", affiliation: "FIFA affiliation year", fifaMember: "FIFA member", gameImportance: "Importance of football", financialPower: "Financial power (0–20)", patience: "Federation patience (0–20)", foreignManager: "Accepts a foreign manager (0–20)",
      attackingStyle: "Attacking", depth: "Depth", directness: "Directness", flamboyancy: "Flamboyancy", flexibility: "Flexibility", freeRoles: "Free roles", marking: "Marking", offside: "Offside", pressing: "Pressing", sittingBack: "Sitting back", tempo: "Tempo", playmaker: "Use of playmaker", width: "Width",
      squadNumbers: "Fixed squad numbers", extraOfficials: "Extra officials", seatedOnly: "Seated places only", minPitchLength: "Minimum pitch length (m)", minPitchWidth: "Minimum pitch width (m)",
      record1: "Highest league position", record2: "Lowest league position", record3: "Most points", record4: "Fewest points", record5: "Most league wins", record6: "Fewest league wins", record7: "Most league goals scored", record8: "Fewest league goals scored", record9: "Most league defeats", record10: "Fewest league defeats", record11: "Most league draws", record12: "Fewest league draws",
      record13: "Highest attendance", record14: "Highest gate receipts", record15: "Lowest attendance", record16: "Highest average attendance", record59: "Highest competition average", record60: "Lowest competition average",
      record17a: "Biggest win: scored", record17b: "Biggest win: conceded", record18a: "Biggest defeat: scored", record18b: "Biggest defeat: conceded", record19a: "Highest scoring match: 1st team", record19b: "Highest scoring match: 2nd team", record20a: "Highest scoring league match: 1st team", record20b: "Highest scoring league match: 2nd team",
      record21: "Wins in a row", record22: "Defeats in a row", record23: "Matches without losing", record24: "Matches without winning", record25: "Matches without conceding", record26: "Matches without scoring",
      record27: "Best world ranking", record28: "Worst world ranking", record29: "Goals in a season", record30: "League goals in a season", record31: "Goals in a match", record32: "Goals in a league match", record33: "Assists in a season", record34: "Clean sheets in a season", record35: "Best average rating", record36: "Player of the match awards in a season", record37a: "Worst discipline: yellow cards", record37b: "Worst discipline: red cards", record38: "League appearances for the club", record39: "League goals for the club", record42: "Caps", record48: "International goals", record49: "Fastest goal (seconds)",
      record43: "Highest transfer fee paid", record44: "Highest transfer fee received", record45: "Total spent", record46: "Total received", record52: "Most expensive player of the country", record53: "Highest fee paid in the country", record54: "Highest fee received in the country",
      record55: "Most titles", record56: "Most goals scored", record58: "Most goals conceded", record61a: "Worst team discipline: yellow cards", record61b: "Worst team discipline: red cards",
    },
    options: {
      benefactor: ["None", "Foreground", "Background", "Underwriter", "Underwriter (expects returns)"],
      surface: ["No data", "Grass", "Synthetic, new (soft)", "Synthetic, old (hard)", "Gravel, clay or sand", "Gravel", "Clay", "Sand", "Grass and synthetic"],
      stadiumState: { 1: "Very good", 2: "Good", 3: "Average", 4: "Poor", 5: "Very poor" },
      environment: ["No data", "Basic", "Standard", "High end", "State of the art"],
      development: ["No data", "Developed", "Developing", "Less developed"],
      nationalityGain: { 1: "In a row", 2: "Added up" },
      gameImportance: ["No data", "Very important", "Important", "Fairly unimportant", "Unimportant"],
    },
    captains: ["Captain", "Vice-captain"],
  },
};
const clubWords = CLUB_TEXT[lang];

const records = (...codes) => codes.map((code) => `record${code}`);
const RECORD_GROUPS = {
  seasons: records(55, 1, 2, 27, 28, 3, 4, 5, 6, 9, 10, 11, 12, 7, 8, 56, 58, "61a", "61b"),
  crowds: records(13, 15, 16, 59, 60, 14),
  results: records("17a", "17b", "18a", "18b", "19a", "19b", "20a", "20b"),
  runs: records(21, 22, 23, 24, 25, 26),
  players: records(38, 39, 42, 48, 29, 30, 31, 32, 33, 34, 35, 36, 49, "37a", "37b"),
  transfers: records(43, 44, 45, 46, 52, 53, 54),
};
const FIELD_GROUPS = {
  club: {
    general: ["reputation", "clubMorale", "background", "foreground"],
    money: ["balance", "transferBudget", "wageBudget", "benefactor"],
    crowd: ["crowdMin", "crowdAverage", "crowdMax"],
    facilities: ["training", "youthFacilities", "youthCoaching", "youthRecruitment", "corporate"],
    stadium: ["capacity", "seated", "usedCapacity", "allSeater", "expansion", "seatColour", "stadiumState", "decay", "environment", "covered", "retractableRoof"],
    pitch: ["pitchLength", "pitchWidth", "pitchCondition", "surface", "undersoilHeating"],
  },
  nation: {
    general: ["reputation", "background", "foreground"],
    country: ["economy", "development", "nationalityYears", "nationalityGain"],
    federation: ["youthRating", "affiliation", "fifaMember", "gameImportance", "financialPower", "patience", "foreignManager"],
    crowd: ["crowdMin", "crowdAverage", "crowdMax"],
    style: ["attackingStyle", "depth", "directness", "flamboyancy", "flexibility", "freeRoles", "marking", "offside", "pressing", "sittingBack", "tempo", "playmaker", "width"],
  },
  competition: {
    general: ["reputation", "background", "foreground"],
    rules: ["squadNumbers", "extraOfficials", "seatedOnly", "minPitchLength", "minPitchWidth"],
  },
};
const CLUB_MONEY = new Set(["balance", "transferBudget", "wageBudget", ...records(14, 43, 44, 45, 46, 52, 53, 54)]);
const CLUB_COLOURS = new Set(["background", "foreground", "seatColour"]);
const CLUB_SWITCHES = new Set(["covered", "retractableRoof", "undersoilHeating", "fifaMember", "squadNumbers", "extraOfficials", "seatedOnly"]);
// Kept in tenths of a metre, and ratings in hundredths.
const PITCH_SIDES = { pitchLength: ["minPitchLength", "maxPitchLength"], pitchWidth: ["minPitchWidth", "maxPitchWidth"] };
const SCALES = { pitchLength: 10, pitchWidth: 10, minPitchLength: 10, minPitchWidth: 10, record35: 100 };
const SHOWN_SHARING = 4;

let clubTurn = 0;
let subject = "club";
// What was last opened of each kind.
const lastOpened = {};

/** Money that can be below zero, unlike the money in contracts. */
function balanceInput(pounds, [min, max], label, change) {
  const shown = (value) => (euroRate ? Math.round(value * euroRate) : value);
  const start = shown(pounds);
  const input = editInput(start, shown(min), shown(max), label, (value) => {
    if (value === null || value === start) change(value === null ? null : pounds);
    else change(Math.min(max, Math.max(min, euroRate ? Math.round(value / euroRate) : value)));
  });
  input.classList.add("edit-wide");
  return input;
}

function colourInput(value, label, change) {
  const input = make("input", undefined, "edit-input edit-colour");
  input.type = "color";
  input.value = `#${value.toString(16).padStart(6, "0")}`;
  input.setAttribute("aria-label", label);
  input.addEventListener("input", () => {
    change(parseInt(input.value.slice(1), 16));
    editChanged();
  });
  return input;
}

function scaledInput(value, [min, max], scale, label, change) {
  const input = make("input", undefined, "edit-input");
  Object.assign(input, { type: "number", step: 1 / scale, min: min / scale, max: max / scale, value: value / scale });
  input.setAttribute("aria-label", label);
  input.addEventListener("input", () => {
    const next = Math.round(Number(input.value) * scale);
    const valid = input.value !== "" && validNumber(next, min, max);
    input.classList.toggle("invalid", !valid);
    input.classList.toggle("changed", valid && next !== value);
    change(valid ? next : null);
    editChanged();
  });
  return input;
}

/** Whose stadium it is, when more than one club plays there. */
function stadiumNotes({ stadium, sharing }) {
  const notes = stadium ? [stadium] : [];
  if (sharing.length) {
    const names = sharing.slice(0, SHOWN_SHARING);
    if (sharing.length > SHOWN_SHARING) names.push(clubWords.more(sharing.length - SHOWN_SHARING));
    notes.push(clubWords.sharedStadium(names.join(", ")));
  }
  return notes.map((note) => make("p", note, "meta"));
}

function clubChoice(label, options, value, change) {
  const select = choice(label, options, value, (next) => {
    change(next);
    select.classList.toggle("changed", next !== String(value));
    editChanged();
  });
  return editRow(label, select);
}

function clubRow(form, key) {
  const value = form.live.fields[key];
  const limits = form.live.limits[key];
  const label = clubWords.fields[key];
  const change = (next) => { form.fields.set(key, next); };
  if (CLUB_MONEY.has(key)) return editRow(moneyLabel({ rate: euroRate }, label), balanceInput(value, limits, label, change));
  if (CLUB_COLOURS.has(key)) return editRow(label, colourInput(value, label, change));
  if (SCALES[key]) {
    const [min, max] = limits.map((limit, end) => form.live.fields[PITCH_SIDES[key]?.[end]] ?? limit);
    return editRow(label, scaledInput(value, [min, max], SCALES[key], label, change));
  }
  const options = CLUB_SWITCHES.has(key) ? [clubWords.no, clubWords.yes] : clubWords.options[key];
  if (options) return clubChoice(label, Object.entries(options), value, (next) => change(Number(next)));
  const input = editInput(value, ...limits, label, change);
  if (limits[1] > 1000) input.classList.add("edit-wide");
  return editRow(label, input);
}

function captainsSection(form) {
  const players = form.live.players
    .map(({ address, name }) => [address, name ?? words.unknownName])
    .sort((a, b) => a[1].localeCompare(b[1], lang));
  const rows = clubWords.captains.map((label, slot) => {
    const now = form.live.captains[slot];
    const options = [["", clubWords.noCaptain], ...players];
    if (now && !players.some(([address]) => address === now)) options.push([now, clubWords.outsideSquad]);
    return clubChoice(label, options, now ?? "", (next) => { form.captains[slot] = next || null; });
  });
  return editGroup(clubWords.groups.captains, rows);
}

/** What the form changes, or nothing while something in it is not valid. */
function clubEdit({ live, fields, captains }) {
  if ([...fields.values()].includes(null) || (captains[0] && captains[0] === captains[1])) return null;
  const changed = [...fields].filter(([key, after]) => after !== live.fields[key]);
  return {
    fields: Object.fromEntries(changed.map(([key, after]) => [key, { before: live.fields[key], after }])),
    captains: String(captains) === String(live.captains) ? null : { before: live.captains, after: captains },
  };
}

async function applyClub(form) {
  const edit = clubEdit(form);
  form.apply.disabled = true;
  form.apply.textContent = text.applying;
  try {
    await invoke("live_club_apply", { edit: { ...edit, subject: form.subject, team: form.club.team, name: form.club.name } });
  } catch (error) {
    form.apply.disabled = false;
    form.apply.textContent = text.apply;
    if (error?.code !== "live_bad_order") throw error;
    notify(clubWords.order);
    return;
  }
  await refreshChanges();
  await loadClub(form.subject, form.club, form.area);
  notify(words.applied);
}

async function loadClub(kind, club, area) {
  const turn = ++clubTurn;
  area.replaceChildren(make("p", words.loading, "meta"));
  let live;
  try {
    live = await invoke("live_club", { subject: kind, team: club.team });
    await refreshChanges();
  } catch (error) {
    if (turn === clubTurn) area.replaceChildren();
    throw error;
  }
  if (turn !== clubTurn) return;
  const form = { subject: kind, club, area, live, fields: new Map(), captains: [...live.captains] };
  editing.changed = () => {
    const edit = clubEdit(form);
    form.apply.disabled = !edit || (!Object.keys(edit.fields).length && !edit.captains);
  };

  const groups = make("div", undefined, "groups person-groups");
  const known = (keys) => keys.filter((key) => key in live.fields);
  for (const [name, keys] of Object.entries(FIELD_GROUPS[kind])) {
    const rows = known(keys).map((key) => clubRow(form, key));
    if (name === "stadium") rows.unshift(...stadiumNotes(live));
    if (known(keys).length) groups.append(editGroup(clubWords.groups[name], rows));
  }
  if (live.players.length) groups.append(captainsSection(form));
  const notes = kind === "nation" && club.female ? [clubWords.nationNote] : [];
  for (const [name, keys] of Object.entries(RECORD_GROUPS)) {
    if (known(keys).length) groups.append(editGroup(clubWords.groups[name], known(keys).map((key) => clubRow(form, key))));
  }
  if (Object.values(RECORD_GROUPS).some((keys) => known(keys).length)) notes.push(clubWords.recordsNote);

  form.apply = make("button", text.apply, "primary");
  form.apply.type = "button";
  form.apply.disabled = true;
  form.apply.addEventListener("click", () => applyClub(form).catch(fail));
  const actions = make("div", undefined, "edit-actions");
  actions.append(form.apply);
  const change = changes.get(`${kind}|${club.team}`);
  if (change) actions.append(titleButton(text.restoreOne, () => restore(change.address).catch(fail)));
  area.replaceChildren(...[clubLabel(club), ...notes].map((note) => make("p", note, "meta")), groups, actions);
}

/** The buttons that say what the screen is about. */
function subjectChips() {
  const chips = make("div", undefined, "subjects");
  chips.append(...Object.entries(clubWords.subjects).map(([kind, name]) => {
    const chip = make("button", name, "chip");
    chip.type = "button";
    chip.setAttribute("aria-pressed", String(kind === subject));
    chip.addEventListener("click", () => {
      subject = kind;
      openClub().catch(fail);
    });
    return chip;
  }));
  return chips;
}

async function openClub() {
  const kind = subject;
  const screen = {
    title: clubWords.open,
    hint: `${clubWords.hints[kind]} ${words.hint}`,
    first: lastOpened[kind] ?? (kind === "club" ? currentPlayer?.club : undefined),
    reopen: () => openClub().catch(fail),
    wanted: clubWords.wanted[kind],
    above: [subjectChips()],
    load: (club, area) => {
      lastOpened[kind] = club.name;
      return loadClub(kind, club, area);
    },
  };
  if (kind === "club") {
    clubScreen(screen);
    return;
  }
  // The save does not list these, so the game is asked each time.
  const turn = ++clubTurn;
  clubScreen({ ...screen, first: "", among: [], hint: clubWords.listing });
  const among = await invoke("live_subjects", { subject: kind });
  if (turn === clubTurn && subject === kind && editing?.reopen === screen.reopen) clubScreen({ ...screen, among });
}
