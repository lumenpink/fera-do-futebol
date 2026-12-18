//! Contrato dos checks no GitHub (ticket #51, onda 2 da CI externa)
//! — ver `docs/ci-e-espelho-github.md`.
//!
//! O fera não tem workflow canônico na Gambi: o
//! `.github/workflows/ci.yml` é a única CI do repo e nasce dos
//! comandos de verificação do workspace. Este teste trava o formato
//! dele: guarda de `server_url`, os quatro comandos do workspace,
//! toolchain fixa e nada de segredos nem de passos de publicação
//! (a publicação do jogo é CD e fica em casa).

use std::fs;
use std::path::PathBuf;

fn espelho() -> String {
    let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    fs::read_to_string(raiz.join(".github/workflows/ci.yml"))
        .expect(".github/workflows/ci.yml deve existir (checks do ticket #51)")
}

#[test]
fn espelho_tem_guarda_de_server_url() {
    assert!(
        espelho().contains("if: github.server_url == 'https://github.com'"),
        "job do espelho precisa da guarda contra o fallback da Forgejo"
    );
}

#[test]
fn espelho_roda_os_checks_do_workspace() {
    let espelho = espelho();
    for comando in [
        "cargo fmt -- --check",
        "cargo clippy --workspace --all-targets -- -D warnings",
        "cargo test --workspace",
        "cargo build --workspace",
    ] {
        assert!(espelho.contains(comando), "espelho sem o check: {comando}");
    }
}

#[test]
fn espelho_instala_a_dependencia_de_sistema_do_gilrs() {
    // O fera-app depende de gilrs (gamepad), cuja cadeia no Linux
    // compila libudev-sys: sem o pacote libudev-dev do sistema, o
    // build script morre em pkg-config no runner puro do GitHub
    // (provado no run 50316622105; localmente o pacote já existe).
    assert!(
        espelho().contains("libudev-dev"),
        "workflow deve instalar libudev-dev antes dos checks"
    );
}

#[test]
fn espelho_usa_runner_padrao_do_github() {
    let espelho = espelho();
    assert!(
        espelho.contains("runs-on: ubuntu-latest"),
        "fera roda no runner padrão do GitHub, sem imagem gost-ci"
    );
    assert!(
        !espelho.contains("container:"),
        "fera não usa contêiner de CI neste workflow"
    );
    assert!(
        !espelho.contains("gost-ci"),
        "fera não usa imagem gost-ci neste workflow"
    );
}

#[test]
fn espelho_nao_publica_nem_usa_segredos() {
    let espelho = espelho();
    for proibido in [
        "secrets.",
        "GAMBI_2LP_IN_TOKEN",
        "GIT_2LP_TOKEN",
        "cargo publish",
        "publish-web",
        "build-web",
        "fera.2lp.in",
    ] {
        assert!(
            !espelho.contains(proibido),
            "espelho não deve conter '{proibido}': publicação do jogo é exclusiva de casa"
        );
    }
}

#[test]
fn espelho_nao_traz_o_par_de_no_proxy_que_o_github_rejeita() {
    let espelho = espelho();
    assert!(
        !(espelho.contains("no_proxy") && espelho.contains("NO_PROXY")),
        "no_proxy e NO_PROXY juntos no mesmo env invalidam o workflow no GitHub"
    );
}
