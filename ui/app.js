const TEXT = {
  pt: {
    search: "Pesquisar jogadores",
    filters: "Filtros",
    gender: "Género",
    genders: { male: "Masculino", female: "Feminino", all: "Todos" },
    club: "Clube",
    liveStart: "Abrir FM27 com editor",
    liveWaiting: "A abrir o FM27…",
    liveOn: "Editor ligado",
    edit: "Editar",
    transfer: "Transferir",
    squad: "Plantel",
    squadClub: "Clube",
    squadHint: "Grava uma cópia da carreira antes e deixa o jogo parado num ecrã, sem avançar dias. Podes mudar números e inscrições em qualquer altura, mesmo fora dos prazos, e o estado dos jogadores.",
    stateCondition: "Condição %",
    stateSharpness: "Ritmo %",
    stateMorale: "Moral (1–20)",
    stateInjured: "Lesão",
    stateBanned: "Castigo",
    stateUnhappy: "Queixas",
    stateTeam: "Toda a equipa:",
    stateHeal: "Curar lesões",
    stateUnban: "Tirar castigos",
    stateCalm: "Resolver queixas",
    stateHappy: "Moral no máximo",
    stateFit: "Condição e ritmo a 100%",
    stateFrozen: "Congelar",
    stateFreezeAll: "Congelar atributos",
    stateThawAll: "Descongelar atributos",
    freezeHint: "Congelar mantém os atributos e a capacidade atual como estão. Só funciona enquanto esta app estiver aberta.",
    freezeLost: (names) => `Deixaram de estar congelados, porque o jogo ou a carreira foi aberta de novo: ${names}. Retoma só se tiveres aberta a mesma carreira.`,
    freezeResume: "Retomar",
    freezeForget: "Esquecer",
    squadLoading: "A ler o plantel no jogo…",
    squadEmpty: "Este clube não tem jogadores no jogo.",
    squadNoGroups: "Este clube não tem competições com inscrição neste momento.",
    squadPlayer: "Jogador",
    squadNumber: "Número",
    squadOtherTeam: "outra equipa do clube",
    squadApplied: "Plantel alterado no jogo. Sai do ecrã e volta a entrar para o veres. Se já tinhas aberto as inscrições, a lista pode só atualizar depois de gravares e voltares a carregar a carreira.",
    squadChanges: (count) => (count === 1 ? "1 jogador alterado" : `${count} jogadores alterados`),
    numberTaken: (number, name) => `O ${number} é de ${name}.`,
    tradeNumbers: "Trocar os dois",
    overLimit: (group, limit) => `${group}: mais de ${limit} inscritos. O jogo pode não aceitar esta lista.`,
    registerIn: (name, group) => `${name}: inscrito em ${group}`,
    squadGroups: {
      0: "UEFA",
      2: "CONMEBOL",
      3: "Champions Asiática Elite",
      8: "Competições nacionais",
      9: "Champions Asiática Dois",
      10: "Challenge League Asiática",
      18: "África",
      23: "CONCACAF",
      27: "Mundial de Clubes",
      43: "Champions Feminina",
      44: "Taça Intercontinental",
      45: "CONCACAF Feminina",
      46: "Champions Asiática Feminina",
      47: "Champions Africana Feminina",
      48: "Taça da Europa Feminina",
      49: "Libertadores Feminina",
      50: "Taça dos Campeões Feminina da FIFA",
    },
    transferTo: "Clube de destino",
    transferRoute: (from, to) => `${from} → ${to ?? "…"}`,
    transferHint: "Grava uma cópia da carreira antes e deixa o jogo parado num ecrã, sem avançar dias. O contrato mantém-se e podes editá-lo depois. O valor sai do saldo do novo clube, que pode ficar negativo, e entra no do clube a que o jogador pertence. Um empréstimo termina e um acordo com outro clube é anulado. O jogo não cria notícia nem histórico. Se o jogador sai do teu clube, revê a tática.",
    transferFreeHint: "Grava uma cópia da carreira antes e deixa o jogo parado num ecrã, sem avançar dias. O jogador assina por dois anos com um salário normal no plantel, que podes editar depois. O contrato vem de um amador de um clube pequeno, que fica sem clube.",
    transferUntested: "Experimental: ninguém testou transferências no macOS. Podem fechar o jogo ou estragar a carreira.",
    transferFee: (label) => `${label} (opcional)`,
    transferFeeName: "Valor pago ao clube",
    releasedPlayer: (name) => ` ${name} ficou sem clube.`,
    transferring: "A transferir…",
    transferred: (club) => `Transferido para ${club}. Avança um dia para o veres no jogo.`,
    apply: "Aplicar no jogo",
    applying: "A aplicar…",
    applied: "Alterações aplicadas. Avança um dia para as veres no jogo.",
    restoreOne: "Repor original",
    restoreAll: (count) => `Repor todos (${count})`,
    restoring: "A repor…",
    restored: "Valores originais repostos. Avança um dia para os veres e grava outra vez.",
    restoreFailed: (count) => (count === 1 ? "Uma pessoa não foi reposta, porque os valores mudaram no jogo." : `${count} pessoas não foram repostas, porque os valores mudaram no jogo.`),
    cancel: "Cancelar",
    locating: "A procurar o jogador no jogo…",
    recommended: (value) => `Recomendada: ${value}`,
    useRecommended: "Usar",
    positionsGroup: "Posições",
    contractGroup: "Contrato",
    wage: "Salário semanal",
    contractStart: "Data de início",
    contractEnd: "Data de fim",
    joined: "No clube desde",
    squadStatus: "Estatuto no plantel",
    statuses: {
      1: "Estrela",
      2: "Jogador Importante",
      3: "Titular Regular",
      4: "Jogador de Plantel",
      5: "Arma Secreta",
      7: "Jogador Secundário",
      9: "Reserva de Emergência",
      10: "Promessa em Ascensão",
      11: "Promessa de Futuro",
      13: "Jogador Jovem",
      14: "Titular da Equipa B",
      15: "Guarda-redes Titular",
      16: "Guarda-redes de Taças",
      17: "Guarda-redes de Taças Nacionais",
      20: "Guarda-redes Suplente",
      21: "Guarda-redes Reserva de Emergência",
      22: "Jogador Excedentário",
    },
    contractType: "Tipo de contrato",
    contractTypes: { 0: "Contrato Part-time", 1: "Contrato Profissional", 3: "Contrato de Formação" },
    code: (code) => `Código ${code}`,
    clausesGroup: "Prémios e cláusulas",
    clauseKind: (kind) => `Tipo ${kind}`,
    addClause: "Adicionar",
    clauses: {
      0: "Cláusula de Rescisão",
      1: "Cláusula de Dispensa por Despromoção",
      2: "Cláusula de Dispensa por Falhar Promoção",
      3: "Aumento Salarial Anual",
      4: "Aumento salarial por promoção",
      5: "Redução salarial por despromoção",
      8: "Percentagem de Comissão de Venda",
      10: "Prémio de Golo após atingir Marca na Época",
      11: "Extensão de 1 Ano Após Jogos na Liga (Última Época)",
      12: "Cláusula de Igualdade Com o Mais Bem Pago",
      13: "Salário após alcançar os jogos da liga de clube",
      14: "Aumento salarial por subida à Divisão de Topo",
      15: "Redução salarial por descida da Divisão de Topo",
      16: "Cláusula de Rescisão (Clubes Estrangeiros)",
      32: "Bónus por Presença",
      33: "Bónus por Golo marcado",
      34: "Jogo sem sofrer Golos",
      37: "Prémio Por Internacionalização",
      38: "Bónus de Suplente Não Utilizado",
      39: "Prémio por assistências",
      40: "Bónus de Época Por Assistências",
    },
    units: { percent: "%", goals: "golos", assists: "assistências", games: "jogos" },
    noClauses: "Sem bónus nem cláusulas.",
    noEnd: "Sem data de fim",
    contractUnavailable: "O contrato deste jogador não está disponível no editor.",
    more: "Carregar mais",
    addCondition: "Adicionar atributo",
    sortBy: "Ordenar por",
    highFirst: "Maior primeiro",
    lowFirst: "Menor primeiro",
    clear: "Limpar",
    remove: "Remover",
    amount: "Valor",
    atLeast: "Pelo menos",
    atMost: "No máximo",
    general: "Geral",
    stats: { current: "Capacidade atual", potential: "Potencial", age: "Idade", value: "Valor estimado (M €)", height: "Altura (cm)", wage: "Salário semanal (mil €)", name: "Nome" },
    facts: { club: "Clube", nation: "Nacionalidade", age: "Idade", height: "Altura", positions: "Posições", joined: "No clube desde", contract: "Contrato até", wage: "Salário semanal" },
    noClub: "Sem clube",
    years: (age) => `${age} anos`,
    count: (shown, total) => (total > shown ? `${shown} de ${total.toLocaleString("pt-PT")} jogadores` : `${total.toLocaleString("pt-PT")} jogadores`),
    otherFile: "Outro ficheiro…",
    chooseSave: "Escolher save…",
    kinds: { latest: "último", auto: "automático", backup: "cópia de segurança" },
    unrecognised: "não reconhecido",
    create: "Mostrar atributos",
    alreadyVisible: "Atributos visíveis",
    creating: "A criar cópia…",
    loading: "A ler jogadores…",
    noSave: "Escolhe um save do FM27.",
    noPlayers: "Nenhum jogador encontrado.",
    gameOpen: "Grava e fecha o FM27 primeiro.",
    untested: "Versão do jogo não testada.",
    current: "atual",
    potential: "potencial",
    value: (amount) => `Valor estimado ${amount}`,
    notForSale: "Não está à venda",
    noValue: "Sem valor definido",
    groups: { technical: "Técnicos", goalkeeping: "Guarda-redes", mental: "Mentais", physical: "Físicos", hidden: "Ocultos (estimado)", personality: "Personalidade (estimado)", feet: "Pés" },
    positions: ["GR", "L", "D (E)", "D (C)", "D (D)", "MDC", "M (E)", "M (C)", "M (D)", "MO (E)", "MO (C)", "MO (D)", "PL", "DA (E)", "DA (D)"],
    attributes: { 0: "Cruzamentos", 1: "Finta", 2: "Finalização", 3: "Cabeceamento", 4: "Remates de Longe", 5: "Marcação", 6: "Sem Bola", 7: "Passe", 8: "Penáltis", 9: "Desarme", 10: "Visão de Jogo", 11: "Jogo de Mãos", 12: "Alcance Aéreo", 13: "Comando de Área", 14: "Comunicação", 15: "Pontapé", 16: "Lançamentos", 17: "Antecipação", 18: "Decisões", 19: "Um Para Um", 20: "Posicionamento", 21: "Reflexos", 22: "Primeiro Toque", 23: "Técnica", 24: "Esquerdo", 25: "Direito", 26: "Imprevisibilidade", 27: "Cantos", 28: "Trabalho de Equipa", 29: "Índice de Trabalho", 30: "Lançamentos Longos", 31: "Excentricidade", 32: "Saídas (estimado)", 33: "Socar (estimado)", 34: "Aceleração", 35: "Livres", 36: "Força", 37: "Resistência", 38: "Velocidade", 39: "Impulsão", 40: "Liderança", 41: "Jogo Sujo", 42: "Equilíbrio", 43: "Bravura", 44: "Consistência", 45: "Agressividade", 46: "Agilidade", 47: "Jogos Importantes", 48: "Propensão a Lesões", 49: "Versatilidade", 50: "Aptidão Física", 51: "Determinação", 52: "Compostura", 53: "Concentração" },
    personality: ["Adaptabilidade", "Ambição", "Lealdade", "Pressão", "Profissionalismo", "Desportivismo", "Temperamento", "Controvérsia"],
    errors: {
      live_not_connected: "O editor não está ligado. Abre o FM27 pelo botão.",
      live_outdated: "Grava e fecha o FM27, e abre-o de novo pelo botão.",
      live_not_found: "Jogador não encontrado no jogo. Confirma se a carreira está carregada.",
      live_ambiguous: "Há mais do que um jogador parecido. Nada foi alterado.",
      live_changed: "Os valores mudaram no jogo. Nada foi alterado. Tenta outra vez.",
      live_game_open: "Fecha o FM27 para o abrir com o editor.",
      live_not_installed: "Não foi possível encontrar o FM27 ou o módulo do editor.",
      live_undo_failed: "Não foi possível guardar os valores originais. Nada foi alterado.",
      live_no_contract: "O jogo ainda liga este jogador a uma equipa, mas sem contrato. Nada foi alterado.",
      live_on_loan: "Não foi possível encontrar o clube que emprestou este jogador. Nada foi alterado.",
      live_no_amateur: "Não há um contrato que este jogador livre possa usar. Nada foi alterado.",
      live_bad_fee: "Esse valor não é possível para estes clubes. Nada foi alterado.",
      live_other_gender: "Esse clube não é do mesmo género do jogador. Nada foi alterado.",
      live_same_club: "O jogador já está nesse clube.",
      live_club_not_found: "Clube não encontrado no jogo. Confirma se a carreira aberta é a deste save.",
      live_already_related: "Essa pessoa ou esse clube já está nas relações. Nada foi alterado.",
      live_number_taken: "Esse número já é de outro jogador do clube. Nada foi alterado.",
      live_no_room: "O jogo ainda não tem espaço livre para esta alteração, o que é normal logo depois de carregar uma carreira. Carrega em Continuar no jogo, deixa avançar um pouco e tenta outra vez. Nada foi alterado.",
      live_cannot_pause: "Não foi possível parar o jogo para fazer a alteração. Nada foi alterado.",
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
    filters: "Filters",
    gender: "Gender",
    genders: { male: "Men", female: "Women", all: "All" },
    club: "Club",
    liveStart: "Open FM27 with editor",
    liveWaiting: "Opening FM27…",
    liveOn: "Editor connected",
    edit: "Edit",
    transfer: "Transfer",
    squad: "Squad",
    squadClub: "Club",
    squadHint: "Save a copy of the career first and leave the game on one screen, without advancing days. Numbers and registrations can be changed at any time, even outside the windows, and so can the state of the players.",
    stateCondition: "Condition %",
    stateSharpness: "Sharpness %",
    stateMorale: "Morale (1–20)",
    stateInjured: "Injury",
    stateBanned: "Ban",
    stateUnhappy: "Complaints",
    stateTeam: "Whole team:",
    stateHeal: "Heal injuries",
    stateUnban: "Remove bans",
    stateCalm: "Settle complaints",
    stateHappy: "Highest morale",
    stateFit: "Condition and sharpness at 100%",
    stateFrozen: "Freeze",
    stateFreezeAll: "Freeze attributes",
    stateThawAll: "Unfreeze attributes",
    freezeHint: "Freezing keeps the attributes and the current ability as they are. It only works while this app is open.",
    freezeLost: (names) => `No longer frozen, because the game or the career was opened again: ${names}. Resume only if the same career is open.`,
    freezeResume: "Resume",
    freezeForget: "Forget",
    squadLoading: "Reading the squad in the game…",
    squadEmpty: "This club has no players in the game.",
    squadNoGroups: "This club has no competitions with registration right now.",
    squadPlayer: "Player",
    squadNumber: "Number",
    squadOtherTeam: "another team of the club",
    squadApplied: "Squad changed in the game. Leave the screen and open it again to see it. If you had already opened the registrations, the list may only update after you save and load the career again.",
    squadChanges: (count) => (count === 1 ? "1 player changed" : `${count} players changed`),
    numberTaken: (number, name) => `${number} belongs to ${name}.`,
    tradeNumbers: "Swap them",
    overLimit: (group, limit) => `${group}: more than ${limit} registered. The game may not accept this list.`,
    registerIn: (name, group) => `${name}: registered for ${group}`,
    squadGroups: {
      0: "UEFA",
      2: "CONMEBOL",
      3: "AFC Champions League Elite",
      8: "Domestic competitions",
      9: "AFC Champions League Two",
      10: "AFC Challenge League",
      18: "Africa",
      23: "CONCACAF",
      27: "Club World Cup",
      43: "Women's Champions League",
      44: "Intercontinental Cup",
      45: "CONCACAF Women",
      46: "AFC Women's Champions League",
      47: "CAF Women's Champions League",
      48: "Women's Europa Cup",
      49: "Copa Libertadores Femenina",
      50: "FIFA Women's Champions Cup",
    },
    transferTo: "New club",
    transferRoute: (from, to) => `${from} → ${to ?? "…"}`,
    transferHint: "Save a copy of the career first and leave the game on one screen, without advancing days. The contract stays and can be edited afterwards. The fee leaves the new club's balance, which can go negative, and goes to the club that owns the player. A loan ends and an agreement with another club is cancelled. The game adds no news or history. If the player leaves your club, check your tactics.",
    transferFreeHint: "Save a copy of the career first and leave the game on one screen, without advancing days. The player signs for two years on a normal wage for the squad, which can be edited afterwards. The contract comes from an amateur at a small club, who is left without one.",
    transferUntested: "Experimental: nobody has tested transfers on macOS. They may close the game or damage the career.",
    transferFee: (label) => `${label} (optional)`,
    transferFeeName: "Fee paid to the club",
    releasedPlayer: (name) => ` ${name} is now without a club.`,
    transferring: "Transferring…",
    transferred: (club) => `Transferred to ${club}. Advance one day to see it in the game.`,
    apply: "Apply in game",
    applying: "Applying…",
    applied: "Changes applied. Advance one day to see them in the game.",
    restoreOne: "Restore original",
    restoreAll: (count) => `Restore all (${count})`,
    restoring: "Restoring…",
    restored: "Original values restored. Advance one day to see them, then save again.",
    restoreFailed: (count) => (count === 1 ? "One person was not restored, because the values changed in the game." : `${count} people were not restored, because the values changed in the game.`),
    cancel: "Cancel",
    locating: "Finding the player in the game…",
    recommended: (value) => `Recommended: ${value}`,
    useRecommended: "Use",
    positionsGroup: "Positions",
    contractGroup: "Contract",
    wage: "Weekly wage",
    contractStart: "Start date",
    contractEnd: "End date",
    joined: "Joined club",
    squadStatus: "Squad status",
    statuses: {
      1: "Star Player",
      2: "Important Player",
      3: "Regular Starter",
      4: "Squad Player",
      5: "Impact Sub",
      7: "Fringe Player",
      9: "Emergency Backup",
      10: "Hot Prospect",
      11: "Future Prospect",
      13: "Youngster",
      14: "B Team Regular",
      15: "First-Choice Goalkeeper",
      16: "Cup Goalkeeper",
      17: "Domestic Cup Goalkeeper",
      20: "Backup Goalkeeper",
      21: "Emergency Backup Goalkeeper",
      22: "Surplus to Requirements",
    },
    contractType: "Contract type",
    contractTypes: { 0: "Part-time contract", 1: "Professional contract", 3: "Youth contract" },
    code: (code) => `Code ${code}`,
    clausesGroup: "Bonuses and clauses",
    clauseKind: (kind) => `Type ${kind}`,
    addClause: "Add",
    clauses: {
      0: "Minimum Fee Release Clause",
      1: "Relegation Release Clause",
      2: "Non Promotion Release Clause",
      3: "Yearly Wage Rise",
      4: "Promotion Wage Rise",
      5: "Relegation Wage Drop",
      8: "Sell On Fee Percentage",
      10: "Seasonal Landmark Goal Bonus",
      11: "One-Year Extension After League Games (Final Season)",
      12: "Match Highest Earner Clause",
      13: "Wage After Reaching Club League Games",
      14: "Top Division Promotion Wage Rise",
      15: "Top Division Relegation Wage Drop",
      16: "Minimum Fee Release Clause (Foreign Clubs)",
      32: "Appearance Fee",
      33: "Goal Bonus",
      34: "Clean Sheet Bonus",
      37: "International Cap Bonus",
      38: "Unused Substitute Fee",
      39: "Assist Bonus",
      40: "Seasonal Landmark Assist Bonus",
    },
    units: { percent: "%", goals: "goals", assists: "assists", games: "games" },
    noClauses: "No bonuses or clauses.",
    noEnd: "No end date",
    contractUnavailable: "This player's contract is not available in the editor.",
    more: "Load more",
    addCondition: "Add attribute",
    sortBy: "Sort by",
    highFirst: "Highest first",
    lowFirst: "Lowest first",
    clear: "Clear",
    remove: "Remove",
    amount: "Value",
    atLeast: "At least",
    atMost: "At most",
    general: "General",
    stats: { current: "Current ability", potential: "Potential", age: "Age", value: "Estimated value (€M)", height: "Height (cm)", wage: "Weekly wage (€k)", name: "Name" },
    facts: { club: "Club", nation: "Nationality", age: "Age", height: "Height", positions: "Positions", joined: "Joined", contract: "Contract until", wage: "Weekly wage" },
    noClub: "No club",
    years: (age) => `${age}`,
    count: (shown, total) => (total > shown ? `${shown} of ${total.toLocaleString("en-GB")} players` : `${total.toLocaleString("en-GB")} players`),
    otherFile: "Other file…",
    chooseSave: "Choose save…",
    kinds: { latest: "latest", auto: "autosave", backup: "backup" },
    unrecognised: "not recognised",
    create: "Show attributes",
    alreadyVisible: "Attributes visible",
    creating: "Creating copy…",
    loading: "Reading players…",
    noSave: "Choose an FM27 save.",
    noPlayers: "No players found.",
    gameOpen: "Save and close FM27 first.",
    untested: "Untested game version.",
    current: "current",
    potential: "potential",
    value: (amount) => `Estimated value ${amount}`,
    notForSale: "Not for sale",
    noValue: "No value set",
    groups: { technical: "Technical", goalkeeping: "Goalkeeping", mental: "Mental", physical: "Physical", hidden: "Hidden (estimated)", personality: "Personality (estimated)", feet: "Feet" },
    positions: ["GK", "SW", "D (L)", "D (C)", "D (R)", "DM", "M (L)", "M (C)", "M (R)", "AM (L)", "AM (C)", "AM (R)", "ST", "WB (L)", "WB (R)"],
    attributes: { 0: "Crossing", 1: "Dribbling", 2: "Finishing", 3: "Heading", 4: "Long Shots", 5: "Marking", 6: "Off the Ball", 7: "Passing", 8: "Penalties", 9: "Tackling", 10: "Vision", 11: "Handling", 12: "Aerial Reach", 13: "Command of Area", 14: "Communication", 15: "Kicking", 16: "Throwing", 17: "Anticipation", 18: "Decisions", 19: "One on Ones", 20: "Positioning", 21: "Reflexes", 22: "First Touch", 23: "Technique", 24: "Left", 25: "Right", 26: "Flair", 27: "Corners", 28: "Teamwork", 29: "Work Rate", 30: "Long Throws", 31: "Eccentricity", 32: "Rushing Out (estimated)", 33: "Punching (estimated)", 34: "Acceleration", 35: "Free Kicks", 36: "Strength", 37: "Stamina", 38: "Pace", 39: "Jumping Reach", 40: "Leadership", 41: "Dirtiness", 42: "Balance", 43: "Bravery", 44: "Consistency", 45: "Aggression", 46: "Agility", 47: "Important Matches", 48: "Injury Proneness", 49: "Versatility", 50: "Natural Fitness", 51: "Determination", 52: "Composure", 53: "Concentration" },
    personality: ["Adaptability", "Ambition", "Loyalty", "Pressure", "Professionalism", "Sportsmanship", "Temperament", "Controversy"],
    errors: {
      live_not_connected: "The editor is not connected. Open FM27 with the button.",
      live_outdated: "Save and close FM27, then open it again with the button.",
      live_not_found: "Player not found in the game. Check that the career is loaded.",
      live_ambiguous: "More than one similar player found. Nothing was changed.",
      live_changed: "The values changed in the game. Nothing was changed. Try again.",
      live_game_open: "Close FM27 to open it with the editor.",
      live_not_installed: "FM27 or the editor module could not be found.",
      live_undo_failed: "The original values could not be stored. Nothing was changed.",
      live_no_contract: "The game still ties this player to a team, but without a contract. Nothing was changed.",
      live_on_loan: "The club that loaned this player out could not be found. Nothing was changed.",
      live_no_amateur: "There is no contract this free agent can use. Nothing was changed.",
      live_bad_fee: "That fee is not possible for these clubs. Nothing was changed.",
      live_other_gender: "That club is not of the player's gender. Nothing was changed.",
      live_same_club: "The player is already at that club.",
      live_club_not_found: "Club not found in the game. Check that the open career is the one in this save.",
      live_already_related: "That person or club is already in the relationships. Nothing was changed.",
      live_number_taken: "Another player at the club has that number. Nothing was changed.",
      live_no_room: "The game has no free room for this change yet, which is normal right after loading a career. Press Continue in the game, let it move on a little and try again. Nothing was changed.",
      live_cannot_pause: "The game could not be stopped for the change. Nothing was changed.",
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
const MID_VALUE = 10;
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

const STAT_PERSONALITY = 54;
const STAT_CURRENT = 62;
const STAT_POTENTIAL = 63;
const STAT_AGE = 64;
const STAT_VALUE = 65;
const STAT_HEIGHT = 66;
const STAT_WAGE = 67;
const STAT_NAME = 68;
const MAX_FEE = 2_000_000_000;
const MAX_CLUB_SUGGESTIONS = 20;
const MAX_SHIRT_NUMBER = 99;
const LIVE_POLL_MS = 3000;
const LIVE_POLL_ATTEMPTS = 60;
const MIN_ABILITY = 1;
const MAX_ABILITY = 200;
const SWEEPER_INDEX = 1;
const STAT_UNITS = { [STAT_VALUE]: 1000000, [STAT_WAGE]: 1000 };
const CENTIMETRES_PER_METRE = 100;
const SWEEPER_POSITION = 1;
const DEFAULT_CONDITION_VALUE = 15;
const PICK_FILE = "pick-file";
const GOALKEEPER_ONLY = [11, 12, 13, 14, 15, 16, 19, 21, 31, 32, 33];
const MAX_CLAUSE_VALUE = 4294967295;
const MAX_CLAUSE_PARAM = 32767;
const UNUSED_PARAM = -1;
const UNUSED_VALUE = 4294967295;
const DEFAULT_CLAUSE_PARAM = 10;
// Bonus and clause codes matched to the game's contract screen. `money` values
// are in pounds; `param` names what the second number counts.
const CLAUSES = {
  0: { money: true },
  1: { money: true },
  2: { money: true },
  3: { param: "percent" },
  4: { param: "percent" },
  5: { param: "percent" },
  8: { param: "percent" },
  10: { money: true, param: "goals" },
  11: { param: "games" },
  12: {},
  13: { money: true, param: "games" },
  14: { param: "percent" },
  15: { param: "percent" },
  16: { money: true },
  32: { money: true },
  33: { money: true },
  34: { money: true },
  37: { money: true },
  38: { money: true },
  39: { money: true },
  40: { money: true, param: "assists" },
};
const DAY_MS = 86400000;
const DEFAULT_GENDER = "male";

const lang = navigator.language.toLowerCase().startsWith("pt") ? "pt" : "en";
const text = TEXT[lang];
const { invoke } = window.__TAURI__.core;
const el = (id) => document.getElementById(id);
const moneyFormat = new Intl.NumberFormat(navigator.language, { style: "currency", currency: "EUR", notation: "compact", maximumFractionDigits: 1 });
const heightFormat = new Intl.NumberFormat(navigator.language, { minimumFractionDigits: 2, maximumFractionDigits: 2 });
const calendarFormat = new Intl.DateTimeFormat(navigator.language, { dateStyle: "short", timeZone: "UTC" });
const dateFormat = new Intl.DateTimeFormat(navigator.language, { dateStyle: "short", timeStyle: "short" });

let save = null;
let saves = [];
let pickedSaves = [];
let busy = false;
let searchFrame = 0;
let searchTurn = 0;
let shownPlayers = 0;
let clubs = [];
let destinations = [];
let transfersUntested = false;
let squadsSupported = false;
// The club last opened in the squad screen.
let squadClub = null;
let squadTurn = 0;
// Euros per pound in the open save, when known.
let euroRate = null;
let liveConnected = false;
let liveSupported = null;
let changes = new Map();
let currentPlayer = null;
let editing = null;
// Clubs before a transfer made here, to show again when it is undone.
const originalClubs = new Map();
let recommendFrame = 0;
let recommendTurn = 0;
let gender = DEFAULT_GENDER;
let positions = new Set();
let conditions = [];
let sortStat = STAT_CURRENT;
let descending = true;

function make(tag, content, className) {
  const node = document.createElement(tag);
  if (content !== undefined) node.textContent = content;
  if (className) node.className = className;
  return node;
}

function errorMessage(error) {
  return text.errors[error?.code] ?? text.errors.io;
}

function valueClass(value) {
  if (value === null || !(value >= 1 && value <= MAX_VALUE)) return undefined;
  if (value >= HIGH_VALUE) return "high";
  return value >= MID_VALUE ? "mid" : undefined;
}

function stat(label, value) {
  const row = make("div", undefined, "stat");
  const known = value >= 1 && value <= MAX_VALUE;
  row.append(make("span", label), make("b", known ? value : "–", valueClass(value)));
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

function dateText(date) {
  return date ? calendarFormat.format(new Date(Date.UTC(date.year, 0, date.day))) : "–";
}

function fact(label, value) {
  const row = make("div", undefined, "fact");
  const shown = make("b", value ?? "–");
  shown.title = value ?? "";
  row.append(make("span", label), shown);
  return row;
}

function clubText(player) {
  return player.club ?? (player.freeAgent ? text.noClub : null);
}

function heightText(player) {
  return player.heightCm ? `${heightFormat.format(player.heightCm / CENTIMETRES_PER_METRE)} m` : null;
}

function wageText(player) {
  return player.wageEuros === null ? null : moneyFormat.format(player.wageEuros);
}

function playerFacts(player, positions) {
  const facts = make("div", undefined, "facts");
  facts.append(
    fact(text.facts.club, clubText(player)),
    fact(text.facts.nation, player.nation),
    fact(text.facts.age, text.years(player.age)),
    fact(text.facts.height, heightText(player)),
    fact(text.facts.positions, positions),
    fact(text.facts.joined, dateText(player.joined)),
    fact(text.facts.contract, dateText(player.contractEnd)),
    fact(text.facts.wage, wageText(player))
  );
  return facts;
}

function playerKey(player) {
  const { name, birthDate, nation, heightCm } = player;
  return [name, birthDate.year, birthDate.day, nation, heightCm].join("|");
}

function titleButton(label, onClick) {
  const button = make("button", label, "link");
  button.type = "button";
  button.addEventListener("click", onClick);
  return button;
}

// A changed height or birth date gives the player another key in later saves.
function changeOf(player) {
  return changes.get(playerKey(player)) ?? [...changes.values()].find((change) => !change.staff && player.uid !== null && change.uid === player.uid);
}

function playerTitle(player) {
  const title = make("div", undefined, "title");
  title.append(make("h1", player.name));
  if (liveConnected) {
    const actions = make("div", undefined, "title-actions");
    const change = changeOf(player);
    if (change) actions.append(titleButton(text.restoreOne, () => restore(change.address).catch(fail)));
    actions.append(titleButton(text.transfer, () => openTransfer(player)));
    if (squadsSupported && player.uid !== null) actions.append(titleButton(words.open, () => openPerson(player).catch(fail)));
    actions.append(titleButton(text.edit, () => openEditor(player).catch(fail)));
    title.append(actions);
  }
  return title;
}

function showPlayer(player) {
  currentPlayer = player;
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
    playerTitle(player),
    make("p", `${player.currentAbility} ${text.current}, ${player.potentialAbility} ${text.potential}`, "meta abilities"),
    make("p", valueText(player), "meta value"),
    playerFacts(player, positions),
    groups
  );
}

function selectRow(row, player) {
  document.querySelector(".row[aria-current]")?.removeAttribute("aria-current");
  row.setAttribute("aria-current", "true");
  editing = null;
  showPlayer(player);
}

function validNumber(value, min, max) {
  return Number.isInteger(value) && value >= min && value <= max;
}

function paintValue(input, value) {
  const name = valueClass(value);
  input.classList.toggle("high", name === "high");
  input.classList.toggle("mid", name === "mid");
}

function editInput(value, min, max, label, onChange, coloured = false) {
  const input = make("input", undefined, "edit-input");
  input.type = "number";
  input.min = min;
  input.max = max;
  input.value = value;
  input.setAttribute("aria-label", label);
  if (coloured) paintValue(input, value);
  input.addEventListener("input", () => {
    const number = Number(input.value);
    const valid = input.value !== "" && validNumber(number, min, max);
    input.classList.toggle("invalid", !valid);
    input.classList.toggle("changed", valid && number !== value);
    if (coloured) paintValue(input, valid ? number : null);
    onChange(valid ? number : null);
    editChanged();
  });
  return input;
}

function editRow(label, input) {
  const row = make("label", undefined, "edit-stat");
  row.append(make("span", label), input);
  return row;
}

function editGroup(title, rows) {
  const section = make("section");
  section.append(make("h2", title), ...rows);
  return section;
}

function attributeRows(indexes) {
  return [...indexes]
    .map((i) => [text.attributes[i], i])
    .sort((a, b) => a[0].localeCompare(b[0], lang))
    .map(([label, i]) =>
      editRow(label, editInput(Math.round(editing.live.attributes[i] / ATTRIBUTE_SCALE), 1, MAX_VALUE, label, (value) => {
        editing.shown[i] = value;
      }, true))
    );
}

function positionRows() {
  return text.positions
    .map((label, i) => [label, i])
    .filter(([, i]) => i !== SWEEPER_INDEX)
    .map(([label, i]) =>
      editRow(label, editInput(editing.live.positions[i], 1, MAX_VALUE, label, (value) => {
        editing.positions[i] = value;
      }))
    );
}

function dateInputValue(date) {
  return new Date(Date.UTC(date.year, 0, date.day)).toISOString().slice(0, 10);
}

function gameDate(value) {
  const time = Date.parse(`${value}T00:00:00Z`);
  if (!value || Number.isNaN(time)) return null;
  const year = new Date(time).getUTCFullYear();
  return { year, day: Math.round((time - Date.UTC(year, 0, 1)) / DAY_MS) + 1 };
}

function sameDate(a, b) {
  return a !== null && b !== null && a.year === b.year && a.day === b.day;
}

function dateField(label, value, onChange) {
  const input = make("input", undefined, "edit-input edit-date");
  input.type = "date";
  input.value = dateInputValue(value);
  input.setAttribute("aria-label", label);
  input.addEventListener("input", () => {
    const date = gameDate(input.value);
    input.classList.toggle("invalid", date === null);
    input.classList.toggle("changed", date !== null && !sameDate(date, value));
    onChange(date);
    editChanged();
  });
  return editRow(label, input);
}

// The game keeps money in pounds; the editor shows euros when the rate is known.
function moneyInput(contract, pounds, label, onChange) {
  const { rate } = contract;
  const shown = rate ? Math.round(pounds * rate) : pounds;
  const input = editInput(shown, 0, MAX_CLAUSE_VALUE, label, (value) => {
    if (value === null) onChange(null);
    else onChange(value === shown ? pounds : rate ? Math.round(value / rate) : value);
  });
  input.classList.add("edit-wide");
  return input;
}

function moneyLabel(contract, label) {
  return `${label} (${contract.rate ? "€" : "£"})`;
}

function statusField(contract) {
  const { status } = contract.live;
  const select = make("select", undefined, "edit-input edit-select");
  select.setAttribute("aria-label", text.squadStatus);
  const codes = Object.keys(text.statuses).map(Number);
  if (!codes.includes(status)) codes.push(status);
  for (const code of codes) {
    select.append(new Option(text.statuses[code] ?? text.code(code), code, false, code === status));
  }
  select.addEventListener("change", () => {
    contract.status = Number(select.value);
    select.classList.toggle("changed", contract.status !== status);
    editChanged();
  });
  return editRow(text.squadStatus, select);
}

function clauseName(kind) {
  return text.clauses[kind] ?? text.clauseKind(kind);
}

function paramInput(clause, unit, label) {
  const input = editInput(clause.param, 0, MAX_CLAUSE_PARAM, label, (number) => {
    clause.param = number;
  });
  const field = make("span", undefined, "clause-param");
  field.append(input, make("span", text.units[unit] ?? ""));
  return field;
}

function clauseRow(contract, clause, rerender) {
  const row = make("div", undefined, "edit-stat clause-row");
  const name = clauseName(clause.kind);
  const known = CLAUSES[clause.kind];
  const fields = make("span", undefined, "clause-fields");
  if (clause.param !== UNUSED_PARAM) fields.append(paramInput(clause, known?.param, name));
  if (clause.value !== UNUSED_VALUE) {
    const onChange = (number) => {
      clause.value = number;
    };
    fields.append(known?.money
      ? moneyInput(contract, clause.value, name, onChange)
      : editInput(clause.value, 0, MAX_CLAUSE_VALUE, name, onChange));
  }
  const remove = make("button", text.remove, "link");
  remove.type = "button";
  remove.addEventListener("click", () => {
    contract.clauses = contract.clauses.filter((other) => other !== clause);
    rerender();
    editChanged();
  });
  fields.append(remove);
  row.append(make("span", name), fields);
  return row;
}

function newClause(kind) {
  const known = CLAUSES[kind];
  return {
    kind,
    param: known.param ? DEFAULT_CLAUSE_PARAM : UNUSED_PARAM,
    value: known.money ? 0 : UNUSED_VALUE,
  };
}

// Shown only when the game left room in the list: the editor never makes room.
function addClauseRow(contract, rerender) {
  const row = make("div", undefined, "edit-stat clause-row");
  const select = make("select", undefined, "edit-input edit-select");
  select.setAttribute("aria-label", text.addClause);
  const kinds = Object.keys(CLAUSES).map(Number).sort((a, b) => clauseName(a).localeCompare(clauseName(b), lang));
  select.append(...kinds.map((kind) => new Option(clauseName(kind), kind)));
  const add = make("button", text.addClause, "link");
  add.type = "button";
  add.addEventListener("click", () => {
    contract.clauses = [...contract.clauses, newClause(Number(select.value))];
    rerender();
    editChanged();
  });
  row.append(select, add);
  return row;
}

function contractRows(contract) {
  const rows = make("div");
  const { live } = contract;
  const render = () => {
    const clauses = contract.clauses.map((clause) => clauseRow(contract, clause, render));
    const room = contract.clauses.length < live.capacity;
    rows.replaceChildren(
      statusField(contract),
      editRow(text.contractType, make("span", text.contractTypes[live.kind] ?? text.code(live.kind))),
      editRow(moneyLabel(contract, text.wage), moneyInput(contract, live.wage, text.wage, (value) => {
        contract.wage = value;
      })),
      dateField(text.contractStart, live.start, (date) => {
        contract.start = date;
      }),
      live.end
        ? dateField(text.contractEnd, live.end, (date) => {
          contract.end = date;
        })
        : editRow(text.contractEnd, make("span", text.noEnd)),
      dateField(text.joined, live.joined, (date) => {
        contract.joined = date;
      }),
      make("h3", text.clausesGroup),
      ...(clauses.length ? clauses : [make("p", text.noClauses, "meta")]),
      ...(room ? [addClauseRow(contract, render)] : [])
    );
  };
  render();
  return rows;
}

function contractSection() {
  const section = make("section", undefined, "contract");
  section.append(make("h2", text.contractGroup));
  section.append(editing.contract ? contractRows(editing.contract) : make("p", text.contractUnavailable, "meta"));
  return section;
}

function contractIsValid(contract) {
  if (!contract) return true;
  const { live, wage, start, end, joined, clauses } = contract;
  const before = (a, b) => a.year < b.year || (a.year === b.year && a.day < b.day);
  const ends = live.end === null ? end === null : end !== null && before(start, end);
  const dates = start !== null && joined !== null && ends;
  return wage !== null && dates && clauses.every((clause) => clause.value !== null && clause.param !== null);
}

function contractValues(contract) {
  const { wage, start, end, joined, status, clauses } = contract;
  const copies = clauses.map(({ kind, param, value }) => ({ kind, param, value }));
  return { wage, start, end, joined, status, clauses: copies };
}

function editedAttributes() {
  return editing.shown.map((value, i) => {
    const raw = editing.live.attributes[i];
    return value === Math.round(raw / ATTRIBUTE_SCALE) ? raw : value * ATTRIBUTE_SCALE;
  });
}

function editIsValid() {
  if (!editing.shown) return false;
  const { shown, positions: ratings, current, potential } = editing;
  return shown.every((value) => value !== null)
    && ratings.every((value) => value !== null)
    && current !== null
    && potential !== null
    && current <= potential
    && contractIsValid(editing.contract);
}

async function updateRecommended() {
  if (!editing || !editIsValid()) return;
  const turn = ++recommendTurn;
  const value = await invoke("recommend_ability", {
    request: {
      baseAbility: editing.player.currentAbility,
      basePositions: editing.player.positions,
      baseAttributes: editing.player.attributes,
      positions: editing.positions,
      attributes: editedAttributes(),
    },
  });
  if (turn !== recommendTurn || !editing) return;
  editing.recommended = value;
  el("recommended").textContent = value === null ? "" : text.recommended(value);
  el("use-recommended").hidden = value === null;
}

function editChanged() {
  if (editing?.changed) {
    editing.changed();
    return;
  }
  el("apply").disabled = !editIsValid();
  cancelAnimationFrame(recommendFrame);
  recommendFrame = requestAnimationFrame(() => updateRecommended().catch(fail));
}

function abilityField(label, value, onChange) {
  const field = make("label");
  const input = editInput(value, MIN_ABILITY, MAX_ABILITY, label, onChange);
  field.append(make("span", label), input);
  return [field, input];
}

function showEditor() {
  const { player, live } = editing;
  const isGoalkeeper = live.positions[0] >= NATURAL_POSITION;
  const [currentField, currentInput] = abilityField(text.stats.current, live.currentAbility, (value) => {
    editing.current = value;
  });
  const [potentialField] = abilityField(text.stats.potential, live.potentialAbility, (value) => {
    editing.potential = value;
  });
  const recommended = make("span", "", "recommended");
  recommended.id = "recommended";
  const use = make("button", text.useRecommended, "link");
  use.type = "button";
  use.id = "use-recommended";
  use.hidden = true;
  use.addEventListener("click", () => {
    currentInput.value = editing.recommended;
    currentInput.dispatchEvent(new Event("input"));
  });
  const abilities = make("div", undefined, "edit-abilities");
  abilities.append(currentField, potentialField, recommended, use);

  const groups = make("div", undefined, "groups");
  groups.append(
    editGroup(text.groups[isGoalkeeper ? "goalkeeping" : "technical"], attributeRows(GROUPS[isGoalkeeper ? "goalkeeping" : "technical"])),
    editGroup(text.groups.mental, attributeRows(GROUPS.mental)),
    editGroup(text.groups.physical, attributeRows(GROUPS.physical)),
    editGroup(text.groups.hidden, attributeRows(GROUPS.hidden)),
    editGroup(text.groups.feet, attributeRows(GROUPS.feet)),
    editGroup(text.positionsGroup, positionRows())
  );

  const apply = make("button", text.apply, "primary");
  apply.type = "button";
  apply.id = "apply";
  apply.addEventListener("click", () => applyEdit().catch(fail));
  const cancel = make("button", text.cancel, "link");
  cancel.type = "button";
  cancel.addEventListener("click", () => {
    editing = null;
    notify(null);
    showPlayer(player);
  });
  const actions = make("div", undefined, "edit-actions");
  actions.append(apply, cancel);

  el("detail").replaceChildren(make("h1", player.name), abilities, contractSection(), groups, actions);
  el("detail").scrollTop = 0;
  updateRecommended().catch(fail);
}

async function openEditor(player) {
  notify(text.locating);
  const live = await invoke("live_locate", {
    key: playerKey(player),
    positions: player.positions,
    attributes: player.attributes,
    uid: player.uid,
  });
  notify(null);
  const contract = live.contract && {
    live: live.contract,
    rate: live.euroRate,
    ...contractValues(live.contract),
  };
  editing = {
    player,
    live,
    contract,
    shown: live.attributes.map((value) => Math.round(value / ATTRIBUTE_SCALE)),
    positions: [...live.positions],
    current: live.currentAbility,
    potential: live.potentialAbility,
    recommended: null,
  };
  showEditor();
}

async function applyEdit() {
  const { player, live } = editing;
  const attributes = editedAttributes();
  el("apply").disabled = true;
  el("apply").textContent = text.applying;
  try {
    await invoke("live_apply", {
      edit: {
        key: playerKey(player),
        name: player.name,
        address: live.address,
        uid: player.uid,
        before: [...live.positions, ...live.attributes],
        after: [...editing.positions, ...attributes],
        currentBefore: live.currentAbility,
        potentialBefore: live.potentialAbility,
        currentAfter: editing.current,
        potentialAfter: editing.potential,
        contract: editing.contract && {
          address: editing.contract.live.address,
          before: contractValues(editing.contract.live),
          after: contractValues(editing.contract),
        },
      },
    });
  } catch (error) {
    el("apply").textContent = text.apply;
    el("apply").disabled = false;
    throw error;
  }
  player.positions = [...editing.positions];
  player.attributes = attributes;
  player.currentAbility = editing.current;
  player.potentialAbility = editing.potential;
  if (editing.contract) {
    const { wage, end, rate } = editing.contract;
    if (end) player.contractEnd = end;
    player.wageEuros = rate ? Math.round(wage * rate) : player.wageEuros;
  }
  editing = null;
  await refreshChanges();
  showPlayer(player);
  notify(text.applied);
}

function clubSuggestions(names, typed) {
  const wanted = plainText(typed.trim());
  if (!wanted) return [];
  const matches = names.filter((name) => plainText(name).includes(wanted));
  // Names that start with what was typed come first.
  const rank = (name) => (plainText(name).startsWith(wanted) ? 0 : 1);
  return matches.sort((a, b) => rank(a) - rank(b)).slice(0, MAX_CLUB_SUGGESTIONS);
}

function closeTransfer(player) {
  editing = null;
  notify(null);
  showPlayer(player);
}

function openTransfer(player) {
  // Keeps a new search from replacing the form, like an open editor does.
  editing = { player };
  notify(null);
  const available = destinations.filter((club) => player.female === null || club.female === player.female);
  const from = clubText(player) ?? "–";
  const route = make("p", text.transferRoute(from), "meta");
  const list = make("datalist");
  list.id = "transfer-clubs";
  const input = make("input", undefined, "transfer-club");
  input.type = "search";
  input.autocomplete = "off";
  input.spellcheck = false;
  input.placeholder = text.transferTo;
  input.setAttribute("aria-label", text.transferTo);
  input.setAttribute("list", list.id);
  const fee = make("input", undefined, "transfer-club");
  fee.type = "number";
  fee.min = 0;
  fee.max = euroRate ? Math.floor(MAX_FEE * euroRate) : MAX_FEE;
  fee.step = 1;
  fee.placeholder = text.transferFee(moneyLabel({ rate: euroRate }, text.transferFeeName));
  fee.setAttribute("aria-label", fee.placeholder);
  fee.hidden = player.freeAgent;
  const apply = make("button", text.transfer, "primary");
  apply.type = "button";
  apply.disabled = true;
  const cancel = make("button", text.cancel, "link");
  cancel.type = "button";
  cancel.addEventListener("click", () => closeTransfer(player));

  let chosen = null;
  input.addEventListener("input", () => {
    const names = available.map((club) => club.name);
    list.replaceChildren(...clubSuggestions(names, input.value).map((name) => new Option("", name)));
    const typed = plainText(input.value.trim());
    chosen = available.find((club) => plainText(club.name) === typed) ?? null;
    route.textContent = text.transferRoute(from, chosen?.name);
    apply.disabled = chosen === null;
  });
  apply.addEventListener("click", async () => {
    const club = chosen;
    if (!fee.reportValidity()) return;
    const controls = [input, fee, apply, cancel];
    controls.forEach((control) => { control.disabled = true; });
    apply.textContent = text.transferring;
    try {
      const typed = Number(fee.value);
      await transferPlayer(player, club, euroRate ? Math.round(typed / euroRate) : typed);
    } catch (error) {
      controls.forEach((control) => { control.disabled = false; });
      apply.textContent = text.transfer;
      fail(error);
    }
  });

  const actions = make("div", undefined, "edit-actions");
  actions.append(apply, cancel);
  const hints = [player.freeAgent ? text.transferFreeHint : text.transferHint];
  if (transfersUntested) hints.unshift(text.transferUntested);
  el("detail").replaceChildren(make("h1", player.name), route, input, fee, list, ...hints.map((hint) => make("p", hint, "meta")), actions);
  el("detail").scrollTop = 0;
  input.focus();
}

async function transferPlayer(player, club, fee) {
  notify(text.locating);
  const key = playerKey(player);
  const live = await invoke("live_locate", { key, positions: player.positions, attributes: player.attributes, uid: player.uid });
  notify(text.transferring);
  const request = { key, name: player.name, address: live.address, team: club.team, fee, uid: player.uid };
  const { released } = await invoke("live_transfer", { request });
  const before = { club: player.club, freeAgent: player.freeAgent };
  originalClubs.set(key, originalClubs.get(key) ?? before);
  player.club = club.name;
  player.freeAgent = false;
  await refreshChanges();
  if (editing?.player === player) closeTransfer(player);
  notify(text.transferred(club.name) + (released ? text.releasedPlayer(released) : ""));
}

// What the form holds for one player, next to what the game has.
function squadDraft({ player, ...live }) {
  return {
    live,
    player,
    name: player?.name ?? live.name ?? "–",
    key: player ? playerKey(player) : `uid:${live.uid}`,
    number: live.number,
    registered: new Set(live.registered),
    state: live.state && { ...live.state },
    controls: {},
    frozen: live.frozen,
  };
}

function numberChanged(draft) {
  return draft.number !== draft.live.number;
}

function stateChanged({ state, live }) {
  return Boolean(state) && Object.keys(state).some((field) => state[field] !== live.state[field]);
}

function registrationChanges(draft, groups) {
  return groups
    .map(({ id }) => ({ group: id, registered: draft.registered.has(id) }))
    .filter(({ group: id, registered }) => registered !== draft.live.registered.includes(id));
}

function freezeEdits({ drafts }) {
  return drafts
    .filter((draft) => draft.frozen !== draft.live.frozen)
    .map(({ name, live, frozen }) => ({ name, address: live.address, uid: live.uid, frozen }));
}

function squadEdits({ drafts, groups }) {
  return drafts
    .map((draft) => ({ draft, registrations: registrationChanges(draft, groups) }))
    .filter(({ draft, registrations }) => numberChanged(draft) || stateChanged(draft) || registrations.length)
    .map(({ draft, registrations }) => ({
      key: draft.key,
      name: draft.name,
      address: draft.live.address,
      uid: draft.live.uid,
      number: numberChanged(draft) ? { before: draft.live.number, after: draft.number } : null,
      registrations,
      state: stateChanged(draft) ? { before: draft.live.state, after: draft.state } : null,
    }));
}

function numberHolder(drafts, draft) {
  if (draft.number === null || !numberChanged(draft)) return undefined;
  return drafts.find((other) => other !== draft && other.number === draft.number);
}

function groupName(id) {
  return text.squadGroups[id] ?? text.code(id);
}

// The other player gets the number this one has in the game. If someone else
// took it meanwhile, that player stays without one.
function tradeNumbers(drafts, draft, holder) {
  const free = !drafts.some((other) => other !== draft && other !== holder && other.number === draft.live.number);
  holder.number = free ? draft.live.number : null;
}

function showSquadState(form) {
  const { drafts, groups, notes, apply, counts } = form;
  const messages = [];
  let valid = true;
  for (const draft of drafts) {
    draft.freezeBox.checked = draft.frozen;
    if (!showPlayerState(draft)) valid = false;
    const { input } = draft;
    if (!input) continue;
    const holder = numberHolder(drafts, draft);
    if (document.activeElement !== input) input.value = draft.number ?? "";
    input.classList.toggle("changed", numberChanged(draft) && !draft.invalid);
    input.classList.toggle("invalid", Boolean(holder || draft.invalid));
    if (draft.invalid) valid = false;
    if (!holder) continue;
    valid = false;
    // Two players typed the same new number: only one of them can trade.
    const message = make("p", `${text.numberTaken(draft.number, holder.name)} `, "meta");
    if (!numberChanged(holder)) {
      message.append(titleButton(text.tradeNumbers, () => {
        tradeNumbers(drafts, draft, holder);
        showSquadState(form);
      }));
    }
    messages.push(message);
  }
  for (const { id, limit } of groups) {
    const count = drafts.filter((draft) => draft.registered.has(id)).length;
    const over = limit !== null && count > limit;
    counts.get(id).textContent = limit === null ? count : `${count}/${limit}`;
    counts.get(id).classList.toggle("over", over);
    if (over) messages.push(make("p", text.overLimit(groupName(id), limit), "meta"));
  }
  const edited = new Set([...squadEdits(form), ...freezeEdits(form)].map(({ uid }) => uid));
  if (edited.size) messages.push(make("p", text.squadChanges(edited.size), "meta"));
  notes.replaceChildren(...messages);
  apply.disabled = !valid || edited.size === 0;
}

function numberCell(form, draft) {
  const cell = make("td");
  if (!draft.live.canHaveNumber) {
    cell.textContent = "–";
    return cell;
  }
  const input = make("input", undefined, "edit-input");
  input.type = "number";
  input.min = 1;
  input.max = MAX_SHIRT_NUMBER;
  input.value = draft.number ?? "";
  input.setAttribute("aria-label", `${draft.name}: ${text.squadNumber}`);
  input.addEventListener("input", () => {
    const number = Number(input.value);
    draft.invalid = !input.validity.valid || (input.value !== "" && !validNumber(number, 1, MAX_SHIRT_NUMBER));
    if (!draft.invalid) draft.number = input.value === "" ? null : number;
    showSquadState(form);
  });
  draft.input = input;
  cell.append(input);
  return cell;
}

// Lowest and highest value of each number the editor accepts.
const STATE_NUMBERS = { condition: [10, 100], sharpness: [35, 100], morale: [1, 20] };
const STATE_MARKS = ["injured", "banned", "unhappy"];
const STATE_LABELS = {
  condition: "stateCondition",
  sharpness: "stateSharpness",
  morale: "stateMorale",
  injured: "stateInjured",
  banned: "stateBanned",
  unhappy: "stateUnhappy",
};
const STATE_FIELDS = Object.keys(STATE_LABELS);

function stateFieldValid({ state, live }, field) {
  const [min, max] = STATE_NUMBERS[field];
  return state[field] === live.state[field] || validNumber(state[field], min, max);
}

function showPlayerState(draft) {
  let valid = true;
  for (const [field, control] of Object.entries(draft.controls)) {
    const value = draft.state[field];
    if (control.type === "checkbox") {
      control.checked = value;
      continue;
    }
    const fieldValid = stateFieldValid(draft, field);
    if (document.activeElement !== control) control.value = value ?? "";
    control.classList.toggle("changed", fieldValid && value !== draft.live.state[field]);
    control.classList.toggle("invalid", !fieldValid);
    valid &&= fieldValid;
  }
  return valid;
}

function stateCell(form, draft, field) {
  const cell = make("td");
  const mark = STATE_MARKS.includes(field);
  // There is nothing to take away from a player without one.
  if (!draft.state || (mark && !draft.live.state[field])) {
    cell.textContent = mark && draft.state ? "" : "–";
    return cell;
  }
  const control = make("input", undefined, mark ? undefined : "edit-input");
  control.type = mark ? "checkbox" : "number";
  if (!mark) [control.min, control.max] = STATE_NUMBERS[field];
  control.setAttribute("aria-label", `${draft.name}: ${text[STATE_LABELS[field]]}`);
  control.addEventListener("input", () => {
    if (mark) draft.state[field] = control.checked;
    else draft.state[field] = control.value === "" ? null : Number(control.value);
    // Healing also rests the player, as in the game.
    if (field === "injured" && !control.checked) Object.assign(draft.state, { condition: 100, sharpness: 100 });
    showSquadState(form);
  });
  draft.controls[field] = control;
  cell.append(control);
  return cell;
}

function freezeCell(form, draft) {
  const [cell, box] = [make("td"), make("input")];
  box.type = "checkbox";
  box.setAttribute("aria-label", `${draft.name}: ${text.stateFrozen}`);
  box.addEventListener("change", () => {
    draft.frozen = box.checked;
    showSquadState(form);
  });
  draft.freezeBox = box;
  cell.append(box);
  return cell;
}

function lostFreezes(frozen, reload) {
  const lost = frozen.filter((player) => !player.active);
  if (!lost.length) return [];
  const area = make("p", `${text.freezeLost(lost.map(({ name }) => name).join(", "))} `, "meta");
  const run = (command) => () => invoke(command).then(reload).catch(fail);
  area.append(
    titleButton(text.freezeResume, run("live_freeze_resume")),
    " ",
    titleButton(text.freezeForget, run("live_freeze_forget")),
  );
  return [area];
}

function teamStateButtons(form) {
  const bar = make("div", undefined, "squad-state");
  const actions = [
    [text.stateHeal, ({ injured }) => injured && { injured: false, condition: 100, sharpness: 100 }],
    [text.stateUnban, () => ({ banned: false })],
    [text.stateCalm, () => ({ unhappy: false })],
    [text.stateHappy, () => ({ morale: STATE_NUMBERS.morale[1] })],
    [text.stateFit, () => ({ condition: 100, sharpness: 100 })],
  ];
  bar.append(make("span", text.stateTeam, "meta"));
  for (const [label, change] of actions) {
    bar.append(titleButton(label, () => {
      for (const { state } of form.drafts.filter((draft) => draft.live.inTeam && draft.state)) {
        Object.assign(state, change(state));
      }
      showSquadState(form);
    }));
  }
  for (const [label, frozen] of [[text.stateFreezeAll, true], [text.stateThawAll, false]]) {
    bar.append(titleButton(label, () => {
      for (const draft of form.drafts.filter(({ live }) => live.inTeam)) draft.frozen = frozen;
      showSquadState(form);
    }));
  }
  return bar;
}

function registrationCell(form, draft, id) {
  const cell = make("td");
  const box = make("input");
  box.type = "checkbox";
  box.checked = draft.registered.has(id);
  box.setAttribute("aria-label", text.registerIn(draft.name, groupName(id)));
  box.addEventListener("change", () => {
    if (box.checked) draft.registered.add(id);
    else draft.registered.delete(id);
    showSquadState(form);
  });
  cell.append(box);
  return cell;
}

function squadTable(form) {
  const table = make("table", undefined, "squad");
  const head = make("tr");
  head.append(make("th", text.squadPlayer), make("th", text.squadNumber));
  head.append(...STATE_FIELDS.map((field) => make("th", text[STATE_LABELS[field]])), make("th", text.stateFrozen));
  for (const { id } of form.groups) {
    const count = make("span", "", "squad-count");
    form.counts.set(id, count);
    const cell = make("th", groupName(id));
    cell.append(count);
    head.append(cell);
  }
  const rows = form.drafts.map((draft) => {
    const row = make("tr");
    const name = make("td", draft.name);
    if (!draft.live.inTeam) name.append(make("span", ` ${text.squadOtherTeam}`, "squad-note"));
    row.append(name, numberCell(form, draft), ...STATE_FIELDS.map((field) => stateCell(form, draft, field)), freezeCell(form, draft), ...form.groups.map(({ id }) => registrationCell(form, draft, id)));
    return row;
  });
  const [header, body] = [make("thead"), make("tbody")];
  header.append(head);
  body.append(...rows);
  table.append(header, body);
  return table;
}

function compareDrafts(a, b) {
  if (a.live.inTeam !== b.live.inTeam) return a.live.inTeam ? -1 : 1;
  const number = (draft) => draft.live.number ?? MAX_SHIRT_NUMBER + 1;
  return number(a) - number(b) || a.name.localeCompare(b.name, lang);
}

async function applySquad(club, form, area) {
  const controls = area.querySelectorAll("input, button");
  controls.forEach((control) => { control.disabled = true; });
  form.apply.textContent = text.applying;
  try {
    const [players, freezes] = [squadEdits(form), freezeEdits(form)];
    if (freezes.length) await invoke("live_freeze", { players: freezes });
    if (players.length) await invoke("live_squad_apply", { edit: { team: club.team, players } });
  } catch (error) {
    controls.forEach((control) => { control.disabled = false; });
    form.apply.textContent = text.apply;
    showSquadState(form);
    throw error;
  }
  await refreshChanges();
  await loadSquad(club, area);
  notify(text.squadApplied);
}

async function loadSquad(club, area) {
  const turn = ++squadTurn;
  area.replaceChildren(make("p", text.squadLoading, "meta"));
  let found;
  let frozen;
  try {
    found = await invoke("live_squad", { team: club.team });
    frozen = await invoke("live_frozen");
    await refreshChanges();
  } catch (error) {
    if (turn === squadTurn) area.replaceChildren();
    throw error;
  }
  if (turn !== squadTurn) return;
  const { players, groups } = found;
  if (!players.length) {
    area.replaceChildren(make("p", text.squadEmpty, "meta"));
    return;
  }
  const apply = make("button", text.apply, "primary");
  apply.type = "button";
  const form = { drafts: players.map(squadDraft).sort(compareDrafts), groups, apply, notes: make("div"), counts: new Map() };
  apply.addEventListener("click", () => applySquad(club, form, area).catch(fail));
  const body = make("div", undefined, "squad-body");
  const actions = make("div", undefined, "edit-actions squad-actions");
  actions.append(apply, form.notes);
  body.append(squadTable(form), actions);
  const empty = groups.length ? [] : [make("p", text.squadNoGroups, "meta")];
  area.replaceChildren(...lostFreezes(frozen, () => loadSquad(club, area)), teamStateButtons(form), make("p", text.freezeHint, "meta"), ...empty, body);
  showSquadState(form);
}

/** The name of a club, which says when it is a women's team. */
function clubLabel(club) {
  return club.female ? `${club.name} (${text.genders.female.toLowerCase()})` : club.name;
}

/** A screen for one club at a time, which the user finds by name. Other
    things with a name and an id can take the place of the clubs. */
function clubScreen({ title, hint, first, reopen, load, among = destinations, wanted = text.squadClub, above = [] }) {
  // Keeps a new search from replacing the screen, like an open editor does.
  editing = { reopen };
  document.querySelector(".row[aria-current]")?.removeAttribute("aria-current");
  notify(null);
  const list = make("datalist");
  list.id = "screen-clubs";
  const input = make("input", undefined, "transfer-club");
  input.type = "search";
  input.autocomplete = "off";
  input.spellcheck = false;
  input.placeholder = wanted;
  input.setAttribute("aria-label", wanted);
  input.setAttribute("list", list.id);
  const area = make("div");
  let shown = null;
  const choose = () => {
    const names = clubSuggestions(among.map((club) => club.name), input.value);
    list.replaceChildren(
      ...names.map((name) => {
        const named = among.filter((club) => club.name === name);
        return new Option(named.every((club) => club.female) ? clubLabel(named[0]) : "", name);
      }),
    );
    const typed = plainText(input.value.trim());
    const matches = among.filter((club) => plainText(club.name) === typed);
    const club = matches.find((match) => match.female === (gender === "female")) ?? matches[0];
    if (!club || club === shown) return;
    shown = club;
    load(club, area).catch((error) => {
      shown = null;
      fail(error);
    });
  };
  input.addEventListener("input", choose);
  el("detail").replaceChildren(make("h1", title), ...above, make("p", hint, "meta"), input, list, area);
  el("detail").scrollTop = 0;
  input.value = first ?? "";
  choose();
  if (!shown) input.focus();
}

function openSquad() {
  clubScreen({
    title: text.squad,
    hint: text.squadHint,
    first: squadClub ?? currentPlayer?.club,
    reopen: openSquad,
    load: (club, area) => {
      squadClub = club.name;
      return loadSquad(club, area);
    },
  });
}

function showChanges() {
  el("undo-all").textContent = text.restoreAll(changes.size);
  el("undo-all").hidden = changes.size === 0;
}

async function refreshChanges() {
  const list = liveConnected ? await invoke("live_changes") : [];
  changes = new Map(list.map((change) => [change.key, change]));
  showChanges();
}

function showRestored(restored) {
  for (const { key } of restored) {
    if (currentPlayer && key === playerKey(currentPlayer) && originalClubs.has(key)) {
      Object.assign(currentPlayer, originalClubs.get(key));
    }
    originalClubs.delete(key);
  }
  const shown = currentPlayer && restored.find((item) => item.key === playerKey(currentPlayer));
  if (shown) {
    currentPlayer.positions = shown.positions;
    currentPlayer.attributes = shown.attributes;
    currentPlayer.currentAbility = shown.currentAbility;
    currentPlayer.potentialAbility = shown.potentialAbility;
  }
  if (shown || !editing) editing = null;
  if (currentPlayer && !editing) showPlayer(currentPlayer);
}

async function restore(address) {
  notify(text.restoring);
  el("undo-all").disabled = true;
  try {
    const result = await invoke("live_restore", { address });
    await refreshChanges();
    const reopen = editing?.reopen;
    showRestored(result.restored);
    reopen?.();
    notify(result.failed ? text.restoreFailed(result.failed) : text.restored);
  } finally {
    el("undo-all").disabled = false;
  }
}

function showLive() {
  el("live").hidden = liveSupported === false;
  el("live").textContent = liveConnected ? text.liveOn : text.liveStart;
  el("live").disabled = liveConnected;
  el("squad").hidden = !liveConnected || !squadsSupported;
  el("staff").hidden = el("squad").hidden;
  el("club").hidden = el("squad").hidden;
  if (currentPlayer && !editing) showPlayer(currentPlayer);
}

async function checkLive() {
  const status = await invoke("live_status");
  if (status.supported !== liveSupported) {
    liveSupported = status.supported;
    transfersUntested = status.transfersUntested;
    squadsSupported = status.squadsSupported;
    showLive();
  }
  if (status.outdated) fail({ code: "live_outdated" });
  if (status.connected !== liveConnected) {
    liveConnected = status.connected;
    await refreshChanges();
    showLive();
  }
  return liveConnected;
}

function waitForLive(attempts) {
  if (attempts === 0) return showLive();
  setTimeout(async () => {
    if (!(await checkLive().catch(() => false))) waitForLive(attempts - 1);
  }, LIVE_POLL_MS);
}

async function startLive() {
  await invoke("live_start");
  el("live").textContent = text.liveWaiting;
  el("live").disabled = true;
  waitForLive(LIVE_POLL_ATTEMPTS);
}

function valueText(player) {
  if (player.notForSale) return text.notForSale;
  return player.valueEuros === null ? text.noValue : text.value(moneyFormat.format(player.valueEuros));
}

function statValue(player, stat) {
  if (stat === STAT_NAME) return player.currentAbility;
  if (stat === STAT_VALUE) return player.valueEuros === null ? "–" : moneyFormat.format(player.valueEuros);
  if (stat === STAT_POTENTIAL) return player.potentialAbility;
  if (stat === STAT_AGE) return player.age;
  if (stat === STAT_HEIGHT) return player.heightCm || "–";
  if (stat === STAT_WAGE) return player.wageEuros === null ? "–" : moneyFormat.format(player.wageEuros);
  if (stat >= STAT_CURRENT) return player.currentAbility;
  if (stat >= STAT_PERSONALITY) return player.personality[stat - STAT_PERSONALITY];
  return Math.round(player.attributes[stat] / ATTRIBUTE_SCALE);
}

function rowValue(player) {
  return statValue(player, sortStat);
}

function playerRow(player) {
  const row = make("button", undefined, "row");
  row.type = "button";
  row.append(make("span", player.name), make("span", rowValue(player)));
  row.addEventListener("click", () => selectRow(row, player));
  return row;
}

function searchRequest(offset) {
  return {
    offset,
    query: el("search").value,
    gender,
    club: el("club-filter").value,
    positions: [...positions],
    conditions: conditions
      .filter((condition) => condition.value !== "" && Number.isFinite(Number(condition.value)))
      .map(({ stat, atLeast, value }) => ({ stat, atLeast, value: Number(value) * (STAT_UNITS[stat] ?? 1) })),
    sort: sortStat,
    descending,
  };
}

function filterCount() {
  return positions.size + conditions.length + (el("club-filter").value.trim() ? 1 : 0) + (gender === DEFAULT_GENDER ? 0 : 1);
}

function queueSearch() {
  cancelAnimationFrame(searchFrame);
  searchFrame = requestAnimationFrame(() => search().catch(fail));
}

function filtersChanged() {
  const count = filterCount();
  el("filters-toggle").textContent = count ? `${text.filters} (${count})` : text.filters;
  queueSearch();
}

function statOptions(includeName) {
  const general = [
    [STAT_CURRENT, text.stats.current],
    [STAT_POTENTIAL, text.stats.potential],
    [STAT_AGE, text.stats.age],
    [STAT_VALUE, text.stats.value],
    [STAT_HEIGHT, text.stats.height],
    [STAT_WAGE, text.stats.wage],
  ];
  if (includeName) general.push([STAT_NAME, text.stats.name]);
  const fromAttributes = (indexes) => indexes.map((i) => [i, text.attributes[i]]);
  const named = (stats) => [...stats].sort((a, b) => a[1].localeCompare(b[1], lang));
  const sections = [
    [text.general, general],
    [text.groups.technical, named(fromAttributes(GROUPS.technical))],
    [text.groups.goalkeeping, named(fromAttributes(GOALKEEPER_ONLY))],
    [text.groups.mental, named(fromAttributes(GROUPS.mental))],
    [text.groups.physical, named(fromAttributes(GROUPS.physical))],
    [text.groups.feet, named(fromAttributes(GROUPS.feet))],
    [text.groups.hidden, named(fromAttributes(GROUPS.hidden))],
    [text.groups.personality, named(text.personality.map((label, i) => [STAT_PERSONALITY + i, label]))],
  ];
  return sections.map(([label, stats]) => {
    const section = document.createElement("optgroup");
    section.label = label;
    section.append(...stats.map(([value, name]) => new Option(name, value)));
    return section;
  });
}

function conditionRow(condition) {
  const row = make("div", undefined, "condition");
  const stat = document.createElement("select");
  stat.setAttribute("aria-label", text.addCondition);
  stat.append(...statOptions(false));
  stat.value = condition.stat;
  stat.addEventListener("change", () => {
    condition.stat = Number(stat.value);
    queueSearch();
  });

  const comparison = document.createElement("select");
  comparison.append(new Option("≥", "min"), new Option("≤", "max"));
  comparison.title = text.atLeast;
  comparison.setAttribute("aria-label", text.atLeast);
  comparison.addEventListener("change", () => {
    condition.atLeast = comparison.value === "min";
    comparison.title = condition.atLeast ? text.atLeast : text.atMost;
    queueSearch();
  });

  const value = document.createElement("input");
  value.type = "number";
  value.value = condition.value;
  value.setAttribute("aria-label", text.amount);
  value.addEventListener("input", () => {
    condition.value = value.value;
    queueSearch();
  });

  const remove = make("button", text.remove, "link");
  remove.type = "button";
  remove.addEventListener("click", () => {
    conditions = conditions.filter((item) => item !== condition);
    row.remove();
    filtersChanged();
  });

  row.append(stat, comparison, value, remove);
  return row;
}

function addCondition() {
  const condition = { stat: 2, atLeast: true, value: DEFAULT_CONDITION_VALUE };
  conditions.push(condition);
  el("conditions").append(conditionRow(condition));
  filtersChanged();
}

function showDirection() {
  el("direction").textContent = descending ? text.highFirst : text.lowFirst;
}

function plainText(value) {
  return value.normalize("NFD").replace(/\p{Mark}/gu, "").toLowerCase();
}

function suggestClubs() {
  const typed = plainText(el("club-filter").value.trim());
  const matches = [];
  if (typed) {
    for (const club of clubs) {
      if (plainText(club).includes(typed)) matches.push(new Option("", club));
      if (matches.length === MAX_CLUB_SUGGESTIONS) break;
    }
  }
  el("club-list").replaceChildren(...matches);
}

function clearFilters() {
  el("club-filter").value = "";
  el("club-list").replaceChildren();
  gender = DEFAULT_GENDER;
  showGender();
  positions = new Set();
  conditions = [];
  sortStat = STAT_CURRENT;
  descending = true;
  el("conditions").replaceChildren();
  el("sort").value = sortStat;
  document.querySelectorAll("#positions .chip").forEach((chip) => chip.setAttribute("aria-pressed", "false"));
  showDirection();
  filtersChanged();
}

function positionChip(label, index) {
  const chip = make("button", label, "chip");
  chip.type = "button";
  chip.setAttribute("aria-pressed", "false");
  chip.addEventListener("click", () => {
    if (positions.has(index)) positions.delete(index);
    else positions.add(index);
    chip.setAttribute("aria-pressed", String(positions.has(index)));
    filtersChanged();
  });
  return chip;
}

function showGender() {
  for (const chip of el("gender").children) {
    chip.setAttribute("aria-pressed", String(chip.dataset.gender === gender));
  }
}

function genderChip([value, label]) {
  const chip = make("button", label, "chip");
  chip.type = "button";
  chip.dataset.gender = value;
  chip.addEventListener("click", () => {
    gender = value;
    showGender();
    filtersChanged();
  });
  return chip;
}

function setUpFilters() {
  el("gender").setAttribute("aria-label", text.gender);
  el("gender").append(...Object.entries(text.genders).map(genderChip));
  showGender();
  el("filters-toggle").textContent = text.filters;
  el("club-filter").placeholder = text.club;
  el("club-filter").setAttribute("aria-label", text.club);
  el("club-filter").addEventListener("input", () => {
    suggestClubs();
    filtersChanged();
  });
  el("add-condition").textContent = text.addCondition;
  el("sort-label").textContent = text.sortBy;
  el("clear").textContent = text.clear;
  showDirection();
  el("positions").append(
    ...text.positions
      .map((label, index) => [label, index])
      .filter(([, index]) => index !== SWEEPER_POSITION)
      .map(([label, index]) => positionChip(label, index))
  );
  el("sort").append(...statOptions(true));
  el("sort").value = sortStat;

  el("filters-toggle").addEventListener("click", () => {
    const open = el("filters").hidden;
    el("filters").hidden = !open;
    el("filters-toggle").setAttribute("aria-expanded", String(open));
  });
  el("add-condition").addEventListener("click", addCondition);
  el("clear").addEventListener("click", clearFilters);
  el("sort").addEventListener("change", () => {
    sortStat = Number(el("sort").value);
    descending = sortStat !== STAT_NAME;
    showDirection();
    queueSearch();
  });
  el("direction").addEventListener("click", () => {
    descending = !descending;
    showDirection();
    queueSearch();
  });
}

function showCount(total) {
  el("count").textContent = text.count(shownPlayers, total);
  el("count").hidden = filterCount() === 0 && !el("search").value;
  el("more").hidden = shownPlayers >= total;
}

async function search() {
  const turn = ++searchTurn;
  const { total, players } = await invoke("search_players", { request: searchRequest(0) });
  if (turn !== searchTurn) return;
  const rows = players.map(playerRow);
  shownPlayers = players.length;
  el("rows").replaceChildren(...rows);
  el("results").scrollTop = 0;
  showCount(total);
  if (editing) return;
  if (rows.length) selectRow(rows[0], players[0]);
  else el("detail").replaceChildren(make("p", text.noPlayers, "meta"));
}

async function loadMore() {
  const turn = ++searchTurn;
  el("more").disabled = true;
  try {
    const { total, players } = await invoke("search_players", { request: searchRequest(shownPlayers) });
    if (turn !== searchTurn) return;
    el("rows").append(...players.map(playerRow));
    shownPlayers += players.length;
    showCount(total);
  } finally {
    el("more").disabled = false;
  }
}

function notify(message) {
  el("status").textContent = message ?? "";
  el("status").hidden = !message;
}

function saveLabel(item) {
  const date = dateFormat.format(new Date(item.modifiedMs));
  const tag = item.state === "unknown" ? text.unrecognised : text.kinds[item.kind];
  return tag ? `${item.name} (${tag}), ${date}` : `${item.name}, ${date}`;
}

function showSaves() {
  const options = saves.map((item) => {
    const option = new Option(saveLabel(item), item.path);
    option.disabled = item.state === "unknown";
    return option;
  });
  const pick = new Option(saves.length ? text.otherFile : text.chooseSave, PICK_FILE);
  el("save").replaceChildren(...options, pick);
  el("save").value = save ? save.path : PICK_FILE;
}

function showSave() {
  notify(save.state === "hidden" && !save.versionTested ? text.untested : null);
  const hidden = save.state === "hidden";
  el("create").hidden = false;
  el("create").disabled = !hidden;
  el("create").textContent = hidden ? text.create : text.alreadyVisible;
}

async function openSave(next) {
  save = next;
  showSaves();
  showSave();
  el("detail").replaceChildren(make("p", text.loading, "meta"));
  await invoke("load_players", { path: save.path });
  clubs = await invoke("list_clubs");
  destinations = await invoke("list_destinations");
  euroRate = await invoke("euro_rate");
  await search();
}

function fail(error) {
  notify(errorMessage(error));
}

function addPicked(next) {
  pickedSaves = [next, ...pickedSaves.filter((item) => item.path !== next.path)];
}

function mergeSaves(found) {
  const extra = pickedSaves.filter((item) => !found.some((other) => other.path === item.path));
  saves = [...found, ...extra];
}

async function refreshSaves() {
  if (busy) return;
  mergeSaves(await invoke("list_saves"));
  const current = saves.find((item) => save && item.path === save.path);
  const fallback = saves.find((item) => item.state !== "unknown");
  if (current && current.modifiedMs === save.modifiedMs) {
    save = current;
    showSaves();
    showSave();
  } else if (current || fallback) {
    await openSave(current ?? fallback);
  } else {
    showSaves();
  }
}

async function pickSave() {
  const next = await invoke("pick_save");
  showSaves();
  if (!next) return;
  if (next.error) return fail({ code: next.error });
  addPicked(next);
  mergeSaves(saves.filter((item) => item.path !== next.path));
  await openSave(next);
}

async function saveChosen() {
  if (el("save").value === PICK_FILE) return pickSave();
  const next = saves.find((item) => item.path === el("save").value);
  if (next) await openSave(next);
}

async function createCopy() {
  if (await invoke("game_running")) {
    notify(text.gameOpen);
    return;
  }
  busy = true;
  el("create").disabled = true;
  el("create").textContent = text.creating;
  try {
    const created = await invoke("create_visible", { path: save.path, lang });
    busy = false;
    mergeSaves(await invoke("list_saves"));
    await openSave(saves.find((item) => item.path === created.path) ?? created);
  } catch (error) {
    busy = false;
    showSave();
    fail(error);
  }
}

async function start() {
  document.documentElement.lang = lang;
  el("search").placeholder = text.search;
  el("search").setAttribute("aria-label", text.search);
  el("save").setAttribute("aria-label", text.chooseSave);
  notify(text.noSave);

  el("save").addEventListener("change", () => saveChosen().catch(fail));
  window.addEventListener("focus", () => {
    refreshSaves().catch(fail);
    checkLive().catch(() => {});
  });
  el("live").addEventListener("click", () => startLive().catch(fail));
  el("squad").textContent = text.squad;
  el("squad").addEventListener("click", openSquad);
  el("staff").textContent = words.staff;
  el("staff").addEventListener("click", openStaff);
  el("club").textContent = clubWords.open;
  el("club").addEventListener("click", () => openClub().catch(fail));
  el("undo-all").addEventListener("click", () => restore(null).catch(fail));
  showLive();
  checkLive().catch(() => {});
  el("create").addEventListener("click", createCopy);
  el("search").addEventListener("input", queueSearch);
  el("more").textContent = text.more;
  el("more").addEventListener("click", () => loadMore().catch(fail));
  setUpFilters();
  el("search").focus();

  await refreshSaves();
}

// The other script has to be there first.
document.addEventListener("DOMContentLoaded", () => start().catch(fail));
