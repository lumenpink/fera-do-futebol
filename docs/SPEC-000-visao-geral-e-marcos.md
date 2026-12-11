# SPEC-000: Visão Geral, Roteiro e Marcos do Projeto Fera do Futebol

- **Status:** Especificado (revisado e alinhado em 2026-12-11)
- **Escopo:** Game Design Document enxuto, roteiro em 3 atos, mecânicas
  centrais, sistema de 3 corações com checkpoint e marcos de entrega.
- **Fonte única:** este repositório. Cópias no Google Drive são arquivo
  histórico; em caso de divergência, vale o que está aqui.

---

## 1. Identidade e Conceito Central

* **Título:** *Fera do Futebol* (referência afetiva ao episódio dos
  *Backyardigans*).
* **Gênero:** Plataforma 2D de alta fluidez baseado em momento/embalo
  (*momentum-based platformer*, estilo *Fancy Pants Adventures*).
* **Protagonista:** Pedro (13 anos), em estética de rabisco energético em
  caderno quadriculado/pautado — garoto loiro, esguio, cabelo espetado,
  chuteira, meião e calção de cor vibrante. Animação procedural por
  paper-doll (`SPEC-003`), sem spritesheet gerada por difusão.
* **Direção de Arte:** Alto contraste sobre papel pautado/quadriculado,
  traço de nanquim expressivo. O terreno é desenhado a partir da mesma
  polilinha da colisão (`SPEC-002`), então arte e física nunca desalinham.
* **Plataformas e Entradas:** WebAssembly no navegador como alvo principal,
  desktop nativo e Android APK depois, com suporte simultâneo a teclado,
  gamepad e touch desde a fundação (`ADR-002`).
* **Arquitetura:** núcleo de simulação puro e determinístico (`fera-core`)
  + shell fino macroquad (`fera-app`), conforme `ADR-001`.

---

## 2. Mecânicas Principais (Core Loop)

1. **Locomoção de Embalo e Pulo Duplo:**
   * Aceleração progressiva em retas, ganho de velocidade em rampas
     descendentes, conservação de momento em saltos, *coyote time* e
     *jump buffering* generosos.
   * **Pulo duplo com cambalhota (`DoubleJumpFlip`):** segundo salto aéreo,
     renovável ao tocar o chão ou executar `WallJump`.
2. **Manobras de Mobilidade:**
   * **Carrinho (*Slide*):** passa por baixo de travessões e obstáculos
     baixos mantendo ou aumentando a velocidade em declives.
   * **Quique na parede (*WallJump*):** escalada dinâmica entre paredes
     verticais (armários, arquibancadas, muros).
3. **Posse Real da Bola (`BallState`) e Reposição Condicional:**
   * O Pedro conduz a bola (`Dribbling`) ou a dispara com chute rasante,
     passe de carrinho ou voleio aéreo. As regras de posse em cada estado
     do personagem estão fechadas na `SPEC-001` §4.
   * Ao acertar alvos ou obstáculos, a bola rebate; em caminho livre, rola
     até parar e é recolhida ao passar por cima. Sem teleporte mágico: se
     a bola cair num abismo, o jogador segue a pé e coleta outra em pontos
     `BallSpawner` (que só ativam se `has_ball == false`).
4. **Sistema de 3 Corações, Dano Local e Checkpoint:**
   * Cada ato começa com **3 corações**. Dano de zagueiro, bola pesada,
     cartão vermelho ou queda em abismo custa 1 coração, com recuo e
     invulnerabilidade de 1,5 s, **continuando do ponto onde está**.
     Cone não tira coração: só freia e derruba (`SPEC-001` §3).
   * Cada ato tem um **checkpoint** no meio do caminho. Ao zerar os
     corações, a tela de Continue devolve o jogador ao checkpoint (ou ao
     início, se ainda não passou por ele), com os corações restaurados e
     os troféus já coletados mantidos.

---

## 3. Roteiro em 3 Atos (Escopo Fechado — ~3 a 4 min por ato)

### Premissa
O cartola rabiscado (**Juizão do Apito Dourado**) confiscou a bola oficial
da final do campeonato e fugiu pelas páginas de um caderno de rascunhos
gigante, espalhando obstáculos e zagueiros-robôs de papelão pelo caminho.

### Ato 1 — O Campinho do Recreio (Tutorial em Movimento, ~3 min)
* **Ambiente:** Quadra de cimento rabiscada, arquibancadas de madeira e
  redes de gol formando rampas curvas.
* **Foco:** Aceleração em rampas, saltos e pulo duplo sobre cones, carrinho
  por baixo de travessões baixos, chute em `KickSwitch` e coleta de 30
  mini-troféus até o gol.

### Ato 2 — O Túnel dos Vestiários e Arquibancada (~3,5 min)
* **Ambiente:** Corredores inclinados, armários empilhados e molas feitas
  de redes esticadas (`Net_Bounce`).
* **Foco:** Encadear wall-jumps verticais, derrubar zagueiros-robôs de
  papelão e coletar 35 mini-troféus.

### Ato 3 — A Final no Estádio de Rabiscos (Chefe Único, ~3 min)
* **Ambiente:** Arena curva em meia-lua (*half-pipe* de estádio) que mantém
  o jogador em movimento contínuo.
* **Desafio:** O Juizão, num camarote suspenso, lança cartões vermelhos e
  bolas pesadas. O jogador usa as rampas laterais para ganhar altura,
  intercepta as bolas no ar com voleios e acerta o placar eletrônico três
  vezes para recuperar a taça.

---

## 4. Marcos de Desenvolvimento

| Marco | Objetivo | Critério de pronto |
| :--- | :--- | :--- |
| **M0 — Fundação e Documento** | Repo na Gambi, specs/ADRs corrigidos como fonte única, workspace Rust compilando para desktop e `wasm32`. | Documentos alinhados neste repo; build vazio verde nos dois alvos. |
| **M1 — Spike de Movimento** | Validar a sensação de embalo: pista greybox com rampa, half-pipe, corrida, pulo duplo, carrinho e wall-jump, com `IntentState` (teclado + gamepad; overlay touch mínimo). Publicado em Wasm para playtest. | Embalo gostoso em rampas curvas sem travar em vértices, validado em playtest real. Se não for gostoso aqui, para e repensa antes de conteúdo. |
| **M2 — Bola, Corações e Interações** | Posse real da bola, rebote, `BallSpawner` condicional, voleio, dano local, checkpoint e Continue. | Bola responde a chutes/rebotes; corações descontam no local; Continue volta ao checkpoint. |
| **M3 — Formato de Fases e Ato 1** | Carregamento de fases do formato de texto próprio (`SPEC-002`), editor de pontos dentro do jogo, Ato 1 completo jogável. | Ato 1 carregado de arquivo, com `BallSpawner`, coletáveis, checkpoint e tela de conclusão. |
| **M4 — Arte, Áudio e Atos 2 e 3** | Substituir greybox pelo visual de caderno procedural, áudio sintetizado e concluir Atos 2 e 3 (chefe). | Campanha completa jogável com trilha e efeitos sincronizados. |
| **M5 — Empacotamento Web e Desktop** | Build Wasm otimizado (paisagem, touch validado) e binários desktop. | Jogo em URL estática a 60 FPS no navegador, desktop e mobile, sem travamento de áudio. |
| **M6 — Android Nativo (APK)** | APK via `cargo-quad-apk`, reaproveitando touch e gamepad validados no M5. | APK instalável com touch e Bluetooth responsivos. Só se a PWA/Wasm não bastar. |
