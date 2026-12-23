#!/usr/bin/env bash
# Gera os guias de uso: segue os passos deles no app sem janela, tira as capturas e monta de
# cada um o HTML (um arquivo só) e o PDF, com os exemplos ao lado.
#   scripts/guia.sh <pasta de saída>
set -euo pipefail
cd "$(dirname "$0")/.."
SAIDA="$1"

export UTSIM_GUIA="$(cygpath -m "$PWD/docs/guias/fluxo-principal/imagens")"
export UTSIM_GUIA_MAPA="$(cygpath -m "$PWD/docs/guias/mapofluxograma/imagens")"
cargo test -q -p utsim-fluxogramas-app --test guia_fluxo --test guia_mapa --no-run
# Compilados, os dois guias são seguidos ao mesmo tempo.
cargo test -q -p utsim-fluxogramas-app --test guia_fluxo &
UM=$!
cargo test -q -p utsim-fluxogramas-app --test guia_mapa &
DOIS=$!
wait "$UM"
wait "$DOIS"

mkdir -p "$SAIDA/exemplos"
gerar() {
  local GUIA="docs/guias/$1" NOME="$2"
  python - "$GUIA" "$SAIDA/$NOME.html" <<'PY'
import base64, pathlib, re, sys
guia = pathlib.Path(sys.argv[1])
html = (guia / "guia.html").read_text(encoding="utf-8")
def embutir(m):
    dados = base64.b64encode((guia / m[1]).read_bytes()).decode()
    return f'src="data:image/png;base64,{dados}"'
html = re.sub(r'src="(imagens/[^"]+)"', embutir, html)
pathlib.Path(sys.argv[2]).write_text(html, encoding="utf-8", newline="\n")
PY
  powershell -NoProfile -ExecutionPolicy Bypass -File scripts/html-para-pdf.ps1 "$SAIDA/$NOME.html" "$SAIDA/$NOME.pdf"
}
gerar fluxo-principal guia-do-primeiro-simbolo-a-pagina-impressa
gerar mapofluxograma guia-da-carta-de-processo-ao-mapofluxograma
cp exemplos/* "$SAIDA/exemplos/"
echo "Pronto em $SAIDA"
