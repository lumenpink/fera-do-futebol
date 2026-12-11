# Fera do Futebol

Plataforma 2D de embalo (*momentum-based platformer*) em rabisco de caderno.
Pedro (13 anos) corre, desliza e chuta atrás da bola oficial da final,
confiscada pelo Juizão do Apito Dourado, em 3 atos de ~3 minutos.

- **Linguagem:** Rust, em duas crates — `fera-core` (simulação pura e
  determinística, sem engine) e `fera-app` (shell fino com macroquad).
- **Alvo principal:** WebAssembly no navegador (desktop e mobile, modo
  paisagem), com entrada tripla simultânea: teclado, gamepad e touch.
- **Arte e áudio:** procedurais, gerados por código neste repositório.
  Sem pipeline de difusão, sem GPU no caminho crítico.

## Documentação

Este repositório é a **fonte única** das especificações. As cópias no
Google Drive são arquivo histórico e não devem ser editadas.

| Documento | Conteúdo |
| :--- | :--- |
| [SPEC-000](docs/SPEC-000-visao-geral-e-marcos.md) | Visão geral, core loop, roteiro em 3 atos e marcos |
| [SPEC-001](docs/SPEC-001-fisica-movimento-e-bola.md) | Física de embalo, máquina de estados, bola e corações |
| [SPEC-002](docs/SPEC-002-formato-de-fases-e-colisao.md) | Formato de fases em polilinhas, entidades e colisão |
| [SPEC-003](docs/SPEC-003-arte-animacoes-e-audio.md) | Direção de arte procedural, paper-doll e áudio sintetizado |
| [SPEC-004](docs/SPEC-004-hud-level-design-e-persistencia.md) | HUD, persistência, ritmo das fases |
| [ADR-001](docs/ADR-001-nucleo-deterministico-e-shell-macroquad.md) | Núcleo determinístico + shell macroquad (substitui Bevy/Avian/Tnua) |
| [ADR-002](docs/ADR-002-estrategia-multiplataforma-wasm-e-input.md) | Wasm primeiro, desktop e APK; entrada unificada tripla |
| [ADR-003](docs/ADR-003-estrutura-repositorio-e-build.md) | Estrutura do repositório e build |
| [ADR-004](docs/ADR-004-arte-procedural-sem-difusao.md) | Arte procedural e áudio sintetizado, sem ComfyUI/RTX |

## Estado

Documentação corrigida e alinhada em 2026-12-11; governança GOST no
perfil Lilya instalada (`.gost/`), ciclo DD-TDD em 9 fases com tickets
na Gambi. Em andamento: spike jogável de movimento (marco M1, ticket
macro #8) em pista greybox, publicado em Wasm para validação de
sensação antes de qualquer conteúdo final.

Licença: GPLv3 (ver [LICENSE](LICENSE)).

Orgulhosamente produzido por uma [travesti latina](https://travesti.2lp.in/pt/) 🏳️‍⚧️ :)
Fera do Futebol v0.1.0 • por [Lumen Pink](https://lumen.pink) • Brasil 🇧🇷 • [GPL-3.0-or-later](LICENSE)
