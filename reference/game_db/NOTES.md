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

## Memória do jogo

- O objeto do jogador guarda os mesmos 69 bytes do save, antecedidos por um ponteiro fixo da sessão. As cópias das fotografias de jogo não têm esse ponteiro.
- Capacidade e potencial são `u16` em +276 e +278 a partir das posições. O byte em +282 parece ser a capacidade máxima atingida.

A ficha do jogador não mostra logo o valor escrito em memória: no teste feito pela app, só apareceu depois de avançar um dia. Depois disso, manteve-se e ficou no save gravado.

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
