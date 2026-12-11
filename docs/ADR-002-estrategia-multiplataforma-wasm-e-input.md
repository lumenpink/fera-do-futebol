# ADR-002: Estratégia Multiplataforma (Wasm Primeiro, Desktop e APK) e Entrada Unificada Tripla

- **Status:** Aceito (revisado em 2026-12-11 para o shell macroquad;
  a estratégia de alvos e de entrada não mudou)
- **Escopo:** Alvos de distribuição e arquitetura de entrada.

---

## Contexto

O Fera do Futebol roda em computadores e em dispositivos móveis, pelo
navegador (WebAssembly) ou empacotado (desktop e APK). Um plataforma de
embalo exige resposta imediata: touch não pode ser remendo tardio.
Teclado, gamepad e touch coexistem desde o núcleo. Além disso, o
desenvolvimento acontece num terminal sem display nativo — o build Wasm é
também a forma de testar visualmente durante o desenvolvimento.

## Decisão

1. **Alvos de distribuição, nesta ordem:**
   * **WebAssembly (`wasm32-unknown-unknown`):** alvo principal. Roda em
     PC, celular e tablet pelo navegador, sem instalação; é o canal de
     playtest desde o spike M1.
   * **Desktop nativo (Linux/Windows):** mesma base de código, binário
     direto do shell macroquad.
   * **Android (APK):** só no marco M6, via `cargo-quad-apk`, e apenas se
     a experiência Wasm/PWA não bastar. Não travar o protótipo com
     NDK/SDK antes de a física estar fechada.
2. **Entrada tripla simultânea e nativa:**
   * **Teclado:** setas/WASD + pulo, carrinho, chute/voleio.
   * **Gamepad:** USB/Bluetooth, via crate `gamepads` (gilrs no desktop,
     Gamepad API na web), como plugin do macroquad.
   * **Touch:** HUD virtual adaptativo, ativado ao detectar toque ou
     alternável manualmente.
3. **Arquitetura de entrada desacoplada (`IntentState`, `SPEC-001` §1):**
   os três dispositivos alimentam uma única estrutura de intenção; a
   simulação nunca lê hardware diretamente. Testes do `fera-core` injetam
   `IntentState` sintéticos — replay é só uma sequência gravada disso.

## Design de Ergonomia Touch

* **Lado esquerdo — thumbstick analógico flutuante:** o toque na metade
  esquerda cria o direcional relativo ao ponto inicial de contato, com
  zona morta configurável; inclinar para baixo em movimento ativa o
  carrinho; inclinar para cima/baixo modula a mira do chute (`aim_y`).
* **Lado direito — 2 botões grandes:** **Pular** e **Chutar/Voleio**, bem
  espaçados. Nada de combinações de três dedos.
* **Assistências:** coyote time e jump buffering mais generosos quando o
  último input ativo é touch.

## Consequências e Árvore de Decisão para a Natasha

* **Positivas:** o mesmo bundle Wasm roda no tablet, aceita gamepad
  Bluetooth e funciona no teclado do PC, sem modos separados. Playtest é
  abrir uma URL.
* **Restrições desde o M1:**
  * A caixa de areia de movimento já nasce com `IntentState` e overlay
    touch mínimo funcional, para validar ergonomia em tela pequena cedo —
    mas a validação de *sensação* do embalo é feita primeiro no teclado/
    gamepad; touch não bloqueia o spike.
  * No Wasm mobile: viewport em paisagem, `touch-action: none` no canvas,
    sem rolagem nem zoom acidental; áudio só após o primeiro toque/tecla
    (regra dos navegadores, já prevista no `AppState`).
  * Se o gamepad via `gamepads` falhar em algum alvo, a ordem é:
    contornar no shell → trocar a crate de gamepad → nunca vazar leitura
    de hardware para o `fera-core`.

## Implementação do overlay touch e gamepad (ticket #6)

* `gamepads` entra com `default-features = false` (plugin macroquad, sem
  wasm-bindgen) e o JS `web/macroquad-gamepads-0.1.js` vendorizado.
  Analógico esquerdo move (zona morta 0,18), botão sul salta, gatilho/
  botão leste dá carrinho, botão oeste chuta.
* Overlay touch: thumbstick flutuante na metade esquerda (arrastar para
  baixo = carrinho, inclinação vertical vira `aim_y`), botões PULAR e
  CHUTAR na direita. Overlay aparece no primeiro toque e some ao usar
  teclado/gamepad; `active_device` acompanha o último input.
* Merge de intenções: teclado, gamepad e touch somam no mesmo
  `IntentState`, com `move_x` clampado em `[-1, 1]`.
