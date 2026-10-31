# Notas do `game_db`

Conclusões obtidas a analisar só dados do save (build 27.0.0+2486695).

- O bloco `game_db` tem 218 MB descomprimido. As tabelas de nomes guardam `u32 id, u32 tamanho, utf8`.
- Há cerca de 112 mil blocos de jogadores, entre os offsets 72 MB e 208 MB.
- O bloco de um jogador fica antes do cabeçalho da pessoa, a cerca de 700 a 1100 bytes.
- Cabeçalho da pessoa: `u32 nome, 0, u32 apelido, 0, u32 nome comum, 0, u32 tamanho, nome completo, u16 dia do ano, u16 ano`.
- Relativamente ao início das posições: `u16 capacidade atual` em -24 e `u16 potencial` em -22.
- Depois vêm 15 bytes de posições (1 a 20) e 54 bytes de atributos na escala 5 a 100.

## Posições confirmadas

Índice 0 é guarda-redes, 3 é defesa-central e 12 é ponta de lança.

## Atributos

Por posição: guarda-redes exclusivos nos índices 11 a 16, 19, 21 e 31 a 33. Pé esquerdo 24 e pé direito 25 são hipóteses fortes.
A ordem completa ainda não está confirmada: falta comparar com os valores mostrados no jogo.

Confirmados por dados: Mbappé 192/197, Haaland 187/195, Trubin 145/155, Otamendi 138/159, Pavlidis 150/158.
