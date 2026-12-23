# Changelog

As mudanças deste repositório ficam registradas aqui.

## [Não lançado]

## [fl-0.2.0] - 2026-12-23

### Novo
- Folha de análise do fluxograma vertical: cabeçalho, uma linha por passo com os cinco símbolos e a linha que os liga, distância, tempo, quantidade, observações e quadro-resumo, em A4, com prévia na tela, em PDF, HTML e planilha com fórmulas.
- Comparação do método atual com o proposto, com a economia de passos, tempo e distância; o proposto nasce de um clique.
- Quantidade e observações em cada passo do processo.
- Fluxograma horizontal, com modelo pronto na tela inicial; no básico, a direção do fluxo se escolhe nas propriedades.
- Fluxograma de blocos: só retângulos e setas, para a visão geral do processo, com conferência própria.
- Relatório em todos os tipos, em A4, com prévia na tela e em PDF, HTML e planilha: o desenho, os passos, a conferência e a análise do tipo (decisões, caminhos e voltas; responsáveis e trocas de mão; as cinco colunas do SIPOC; o papel de cada bloco).
- Mapofluxograma: os passos do fluxograma vertical em cima da planta, com o caminho, as dobras e a distância medida por uma escala de dois pontos. A planta é uma imagem PNG ou JPG, guardada no arquivo, ou a de um modelo do UTSim. Sai em PDF, HTML, planilha, PNG e SVG, e as distâncias voltam para o desenho com um clique.
- Créditos: o botão no rodapé, ao lado da língua, abre a janela com as fontes e as bibliotecas do programa, cada uma com autoria, licença, endereço e texto da licença, nas cinco línguas, com busca e "Copiar tudo".
- Guia de uso "Da carta de processo ao mapofluxograma", em HTML e PDF, e a planta de exemplo que ele usa.

### Mudou
- "Processo industrial" passa a se chamar "Fluxograma vertical (carta de processo)", e as raias dizem que também são chamadas de multicolunas ou funcional.
- O arquivo passa ao formato 2; os desenhos da 0.1.0 abrem normalmente.
- O desenho e a planta se enquadram de novo quando a janela muda de tamanho, enquanto o zoom e a posição não forem mexidos.

## [fl-0.1.0] - 2026-12-23

### Novo
- UTSim Fluxogramas, a primeira versão: cinco tipos de desenho (fluxograma básico, processo industrial com tempo e distância, raias por responsável, processo de negócio e SIPOC), cada um com um modelo pronto.
- Mesa de desenho sem fim: arrastar símbolos, ligar com setas que dão a volta nas formas, escrever no lugar, alinhar, encaixar na grade, copiar e colar, desfazer e refazer, zoom e arrumar automaticamente.
- Conferência por tipo, com o problema e o que fazer; um clique leva à forma.
- Totais da carta de processo por símbolo no processo industrial.
- Um modelo do UTSim (`.ron`) vira um desenho editável de qualquer tipo.
- Exportação em SVG, PNG, HTML para imprimir e texto Mermaid.
- Guia de uso "Do primeiro símbolo à página impressa", em HTML e PDF, com os passos e as telas.
