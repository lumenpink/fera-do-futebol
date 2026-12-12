# SPEC-003: Direção de Arte Procedural, Paper-Doll e Áudio Sintetizado

- **Status:** Especificado (revisado em 2026-12-11; substitui o pipeline
  ComfyUI/ControlNet na RTX da versão anterior — ver `ADR-004`)
- **Escopo:** Orçamento visual e sonoro fechado, tudo gerado por código
  neste repositório, sem difusão e sem GPU no caminho crítico.

---

## 1. Direção de Arte (*Motion Sketch* em Caderno)

* **Paleta restrita (4 cores base + destaque):**
  1. **Papel** `#F7F5EE` — fundo off-white quente de caderno.
  2. **Pauta/grade** `#B8D0E8` e margem `#E28A8A` — linhas azuis suaves e
     margem vertical vermelha discreta, geradas proceduralmente com
     paralaxe leve.
  3. **Nanquim/caneta** `#1C1E26` — contornos expressivos com variação de
     espessura.
  4. **Destaque do Pedro:** cabelo loiro `#F2B705`, uniforme `#E63946` /
     `#1D3557` — leitura imediata da silhueta em alta velocidade.
* **Regra de simplicidade:** nenhum cenário usa pintura digital complexa.
  Terreno, fundo e entidades são traços vetoriais desenhados em tempo real
  a partir dos dados da fase, com jitter de nanquim semeado (determinístico
  por vértice, para o traço não "ferver" entre frames).

## 2. Pedro como Paper-Doll Procedural (sem spritesheet)

Em vez de 32 quadros gerados por difusão, o Pedro é um boneco de partes —
cabeça, tronco, braços, pernas, chuteiras — desenhadas como traços e
animadas por código a partir do estado da simulação:

| Estado | Animação procedural |
| :--- | :--- |
| `Idle` | Respiração leve, balanço de joelhos, cabelo espetado. |
| `Run` / `SlopeMomentum` | Ciclo de corrida cuja frequência e inclinação do tronco seguem a velocidade e o ângulo da rampa; linhas de velocidade atrás do calção acima de `v_base`. |
| `Jump_Up` / `Fall_Down` | Braços abertos no impulso, pernas flexionadas na queda; pose interpola pela velocidade vertical. |
| `DoubleJumpFlip` | Rotação completa do boneco agrupado ao longo do impulso, com rastro circular rabiscado. |
| `Slide` | Corpo rente ao chão, perna estendida, poeira de grafite. |
| `WallSlide` | Mão e chuteira apoiadas na parede, corpo afastado. |
| `Kick` / voleio | Arco de perna amplo com arco de impacto branco/amarelo. |
| `Hurt` | Inclinação para trás, expressão de susto, estrelinhas de giz. |
| `Celebrate` | Braços erguidos ao cruzar o gol ou pegar a taça. |

Vantagens sobre spritesheet: a animação responde continuamente a
velocidade e inclinação (o embalo fica visível no corpo), não há
inconsistência entre quadros, e ajustar uma pose é ajustar um parâmetro,
não regenerar imagem. Se o charme do boneco vetorial não bastar no M4, o
plano B é gerar **uma** imagem-herói do Pedro, aprovar, e recortá-la em
partes texturizadas do mesmo rig — nunca 32 quadros soltos (`ADR-004`).

## 3. Entidades e Objetos Reativos

* **Bola:** círculo com costuras desenhadas em rotação conforme a física;
  squash ovalado por 80 ms no chute e no quique forte.
* **`BallSpawner`:** marca de giz no chão com seta discreta quando ativo.
* **Zagueiros de papelão:** corpo de caixa desenhado por traços, rodinhas,
  placa "PARE" ao alertar, dobra ao meio e voa girando ao ser derrubado —
  tudo transformação do mesmo desenho, sem quadros separados.
* **Cones:** um desenho só, girando e caindo por física procedural ao ser
  derrubado.
* **Juizão do Apito Dourado:** boneco maior no mesmo sistema de partes —
  flutuar, apitar, lançar, choque no placar, bandeira branca.
* **Coletáveis e partículas:** troféu com brilho rabiscado; três partículas
  universais — poeira de giz, faísca de impacto e estrelinha de tontura.

## 4. Áudio Sintetizado (13 arquivos OGG, gerados por script)

Nenhum áudio depende de gravação ou de DAW manual: um script no repo
(síntese em Rust ou ffmpeg) gera os arquivos de forma reprodutível.

| Categoria | Ativos |
| :--- | :--- |
| SFX de movimento e impacto (7) | `step_sketch`, `jump_whoosh`, `double_jump_flip`, `slide_scrape`, `wall_tap`, `player_bonk`, `cone_knock` |
| SFX de bola, inimigos e gol (4) | `ball_bounce`, `ball_kick`, `cardboard_hit`, `goal_cheer` |
| Trilhas (2) | `bgm_notebook_run` (Atos 1 e 2) e `bgm_final_whistle` (chefe do Ato 3) — loops chiptune curtos (30–45 s) gerados por sequenciador em código. |

Se um dia a trilha merecer composição manual, ela entra como arquivo
substituindo o gerado, sem mudar o jogo.

## 5. Árvore de Decisão para a Natasha

* **Por que procedural e não difusão?** Consistência, custo e controle:
  o traço de caderno é geometria simples, e o que o jogo precisa é de
  animação que responde à física. Difusão entrega quadros bonitos e
  inconsistentes que custam limpeza manual — lição aprendida no Ayvu em
  2026-12-11. Ver `ADR-004`.
* **Jitter semeado, nunca aleatório por frame:** o rabisco pode tremer de
  leve em movimento (charme), mas a semente vem do vértice/entidade, para
  o mundo não ferver parado.

---

## 6. Shell greybox do spike M1 (ticket #5)

O shell desenha a pista greybox a partir da mesma polilinha da colisão:
papel pautado com paralaxe, terreno em nanquim com hachura, Pedro como
boneco de palitos animado pela velocidade (corrida, salto, cambalhota no
pulo duplo, carrinho deitado) e HUD mínima com velocidade em px/s.
Câmera segue com lookahead proporcional à velocidade e suavização
exponencial, presa aos limites da pista. Acumulador de timestep fixo de
120 Hz com interpolação de posição entre ticks. Teclado: setas/AD movem,
Espaço/W/↑ salta, S/↓ carrinho, R reinicia a pista.
* Cambalhota do pulo duplo gira **para frente** (sentido do facing) e
  dura uma volta (~0,57 s), parando de pé mesmo se encostar na parede
  no meio — nunca girando até o chão (playtest 2026-12-11, #12).
* Cair abaixo da pista respawna no spawn (evento `Respawned` no core),
  em vez de cair para sempre fora da tela.
* M2 no shell: bola branca com gomos em nanquim, cones laranja que
  tombam, zagueiro como caixa de papelão patrulhando, alvo do
  KickSwitch, portão de grades, bandeira de checkpoint e corações no
  HUD. Invulnerabilidade pisca o Pedro.
* Fundo sincronizado (#24): a pauta e a margem se movem junto com o
  primeiro plano, sem paralaxe — os bonecos estão desenhados no
  caderno, não flutuando sobre ele. Grade quadriculada leve nos dois
  eixos, presa às coordenadas do mundo.
