# FM27 Save Tool

Ferramenta não oficial, sem ligação à Sports Interactive ou à SEGA.

Cria uma cópia de um save do Football Manager 27 com os atributos dos jogadores visíveis. O save original nunca é alterado.

## Como usar

1. Grava e fecha o FM27.
2. Abre a app. O último save abre sozinho. Para usar outro, escolhe-o na lista junto à pesquisa.
3. Se os atributos estiverem escondidos, carrega em **Mostrar atributos**.
4. No FM27, carrega o save novo, que termina em `(atributos visiveis)`.

Para editar com o jogo aberto, fecha o FM27, abre-o pelo botão **Abrir FM27 com editor** e carrega a carreira. Depois, usa **Editar** na ficha do jogador. As alterações aparecem no jogo depois de avançares um dia e só ficam no save quando gravares. Usa **Repor original** ou **Repor todos** para voltar aos valores anteriores enquanto o FM27 estiver aberto. Usa apenas em carreira individual.

Para consultar um jogador, escreve o nome, o clube ou o país na pesquisa. Em **Filtros** podes escolher posições, juntar condições sobre atributos e ordenar por qualquer valor. A app mostra o que está gravado no save e não altera nada.

Os atributos ocultos, como a consistência, continuam escondidos.

## Primeira abertura

A app não tem certificado pago, por isso o sistema mostra um aviso.

- **macOS:** tenta abrir a app, vai a Definições do Sistema > Privacidade e Segurança e escolhe **Abrir mesmo assim**.
- **Windows:** no aviso do SmartScreen, escolhe **Mais informações** e depois **Executar mesmo assim**.

## Estado

Projeto de uso pessoal, não destinado a publicação.

- **macOS:** núcleo testado com saves reais do FM27 27.0.0+2486695.
- **Windows:** o instalador (`.exe`) é gerado no GitHub. Só tem a cópia do save com atributos visíveis e a consulta de jogadores; o editor ao vivo é só para macOS. Ainda não testado com um save real.

## Desenvolvimento

```sh
npm install
cargo test --workspace
FM27_SAVE="/caminho/save.fm" cargo test -p fm_save --release -- --ignored --nocapture
npm run dev
npm run install-app
```

Os scripts em `reference/` documentam o método original.

---

# English

Unofficial tool, not affiliated with Sports Interactive or SEGA.

Creates a copy of a Football Manager 27 save with player attributes visible. Your original save is never changed. Close FM27, choose a save, press **Show attributes**, then load the new save in the game. Hidden attributes such as consistency stay hidden.

Windows support has not been tested with a real save yet.
