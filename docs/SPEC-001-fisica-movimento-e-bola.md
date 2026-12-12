# SPEC-001: Física de Movimento, Máquina de Estados e Mecânica da Bola

- **Status:** Especificado (revisado em 2026-12-11)
- **Escopo:** Física de plataforma baseada em embalo sobre polilinhas,
  máquina de estados do jogador com pulo duplo, comportamento da bola
  (posse real, rebote e `BallSpawner`), 3 corações com dano local e
  checkpoint, e parâmetros iniciais de calibração. Tudo isto vive no
  `fera-core` (`ADR-001`), determinístico e testável headless.

---

## 1. Camada de Intenção de Entrada (`IntentState`)

Nenhum sistema de física ou animação lê hardware diretamente. Cada tick de
simulação consome um `IntentState` consolidado pelo shell (`ADR-002`):

| Campo | Tipo lógico | Semântica |
| :--- | :--- | :--- |
| `move_x` | Float `[-1.0, 1.0]` | Direção e intensidade horizontal desejada (zona morta aplicada na leitura analógica/touch). |
| `jump_pressed` | Bool (borda de subida) | Aciona o jump buffer ou o pulo duplo no ar. |
| `jump_held` | Bool (contínuo) | Altura variável do primeiro salto (soltar cedo corta a subida). |
| `slide_held` | Bool (contínuo) | Mantém carrinho enquanto pressionado ou sob teto baixo. |
| `kick_pressed` | Bool (borda de subida) | Tenta chute (no chão) ou voleio (no ar). Sem bola, não invoca nada. |
| `aim_y` | Float `[-1.0, 1.0]` | Mira vertical do chute: para cima, rasante ou para baixo no ar. No teclado, setas/WASD; no touch, inclinação do thumbstick. |
| `active_device` | Enum (`Keyboard`, `Gamepad`, `Touch`) | Só para ícones do HUD e tolerância extra de coyote time no touch. |

A simulação roda em **timestep fixo de 120 Hz** com acumulador no shell e
interpolação apenas na renderização. A 650 px/s, cada tick avança ~5,4 px —
abaixo da espessura mínima de parede (32 px), sem tunneling e sem precisar
de CCD.

---

## 2. Modelo Físico: Cápsula sobre Polilinhas

O terreno sólido é um conjunto de **polilinhas de segmentos** (`SPEC-002`),
não uma grade de tiles. O Pedro é uma cápsula (segmento vertical com raio)
que desliza sobre os segmentos:

* **Chão:** segmento cujo ângulo em relação à horizontal é ≤ 60° e que está
  abaixo do centro da cápsula. A normal do segmento define o "para cima"
  local; a tangente define a direção de corrida.
* **Embalo:** em descida, a componente tangencial da gravidade
  (`g · sin θ`) soma velocidade ao longo da tangente, até `v_max`. Em
  subida, subtrai. Ao voltar ao plano, o excesso decai por atrito com
  inércia de ~0,6 s.
* **Snap ao chão:** ao descer uma rampa ou passar por um vértice convexo
  em velocidade, a cápsula é projetada de volta ao segmento dentro de uma
  distância de snap, para não "decolar" em cada quebra de polilinha.
  Decolar só acontece em salto, mola ou borda de verdade.
* **Parede:** segmento com ângulo > 60°. Bloqueia o avanço, habilita
  `WallSlide`/`WallJump` no ar.
* **Teto:** segmento acima da cápsula; força permanência em `Slide`
  enquanto não houver altura livre para levantar.

A bola é um **círculo** contra os mesmos segmentos, com restituição e
atrito próprios. Cones e zagueiros são corpos simples roteirizados
(derrubar = animação física procedural, sem solver de corpos rígidos).

---

## 3. Máquina de Estados do Personagem (`PlayerState`)

```text
                 ┌──────────────────────────┐
                 │           Idle           │
                 └────────────┬─────────────┘
                              │ |move_x| > 0.1
                              ▼
┌──────────┐     ┌──────────────────────────┐     ┌──────────────────┐
│  Slide   │◄───►│           Run            │────►│  Airborne (Jump) │
└────┬─────┘     └────────────┬─────────────┘     └────────┬─────────┘
     │                        │                            │ jump_pressed (1x no ar)
     │                        ▼                            ▼
     │           ┌──────────────────────────┐     ┌──────────────────┐
     └──────────►│      SlopeMomentum       │◄───►│  DoubleJumpFlip  │
                 └──────────────────────────┘     └────────┬─────────┘
                                                           │ encosta parede
                                                           ▼
                                                  ┌──────────────────┐
                                                  │    WallSlide     │
                                                  └────────┬─────────┘
                                                           │ jump_pressed
                                                           ▼
                                                  ┌──────────────────┐
                                                  │     WallJump     │
                                                  └──────────────────┘
```

### Regras de transição e sensação

1. **Corrida e embalo (`Run` / `SlopeMomentum`):** no plano, acelera até
   `v_base`; em descida (θ > 10°), a gravidade tangencial leva acima de
   `v_base` até `v_max ≈ 1,8 × v_base`; o excesso decai no plano com
   inércia de ~0,6 s, preservando embalo para saltos longos.
2. **Carrinho (`Slide`):** altura da cápsula cai pela metade; sob teto
   baixo, permanece em `Slide` mesmo soltando o comando, até haver espaço
   para levantar. Em descida, atrito próximo de zero.
3. **Salto, pulo duplo, coyote time e jump buffering:**
   * Primeiro salto com corte de altura ao soltar o botão; coyote time de
     100 ms (teclado/gamepad) e 140 ms (touch); jump buffering de 120 ms.
   * `DoubleJumpFlip`: 1 vez por saída do chão (recarrega ao tocar o chão
     ou executar `WallJump`); impulso vertical renovado, cambalhota
     completa e partículas de giz no ponto do impulso.
4. **Parede (`WallSlide`/`WallJump`):** encostar em parede no ar reduz a
   queda a deslize controlado; pular aplica impulso diagonal de 45°,
   recarrega o pulo duplo e bloqueia retorno contra a mesma parede por
   150 ms.

---

## 4. Física da Bola: Posse Real, Perda e Reposição

A bola não tem teleporte nem botão de invocação. Regras de posse por
estado do Pedro — fechadas para não virar teleporte disfarçado:

| Estado da bola | Comportamento | Transição |
| :--- | :--- | :--- |
| **`Dribbling`** | Bola cinemática junto aos pés, com leve quique sincronizado à velocidade. `has_ball = true`. | `kick_pressed` → `Kicked`; entrar em `Slide` → passe de carrinho (bola sai rasante à frente, `Kicked` fraco); `WallJump` ou queda longa → bola se solta (`Free`) no ponto onde estava. Pulo simples e pulo duplo mantêm a posse. |
| **`Kicked`** | Alta velocidade, rastro de rabisco, derruba cones, desmonta zagueiros, ativa `KickSwitch`. Direção = frente do Pedro modulada por `aim_y`. | Ao colidir com alvo/parede, rebate com restituição; após 0,45 s sem impacto, vira `Free`. |
| **`Free`** | Física completa: gravidade, quique, atrito no chão, rotação visual. Cair em `Hazard_Out` = perdida (`Despawned`), sem penalidade. | Pedro passar por cima no chão → `Dribbling`. |

### Reposição condicional (`BallSpawner`)
* Trechos de plataforma pura não penalizam estar sem bola.
* Antes de qualquer desafio que exija chute (`KickSwitch`, sequência de
  zagueiros), o level design coloca um `BallSpawner`: inativo se
  `has_ball == true` ou se já houver bola livre na sala; caso contrário,
  disponibiliza uma bola quicando para coletar ao passar.
* **Garantia anti-softlock:** nenhuma porta ou interruptor dependente de
  chute existe sem `BallSpawner` na mesma sala ou imediatamente antes.

---

## 5. Sistema de Vidas: 3 Corações, Dano Local e Checkpoint

O Pedro começa cada ato com **3 corações**.

* **Fontes de dano (4 gatilhos):** zagueiro-robô de papelão sem derrubá-lo
  antes; bola pesada do Juizão; cartão vermelho do Juizão; queda em
  abismo (`Hazard_Out`).
* **Cone não tira coração.** Tropeçar num cone correndo derruba o cone,
  freia o Pedro e toca o tropeço — punir com coração quem está embalado
  puniria o core loop. Pular, dar carrinho ou acertar com a bola derruba o
  cone sem frear.
* **Enquanto restarem corações:** animação `Hurt` (~0,4 s), recuo leve,
  −1 coração, 1,5 s de invulnerabilidade piscando, **continuando do ponto
  onde está**. Queda em abismo devolve à última borda segura
  (`LastSafeGround`, `SPEC-002`).
* **Checkpoint:** um por ato, no meio do caminho (entidade `Checkpoint`).
  Ao zerar os corações, a tela de Continue devolve ao checkpoint já
  ativado — ou ao `PlayerSpawn`, se ainda não passou por ele — com
  3 corações, bola nos pés e troféus coletados mantidos. Voltar ao início
  de um ato de 3 minutos por três erros é punição desproporcional para o
  público do jogo; o checkpoint é o meio-termo.

---

## 6. Tabela de Calibração Inicial

| Parâmetro | Valor inicial | Observação |
| :--- | :--- | :--- |
| Timestep da simulação | 120 Hz fixo | Renderização interpolada; determinismo total. |
| Gravidade do jogador | 1800 px/s² | Mais pesada que a real, sem sensação flutuante. |
| Velocidade base (`v_base`) | 360 px/s | Corrida padrão no plano. |
| Velocidade máxima (`v_max`) | 650 px/s | Embalando em rampas ou carrinho. |
| Impulso do 1º salto | 680 px/s | Altura máxima ≈ 128 px (2 células). |
| Impulso do pulo duplo | 600 px/s | Renovação limpa no ar. |
| Invulnerabilidade pós-dano | 1,5 s | Evita perda múltipla no mesmo obstáculo. |
| Gravidade da bola | 1200 px/s² | Mais leve que o jogador, facilita voleio. |
| Velocidade do chute | 920 px/s | Cruza meia tela em ~0,7 s. |
| Restituição da bola | 0,72 | Quique vivo e retorno previsível. |

Estes números são ponto de partida para o spike M1, não verdade revelada:
o critério de ajuste é o playtest, e cada mudança de calibração deve vir
com o teste de replay atualizado no `fera-core`.

---

## 7. Árvore de Decisão para a Natasha

* **Por que física própria sobre polilinhas, e não um motor de física?**
  O jogo tem um personagem, uma bola e obstáculos roteirizados. Um solver
  de corpos rígidos traria não-determinismo prático, tuning opaco e uma
  segunda autoridade física. Cápsula + segmentos é auditável, testável e
  faz exatamente o embalo que o design pede. Ver `ADR-001`.
* **Por que o retorno é ao checkpoint, e não ao início da fase?** Com dano
  local, cada coração já tem valor real de progressão. O Continue existe
  para o fracasso acumulado; devolver ao início de um ato de 3 minutos
  transformaria três tropeços em replay forçado. Checkpoint no meio
  mantém consequência sem frustração.
* **Por que cone não tira coração?** Porque o jogo recompensa embalo;
  cobrar coração por estar rápido ensina o jogador a jogar devagar, o
  oposto do design. Cone cobra velocidade, que é a moeda certa ali.

---

## 8. Contrato de API do `fera-core` (ticket #3)

Coordenadas em pixels, `y` para baixo, origem no canto superior esquerdo
do mundo. `Player.pos` é o centro dos pés; a cápsula tem raio 16 px e
altura 64 px em pé.

```rust
pub struct IntentState { move_x: f32, jump_pressed: bool, jump_held: bool,
    slide_held: bool, kick_pressed: bool, aim_y: f32, active_device: ActiveDevice }
pub struct Segment { a: Vec2, b: Vec2, surface: Surface } // Ground|OneWay|NetBounce
pub struct Level { segments: Vec<Segment>, spawn: Vec2 }
pub struct World { /* level, player, tick */ }
impl World {
    pub fn new(level: Level) -> Self;
    pub fn step(&mut self, intent: IntentState) -> &[Event]; // 1 tick de 120 Hz
    pub fn player(&self) -> &Player; // pos, vel, facing, grounded, ground_normal
    pub fn level(&self) -> &Level;
}
```

Invariantes testadas por replay headless: corrida no plano tende a
`v_base` sem passar dele por input; descida ganha velocidade além de
`v_base` até `v_max`; vértice convexo em descida não descola do chão
(snap); parede a `v_max` não sofre tunneling; sem input no plano, o
excesso de embalo decai em ~0,6 s.

---

## 9. Transições de salto, carrinho e parede (ticket #4)

* **Salto:** impulso 680 px/s ao longo da normal do chão (altura ~128 px
  no plano). Soltar o botão subindo corta `vel.y` pela metade, uma vez.
* **Coyote time:** 100 ms (12 ticks) após sair do chão sem saltar; 140 ms
  (17 ticks) no touch. **Jump buffer:** 120 ms (14 ticks) antes de pousar.
* **Pulo duplo:** impulso vertical de 600 px/s, 1× por saída do chão;
  recarrega ao pousar ou ao dar wall-jump.
* **Carrinho (`Slide`):** altura 32 px enquanto `slide_held` no chão ou
  sob teto baixo; atrito menor que o da corrida, gravidade tangencial
  continua valendo (carrinho em descida embala). Levantar exige altura
  livre de 64 px acima dos pés.
* **Wall slide/jump:** encostado em parede no ar, queda limitada a
  180 px/s; saltar empurra a 420 px/s para longe da parede e 620 px/s
  para cima, com lockout de retorno de 150 ms (18 ticks).

## Correções do primeiro playtest (ticket #9)

* Segmento de chão da pista greybox fica abaixo de 50°: acima de 60° o
  classificador trata como parede, e o half-pipe original terminava a
  61°, virando parede invisível no topo da subida.
* Borda de salto/chute no teclado é derivada da transição
  solto→segurado no shell. `is_key_pressed` repete com o auto-repeat do
  navegador e disparava a cambalhota segurando Espaço; cambalhota é só
  no segundo toque.
* Wall-jump é impulso cheio: o corte de subida ao soltar o botão vale
  para salto do chão e cambalhota, nunca para o quique na parede —
  senão tocar Espaço faz voltar à parede mais baixo do que saiu
  (playtest 2026-12-11, ticket #10).
* Afastamento do wall-jump é 300 px/s: a 420 o retorno à parede levava
  ~0,85 s e o ciclo perdia altura com timing humano, mesmo com impulso
  cheio (ticket #11). Teste de regressão usa timing humano — tocar já
  deslizando na parede — não o toque antecipado da simulação.

## Bola no M2 (tickets #13–#16)

* Pedro começa com a bola (`Dribbling`, cinemática nos pés).
* `kick_pressed` com posse = chute rasante na direção do facing,
  modulado por `aim_y`; no ar vira voleio para cima.
* Carrinho com posse = passe rasante à frente; wall-jump ou queda
  longa solta a bola (`Free`) onde estava. Pulo e cambalhota mantêm.
* `Kicked` vira `Free` após 0,45 s sem impacto; bola livre quica com
  restituição 0,72, é coletada ao passar por cima e o `BallSpawner`
  só repõe se não houver bola em jogo.
* 3 corações; dano de zagueiro/abismo com invulnerabilidade de 1,5 s;
  cone só freia. Checkpoint no meio da pista; zerar volta a ele com
  3 corações e bola nos pés.
* Bola livre colide como círculo de raio 12 contra os mesmos segmentos,
  restituição 0,72 e atrito de rolamento; abaixo da pista ela some
  (`Despawned`) e o spawner repõe uma nova no ponto dele.
* Checkpoint do greybox fica no platô do half-pipe; passar por ele
  grava o ponto de retorno. Cair no abismo custa 1 coração e volta ao
  checkpoint (ou spawn); zerar os corações é Continue: volta ao
  checkpoint com 3 corações e bola nos pés.
* Greybox do M2: cones no plano e no platô, zagueiro de papelão
  patrulhando antes da parede, `KickSwitch` depois do túnel abrindo
  portão antes da parede final. Cone derrubado correndo freia; de
  carrinho ou com a bola, não. Zagueiro encostado tira coração;
  bola chutada desmonta ele.
* Correção de playtest (#20): a bola é sempre física. Conduzir é
  empurrar: no chão e perto, um empurrão suave mantém a bola à frente
  dos pés; virar de direção deixa a bola rolando com a inércia dela
  até parar, e pular deixa a bola no chão. Chute e passe exigem a
  bola perto dos pés; voleio, perto no ar.
* Pular com a bola (#22): saltar com a bola perto dos pés dá um
  chapéu nela — ela sobe junto, um pouco à frente, e dá pra emendar
  voleio com J no ar ou deixar cair e seguir conduzindo. Cone só
  tomba com chute ou carrinho; encostar conduzindo tropeça e freia,
  mas o cone fica de pé.
