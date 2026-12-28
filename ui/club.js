// The club form: money, reputation, facilities, stadium, attendances and captains.
const CLUB_TEXT = {
  pt: {
    open: "Clube",
    hint: "Escolhe um clube para veres e mudares os valores dele.",
    noCaptain: "Nenhum",
    outsideSquad: "Fora do plantel principal",
    order: "Os valores não batem certo: a assistência mínima não pode passar a média, nem a média a máxima. Os lugares não podem passar a lotação, nem a lotação a expansão máxima. O relvado tem de caber no estádio. Nada foi alterado.",
    sharedStadium: (names) => `Também jogam aqui: ${names}. O que mudares no estádio muda para todos.`,
    more: (count) => `mais ${count}`,
    yes: "Sim",
    no: "Não",
    groups: { general: "Geral", money: "Finanças", crowd: "Assistência em casa", facilities: "Instalações (1–20)", captains: "Capitães", stadium: "Estádio", pitch: "Relvado" },
    fields: {
      reputation: "Reputação", clubMorale: "Moral (0–20)", background: "Cor de fundo", foreground: "Cor do texto",
      balance: "Saldo", transferBudget: "Orçamento para transferências", wageBudget: "Orçamento salarial por semana", benefactor: "Benfeitor rico",
      crowdMin: "Mínima", crowdAverage: "Média", crowdMax: "Máxima",
      training: "Treino", youthFacilities: "Formação", youthCoaching: "Treino de jovens", youthRecruitment: "Recrutamento jovem", corporate: "Empresariais",
      capacity: "Lotação", seated: "Lugares sentados", usedCapacity: "Lotação usada (0 = toda)", allSeater: "Lotação só com lugares sentados", expansion: "Expansão máxima", seatColour: "Cor das cadeiras",
      stadiumState: "Estado", decay: "Degradação (0–20)", environment: "Ambiente", covered: "Coberto", retractableRoof: "Teto retrátil",
      pitchLength: "Comprimento (m)", pitchWidth: "Largura (m)", pitchCondition: "Condição (0–200)", surface: "Piso", undersoilHeating: "Aquecimento do relvado",
    },
    options: {
      benefactor: ["Nenhum", "Em primeiro plano", "Nos bastidores", "Cobre prejuízos", "Cobre prejuízos (espera retorno)"],
      surface: ["Sem dados", "Relva", "Sintético novo (macio)", "Sintético antigo (duro)", "Gravilha, barro ou areia", "Gravilha", "Barro", "Areia", "Relva e sintético"],
      stadiumState: { 1: "Muito bom", 2: "Bom", 3: "Médio", 4: "Mau", 5: "Muito mau" },
      environment: ["Sem dados", "Básico", "Normal", "Muito bom", "Topo de gama"],
    },
    captains: ["Capitão", "Subcapitão"],
  },
  en: {
    open: "Club",
    hint: "Choose a club to see and change its values.",
    noCaptain: "None",
    outsideSquad: "Outside the main squad",
    order: "The values do not agree: the lowest attendance cannot be above the average, nor the average above the highest. The seats cannot be above the capacity, nor the capacity above the expansion limit. The pitch must fit in the stadium. Nothing was changed.",
    sharedStadium: (names) => `Also played in by: ${names}. What you change in the stadium changes for everyone.`,
    more: (count) => `${count} more`,
    yes: "Yes",
    no: "No",
    groups: { general: "General", money: "Finances", crowd: "Home attendance", facilities: "Facilities (1–20)", captains: "Captains", stadium: "Stadium", pitch: "Pitch" },
    fields: {
      reputation: "Reputation", clubMorale: "Morale (0–20)", background: "Background colour", foreground: "Text colour",
      balance: "Balance", transferBudget: "Transfer budget", wageBudget: "Weekly wage budget", benefactor: "Rich benefactor",
      crowdMin: "Lowest", crowdAverage: "Average", crowdMax: "Highest",
      training: "Training", youthFacilities: "Youth", youthCoaching: "Youth coaching", youthRecruitment: "Youth recruitment", corporate: "Corporate",
      capacity: "Capacity", seated: "Seats", usedCapacity: "Used capacity (0 = all)", allSeater: "All-seater capacity", expansion: "Expansion limit", seatColour: "Seat colour",
      stadiumState: "State", decay: "Decay (0–20)", environment: "Environment", covered: "Covered", retractableRoof: "Retractable roof",
      pitchLength: "Length (m)", pitchWidth: "Width (m)", pitchCondition: "Condition (0–200)", surface: "Surface", undersoilHeating: "Undersoil heating",
    },
    options: {
      benefactor: ["None", "Foreground", "Background", "Underwriter", "Underwriter (expects returns)"],
      surface: ["No data", "Grass", "Synthetic, new (soft)", "Synthetic, old (hard)", "Gravel, clay or sand", "Gravel", "Clay", "Sand", "Grass and synthetic"],
      stadiumState: { 1: "Very good", 2: "Good", 3: "Average", 4: "Poor", 5: "Very poor" },
      environment: ["No data", "Basic", "Standard", "High end", "State of the art"],
    },
    captains: ["Captain", "Vice-captain"],
  },
};
const clubWords = CLUB_TEXT[lang];

const CLUB_GROUPS = {
  general: ["reputation", "clubMorale", "background", "foreground"],
  money: ["balance", "transferBudget", "wageBudget", "benefactor"],
  crowd: ["crowdMin", "crowdAverage", "crowdMax"],
  facilities: ["training", "youthFacilities", "youthCoaching", "youthRecruitment", "corporate"],
  stadium: ["capacity", "seated", "usedCapacity", "allSeater", "expansion", "seatColour", "stadiumState", "decay", "environment", "covered", "retractableRoof"],
  pitch: ["pitchLength", "pitchWidth", "pitchCondition", "surface", "undersoilHeating"],
};
const CLUB_MONEY = new Set(["balance", "transferBudget", "wageBudget"]);
const CLUB_COLOURS = new Set(["background", "foreground", "seatColour"]);
const CLUB_SWITCHES = new Set(["covered", "retractableRoof", "undersoilHeating"]);
// Kept in tenths of a metre.
const PITCH_SIDES = { pitchLength: ["minPitchLength", "maxPitchLength"], pitchWidth: ["minPitchWidth", "maxPitchWidth"] };
const SHOWN_SHARING = 4;

let clubTurn = 0;
// The club last opened in this screen.
let editedClub = null;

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

function sideInput(value, [min, max], label, change) {
  const input = make("input", undefined, "edit-input");
  Object.assign(input, { type: "number", step: 0.1, min: min / 10, max: max / 10, value: value / 10 });
  input.setAttribute("aria-label", label);
  input.addEventListener("input", () => {
    const next = Math.round(Number(input.value) * 10);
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
  if (PITCH_SIDES[key]) return editRow(label, sideInput(value, PITCH_SIDES[key].map((side) => form.live.fields[side]), label, change));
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
    await invoke("live_club_apply", { edit: { ...edit, team: form.club.team, name: form.club.name } });
  } catch (error) {
    form.apply.disabled = false;
    form.apply.textContent = text.apply;
    if (error?.code !== "live_bad_order") throw error;
    notify(clubWords.order);
    return;
  }
  await refreshChanges();
  await loadClub(form.club, form.area);
  notify(words.applied);
}

async function loadClub(club, area) {
  const turn = ++clubTurn;
  area.replaceChildren(make("p", words.loading, "meta"));
  let live;
  try {
    live = await invoke("live_club", { team: club.team });
    await refreshChanges();
  } catch (error) {
    if (turn === clubTurn) area.replaceChildren();
    throw error;
  }
  if (turn !== clubTurn) return;
  const form = { club, area, live, fields: new Map(), captains: [...live.captains] };
  editing.changed = () => {
    const edit = clubEdit(form);
    form.apply.disabled = !edit || (!Object.keys(edit.fields).length && !edit.captains);
  };

  const groups = make("div", undefined, "groups person-groups");
  for (const [name, keys] of Object.entries(CLUB_GROUPS)) {
    const known = keys.filter((key) => key in live.fields);
    const rows = known.map((key) => clubRow(form, key));
    if (name === "stadium") rows.unshift(...stadiumNotes(live));
    if (known.length) groups.append(editGroup(clubWords.groups[name], rows));
  }
  groups.append(captainsSection(form));

  form.apply = make("button", text.apply, "primary");
  form.apply.type = "button";
  form.apply.disabled = true;
  form.apply.addEventListener("click", () => applyClub(form).catch(fail));
  const actions = make("div", undefined, "edit-actions");
  actions.append(form.apply);
  const change = changes.get(`club|${club.team}`);
  if (change) actions.append(titleButton(text.restoreOne, () => restore(change.address).catch(fail)));
  area.replaceChildren(make("p", clubLabel(club), "meta"), groups, actions);
}

function openClub() {
  clubScreen({
    title: clubWords.open,
    hint: `${clubWords.hint} ${words.hint}`,
    first: editedClub ?? currentPlayer?.club,
    reopen: openClub,
    load: (club, area) => {
      editedClub = club.name;
      return loadClub(club, area);
    },
  });
}
