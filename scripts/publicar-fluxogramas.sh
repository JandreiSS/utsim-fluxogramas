#!/usr/bin/env bash
# Publica o UTSim Fluxogramas pelo launcher, como produto próprio (`fluxogramas`): monta a
# pasta do programa, cifra, assina e grava o pacote e o manifesto na pasta de publicação (local). Não envia nada à internet: depois,
# 'utsim-publicar github' sobe o pacote e o manifesto para o GitHub. O launcher já instalado passa a mostrar o produto; ele não precisa mudar.
#
# Uso: bash scripts/publicar-fluxogramas.sh <pasta_de_publicação> [canal] [versão]
#   canal   padrão: estavel (o launcher 0.4.0 mostra todos; o canal só conta para launchers antigos)
#   versão  padrão: a de crates/utsim-fluxogramas-app/Cargo.toml (versão própria, tag fl-v<versão>)
#
# Antes: cargo build --release -p utsim-fluxogramas-app -p utsim-publicar
# Notas da versão: a seção "## [fl-<versão>]" do CHANGELOG.md, se existir; senão, os itens
# da seção "## [Não lançado]" que citam o UTSim Fluxogramas.

set -eu

cd "$(dirname "$0")/.." || exit 1

[ $# -ge 1 ] || { echo "uso: $0 <pasta_de_publicação> [canal] [versão]" >&2; exit 2; }
SAIDA=$1
CANAL=${2:-estavel}
VERSAO=${3:-$(awk -F'"' '/^version = /{print $2; exit}' crates/utsim-fluxogramas-app/Cargo.toml)}
VERSAO=${VERSAO#fl-}
VERSAO=${VERSAO#v}

PUBLICAR=target/release/utsim-publicar
[ -x "$PUBLICAR" ] || PUBLICAR=target/release/utsim-publicar.exe
[ -x "$PUBLICAR" ] || { echo "erro: rode antes cargo build --release -p utsim-publicar" >&2; exit 1; }

case "$(uname -s)" in
    MINGW*|MSYS*|CYGWIN*) PLATAFORMA=windows-x64; NOME=utsim-fluxogramas.exe ;;
    Linux) PLATAFORMA=linux-x64; NOME=utsim-fluxogramas ;;
    *) echo "erro: plataforma não suportada" >&2; exit 1 ;;
esac
BIN=target/release/$NOME
[ -f "$BIN" ] || { echo "erro: $BIN não encontrado; rode antes cargo build --release -p utsim-fluxogramas-app" >&2; exit 1; }

PASTA=$(mktemp -d)
trap 'rm -rf "$PASTA"' EXIT
mkdir -p "$PASTA/fluxogramas/bin" "$PASTA/fluxogramas/manual" "$PASTA/fluxogramas/exemplos"
cp "$BIN" "$PASTA/fluxogramas/bin/"
cp docs/manual/src/fluxogramas-app.md "$PASTA/fluxogramas/manual/"
cp exemplos/*.fluxo exemplos/*.ron "$PASTA/fluxogramas/exemplos/"

if grep -q "^## \[fl-$VERSAO\]" CHANGELOG.md; then
    awk -v s="## [fl-$VERSAO]" 'index($0, s) == 1 { on = 1; next } /^## \[/ { on = 0 } on' CHANGELOG.md > "$PASTA/notas.md"
else
    awk '/^## \[/ { n++ } n == 1 && /^- / && /UTSim Fluxogramas/ { print }' CHANGELOG.md > "$PASTA/notas.md"
fi
[ -s "$PASTA/notas.md" ] || echo "(sem notas)" > "$PASTA/notas.md"

"$PUBLICAR" publicar \
    --saida "$SAIDA" \
    --produto fluxogramas \
    --nome "UTSim Fluxogramas" \
    --descricao "Fluxogramas de processo de vários tipos, folha de análise e mapofluxograma" \
    --subtitulo "Fluxogramas com conferência" \
    --autor "UTSim" \
    --cor "#D9A514" \
    --icone assets/icone/familia/fluxogramas_256.png \
    --versao "$VERSAO" \
    --canal "$CANAL" \
    --plataforma "$PLATAFORMA" \
    --pasta "$PASTA/fluxogramas" \
    --executavel "bin/$NOME" \
    --notas "$PASTA/notas.md"
