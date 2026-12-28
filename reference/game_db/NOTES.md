# Notas do `game_db`

Conclusões obtidas a analisar só dados do save (build 27.0.0+2486695).

- O bloco `game_db` tem 218 MB descomprimido. As tabelas de nomes guardam `u32 id, u32 tamanho, utf8`.
- Há cerca de 112 mil blocos de jogadores, entre os offsets 72 MB e 208 MB.
- O bloco de um jogador fica antes do cabeçalho da pessoa, a cerca de 700 a 1100 bytes. Foram lidos 112 489 jogadores em cerca de 0,7 segundos.
- O cabeçalho verdadeiro tem a data vazia `01 00 6c 07` 25 bytes antes. Sem esta verificação, zonas de zeros seguidas de uma data parecem cabeçalhos, e a entrada 0 das tabelas de nomes não é um nome real.
- Depois dos atributos vem um `u32` com o valor do jogador em libras. 0 e `0xffffffff` significam sem valor, e 300 000 000 é o marcador de "Não está à venda". Confirmado com Otamendi; Trubin dá 16,9M €, dentro do intervalo mostrado no jogo.
- A taxa do euro é um `f32` depois do símbolo `€` no registo `European Euro` (1,1641 neste save).
- Contados a partir do fim dos atributos: data de entrada no clube em +5 e altura em +28.
- `u32` do clube 8 bytes antes das posições. Pode ser o código de uma equipa B ou sub-19.
- Clubes: `flags, nome completo, nome curto, estatuto`, seguido mais à frente de `0 ou 1, n, código do clube, n-1 códigos de equipas`. Os códigos sobem pela ordem do ficheiro, o que permite filtrar coincidências.
  - O estatuto é 1, 2 ou 3 (só 1 deixava de fora cerca de 22 mil clubes). O byte baixo das flags pode ter o bit `0x80` (Arsenal, Aston Villa, Benfica).
- Tabelas de nomes: começam com `u32 número de entradas`. Os nomes criados durante a carreira ficam no fim, depois de entradas vazias.
- Jogadores criados durante a carreira (por exemplo, juniores) podem ser conhecidos pelo primeiro nome: o código do nome comum repete o do primeiro nome e fica fora da tabela de nomes comuns.
- Contrato: depois de 8 bytes `ff`, data de fim, clube em +47 e salário em libras em +55.
- Nacionalidade: `u16` 10 bytes depois da data de nascimento. Os nomes dos países não estão no save; `src-tauri/src/nations.rs` foi preenchido a partir dos jogadores conhecidos de cada código.
- Cabeçalho da pessoa: `u32 nome, 0, u32 apelido, 0, u32 nome comum, 0, u32 tamanho, nome completo, u16 dia do ano, u16 ano`.
- Relativamente ao início das posições: `u16 capacidade atual` em -24 e `u16 potencial` em -22.
- Depois vêm 15 bytes de posições (1 a 20) e 54 bytes de atributos na escala 5 a 100.
- Fim do registo de cada pessoa: `u32 flags, u32, u32 id, u32 uid, u32 uid`, e a pessoa seguinte começa logo depois. O `id` sobe de um em um; o da pessoa anterior está 43 bytes antes das posições. O bit `0x10` do segundo byte das flags marca as mulheres: 127 909 jogadores do save do Freiburg comparados com o jogo, sem diferenças.

## Memória do jogo

- O objeto do jogador guarda os mesmos 69 bytes do save, antecedidos por um ponteiro fixo da sessão. As cópias das fotografias de jogo não têm esse ponteiro.
- Capacidade e potencial são `u16` em +276 e +278 a partir das posições. O byte em +282 parece ser a capacidade máxima atingida.

A ficha do jogador não mostra logo o valor escrito em memória: no teste feito pela app, só apareceu depois de avançar um dia. Depois disso, manteve-se e ficou no save gravado.

## Contrato na memória

O objeto do jogador tem em +480 (contado do início das posições) um ponteiro para o contrato: um objeto de 200 bytes, seguido de outros iguais num bloco contínuo. Confirmado com as capturas do Sudakov, Pavlidis, Prestianni, Rui Araki e Guilherme Gaspar.

- +8 pessoa e +16 clube: ponteiros para objetos com vtable (o id do clube fica em +8 desse objeto). O clube pode não ser o do save: equipas B, empréstimos e transferências. O "clube" é a equipa principal (`TEAM`), repetida em +24.
- +32 `u32` salário semanal em libras.
- +68 data de início do contrato, +72 data de fim, +76 data de entrada no clube. O dia usa os 9 bits de baixo do `u16`; os bits de cima têm outro uso e mantêm-se. `02 00 6c 07` em +72 é um contrato sem data de fim.
- +84 estatuto no plantel, o que o ecrã do plantel mostra. Os bytes +85 e +86 guardam outros estatutos, muitas vezes diferentes (os titulares têm 3 em +84 e 4 em +86).

| Código | Estatuto | Origem |
|---|---|---|
| 1 | Estrela | capturas |
| 2 | Jogador Importante | capturas |
| 3 | Titular Regular | capturas |
| 4 | Jogador de Plantel | capturas |
| 5 | Arma Secreta | ordem |
| 7 | Jogador Secundário | ordem |
| 9 | Reserva de Emergência | ordem |
| 10 | Promessa em Ascensão | capturas |
| 11 | Promessa de Futuro | ordem |
| 13 | Jogador Jovem | capturas |
| 14 | Titular da Equipa B | ordem |
| 15 | Guarda-redes Titular | ordem |
| 16 | Guarda-redes de Taças | ordem |
| 17 | Guarda-redes de Taças Nacionais | capturas |
| 20 | Guarda-redes Suplente | ordem |
| 21 | Guarda-redes Reserva de Emergência | ordem |
| 22 | Jogador Excedentário | ordem |

"Ordem": a tabela salarial do clube, na memória do jogo, lista os estatutos pela ordem da interface (Estrela, Jogador Importante, ..., Guarda-redes Reserva de Emergência, Jogador Excedentário). Os códigos confirmados e a estatística (só guarda-redes nos códigos 15 a 21, idade mediana 17 nos códigos 11 e 13, o código 21 quase sempre no 4.º guarda-redes do clube) fixam os saltos: não há jogadores com os códigos 6, 8, 12, 18 e 19. O Guarda-redes de Taças Internacionais deve ser o 18 ou o 19.
- +195 tipo de contrato: 1 Contrato Profissional (capturas), 0 part-time (salário baixo, com data de fim), 3 contrato de formação (idade mediana 17). 2 e 4 não têm salário nem data de fim: sem contrato ou amador, por separar.
- +104, +112, +120: lista de prémios e cláusulas (início, fim, capacidade). Cada entrada tem `u32 valor, i16 parâmetro, u8 tipo, u8 0`; -1 e `0xffffffff` marcam o que não se usa.

| Tipo | Prémio ou cláusula | Valor | Parâmetro |
|---|---|---|---|
| 0 | Cláusula de Rescisão | libras | – |
| 1 | Cláusula de Dispensa por Despromoção | libras | – |
| 2 | Cláusula de Dispensa por Falhar Promoção | libras | – |
| 3 | Aumento Salarial Anual | – | % |
| 4 | Aumento salarial por promoção | – | % |
| 5 | Redução salarial por despromoção | – | % |
| 8 | Percentagem de Comissão de Venda | – | % |
| 10 | Prémio de Golo após atingir Marca na Época | libras | golos |
| 11 | Extensão de 1 Ano Após Jogos na Liga (Última Época) | – | jogos |
| 12 | Cláusula de Igualdade Com o Mais Bem Pago | – | – |
| 13 | Salário após alcançar os jogos da liga de clube | libras por semana | jogos |
| 14 | Aumento salarial por subida à Divisão de Topo | – | % |
| 15 | Redução salarial por descida da Divisão de Topo | – | % |
| 16 | Cláusula de Rescisão (Clubes Estrangeiros) | libras | – |
| 32 | Bónus por Presença | libras | – |
| 33 | Bónus por Golo marcado | libras | – |
| 34 | Jogo sem sofrer Golos | libras | – |
| 37 | Prémio Por Internacionalização | libras | – |
| 38 | Bónus de Suplente Não Utilizado | libras | – |
| 39 | Prémio por assistências | libras | – |
| 40 | Bónus de Época Por Assistências | libras | assistências |

Os tipos 0 a 16 seguem a ordem das listas de cláusulas do ficheiro de línguas (`languages.fmf`, `english.ltc` e `portuguese.ltc`): Cláusula de Rescisão, Dispensa por Despromoção, Dispensa por Falhar Promoção, Aumento Salarial Anual, ... e, mais à frente, Rescisão a Qualquer Momento, Comissão de Venda, Lucro de Comissão de Venda, Prémio de Golo, Extensão de 1 Ano, Igualdade Com o Mais Bem Pago, Aumento e Redução na Divisão de Topo e Rescisão (Clubes Estrangeiros). Os confirmados (3, 10, 13, 15, 16) e o uso do valor e do parâmetro em todos os contratos (por exemplo, o 8 só usa uma percentagem e o 12 nenhum dos dois) batem com esta ordem. O 6 não aparece nas listas; o 7 (Rescisão a Qualquer Momento) e o 9 (Lucro de Comissão de Venda) quase não se usam.

Por identificar: o código do Guarda-redes de Taças Internacionais, os tipos de contrato 2 e 4, as cláusulas 17 e 18 (valores em libras, provavelmente outras cláusulas de rescisão), 19, 22 (só parâmetro, quase sempre 1), 25 a 31 e o prémio 41, e onde ficam os prémios de lealdade e os prémios por distinções (GOAL50, Melhor Futebolista do Ano), que não estão nesta lista.

## Equipas na memória

Nomes das classes tirados da RTTI do executável de Windows. Offsets do jogador contados do início das posições.

- O jogador (`ACTUAL_PLAYER`, 968 bytes) começa em -336. Em -32 tem a equipa (`TEAM`), em +256 a data de entrada no clube (igual à do contrato em 69% dos jogadores), em +312 a pessoa e em +337 as flags (`0x10` = mulher).
- Quem também é treinador (`ACTUAL_PLAYER_AND_NON_PLAYER`) tem a pessoa e o contrato noutro sítio.
- `TEAM`, 184 bytes: +8 id (o mesmo do clube no save), +48 `CLUB`, +56, +64 e +72 lista de jogadores (início, fim, capacidade; ponteiros para o início do jogador), +136 e +144 capitão e vice-capitão (ponteiros para a pessoa, 0 sem nenhum), +176 tipo (0 é a equipa principal).
- Quem também é staff (`ACTUAL_PLAYER_AND_NON_PLAYER`) tem a pessoa, o contrato e os acordos 248 bytes mais à frente. O uid, repetido em +12 e +16 da pessoa, mostra onde ela começa.
- Em +488 do jogador há um objeto de 32 bytes com os acordos, ou 0: +0 empréstimo (`LOAN_CONTRACT`), +8 equipa B (`B_CLUB_CONTRACT`), +16 e +24 os mesmos para o futuro. Em todos, +8 é a pessoa e +16 a equipa. Nunca está todo a zeros: sem acordos, o ponteiro é 0.
- Emprestado: a equipa em -32 é a do empréstimo, o contrato é do dono e as duas equipas têm o jogador na lista.
- Jogador livre: equipa e contrato a 0, em nenhuma lista. 832 têm equipa sem contrato nem lista; não se sabe o que são e a app recusa-os.
- `CLUB`: +24 e +32 lista das equipas (início e fim), +336 finanças. `CLUB_FINANCE` nos clubes das ligas em jogo e no do utilizador, `CLUB_FINANCE_BASE` nos outros. Em +12 está o saldo em libras (`i32`), confirmado com o ecrã de finanças do jogo: Freiburg 182 487 277 na memória, 212 M € no jogo. O orçamento de transferências é outro campo, não identificado.
- Contrato, +195: 1 profissional, 2 amador sem salário nem cláusulas.
- Cada jogador está na lista da sua equipa e em mais nenhuma. Os emprestados podem estar em duas, e o contrato aponta para outro clube.
- 9 em cada 10 listas estão cheias. O editor não pede memória ao jogo: troca a lista com a de outra equipa que tenha espaço.

## Números e inscrições na memória

Offsets contados das posições. Em quem também é da equipa técnica, os ponteiros da pessoa ficam 248 bytes à frente.

- **Número da camisola:** byte `+93` do contrato, `255` sem número. O jogo só escreve esse byte. Vale o primeiro contrato com o clube, por esta ordem: principal, empréstimo, equipa B. Ignora os de tipo 5 (byte `+195`), que são para o futuro. Um emprestado usa o número do empréstimo.
- Não há números repetidos no clube inteiro, com todas as equipas: 0 casos em 1299 clubes.
- **Equipas B:** são clubes à parte no jogo. O clube principal guarda-as em `CLUB+0x30` `{início, fim}`. Os jogadores têm o contrato principal com o clube e o segundo acordo com a equipa B. Contam para os números e inscrições do clube principal: 2766 em 2766 seguem esta regra.
- **Lista de estados do jogador:** ponteiro em `+432`, para `{início, fim, capacidade}` com entradas de 16 bytes. Nenhuma lista é partilhada.
- **Inscrição:** entrada `[TEAM* 8 bytes, 00 00 04, tipo, grupo, 00 00 ff]`. Tipo 25 inscrito, 26 só em parte, 27 terminada, 56 acabada. Para inscrever, o jogo reaproveita a entrada da mesma equipa e grupo ou junta uma. Para tirar, troca-a com a última. Não mexe em contadores.
- Sem espaço na lista, a app troca o buffer com o de outro jogador, como faz com os plantéis.
- Logo depois de carregar uma carreira nenhuma das 150 011 listas tem espaço livre, e não há com quem trocar. Duas horas de jogo chegaram para inscrever um jogador.
- O ecrã de inscrições do jogo guarda a lista depois de aberto. Depois de carregar a carreira mostra os valores certos.
- Confirmado no jogo: números e inscrições mantêm-se depois de gravar e reabrir. Dois titulares com números trocados jogaram uma partida em resultado instantâneo e ficaram com eles.
- **Grupos:** 0 UEFA, 2 CONMEBOL, 3, 9 e 10 Ásia, 8 competições nacionais, 18 África, 23 CONCACAF, 27 Mundial de Clubes, 44 Taça Intercontinental, 43 e 45 a 50 competições femininas. Os 11, 15, 19, 21, 51 e 255 ficam de fora: são marcas internas, seleções ou não estão confirmados.
- **Limite nacional:** `TEAM+80` divisão, `+0xb0` `ACTUAL_COMP`, `[[+0x370]+0x1e0]+0x60` lista de regras, índice no byte `+0x31`. Na regra, grupo no byte `+0x125` e limite no byte `+240`, `99` sem limite.
- No grupo 8, quando o byte `TEAM+0x28` é 0, o jogo limpa a data dos totais da equipa (`TEAM_DIVISION_SQUAD_SELECTION_TOTAL…`, `+0x1c`), na lista em `CLUB+0xb0`. A app faz o mesmo.

## Estado do jogador na memória

Posições contadas das ratings de posição (P). Nos jogadores que também são equipa técnica, o que está na parte da pessoa fica 248 bytes mais à frente.

| Onde | Campo |
|---|---|
| P+264, P+266, P+268 | `i16` ritmo (até 10000), cansaço (−500 é o melhor), condição (até 10000) |
| P+284 | moral, 1 a 20 (0 em cerca de 50 jogadores) |
| P−88 | ponteiro para lesões (`begin`, `end`, `cap`) e, a +24, castigos; 0 se não houver |
| pessoa, P+618 | bit `0x40`: a moral pode ter qualquer valor. O jogo limpa-o sozinho |
| pessoa, P+610 | bit `0x20`: marca de "congelar" do jogo, ligada em todos |
| contrato +0x30 | anel com até 10 motivos: contagem em +0, ponteiros em +8, primeiro em +0x58 |
| contrato +0x5a | satisfação, −100 a 100 |

- Um motivo tem o início em +0 e o fim em +4 (`u16 dia, u16 ano`). Está aberto se o fim for o dia 1 de 1900. Resolver uma queixa é pôr-lhe a data de hoje. A satisfação fica depois dentro de um intervalo que depende da moral.
- Tirar lesões e castigos é pôr o `end` igual ao `begin`. Os registos ficam na memória e o "Repor original" só os traz de volta se a lista ainda for a mesma.
- A marca de "congelar" não serve: limpa em 75 490 jogadores durante 30 dias, 86,4% mudaram atributos, contra 87,1% dos outros. Por isso a app volta a pôr os valores enquanto está aberta.
- Quem vai acabar a carreira por lesão está também numa lista do jogo que a app não muda (15 pessoas no save do Freiburg).

## Pessoas e equipa técnica na memória

Só no Windows. `P` são as ratings de posição. A pessoa (`B`) começa em P+312, ou P+560 em quem também é equipa técnica. Quem só é equipa técnica (`ACTUAL_NON_PLAYER`) tem a mesma pessoa, e os clubes apontam para B−256. A lista de campos está em `src-tauri/src/person.rs`.

| Onde | Campo |
|---|---|
| P+222 | `i16` altura em cm |
| P+270, P+272, P+274 | `i16` reputação no país, atual e mundial, até 10000 |
| B+112 a B+119 | personalidade, 1 a 20 |
| B+120 | lista de estados: inscrições, relações, nacionalidades |
| B+136 | data de nascimento |
| B+168, B+176 | contrato e acordos (o primeiro é o empréstimo) |
| B+192 | `u64`, um bit por característica de jogo. Os bits 48, 49 e 53 não têm nome |
| B+240 | línguas: ponteiros (`begin`, `end`, `cap`) para pares língua e nível de 1 a 10. A língua principal não está aqui |
| B+308, B+310, B+312, B+313 | internacionalizações e golos, seleção principal (`u16`) e Sub-21 (`u8`) |
| B−0x26, B−0x24 | equipa técnica: capacidade e potencial |
| B−0x2c, B−0x2a, B−0x28 | equipa técnica: reputações |
| B−0xec a B−0xbd | atributos da equipa técnica, 1 a 100. Autoridade e trabalho com jovens vão de 1 a 20 |

- **Relações:** entradas de 16 bytes com o alvo, o motivo em +8, o tipo em +10 e +11 e a força em +12. Clube favorito é (1, 3), clube de que não gosta (1, 4), pessoa favorita (3, 1), pessoa de que não gosta (3, 2). As listas estão quase sempre cheias. Trocar uma relação por outra funciona sempre; juntar mais uma precisa de uma lista maior de outro jogador, o que logo depois de carregar uma carreira pode não haver.
- **Empréstimo (`LOAN_CONTRACT`):** salário pago em +0x20, com cópia em +0xd4, fim em +0x48, valor de compra em +0xc0 (−1 se não houver), prémio por jogar em +0xcc e taxa por não jogar em +0xd0. As cláusulas em +0xe4 e +0xe8 não foram decifradas.
- **Contrato da equipa técnica:** igual ao dos jogadores, com o cargo no byte +38. Diretores e alguns médicos têm `BASIC_CONTRACT`, que é diferente e a app não muda.
- **Listas do clube:** médica em +0x60, preparadores em +0x78 e recrutamento em +0x90, com o treinador em `TEAM`+0x80. Estão sempre cheias (0 de 2197 com espaço). Por isso mudar de clube é uma troca entre duas pessoas: contrato, lugar na lista e lugar de treinador.
- Transferências já combinadas para o futuro: não havia nenhuma nesta carreira para confirmar, e ficaram de fora.
- Alguns ecrãs do jogo só mostram os valores novos depois de o tempo avançar: idade, internacionalizações, reputação e empréstimo.

## Clubes, seleções e competições em memória

Confirmado no código de edição do próprio jogo e nos ecrãs dele. `TEAM` é a equipa principal.

| Onde | Campo |
|---|---|
| `TEAM`+0xa8 | `i16` reputação, até 10000 |
| `TEAM`+136, +144 | capitão e subcapitão |
| `TEAM`+0x50 | liga (`COMP`) |
| `TEAM`+0x78 | estádio, que pode ser de vários clubes |
| `CLUB`+0xb0 | assistências: média +0x68, mínima +0x6c, máxima +0x70; cores +0xa0 e +0xa8 (B, G, R, A); recordes de sempre +0x50 e desta época +0x58 |
| `CLUB`+0x100 | instalações: treino +0x120, moral +0x121, formação +0x12b a +0x12d |
| `CLUB`+0x150 | finanças: saldo +0x0c, benfeitor +0x34, orçamentos +0x7c4 e +0x808 (estes só nas ligas ativas), empresariais +0x8ad |
| `CLUB`+0xd8 | `NATION` |
| Estádio | nome +0x40, cor +0x78, lotações +0x7c a +0x8c, relvado em décimas de metro +0x98 a +0xa6, condição +0xa8, piso +0xad, estado +0xaf, ambiente +0xb0, interruptores +0xba (bits 0, 1 e 6) |
| `NATION` | nome +0x20, contagem dos anos +0x1eb, desenvolvimento +0x1ec, anos para a nacionalidade +0x1ed, economia +0x1f0, seleções +0x108 (homens) e +0x110 (mulheres) |
| `NATIONAL_TEAM_CONTAINER` | mesmas equipas e assistências de um clube, sem finanças nem instalações; filiação +0x864, formação +0x86c, importância +0x87d, membro da FIFA +0x87f, poder financeiro +0x883, paciência +0x885, treinador estrangeiro +0x886, estilo de jogo +0x889 a +0x895 |
| `COMP` | id +0x0c, nome +0x40, país +0x60, época +0xb0, árbitros adicionais +0xfb, só sentados +0xfc, cores +0x130 e +0x134, relvado mínimo +0x164 e +0x166, reputação +0x188 (até 200), números fixos +0x1a9 bit 0 |

- **Recordes:** o bloco começa 8 bytes depois do início e tem registos seguidos. Cada um tem a classe, um byte que diz se é de antes da carreira, o número do recorde em +9 e o valor num lugar que depende do número (`records.rs`). O tamanho também depende do número. As competições chegam lá por `COMP`+0xb0, +0x378 e +0x1248, só quando estão a ser jogadas. Validado em 336 clubes, 418 seleções e 48 ligas.
- Um recorde que ninguém tem guarda −1 ou o valor máximo do tipo.
- As idades (mais novo e mais velho) vêm de duas datas e não são um valor. Os números 47, 57 e 62 a 67 não aparecem no jogo.
- As seleções que o jogo não segue de perto têm jogadores inventados (`VIRTUAL_PLAYER`).
- O jogo guarda as páginas já abertas: os recordes só mudam no ecrã depois de o tempo avançar.

## Capacidade recomendada

O jogo calcula-a por posição, com pesos por atributo. A app ajusta um modelo por grupo de posições aos jogadores do save, com custo extra acima de 16 e número de posições naturais. Erro médio de 1,8 pontos em jogadores fora do treino.

## Posições

Ordem: GR, líbero, D(E), D(C), D(D), MDC, M(E), M(C), M(D), MO(E), MO(C), MO(D), PL, DA(E), DA(D).
GR, D(C), D(D) e PL confirmados com capturas ou jogadores conhecidos. As restantes são coerentes com jogadores conhecidos.

## Atributos, escala 5 a 100

O valor mostrado no jogo é `round(valor / 5)`. Comparação exata com o jogo: Otamendi 36 de 36 e Trubin 32 de 32.

- **Técnicos:** 0 Cruzamentos, 1 Finta, 2 Finalização, 3 Cabeceamento, 4 Remates de Longe, 5 Marcação, 7 Passe, 8 Penáltis, 9 Desarme, 22 Primeiro Toque, 23 Técnica, 27 Cantos, 30 Lançamentos Longos, 35 Livres.
- **Mentais:** 6 Sem Bola, 10 Visão, 17 Antecipação, 18 Decisões, 20 Posicionamento, 26 Imprevisibilidade, 28 Trabalho de Equipa, 29 Índice de Trabalho, 40 Liderança, 43 Bravura, 45 Agressividade, 51 Determinação, 52 Compostura, 53 Concentração.
- **Físicos:** 34 Aceleração, 36 Força, 37 Resistência, 38 Velocidade, 39 Impulsão, 42 Equilíbrio, 46 Agilidade, 50 Aptidão Física.
- **Guarda-redes:** 11 Jogo de Mãos, 12 Alcance Aéreo, 13 Comando de Área, 14 Comunicação, 15 Pontapé, 16 Lançamentos, 19 Um Para Um, 21 Reflexos, 31 Excentricidade.
- **Pés:** 24 esquerdo, 25 direito.

Separados por estatística: 12 e 21 (correlação de 12 com Impulsão 0,73), 13 e 15, 37 e 42, 43 e 51.

### Não confirmados

- 32 Saídas e 33 Socar: valores iguais no Trubin, atribuição fraca.
- Ocultos: 41 Jogo Sujo, 44 Consistência, 47 Jogos Importantes, 48 Propensão a Lesões, 49 Versatilidade.

## Personalidade, escala 1 a 20

Fica 18 bytes depois da data de nascimento: Adaptabilidade, Ambição, Lealdade, Pressão, Profissionalismo, Desportivismo, Temperamento, Controvérsia.
Ordem deduzida por estatística e jogadores conhecidos. Cerca de 2% dos jogadores têm valores fora do intervalo.

Confirmados por dados: Mbappé 192/197, Haaland 187/195, Trubin 146/155, Otamendi 138/159, Pavlidis 150/158.

## Fronteiras do registo de um jogador no save

- O registo de cada pessoa acaba em `u32 id, u32 uid, u32 uid`. O bloco de posições e atributos do jogador seguinte começa **43 bytes** depois desse `id`, e o registo dele fecha com `id + 1`. É a forma segura de reconhecer jogadores: não depende dos atributos, que nos mais fracos são quase todos baixos.
- 25 bytes antes dos nomes há uma data. Está vazia (`0x076c0001`) em quase todos; em cerca de 100 jogadores por save é uma data real, com bits extra acima dos 9 do dia. O significado não é conhecido.
- Com alcunha, o primeiro ou o último nome podem ser `0xffffffff`.
- O nome só pode ser procurado até ao fim do próprio registo. Sem esse limite, apanha-se o nome da pessoa seguinte.
- Medido no save do Freiburg: 150 291 jogadores, contra 140 588 com as regras antigas.
