# SPEC-002: Formato de Fases em Polilinhas, Entidades e Colisão

- **Status:** Especificado (revisado em 2026-12-11; substitui o pipeline
  LDtk da versão anterior — ver `ADR-001`)
- **Escopo:** Formato de texto próprio das fases, contrato entre os arquivos
  de nível e o `fera-core`, catálogo de entidades e regras de colisão.

---

## 1. Por que formato próprio

O terreno do Fera é curva: rampas, arquibancadas inclinadas, half-pipe.
Editores de grade (LDtk, Tiled) quantizam a curva em células e não têm
desenho livre de polígonos de colisão. O formato da fase é, portanto, um
arquivo de texto legível e diffável no Git, com polilinhas de pontos em
coordenadas de mundo (pixels lógicos) e uma lista de entidades. A partir
do marco M3, um editor de pontos dentro do próprio jogo (arrastar vértices
com o mouse, salvar o arquivo) é a ferramenta de level design.

## 2. Métricas de Mundo

| Parâmetro | Valor | Justificativa |
| :--- | :--- | :--- |
| Resolução lógica de referência | 1280 × 720 px (16:9) | Escala em Full HD/HD e telas mobile em paisagem. |
| Altura do Pedro | 64 px em pé, 32 px em carrinho | Referência de escala para portas e travessões. |
| Diâmetro da bola | 24 px | Leitura clara em velocidade. |
| Espessura mínima de parede | 32 px | A 120 Hz e 650 px/s, o passo é ~5,4 px: sem tunneling. |
| Grade de autoria (snap opcional) | 16 px | Só ajuda de edição; a colisão é a polilinha, não a grade. |

## 3. Estrutura do Arquivo de Fase

Formato textual (RON ou JSON — fechar no M3, com preferência por RON pela
legibilidade em diff), um arquivo por ato em `assets/levels/`:

```text
Level {
    name: "ato1-campinho",
    size: (6400, 720),              // largura × altura do mundo, px
    solids: [                       // polilinhas fechadas ou abertas
        Polyline { kind: Ground, points: [(0, 640), (800, 640), (1400, 480), ...] },
        Polyline { kind: OneWay, points: [...] },
        Polyline { kind: NetBounce, points: [...] },
    ],
    hazards: [ Rect { x: ..., y: ..., w: ..., h: ... } ],   // Hazard_Out
    entities: [
        PlayerSpawn { pos: (128, 576), starts_with_ball: true },
        Checkpoint { pos: (3200, 512) },
        BallSpawner { pos: (2900, 576) },
        TrophyCollectible { pos: (1500, 400), golden: false },
        KickSwitch { pos: (...), target: "portao1", one_shot: true },
        GateBarrier { pos: (...), id: "portao1", starts_open: false },
        KnockableCone { pos: (...) },
        CardboardDefender { pos: (...), patrol_width: 256.0, shielded: false },
        GoalFinish { pos: (...), next_level: "ato2-vestiarios" },
    ],
    decor: [ /* rabiscos de fundo/frente, sem colisão */ ],
}
```

### Tipos de superfície (`kind`)

| Tipo | Comportamento |
| :--- | :--- |
| `Ground` | Sólido padrão: chão, rampas e paredes conforme o ângulo do segmento (`SPEC-001` §2). Atualiza `LastSafeGround` quando plano e seguro. |
| `OneWay` | Plataforma atravessável de baixo para cima (arquibancadas, prateleiras). Só colide caindo sobre ela. |
| `NetBounce` | Rede esticada/mola: impulso vertical fixo (820 px/s) ao tocar, preservando o momento horizontal. |
| `LowCeiling` | Não é tipo próprio: teto baixo é só `Ground` acima da cápsula; a regra de forçar `Slide` vem da altura livre (`SPEC-001` §2). |

`Hazard_Out` é retângulo de perigo (abismo/fora de linha), não superfície:
Pedro caindo perde 1 coração e volta ao `LastSafeGround`; bola caindo é
perdida sem penalidade (`SPEC-001` §4–5).

## 4. Catálogo de Entidades

| Entidade | Campos | Papel |
| :--- | :--- | :--- |
| `PlayerSpawn` | `starts_with_ball: bool` (padrão `true`) | Início do ato e retorno do Continue antes do checkpoint. |
| `Checkpoint` | — | Meio do ato; retorno do Continue depois de ativado. Um por ato. |
| `BallSpawner` | `respawn_cooldown: float` (padrão 1,0) | Só instancia bola se `has_ball == false` e não houver bola livre na sala. |
| `TrophyCollectible` | `golden: bool` | Mini-troféus nas linhas de embalo e arcos de pulo duplo. |
| `KickSwitch` | `target: string`, `one_shot: bool` | Alvo que dispara ao ser atingido pela bola em `Kicked`. |
| `GateBarrier` | `id: string`, `starts_open: bool` | Portão que abre/fecha pelo `KickSwitch` correspondente. |
| `KnockableCone` | `color_variant: int` | Derrubável; tropeçar freia sem tirar coração (`SPEC-001` §5). |
| `CardboardDefender` | `patrol_width: float`, `shielded: bool` | Patrulha horizontal; derrubado por chute ou carrinho; encostar sem carrinho tira 1 coração. |
| `RefereeBoss` | `arena_radius: float`, `hp: int` (padrão 3) | Exclusivo do Ato 3: lança cartões e bolas pesadas rebatíveis por voleio. |
| `GoalFinish` | `next_level: string` | Cruzar a linha encerra o ato, com ou sem bola. |

## 5. Validação de Fase (no `fera-core`, em teste)

Toda fase commitada passa por validação automática em `cargo test`:

* Polilinhas sem segmentos de comprimento zero nem auto-interseção óbvia.
* Existe exatamente um `PlayerSpawn`, um `Checkpoint` e um `GoalFinish`.
* Todo `KickSwitch` tem um `BallSpawner` antes dele no eixo de progressão
  (garantia anti-softlock da `SPEC-001` §4) e um `GateBarrier` com o `id`
  alvo existente.
* Contagem de troféus bate com o alvo do ato (30/35/20).

## 6. Árvore de Decisão para a Natasha

* **Por que texto e não binário/editor externo?** Fase em texto é diff,
  revisão e blame no Git; a Natasha de daqui a seis meses lê a fase sem
  abrir ferramenta nenhuma. O editor dentro do jogo escreve o mesmo
  arquivo que o teste valida.
* **`LastSafeGround`:** atualizado quando o Pedro está apoiado em `Ground`
  plano por mais de 0,25 s e a pelo menos 48 px de uma borda de abismo.
  É o ponto de retorno rápido da queda em `Hazard_Out` com corações
  restantes.
* **Posicionamento do `BallSpawner`:** logo após grandes sequências de
  abismos e antes de qualquer `KickSwitch` obrigatório. A validação do
  §5 cobra isso em teste, não na memória de quem desenhou a fase.

## Formato de texto das fases (M3, #26)

Uma entidade por linha, legível e diffável no Git, `#` comenta:

```text
spawn 120 560
segment -400 560 700 560 ground
segment 700 560 1400 900 ground
checkpoint 2850 460
spawner 2850 460
cone 500 560
defender 3550 760 160
switch 5820 618
gate 6000 640 6000 440
trophy 900 700
goal 6150 640
```

Superfícies: `ground`, `oneway`, `net`. Parser no core com erro por
linha, validação de spawn e segmentos, e `to_text` para o editor
exportar a fase editada no mesmo formato.
* Editor no jogo (#28): `E` alterna edição (simulação pausa), clique
  marca pontos de uma polilinha, `Enter` fecha a cadeia em segmentos,
  `T` põe troféu e `C` cone no cursor, `Backspace` desfaz o último
  segmento, `X` exporta a fase em texto no console e na tela.
