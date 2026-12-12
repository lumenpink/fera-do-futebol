#!/usr/bin/env bash
# Publica o build atual na branch `web`, que o watcher do obitwo
# (tulipa-infra spec-121) busca a cada 60s para servir fera.2lp.in.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
export GIT_SSH_COMMAND="${GIT_SSH_COMMAND:-ssh -o BatchMode=yes -o IdentitiesOnly=yes -o StrictHostKeyChecking=accept-new -i $HOME/.ssh/id_ed25519 -o ProxyCommand='python3 $HOME/workspace/custom-connectors/custom.gambi/bin/ssh-proxy.py %h %p'}"

if [[ -n "$(git status --porcelain)" ]]; then
    echo "arvore suja; commite antes de publicar" >&2
    exit 1
fi
main_ref="$(git rev-parse --short HEAD)"
git fetch -q origin web || true
build_number=$(( $(git rev-list --count origin/web -- dist 2>/dev/null || echo 0) + 1 ))
export FERA_BUILD="$build_number"
./tools/build-web.sh >/dev/null
# Guarda os 4 arquivos do contrato fora da arvore.
staging="$(mktemp -d)"
trap 'rm -rf "$staging"' EXIT
cp dist/index.html dist/mq_js_bundle.js dist/macroquad-gamepads-0.1.js dist/fera-app.wasm "$staging/"
git checkout -q -B web origin/web 2>/dev/null || git checkout -q -B web
mkdir -p dist
rm -f dist/*
cp "$staging"/* dist/
git add -f dist/
if git diff --cached --quiet; then
    echo "build identico ao publicado (numero atual: $((build_number - 1))); nada a fazer"
else
    git commit -q -m "chore(web): build $build_number de $main_ref para fera.2lp.in"
    git push -q origin web
    echo "publicado: build $build_number a partir de $main_ref; watcher aplica em ate 60s"
fi
git checkout -q main
./tools/build-web.sh >/dev/null
