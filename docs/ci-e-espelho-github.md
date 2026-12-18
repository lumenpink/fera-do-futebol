# CI e espelho no GitHub

Contrato permanente de como a CI do fera-do-futebol se divide entre
as duas forjas. Parte da migração de CI externa (onda 2, ticket
#51), no desenho fechado da fábrica: checks fora de casa,
publicação em casa.

## Canônica

A forja canônica é a Gambi (`gambi.2lp.in/lumen/fera-do-futebol`):
tickets, PRs e ciclo cccp nascem e fecham lá. O GitHub
(`github.com/lumenpink/fera-do-futebol`) é espelho público
(vitrine) e runner externo de checks, alimentado por push mirror
da Gambi (conferido sincronizado na main `e99d131` em 2026-12-18,
depois do cadastro do PAT nos campos de autorização do espelho).

Issues e PRs vivem na Gambi; merge é ato exclusivo da forja.

## Particularidade deste repo

O fera **não tem workflow canônico** (`.forgejo/workflows/`) nem CI
rodando na Gambi — e isso não trava nada deste contrato. O workflow
do GitHub nasce dos comandos de verificação que o workspace já
usa, e roda no runner padrão do GitHub, sem imagem gost-ci. Criar
o workflow canônico em casa é decisão separada, em ticket próprio,
se um dia fizer sentido.

## Workflow

`.github/workflows/ci.yml` — checks pro GitHub Actions, a partir
dos comandos do workspace Rust (`fera-core` + `fera-app`, lints
com `warnings = deny`):

- `cargo fmt -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `cargo build --workspace`

O job tem a guarda `if: github.server_url == 'https://github.com'`:
se a Forgejo ler este arquivo pelo fallback, o job é pulado sem
custo. Sem segredos: as dependências são todas públicas do
crates.io, sem registro interno.

Antes dos checks, o workflow instala a dependência de sistema do
`fera-app`: `libudev-dev`. A cadeia do `gilrs` (gamepad) compila
`libudev-sys` no Linux, e o runner puro do GitHub não traz o
pacote — sem ele, o build script morre em `pkg-config` (provado
no run 50316622105, o primeiro deste workflow; na máquina de
desenvolvimento o pacote já existe, por isso o ciclo local não
pegava).

Como não há CI da Gambi neste repo, o portão de merge do PR que
mexe neste workflow é o próprio ciclo local (fmt, clippy, test,
build) e a prova final é o run do Actions disparado pelo push do
espelho depois do merge.

## O que não entra

A publicação do jogo — build web e o watcher que alimenta
`fera.2lp.in` a partir da branch `web` — **não** é deste workflow:
é CD e fica em casa.

## Regra de sincronia

Quem mudar os comandos de verificação do workspace muda este
arquivo no mesmo ciclo, mantendo comandos e ordem idênticos ao
uso local. O teste de contrato
`crates/fera-core/tests/github_workflow_test.rs` trava o formato
deste workflow (guarda, comandos, ausência de segredos e de
passos de publicação).
