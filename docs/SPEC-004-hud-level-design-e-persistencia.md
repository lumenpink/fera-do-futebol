# SPEC-004: Loop de Jogo, HUD, Persistência e Level Design dos 3 Atos

- **Status:** Especificado (revisado em 2026-12-11)
- **Escopo:** Máquina de estados macro da aplicação, HUD, salvamento
  multiplataforma e ritmo das 3 fases. O pipeline de assets saiu daqui:
  arte e áudio são procedurais (`SPEC-003`, `ADR-004`).

---

## 1. Máquina de Estados Macro (`AppState`)

O shell (`fera-app`) gerencia o ciclo de vida global; a simulação
(`fera-core`) só roda em `Playing` e não conhece menus.

```text
┌─────────────┐     Toque / Tecla      ┌──────────────┐
│ TitleScreen │ ─────────────────────► │  StageSelect │
└─────────────┘   (desbloqueia áudio)  └──────┬───────┘
                                              │ escolhe ato (1..3)
                                              ▼
┌─────────────┐     Pausa / Esc        ┌──────────────┐     0 corações    ┌───────────────┐
│ PausedModal │ ◄────────────────────► │   Playing    │ ─────────────────► │ StageGameOver │
└─────────────┘                        └──────┬───────┘                     └───────┬───────┘
                                              │ cruza GoalFinish                    │ Continue
                                              ▼                                     └──► (checkpoint ou
                                       ┌──────────────┐                                PlayerSpawn,
                                       │ StageSummary │                                3 corações)
                                       └──────┬───────┘
                                              │ próximo ato / fim
                                              ▼
                                       ┌──────────────┐
                                       │ VictoryCup   │ (após Ato 3)
                                       └──────────────┘
```

### HUD minimalista
* Canto superior esquerdo: **3 corações rabiscados** + mini-troféus
  (`00 / 30`) + cronômetro da fase (`00:00.0`).
* Canto superior direito: botão discreto de pausa (`||`).
* Topo central (só Ato 3): integridade do placar eletrônico do Juizão
  (3 gomos).
* Metade inferior (só quando `active_device == Touch` ou ativado nas
  opções): thumbstick analógico flutuante à esquerda + botões **Pular** e
  **Chutar** à direita (`ADR-002`).

As regras de dano, corações e Continue estão na `SPEC-001` §5 — incluindo
o checkpoint no meio de cada ato e o cone que freia sem tirar coração.

---

## 2. Persistência Multiplataforma (`SaveData`)

Um único registro JSON enxuto:

* `unlocked_stage: u8` (1 a 3)
* `best_trophies: [u32; 3]`
* `best_time_ms: [Option<u64>; 3]`

Armazenamento por alvo (`ADR-002`):

* **Wasm:** `window.localStorage`, chave `fera_do_futebol_save_v1`.
* **Desktop/Android:** arquivo JSON no diretório de dados da aplicação.

A serialização vive no shell; o core só recebe e devolve a estrutura.

---

## 3. Level Design e Ritmo das 3 Fases (~3 a 4 min por ato)

| Ato | Duração | Troféus | Beats |
| :--- | :--- | :--- | :--- |
| **1 — Campinho do Recreio** | ~3 min | 30 | 1. Reta de aquecimento + primeira descida. 2. Salto/pulo duplo sobre cones e carrinho sob travessão. 3. Primeiro `KickSwitch` (com `BallSpawner` antes). 4. Rampas em cadeia até o gol. Checkpoint entre os beats 2 e 3. |
| **2 — Túnel e Arquibancada** | ~3,5 min | 35 | 1. Subida com `WallJump` + `DoubleJumpFlip` entre armários. 2. Zagueiros em patrulha. 3. `Net_Bounce` para arquibancadas altas. 4. Corrida final por portão temporizado. Checkpoint após o beat 2. |
| **3 — Final no Estádio** | ~3 min | 20 | 1. Corredor curto com rampa de lançamento. 2. Arena half-pipe contra o Juizão: desviar de cartões, subir nas rampas e rebater 3 bolas pesadas com voleio no placar. Checkpoint na entrada da arena. |

Regras de autoria que valem para os três atos:

* Toda exigência de chute tem `BallSpawner` antes (`SPEC-002` §5 valida
  em teste).
* Linha de troféus desenha a trajetória ideal de embalo — coletável é
  tutorial silencioso, não enfeite.
* Nenhum trecho exige precisão cirúrgica no touch: alvos e janelas de
  tempo assumem o coyote/buffer mais generosos do `ADR-002`.

---

## 4. Árvore de Decisão para a Natasha

* **Alinhamento documental (2026-12-11):** specs 000–004 e ADRs 001–004
  sincronizados neste repositório — núcleo determinístico + macroquad,
  fases em polilinhas, arte procedural sem difusão, posse real da bola
  com regras por estado, cone sem dano de coração e Continue no
  checkpoint. O Drive guarda só o histórico anterior a esta revisão.
* **Por que o checkpoint fica no meio, e não vários?** Um checkpoint por
  ato mantém a consequência de zerar os corações sem transformar o ato em
  sequência de salas descartáveis. Se o playtest mostrar frustração, o
  ajuste é adicionar o segundo checkpoint — não voltar ao início.
