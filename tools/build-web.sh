#!/usr/bin/env bash
# Build Wasm do spike: gera dist/ (index + JS + wasm) e um HTML unico
# autocontido em dist/fera-do-futebol.html para playtest por link.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"

cargo build -p fera-app --target wasm32-unknown-unknown --release
mkdir -p dist
cp web/index.html web/mq_js_bundle.js web/macroquad-gamepads-0.1.js dist/
cp target/wasm32-unknown-unknown/release/fera-app.wasm dist/

# HTML unico: bundles inline e wasm em base64 via Blob URL.
{
    sed -n '1,/<body>/p' web/index.html
    echo '<canvas id="glcanvas" tabindex="1"></canvas>'
    echo '<div id="rotate">Vira o aparelho deitado pra jogar ⚽</div>'
    echo '<script>'
    cat web/mq_js_bundle.js
    echo '</script>'
    echo '<script>'
    cat web/macroquad-gamepads-0.1.js
    echo '</script>'
    echo '<script>'
    printf 'const wasmB64 = "'
    base64 -w0 dist/fera-app.wasm
    printf '";\n'
    cat <<'JS'
const bytes = Uint8Array.from(atob(wasmB64), (c) => c.charCodeAt(0));
load(URL.createObjectURL(new Blob([bytes], { type: "application/wasm" })));
JS
    echo '</script>'
    echo '</body>'
    echo '</html>'
} > dist/fera-do-futebol.html

ls -lh dist/
