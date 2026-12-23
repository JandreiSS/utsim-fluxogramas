# Créditos

O que este app usa de terceiros e pede atribuição. Atualize o arquivo no mesmo commit que
trouxer algo de fora: nome, autor, licença e endereço.

## Ícones, imagens e sons

Nada de terceiros. O ícone é desenhado por `assets/icone/familia/fonte/fluxogramas.py`, e os
símbolos dos fluxogramas são desenhados pelo próprio app (`forma.rs` e `desenho.rs`).

## Dados

Nada de terceiros. Os processos dos modelos prontos são inventados, e os dois modelos `.ron` de
`exemplos/` vêm dos exemplos do simulador UTSim.

## Código e algoritmos

Nenhum código copiado. O caminho das setas e o "arrumar" foram escritos para este app a partir
de métodos publicados, que não pedem atribuição; ficam aqui como referência:

- Menor caminho com estimativa (A*), em `rota.rs`: P. E. Hart, N. J. Nilsson e B. Raphael, "A
  Formal Basis for the Heuristic Determination of Minimum Cost Paths", *IEEE Transactions on
  Systems Science and Cybernetics* 4(2), 1968.
- Desenho em camadas, em `arrumar.rs`: K. Sugiyama, S. Tagawa e M. Toda, "Methods for Visual
  Understanding of Hierarchical System Structures", *IEEE Transactions on Systems, Man, and
  Cybernetics* 11(2), 1981.

As fontes e as bibliotecas Rust estão na janela Créditos do app. A lista das bibliotecas é
`crates/utsim-fluxogramas-app/creditos.json`, gerada por `bash scripts/creditos.sh`: rode-o
quando mudar uma dependência.
