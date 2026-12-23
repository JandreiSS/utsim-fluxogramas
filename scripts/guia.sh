#!/usr/bin/env bash
# Gera o guia de uso: segue os passos dele no app sem janela, tira as capturas e monta o HTML
# (um arquivo só) e o PDF, com os exemplos ao lado.
#   scripts/guia.sh <pasta de saída>
set -euo pipefail
cd "$(dirname "$0")/.."
SAIDA="$1"
GUIA="docs/guias/fluxo-principal"
NOME="guia-do-primeiro-simbolo-a-pagina-impressa"

UTSIM_GUIA="$(cygpath -m "$PWD/$GUIA/imagens")" \
  cargo test -q -p utsim-fluxogramas-app --test guia_fluxo

mkdir -p "$SAIDA/exemplos"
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
cp exemplos/* "$SAIDA/exemplos/"
echo "Pronto em $SAIDA"
