// The person form, for players and staff, and the list of a club's staff.
const PERSON_TEXT = {
  pt: {
    open: "Pessoa",
    hint: "Grava uma cópia da carreira antes e deixa o jogo parado num ecrã, sem avançar dias.",
    loading: "A ler do jogo…",
    applied: "Alterações aplicadas. Carrega em Continuar no jogo para as veres todas.",
    noRoom: "Não há espaço para mais uma relação. Remove outra ao mesmo tempo, ou avança uns dias no jogo e tenta outra vez. Nada foi alterado.",
    staff: "Equipa técnica",
    staffHint: "Escolhe um clube para ver quem lá trabalha. O treinador que tu controlas não aparece.",
    trade: "Trocar de clube",
    tradeTitle: (name) => `Trocar ${name}`,
    tradeHint: "Escolhe o clube e a pessoa que vem no lugar dela. Cada uma fica com o clube, o cargo e o contrato da outra, porque o jogo não deixa espaço para mais ninguém na equipa técnica.",
    tradeRoute: (a, b) => `${a} ↔ ${b}`,
    traded: "Troca feita. Avança um dia para a veres no jogo.",
    staffEmpty: "Este clube não tem equipa técnica no jogo.",
    groups: {
      details: "Dados pessoais",
      reputation: "Reputação",
      personality: "Personalidade",
      national: "Seleção",
      loan: "Empréstimo",
      ability: "Capacidade (equipa técnica)",
      staffReputation: "Reputação (equipa técnica)",
      coaching: "Treino",
      mental: "Psicológicos",
      scouting: "Observação e gestão",
      medical: "Médico e análise",
      contract: "Contrato",
      moves: "Características de jogo",
      languages: "Línguas",
      relations: "Relações",
    },
    fields: {
      height: "Altura (cm)", birth: "Data de nascimento",
      homeReputation: "No país", currentReputation: "Atual", worldReputation: "Mundial",
      caps: "Jogos", capGoals: "Golos", youthCaps: "Jogos pelos Sub-21", youthGoals: "Golos pelos Sub-21",
      staffAbility: "Capacidade atual", staffPotential: "Potencial",
      staffHomeReputation: "No país", staffCurrentReputation: "Atual", staffWorldReputation: "Mundial",
      attacking: "Ofensivo", defending: "Defensivo", fitness: "Aptidão Física", possession: "Posse de Bola", technical: "Técnico", tactical: "Táctico", goalkeepers: "Guarda-redes", setPieces: "Bolas Paradas", youngsters: "Trabalhar com Jovens (1–20)",
      authority: "Autoridade (1–20)", determination: "Determinação", motivating: "Motivação", peopleManagement: "Gestão de Pessoal",
      judgingAbility: "Avaliar Capacidade", judgingPotential: "Avaliar Potencial", judgingStaff: "Avaliar Equipa Técnica", negotiating: "Capacidade Negocial", tacticalKnowledge: "Conhecimento Táctico",
      analysingData: "Análise de Dados", physiotherapy: "Fisioterapia", sportsScience: "Ciência Desportiva",
      wage: "Salário semanal", contractEnd: "Data de fim",
      loanWage: "Salário pago pelo clube", loanEnd: "Data de fim", loanPlayingFee: "Prémio mensal por jogar", loanIdleFee: "Taxa mensal por não jogar", loanBuyFee: "Valor de compra",
    },
    level: "Nível",
    languageLevel: "Nível (1–10)",
    noLanguages: "O jogo só guarda a língua principal desta pessoa.",
    feelings: { likedClub: "Clube favorito", dislikedClub: "Clube de que não gosta", likedPerson: "Pessoa favorita", dislikedPerson: "Pessoa de que não gosta" },
    reasons: { 1: "Adepto", 2: "Jogador", 3: "Treinador", 4: "Equipa técnica", 5: "Colega de equipa", 6: "Treinador", 7: "Jogador que treinou", 8: "Colega da equipa técnica" },
    otherReason: "Outro motivo",
    noRelations: "Sem relações.",
    unknownName: "Sem nome",
    relationKind: "Tipo",
    relationReason: "Motivo",
    relationClub: "Nome do clube",
    relationPerson: "Nome do jogador",
    addRelation: "Adicionar relação",
    jobs: { 2: "Adjunto", 4: "Presidente", 8: "Diretor", 10: "Diretor de Futebol", 12: "Fisioterapeuta", 14: "Olheiro", 16: "Treinador", 20: "Treinador Adjunto Principal", 22: "Preparador de Lances de Bola Parada", 26: "Preparador Físico", 34: "Treinador de Guarda-redes", 38: "Diretor Clínico", 40: "Coordenador de Ciência Desportiva", 44: "Coordenador de Observação", 46: "Médico", 48: "Cientista Desportivo", 50: "Coordenador de Fisioterapia", 58: "Analista de Recrutamento", 60: "Analista de Desempenho", 62: "Coordenador de Análise", 64: "Coordenador de Formação", 86: "Gestor de Jogadores Emprestados", 88: "Diretor Técnico" },
    job: (code) => `Função ${code}`,
    moves: ["Corre com a Bola pela Esquerda", "Corre com a Bola pela Direita", "Corre com a Bola pelo Meio", "Entra na Grande Área Adversária", "Explora os Espaços", "Chega à Frente Sempre que Possível", "Joga Curto e Simples", "Tenta Desmarcar Colegas Regularmente", "Remates de Longe", "Remata com Força", "Remata Colocado", "Remata com Efeito", "Gosta de Fintar o Guarda-Redes", "Gosta de Jogar no Limite do Fora-de-Jogo", "Usa a Parte de Fora do Pé", "Faz Marcação Cerrada", "Provoca Adversários", "Discute com os Árbitros", "Joga de Costas para a Baliza", "Vem Atrás Buscar Jogo", "Procura fazer Tabelinhas", "Gosta de Fazer Chapéus ao GR", "Gere o Ritmo de Jogo", "Tenta Pontapés de Bicicleta", "Procura o Passe em vez de Tentar o Golo", "Não faz Passes a Rasgar", "Pára o Jogo", "Mete a Bola Por um Lado e Vai Buscar Pelo Outro", "Coloca a Bola no Pé Direito Antes de ir Para a Finta", "Coloca a Bola no Pé Esquerdo Antes de ir Para a Finta", "Lento com a Bola nos Pés", "Chega Tarde à Área Adversária", "Tenta Sair com a Bola Controlada", "Fica sempre Atrás", "Evita Utilizar Pé Mais Fraco", "Tenta Fintar", "Tenta Pontapés Livres de Longe", "Faz Entradas de Carrinho", "Não faz Entradas de Carrinho", "Corta Para o Interior a Partir de Ambas as Alas", "Vai à Linha", "Puxa Pelos Adeptos", "Tenta Chutar de Primeira", "Tenta Fazer Passes Longos", "Gosta da Bola no Pé", "Marca Livres com Força", "Gosta de Bater Repetidamente o Adversário", "Gosta de Mudar o Jogo de Flanco", null, null, "Tem Lançamento Longo e Tenso", "Corre Frequentemente com a Bola", "Raramente Corre com a Bola", null, "Jogador de Área", "Usa Lançamento Longo para Iniciar Contra-Ataques", "Evita Rematar a Longa Distância", "Flecte Para o Centro Desde a Ala Esquerda", "Flecte Para o Centro Desde a Ala Direita", "Cruza Cedo", "Sai da Defesa com a Bola Controlada", "Exige Cobrar Livres Directos", "Exige Cobrar Penáltis", "Joga Com Os Pés"],
  },
  en: {
    open: "Person",
    hint: "Save a copy of the career first and leave the game on one screen, without advancing days.",
    loading: "Reading from the game…",
    applied: "Changes applied. Press Continue in the game to see them all.",
    noRoom: "There is no room for one more relationship. Remove another at the same time, or advance a few days in the game and try again. Nothing was changed.",
    staff: "Staff",
    staffHint: "Choose a club to see who works there. The manager you control is not listed.",
    trade: "Trade clubs",
    tradeTitle: (name) => `Trade ${name}`,
    tradeHint: "Choose the club and the person who takes this place. Each gets the other's club, job and contract, because the game leaves no room for one more staff member.",
    tradeRoute: (a, b) => `${a} ↔ ${b}`,
    traded: "Trade made. Advance a day to see it in the game.",
    staffEmpty: "This club has no staff in the game.",
    groups: {
      details: "Personal details",
      reputation: "Reputation",
      personality: "Personality",
      national: "National team",
      loan: "Loan",
      ability: "Ability (staff)",
      staffReputation: "Reputation (staff)",
      coaching: "Coaching",
      mental: "Mental",
      scouting: "Scouting and management",
      medical: "Medical and analysis",
      contract: "Contract",
      moves: "Player traits",
      languages: "Languages",
      relations: "Relationships",
    },
    fields: {
      height: "Height (cm)", birth: "Date of birth",
      homeReputation: "Home", currentReputation: "Current", worldReputation: "World",
      caps: "Caps", capGoals: "Goals", youthCaps: "Under-21 caps", youthGoals: "Under-21 goals",
      staffAbility: "Current ability", staffPotential: "Potential",
      staffHomeReputation: "Home", staffCurrentReputation: "Current", staffWorldReputation: "World",
      attacking: "Attacking", defending: "Defending", fitness: "Fitness", possession: "Possession", technical: "Technical", tactical: "Tactical", goalkeepers: "Goalkeepers", setPieces: "Set Pieces", youngsters: "Working with Youngsters (1–20)",
      authority: "Authority (1–20)", determination: "Determination", motivating: "Motivating", peopleManagement: "People Management",
      judgingAbility: "Judging Player Ability", judgingPotential: "Judging Player Potential", judgingStaff: "Judging Staff Ability", negotiating: "Negotiating", tacticalKnowledge: "Tactical Knowledge",
      analysingData: "Analysing Data", physiotherapy: "Physiotherapy", sportsScience: "Sports Science",
      wage: "Weekly wage", contractEnd: "End date",
      loanWage: "Wage paid by the club", loanEnd: "End date", loanPlayingFee: "Monthly bonus for playing", loanIdleFee: "Monthly fee for not playing", loanBuyFee: "Fee to buy",
    },
    level: "Level",
    languageLevel: "Level (1–10)",
    noLanguages: "The game only keeps this person's main language.",
    feelings: { likedClub: "Favourite club", dislikedClub: "Disliked club", likedPerson: "Favourite person", dislikedPerson: "Disliked person" },
    reasons: { 1: "Supporter", 2: "Player", 3: "Manager", 4: "Staff", 5: "Teammate", 6: "Manager", 7: "Player they coached", 8: "Staff colleague" },
    otherReason: "Another reason",
    noRelations: "No relationships.",
    unknownName: "No name",
    relationKind: "Kind",
    relationReason: "Reason",
    relationClub: "Club name",
    relationPerson: "Player name",
    addRelation: "Add relationship",
    jobs: { 2: "Coach", 4: "Chairperson", 8: "Director", 10: "Director of Football", 12: "Physio", 14: "Scout", 16: "Manager", 20: "Assistant Manager", 22: "Set Piece Coach", 26: "Fitness Coach", 34: "Goalkeeping Coach", 38: "Chief Doctor", 40: "Head of Sports Science", 44: "Chief Scout", 46: "Doctor", 48: "Sports Scientist", 50: "Head Physio", 58: "Recruitment Analyst", 60: "Performance Analyst", 62: "Head Analyst", 64: "Head of Youth Development", 86: "Loan Manager", 88: "Technical Director" },
    job: (code) => `Job ${code}`,
    moves: ["Runs With Ball Down Left", "Runs With Ball Down Right", "Runs With Ball Through Centre", "Gets Into Opposition Area", "Moves Into Channels", "Gets Forward Whenever Possible", "Plays Short Simple Passes", "Tries Killer Balls Often", "Shoots From Distance", "Shoots With Power", "Places Shots", "Curls Ball", "Likes To Round Keeper", "Likes To Try To Beat Offside Trap", "Uses Outside Of Foot", "Marks Opponent Tightly", "Winds Up Opponents", "Argues With Officials", "Plays With Back To Goal", "Comes Deep To Get Ball", "Plays One-Twos", "Likes To Lob Keeper", "Dictates Tempo", "Attempts Overhead Kicks", "Looks For Pass Rather Than Attempting To Score", "Plays No Through Balls", "Stops Play", "Knocks Ball Past Opponent", "Moves Ball To Right Foot Before Dribble Attempt", "Moves Ball To Left Foot Before Dribble Attempt", "Dwells On Ball", "Arrives Late In Opponents' Area", "Tries To Play Way Out Of Trouble", "Stays Back At All Times", "Avoids Using Weaker Foot", "Tries Tricks", "Tries Long Range Free Kicks", "Dives Into Tackles", "Does Not Dive Into Tackles", "Cuts Inside From Both Wings", "Hugs Line", "Gets Crowd Going", "Tries First Time Shots", "Tries Long Range Passes", "Likes Ball Played Into Feet", "Hits Free Kicks With Power", "Likes To Beat Opponent Repeatedly", "Likes To Switch Ball To Other Flank", null, null, "Possesses Long Flat Throw", "Runs With Ball Often", "Runs With Ball Rarely", null, "Penalty Box Player", "Uses Long Throw To Start Counter Attacks", "Refrains From Taking Long Shots", "Cuts Inside From Left Wing", "Cuts Inside From Right Wing", "Crosses Early", "Brings Ball Out Of Defence", "Demands To Take Free Kicks", "Demands To Take Penalties", "Plays Ball With Feet"],
  },
};
const words = PERSON_TEXT[lang];

const PERSON_GROUPS = {
  details: ["height", "birth"],
  reputation: ["homeReputation", "currentReputation", "worldReputation"],
  personality: ["adaptability", "ambition", "loyalty", "pressure", "professionalism", "sportsmanship", "temperament", "controversy"],
  ability: ["staffAbility", "staffPotential"],
  coaching: ["attacking", "defending", "fitness", "possession", "technical", "tactical", "goalkeepers", "setPieces", "youngsters"],
  mental: ["authority", "determination", "motivating", "peopleManagement"],
  scouting: ["judgingAbility", "judgingPotential", "judgingStaff", "negotiating", "tacticalKnowledge"],
  medical: ["analysingData", "physiotherapy", "sportsScience"],
  staffReputation: ["staffHomeReputation", "staffCurrentReputation", "staffWorldReputation"],
  contract: ["wage", "contractEnd"],
  national: ["caps", "capGoals", "youthCaps", "youthGoals"],
  loan: ["loanWage", "loanEnd", "loanPlayingFee", "loanIdleFee", "loanBuyFee"],
};
const DATE_FIELDS = new Set(["birth", "contractEnd", "loanEnd"]);
const MONEY_FIELDS = new Set(["wage", "loanWage", "loanPlayingFee", "loanIdleFee", "loanBuyFee"]);
// How the game keeps a date in a field: the year times this, plus the day.
const DATE_YEAR = 1000;
const FEELING_REASONS = { likedClub: [1, 2, 3, 4], dislikedClub: [0], likedPerson: [5, 6, 7, 8], dislikedPerson: [0] };
const MAX_LANGUAGE_LEVEL = 10;
const MAX_RELATION_LEVEL = 100;
const SUGGESTED_PLAYERS = 12;

let personTurn = 0;
// The club last opened in the staff screen.
let staffClub = null;

function fieldLabel(key) {
  const trait = PERSON_GROUPS.personality.indexOf(key);
  return trait < 0 ? words.fields[key] : text.personality[trait];
}

function fieldRow(form, key) {
  const value = form.live.fields[key];
  const label = fieldLabel(key);
  const change = (next) => { form.fields.set(key, next); };
  if (DATE_FIELDS.has(key)) {
    const date = { year: Math.floor(value / DATE_YEAR), day: value % DATE_YEAR };
    return dateField(label, date, (next) => change(next && next.year * DATE_YEAR + next.day));
  }
  if (MONEY_FIELDS.has(key)) {
    const money = { rate: euroRate };
    return editRow(moneyLabel(money, label), moneyInput(money, value, label, change));
  }
  const [min, max] = form.live.limits[key];
  return editRow(label, editInput(value, min, max, label, change));
}

function choice(label, options, value, onChange) {
  const select = make("select", undefined, "edit-input edit-select");
  select.setAttribute("aria-label", label);
  select.append(...options.map(([key, name]) => new Option(name, key, false, String(key) === String(value))));
  select.addEventListener("change", () => onChange(select.value));
  return select;
}

function movesSection(form) {
  const rows = words.moves
    .map((name, bit) => [name, bit])
    .filter(([name]) => name)
    .sort((a, b) => a[0].localeCompare(b[0], lang))
    .map(([name, bit]) => {
      const row = make("label", undefined, "person-check");
      const box = make("input");
      box.type = "checkbox";
      box.checked = form.moves.has(bit);
      box.addEventListener("change", () => {
        if (box.checked) form.moves.add(bit);
        else form.moves.delete(bit);
        editChanged();
      });
      row.append(box, make("span", name));
      return row;
    });
  const list = make("div", undefined, "person-moves");
  list.append(...rows);
  return editGroup(words.groups.moves, [list]);
}

function languagesSection(form) {
  const options = form.live.languages.map(({ address, name }) => [address, name]).sort((a, b) => a[1].localeCompare(b[1], lang));
  const rows = form.skills.map((skill, i) => {
    const row = make("div", undefined, "edit-stat");
    const select = choice(words.groups.languages, options, skill.language, (address) => {
      skill.language = address;
      select.classList.toggle("changed", address !== form.live.skills[i].language);
      editChanged();
    });
    row.append(select, editInput(skill.level, 1, MAX_LANGUAGE_LEVEL, words.languageLevel, (level) => { skill.level = level; }));
    return row;
  });
  return editGroup(words.groups.languages, rows.length ? [make("p", words.languageLevel, "meta"), ...rows] : [make("p", words.noLanguages, "meta")]);
}

function reasonName(relation) {
  if (!relation.reason) return null;
  return FEELING_REASONS[relation.feeling].includes(relation.reason) ? words.reasons[relation.reason] : words.otherReason;
}

function relationRow(relation, onRemove) {
  const row = make("div", undefined, "edit-stat");
  const details = [words.feelings[relation.feeling], reasonName(relation)].filter(Boolean).join(", ");
  const name = make("span", relation.name ?? words.unknownName, "person-name");
  name.append(make("span", ` ${details}`, "squad-note"));
  const fields = make("span", undefined, "clause-fields");
  const level = editInput(relation.shown, 1, MAX_RELATION_LEVEL, words.level, (value) => { relation.shown = value; });
  fields.append(level, titleButton(text.remove, onRemove));
  row.append(name, fields);
  return row;
}

/** Suggests clubs or players while typing and tells which one is chosen. */
function targetInput(onChange) {
  const input = make("input", undefined, "transfer-club");
  const list = make("datalist");
  list.id = "relation-targets";
  input.type = "search";
  input.autocomplete = "off";
  input.spellcheck = false;
  input.setAttribute("list", list.id);
  let isClub = true;
  let turn = 0;
  let known = new Map();
  const suggest = (items) => {
    for (const [name, item] of items) known.set(name, item);
    list.replaceChildren(...items.map(([name]) => new Option("", name)));
  };
  const typed = async () => {
    const mine = ++turn;
    onChange(known.get(input.value) ?? null);
    if (known.has(input.value) || !input.value.trim()) return;
    if (isClub) {
      const names = clubSuggestions(destinations.map((club) => club.name), input.value);
      suggest(names.map((name) => [name, destinations.find((club) => club.name === name)]));
    } else {
      const request = { offset: 0, query: input.value, gender: "all", club: "", positions: [], conditions: [], sort: STAT_CURRENT, descending: true };
      const { players } = await invoke("search_players", { request });
      if (mine !== turn) return;
      suggest(players.slice(0, SUGGESTED_PLAYERS).map((player) => [[player.name, clubText(player), player.birthDate.year].filter(Boolean).join(", "), player]));
    }
    onChange(known.get(input.value) ?? null);
  };
  input.addEventListener("input", () => typed().catch(fail));
  const reset = (club) => {
    isClub = club;
    turn += 1;
    known = new Map();
    input.value = "";
    input.placeholder = club ? words.relationClub : words.relationPerson;
    input.setAttribute("aria-label", input.placeholder);
    list.replaceChildren();
    onChange(null);
  };
  reset(true);
  return { nodes: [input, list], reset };
}

function addRelationRow(form, render) {
  const box = make("div", undefined, "person-add");
  let feeling = "likedClub";
  let reason = FEELING_REASONS[feeling][0];
  let target = null;
  const add = titleButton(words.addRelation, () => {
    const isClub = feeling.endsWith("Club");
    form.added.push({ feeling, reason, shown: MAX_RELATION_LEVEL, name: target.name, team: isClub ? target.team : null, player: isClub ? null : target });
    render();
    editChanged();
  });
  add.disabled = true;
  const input = targetInput((found) => {
    target = found;
    add.disabled = !found;
  });
  const reasons = make("span");
  const showReasons = () => {
    const known = FEELING_REASONS[feeling];
    [reason] = known;
    const options = known.map((code) => [code, words.reasons[code]]);
    reasons.replaceChildren(...(reason ? [choice(words.relationReason, options, reason, (code) => { reason = Number(code); })] : []));
  };
  const kinds = choice(words.relationKind, Object.entries(words.feelings), feeling, (next) => {
    feeling = next;
    showReasons();
    input.reset(feeling.endsWith("Club"));
  });
  showReasons();
  const pickers = make("div", undefined, "clause-fields");
  pickers.append(kinds, reasons, add);
  box.append(pickers, ...input.nodes);
  return box;
}

function relationsSection(form) {
  const section = make("section", undefined, "person-relations");
  const render = () => {
    const known = form.relations.filter((relation) => !relation.removed).map((relation) =>
      relationRow(relation, () => {
        relation.removed = true;
        render();
        editChanged();
      }));
    const added = form.added.map((relation) =>
      relationRow(relation, () => {
        form.added.splice(form.added.indexOf(relation), 1);
        render();
        editChanged();
      }));
    const rows = [...known, ...added];
    section.replaceChildren(make("h2", words.groups.relations), ...(rows.length ? rows : [make("p", words.noRelations, "meta")]), addRelationRow(form, render));
  };
  render();
  return section;
}

/** What the form changes, or nothing while something in it is not valid. */
function personEdit(form) {
  const { live } = form;
  const levels = [...form.skills.map((skill) => skill.level), ...[...form.relations, ...form.added].map((relation) => relation.shown)];
  if ([...form.fields.values(), ...levels].includes(null)) return null;
  const fields = Object.fromEntries(
    [...form.fields].filter(([key, after]) => after !== live.fields[key]).map(([key, after]) => [key, { before: live.fields[key], after }])
  );
  const after = [...form.moves].sort((a, b) => a - b);
  const moves = live.moves && String(after) !== String(live.moves) ? { before: live.moves, after } : null;
  const skills = form.skills
    .map((skill, i) => ({ before: live.skills[i], after: skill }))
    .filter(({ before, after: next }) => before.language !== next.language || before.level !== next.level);
  const relations = form.relations
    .filter((relation) => relation.removed || relation.shown !== relation.level)
    .map(({ entry, removed, shown }) => ({ entry, level: removed ? null : shown }));
  return { fields, moves, skills, relations, added: form.added };
}

function personEditIsEmpty(edit) {
  return !Object.keys(edit.fields).length && !edit.moves && ![edit.skills, edit.relations, edit.added].some((list) => list.length);
}

/** The people in new relations are found in the game only now. */
async function locatedRelations(added) {
  const found = [];
  for (const { feeling, reason, shown, team, player } of added) {
    let person = null;
    if (player) {
      const live = await locatePlayer(player);
      person = { address: live.address, uid: player.uid, player: true };
    }
    found.push({ feeling, reason, level: shown, team, person });
  }
  return found;
}

function locatePlayer(player) {
  return invoke("live_locate", { key: playerKey(player), positions: player.positions, attributes: player.attributes, uid: player.uid });
}

async function applyPerson(form) {
  const edit = personEdit(form);
  form.apply.disabled = true;
  form.apply.textContent = text.applying;
  try {
    const added = await locatedRelations(edit.added);
    await invoke("live_person_apply", { edit: { ...edit, added, person: form.subject.person, key: form.subject.key, name: form.subject.name } });
  } catch (error) {
    form.apply.disabled = false;
    form.apply.textContent = text.apply;
    if (error?.code !== "live_no_room") throw error;
    notify(words.noRoom);
    return;
  }
  await refreshChanges();
  await showPerson(form.subject);
  notify(words.applied);
}

function showPersonForm(form) {
  const { live, subject } = form;
  const sections = [];
  for (const [name, keys] of Object.entries(PERSON_GROUPS)) {
    const known = keys.filter((key) => key in live.fields);
    if (known.length) sections.push(editGroup(words.groups[name], known.map((key) => fieldRow(form, key))));
  }
  sections.push(languagesSection(form));
  const groups = make("div", undefined, "groups person-groups");
  groups.append(...sections);

  form.apply = make("button", text.apply, "primary");
  form.apply.type = "button";
  form.apply.disabled = true;
  form.apply.addEventListener("click", () => applyPerson(form).catch(fail));
  const actions = make("div", undefined, "edit-actions");
  actions.append(form.apply, titleButton(text.cancel, subject.close));

  const title = make("div", undefined, "title");
  title.append(make("h1", subject.name));
  const buttons = make("div", undefined, "title-actions");
  const change = subject.change();
  if (change) buttons.append(titleButton(text.restoreOne, () => restore(change.address).catch(fail)));
  if (subject.trade && "contractEnd" in live.fields) buttons.append(titleButton(words.trade, subject.trade));
  title.append(buttons);
  const meta = subject.detail ? [make("p", subject.detail, "meta")] : [];
  el("detail").replaceChildren(title, ...meta, make("p", words.hint, "meta"), groups, relationsSection(form), ...(live.moves ? [movesSection(form)] : []), actions);
  el("detail").scrollTop = 0;
}

async function showPerson(subject) {
  const turn = ++personTurn;
  const live = await invoke("live_person", { person: subject.person });
  if (turn !== personTurn) return;
  const form = {
    subject,
    live,
    fields: new Map(),
    moves: new Set(live.moves ?? []),
    skills: live.skills.map((skill) => ({ ...skill })),
    relations: live.relations.map((relation) => ({ ...relation, shown: relation.level })),
    added: [],
  };
  // Keeps a new search from replacing the form, like an open editor does.
  editing = {
    reopen: () => showPerson(subject).catch(fail),
    changed: () => {
      const edit = personEdit(form);
      form.apply.disabled = !edit || personEditIsEmpty(edit);
    },
  };
  notify(null);
  showPersonForm(form);
}

async function openPerson(player) {
  notify(text.locating);
  const live = await locatePlayer(player);
  const close = () => {
    editing = null;
    notify(null);
    showPlayer(player);
  };
  const person = { address: live.address, uid: player.uid, player: true };
  await showPerson({ person, key: playerKey(player), name: player.name, detail: clubText(player), close, change: () => changeOf(player) });
}

function jobName(code) {
  return code === null ? null : words.jobs[code] ?? words.job(code);
}

/** The staff of a club, each of whom can be chosen. */
async function loadStaff(club, area, choose) {
  const turn = ++personTurn;
  area.replaceChildren(make("p", words.loading, "meta"));
  let members;
  try {
    members = await invoke("live_staff", { team: club.team });
    await refreshChanges();
  } catch (error) {
    if (turn === personTurn) area.replaceChildren();
    throw error;
  }
  if (turn !== personTurn) return;
  const rows = members.map((member) => {
    const row = make("button", undefined, "row");
    row.type = "button";
    const name = member.name ?? words.unknownName;
    const detail = [jobName(member.job), clubLabel(club)].filter(Boolean).join(", ");
    row.append(make("span", name), make("span", jobName(member.job) ?? ""));
    const person = { address: member.address, uid: member.uid, player: false };
    row.addEventListener("click", () => choose({ person, name, detail }));
    return row;
  });
  const team = make("p", clubLabel(club), "meta");
  area.replaceChildren(team, ...(rows.length ? rows : [make("p", words.staffEmpty, "meta")]));
}

function openStaffMember(member) {
  const change = () => [...changes.values()].find((known) => known.staff && known.uid === member.person.uid);
  notify(words.loading);
  showPerson({ ...member, key: "", close: openStaff, change, trade: () => openTrade(member) }).catch(fail);
}

function openTrade(member) {
  clubScreen({
    title: words.tradeTitle(member.name),
    hint: words.tradeHint,
    first: null,
    reopen: () => openStaffMember(member),
    load: (club, area) => loadStaff(club, area, (other) => confirmTrade(member, other)),
  });
}

function confirmTrade(member, other) {
  const lines = [member, other].map(({ name, detail }) => make("p", `${name}: ${detail}`));
  const apply = make("button", text.apply, "primary");
  apply.type = "button";
  apply.addEventListener("click", async () => {
    apply.disabled = true;
    apply.textContent = text.applying;
    try {
      const request = { name: member.name, person: member.person, other_name: other.name, other: other.person };
      await invoke("live_staff_swap", { request });
      await refreshChanges();
      openStaff();
      notify(words.traded);
    } catch (error) {
      apply.disabled = false;
      apply.textContent = text.apply;
      fail(error);
    }
  });
  const actions = make("div", undefined, "edit-actions");
  actions.append(apply, titleButton(text.cancel, () => openTrade(member)));
  el("detail").replaceChildren(make("h1", words.tradeRoute(member.name, other.name)), ...lines, make("p", words.hint, "meta"), actions);
  el("detail").scrollTop = 0;
}

function openStaff() {
  clubScreen({
    title: words.staff,
    hint: words.staffHint,
    first: staffClub ?? currentPlayer?.club,
    reopen: openStaff,
    load: (club, area) => {
      staffClub = club.name;
      return loadStaff(club, area, openStaffMember);
    },
  });
}
