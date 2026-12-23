# UTSim Fluxogramas

Um programa para Windows e Linux que desenha e confere fluxogramas de processo. Os tipos são
fluxograma básico e horizontal, fluxograma de blocos, fluxograma vertical (com tempo, distância e a
folha de análise da carta de processo), mapofluxograma sobre a planta, raias por responsável, processo de negócio e SIPOC. Cada tipo tem um modelo pronto e uma
conferência que mostra o problema e diz o que fazer, e um relatório em PDF, HTML e planilha. O desenho sai em SVG, PNG, página para
imprimir e texto Mermaid.

![Um fluxograma básico na tela do programa](docs/guias/fluxo-principal/imagens/7_conferido.png)

- **Para usar:** o [manual](docs/manual/src/fluxogramas-app.md) e os guias passo a passo:
  [do primeiro símbolo à página impressa](docs/guias/fluxo-principal/guia.html) e
  [da carta de processo ao mapofluxograma](docs/guias/mapofluxograma/guia.html).
- **Para saber o que vem depois:** o [plano](docs/plano.md).

As bibliotecas que este app divide com os outros apps UTSim ficam no repositório
[`utsim-familia`](https://github.com/JandreiSS/utsim-familia).

## Onde fica cada coisa

- `crates/utsim-fluxogramas-core/`: o núcleo, sem janela.
  - `formato.rs`: o arquivo `.fluxo` (JSON) e o conserto de um arquivo com partes ruins.
  - `forma.rs`: o contorno, as portas e o tamanho de cada símbolo.
  - `rota.rs`: o caminho das setas em volta das formas.
  - `arrumar.rs`: a posição automática das formas.
  - `editor.rs`: desfazer, copiar e colar, alinhar, raias.
  - `conferencia.rs`: os problemas de cada tipo. `carta.rs`: os totais do processo industrial.
  - `desenho.rs`: o desenho como uma lista de traços; a tela, o PNG e o SVG pintam a mesma lista.
  - `folhas.rs`: as folhas A4 (títulos, quadros, tabelas), numa lista de traços por página;
    `pdf.rs` grava o PDF. `vertical.rs`: a folha de análise e a comparação de dois métodos;
    `planilha.rs`: a mesma folha em planilha, com fórmulas.
    `relatorio.rs`: o relatório de cada tipo.
  - `mapa.rs`: o mapofluxograma (a planta, a escala, o percurso e as folhas). `figura.rs`: a
    imagem da planta, lida, reduzida e guardada no arquivo.
  - `saida.rs`: SVG, HTML e Mermaid. `importar.rs`: do modelo do UTSim para o desenho.
  - `modelos.rs`: o modelo pronto de cada tipo.
- `crates/utsim-fluxogramas-app/`: a janela (egui).
  - `app.rs`: abertura, escolha do tipo e arquivos. `mesa.rs`: mouse, teclado e zoom.
    `paineis.rs`: ferramentas, paleta, propriedades e conferência. `pintar.rs`: os traços na
    tela e no PNG. `relatorio.rs`: a prévia das folhas e o que vai no cabeçalho.
    `mapa.rs`: a mesa do mapofluxograma.
  - `tests/`: as telas e os gestos, sem abrir janela (com `UTSIM_CAPTURAS=<pasta>` grava PNG).
    `guia_fluxo.rs` e `guia_mapa.rs` seguem os guias de uso passo a passo.
- `exemplos/`: um desenho de cada tipo, uma planta em PNG e dois modelos do UTSim para importar.
- `idiomas/<língua>/fluxogramas.ftl`: os textos nas cinco línguas (pt-BR, en, es, fr, it).
- `assets/icone/familia/`: o ícone; `fonte/fluxogramas.py` desenha os PNG e o ICO.

## Compilar, rodar e verificar

Precisa do Rust estável (https://rustup.rs) e do Git.

```bash
cargo run --release -p utsim-fluxogramas-app                        # abre a janela
cargo run --release -p utsim-fluxogramas-app -- --exemplo=raias     # abre num modelo pronto
bash scripts/verificar.sh                                           # termina com "Tudo certo"
bash scripts/guia.sh <pasta>                                        # refaz os guias (Windows)
```

`--exemplo` aceita `basico`, `horizontal`, `blocos`, `industrial`, `mapa`, `raias`, `negocio` e `sipoc`. Os outros apps abrem um
arquivo com `utsim-fluxogramas --utsim-abrir=<desenho.fluxo ou modelo.ron>`.

## Mudar o núcleo da família junto com o app

`bash scripts/familia-local.sh liga` usa `../utsim-familia` em vez da tag, e
`bash scripts/familia-local.sh desliga` volta. Para trocar de tag, use
`bash scripts/atualizar-familia.sh <tag>`. O `verificar.sh` recusa rodar com a família local
ligada.

## Regras do projeto

- Não há GitHub Actions: a verificação roda na máquina, com `scripts/verificar.sh`.
- Não cite outros softwares de simulação, estatística ou desenho pelo nome (código, docs, commits).
- Textos da interface vêm sempre de `idiomas/`.
- Não acrescente arquivo ou texto de licença.
- O que vier de terceiros (ícone, dado, código) entra em [`docs/creditos.md`](docs/creditos.md) no
  mesmo commit, com autor, licença e endereço.
