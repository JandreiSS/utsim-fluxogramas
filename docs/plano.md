# UTSim Fluxogramas: plano

Um app só para fluxogramas, de vários tipos. A versão 0.1.0 é a fase 1.

## Para quem é

- O aluno de engenharia de produção que desenha o processo de um trabalho ou de um TCC.
- O professor que quer um desenho certo na aula, com a conferência explicando o erro.
- Quem já tem um modelo no simulador e quer o fluxograma dele para editar e entregar.

A diferença para um desenho solto: cada tipo tem os seus símbolos, um modelo pronto e uma
**conferência** que diz o problema e o que fazer.

## Tipos

| Tipo | Símbolos | Direção do "arrumar" | Conferência própria |
|---|---|---|---|
| Básico | início, fim, processo, decisão, documento, dados, conector | para baixo ou, no fluxograma horizontal, para a direita | decisão com menos de duas saídas ou saída sem rótulo, conector sem par, passo com duas saídas sem decisão |
| Blocos | retângulos e setas | para baixo ou para a direita | bloco solto, partes que não se ligam, mais de doze blocos; não pede início nem fim |
| Fluxograma vertical (carta de processo) | operação, transporte, inspeção, espera, armazenagem, início, fim | para baixo | passo sem tempo, transporte sem distância; totais da carta de processo |
| Raias | os do básico, em faixas por responsável | para a direita, na faixa | passo fora das raias, raia vazia, sem nome ou repetida |
| Processo de negócio | eventos de início, meio e fim, tarefa, subprocesso, desvios exclusivo, paralelo e inclusivo | para a direita | desvio sem função, saída sem condição, paralelo que abre e não junta |
| SIPOC | cartões em cinco colunas fixas | empilha em cada coluna | coluna vazia, 4 a 7 etapas, entrada sem fornecedor, saída sem cliente |

Todos: passo solto, passo sem texto, sem início, sem fim, passo que não chega ao fim, passo
que nunca é alcançado, formas sobrepostas, seta repetida.

## Formato do arquivo

`<nome>.fluxo`: um arquivo só, em texto JSON. Guarda `formato` (2), `nome`, `tipo`,
`unidades`, `raias`, `formas` e `ligacoes`. A rota da seta **não** é gravada: sai do desenho,
sempre igual para o mesmo arquivo. O lado de saída ou de chegada só é gravado quando a pessoa
escolhe. Arquivo de versão mais nova não abre (com aviso); ligação para forma que não existe,
id repetido e número absurdo são consertados na leitura, e o app diz quantos.

## O que reaproveita da `utsim-diagram`

- `flowchart` (modelo → passos, símbolos, tempos, transportes, retrabalho).
- `raias::montar` e `areas` (de quem é cada passo), `carta::main_path` (etapas do SIPOC).
- `layout::layers` (camada de cada passo) no "arrumar".

Não dá para reaproveitar o desenho (SVG com tamanhos próprios, sem mover forma) nem o
`layout::apply` (recalcula o tamanho das caixas). O editor tem desenho e rota próprios.

## Fica de fora da fase 1

Várias páginas, imagens (a planta do mapofluxograma entrou na 0.2.0), formas livres, estilos por forma, colaboração ao vivo, importar
Mermaid, PDF direto (entrou na 0.2.0, nos relatórios).

## Fases

1. **Fase 1 (0.1.0)**: editor, cinco tipos, modelos prontos, conferência, importar modelo do
   UTSim, SVG, PNG, HTML e Mermaid.
2. **0.2.0**: folha de análise do vertical com a comparação de dois métodos, fluxograma horizontal,
   fluxograma de blocos, relatório de cada tipo em PDF, HTML e planilha, e mapofluxograma.
   **Depois, na fase 2**: mapa de fluxo de valor, árvore de decisão e organograma.
3. **Fase 3**: conversa com os apps (abaixo), importar Mermaid, várias páginas no arquivo.
4. **Fase 4**: comparar dois desenhos (antes e depois) nos outros tipos.

## Conversa com os outros apps (depois)

- **Entrada**: `--utsim-abrir=<arquivo.fluxo ou modelo.ron>` já funciona na 0.1.0, então o
  launcher e o simulador podem abrir o app sem mudar nada aqui.
- **Simulador**: guardar no `.fluxo` de qual nó veio cada forma, para atualizar tempos sem
  perder o desenho; e o caminho inverso, o fluxograma industrial virar um modelo inicial.
- **Lean Seis Sigma**: SIPOC e raias da fase Definir abertos no app e devolvidos em SVG.
- **Qualidade**: a operação do fluxograma vira linha do FMEA e do plano de controle.
- **Ensino**: exercício "conserte o fluxograma", com nota pela conferência.
