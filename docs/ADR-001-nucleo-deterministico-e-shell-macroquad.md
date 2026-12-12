# ADR-001: Núcleo de Simulação Determinístico + Shell Fino macroquad

- **Status:** Aceito (2026-12-11). Substitui a decisão anterior de
  Bevy + Avian2D + bevy-tnua + bevy_ecs_ldtk, registrada no Drive.
- **Escopo:** Arquitetura de código do jogo inteiro.

---

## Contexto

A decisão original (2026-12-09) adotava Bevy (ECS) com Avian2D para física,
bevy-tnua como controlador de personagem e LDtk via bevy_ecs_ldtk para
fases, justificada em parte pela fluidez de desenvolvimento com o
Antigravity (`agy`). Três fatos mudaram ou foram verificados em 2026-12-11:

1. O desenvolvimento passa a ser conduzido pela Blau, neste terminal
   (4 vCPU, 8 GB de RAM, sem display nativo). Build limpo de Bevy e link
   Wasm com LTO são lentos e pesados nessa máquina, e o bundle final fica
   na casa de 5–15 MB mesmo otimizado — peso morto para um jogo de
   ~10 minutos em rabisco de caderno.
2. Bevy, Avian, Tnua e bevy_ecs_ldtk andam em lockstep de versão: cada um
   só suporta um minor específico do Bevy, que quebra API a cada ~3 meses.
   São quatro relógios de breaking change para um jogo pequeno.
3. O LDtk não tem camada de desenho livre de polígonos (os tipos são
   IntGrid, Entities, Tiles e AutoLayer). A camada `Collision_Slopes`
   prevista na SPEC-002 original não existe no editor; rampas curvas e
   half-pipe — o coração do jogo — teriam de ser encodadas contra a
   ferramenta. Além disso, o Tnua é um controlador que busca
   velocidade-alvo, o que briga com a conservação de momento em descida;
   a spec original já previa um remendo de impulso tangencial externo
   caso ele fosse rígido demais. Quando o ADR nasce com plano B contra a
   lib escolhida, a lib está errada.

## Decisão

1. **Duas crates, uma fronteira dura:**
   * **`fera-core`** — simulação pura e determinística, sem nenhuma
     dependência de engine, janela ou relógio de parede. Física cinemática
     própria sobre polilinhas de segmentos (`SPEC-001`, `SPEC-002`),
     timestep fixo, entrada apenas via `IntentState`, saída como estado
     do mundo + eventos (som, partículas, dano). Testável headless:
     replay de sequências de input, altura de pulo, ganho de velocidade
     em rampa, anti-tunneling, regras de `BallSpawner` e corações.
   * **`fera-app`** — shell fino com **macroquad**: janela, renderização
     2D, áudio, leitura de teclado/touch e gamepad (crate `gamepads`),
     HUD e overlay touch. Compila em segundos, Wasm pequeno, touch nativo,
     APK via `cargo-quad-apk` no marco M6.
2. **Nenhuma física de terceiros.** Pedro é uma cápsula deslizando sobre
   segmentos com gravidade tangencial; a bola é um círculo contra
   segmentos; cones e zagueiros são corpos simples e roteirizados.
   Uma única autoridade física: o `fera-core`.
3. **Fases em formato de texto próprio** (polilinhas + entidades,
   `SPEC-002`), diffável no Git, com editor de pontos dentro do próprio
   jogo a partir do M3. Sem LDtk.
4. **Se o shell não servir um dia** (macroquad parar de ser mantido, por
   exemplo), o `fera-core` migra para outro shell — Bevy, Godot ou outro —
   sem perder o jogo. A aposta fica no núcleo, não na engine.

## Alternativas Consideradas e Rejeitadas

* **Bevy + Avian2D + Tnua + LDtk (decisão anterior):** rejeitada pelos
  motivos do contexto — custo de build nesta máquina, lockstep de versões,
  ausência de polígonos livres no LDtk e atrito do Tnua com embalo.
* **Godot 4:** excelente para sensação de plataforma e exportação, mas fora
  do ecossistema Rust/Cargo da fábrica, com cenas em formato próprio e
  iteração centrada em editor gráfico — o oposto do fluxo em terminal.
* **TypeScript + Canvas/Phaser:** iteração web rapidíssima, mas abandona a
  identidade Rust da fábrica e o núcleo testável em `cargo test`; desktop
  e APK virariam wrappers. Fica como plano C se o Wasm em Rust decepcionar.
* **Física escrita do zero sobre grade de tiles:** rejeitada — grade
  quantiza a curva e mata o embalo. Polilinha é o formato certo.

## Consequências e Árvore de Decisão para a Natasha

* **Positivas:** build de segundos, testes de física em `cargo test` sem
  GPU, bundle Wasm pequeno, uma só autoridade física, fases legíveis em
  diff. A Blau prova a física no terminal; a sensação é validada em
  playtest humano sobre o build Wasm.
* **Atenções / dívida controlada:**
  * macroquad é uma lib pequena; se faltar um recurso (shader específico,
    texto avançado), a ordem é: contornar no shell → contribuir/forkar →
    trocar o shell mantendo o core. Nunca contaminar o core com tipos do
    shell para "resolver rápido".
  * Determinismo exige disciplina: nada de `HashMap` com iteração
    dependente de hash na simulação, nada de relógio de parede, timestep
    fixo com acumulador no shell e interpolação só na renderização.
  * Se o spike M1 mostrar que a cápsula sobre segmentos trava em vértices
    ou perde embalo de forma não corrigível com snap e projeção tangencial,
    a árvore é: ajustar snap/ângulos primeiro; depois testar sensor de chão
    duplo; só então reabrir este ADR.

## Referência Fancy Pants (2026-12-12)

Não há código aberto oficial do Fancy Pants Adventures para transpor:
os projetos encontrados são recompilações/clones sem assets, e o
original é Flash proprietário. Transpomos os princípios públicos da
mecânica: aceleração e desaceleração graduais com derrapagem,
momento conservado em curvas e descidas, carrinho que acelera na
rampa, escalada de parede segurando o pulo e animação que lê a
física (inclinação na rampa, squash/stretch, rastro de velocidade).
