# ADR-003: Estrutura do Repositório, Workspace e Build

- **Status:** Aceito (revisado em 2026-12-11)
- **Escopo:** Organização física do repositório, workspace Cargo e build
  Wasm/desktop. Este repositório é a fonte única da documentação; o Google
  Drive guarda apenas o histórico anterior.

---

## Contexto

O desenvolvimento é conduzido pela Blau em terminal Linux, mirando Wasm
como alvo principal e desktop/APK depois (`ADR-002`). Sem organização
desde o M0, fontes brutos, fases e código se misturam e inflam o bundle.
A experiência anterior também mostrou o custo de documentação duplicada
em vários lugares com o mesmo nome: spec mora aqui, versionada, ou não
mora em lugar nenhum.

## Decisão

1. **Hospedagem:** repositório Git na Gambi (`gambi.2lp.in`), como o resto
   da fábrica. Arquivos pesados de origem ficam fora de `assets/`.
2. **Estrutura de diretórios:**

```text
fera-do-futebol/
├── README.md
├── docs/                    # SPECs e ADRs — fonte única
├── crates/
│   ├── fera-core/           # simulação determinística, sem engine
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── intent.rs    # IntentState
│   │       ├── player.rs    # PlayerState e física de embalo
│   │       ├── ball.rs      # BallState, chutes, voleio
│   │       ├── level.rs     # formato de fase e validação
│   │       └── world.rs     # tick da simulação e eventos
│   └── fera-app/            # shell macroquad
│       └── src/
│           ├── main.rs      # loop, AppState, acumulador de timestep
│           ├── input.rs     # teclado + gamepad + touch -> IntentState
│           ├── render.rs    # rabisco procedural, paper-doll, HUD
│           ├── audio.rs     # reprodução dos OGG gerados
│           └── save.rs      # localStorage (Wasm) / arquivo (nativo)
├── assets/                  # só finais otimizados, vão para o bundle
│   ├── levels/              # fases em texto (SPEC-002)
│   └── audio/               # OGG gerados pelo script de síntese
├── tools/                   # geradores: síntese de áudio, utilidades
├── art_src/                 # fontes brutos — fora do bundle, no .gitignore
├── web/                     # index.html (paisagem, touch-action: none), ícones
└── Cargo.toml               # workspace
```

3. **Build:**
   * `cargo test` no `fera-core` é o portão de qualidade da física —
     roda headless, sem GPU, em segundos.
   * Wasm: `cargo build --target wasm32-unknown-unknown --release` com o
     `web/index.html` do macroquad; perfil de release com `opt-level = 3`
     e strip. Sem LTO pesado nem `codegen-units = 1` por padrão: o bundle
     do macroquad já é pequeno, e tempo de build nesta máquina é recurso
     de iteração. Otimização de tamanho só com medição mostrando
     necessidade.
   * Desktop: `cargo run -p fera-app`. APK (M6): `cargo-quad-apk`.
   * Convenções da fábrica: CCCP para commits/hooks, Gossnab para
     releases quando houver o que lançar.

## Consequências e Árvore de Decisão para a Natasha

* **Positivas:** separação core/shell visível na árvore; `assets/` enxuto;
  documentação com um único endereço.
* **Regras:**
  * Nenhuma dependência do `fera-core` para o `fera-app`, macroquad ou
    qualquer crate de janela/áudio. Se um `use` desses aparecer no core,
    a fronteira quebrou — corrigir na hora.
  * Antes de escrever lógica de jogo no M1, validar o esqueleto:
    `cargo test` verde e build Wasm abrindo a página em paisagem.
  * Spec nova ou alterada entra por commit neste repo, com a árvore de
    decisão para a Natasha quando a mudança for de rumo. Nada de editar
    cópia no Drive.

## Publicação contínua (2026-12-12)

`https://fera.2lp.in` é servido pelo Caddy do obitwo a partir de um
watcher (tulipa-infra, spec-121) que busca a branch `web` deste repo a
cada 60 s e publica o conteúdo de `dist/` atomicamente. Contrato do
lado do jogo: a branch `web` contém `dist/` com exatamente
`index.html`, `mq_js_bundle.js`, `macroquad-gamepads-0.1.js` e
`fera-app.wasm`. Publicar é rodar `tools/publish-web.sh`, que gera o
build, atualiza a branch `web` e faz push; em até ~1 min o site
reflete. Rollback é reverter o commit na branch `web`. O repo
`tulipa-infra` é off-limits para a Blau: só leitura e tickets.
