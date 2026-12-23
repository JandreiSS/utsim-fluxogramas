# UTSim Fluxogramas

Desenhe como o trabalho acontece, confira se o fluxo está completo e mostre para os outros.
Não precisa de um modelo de simulação, mas um modelo do UTSim pode virar um desenho.

## Começar

1. Na abertura, clique em **Novo desenho** e escolha o tipo.
2. **Modelo pronto** abre um exemplo completo para você mudar. **Em branco** abre a folha vazia.

| Tipo | Serve para |
|---|---|
| Fluxograma básico | passos, decisões e documentos, do início ao fim |
| Fluxograma horizontal | o mesmo do básico, da esquerda para a direita |
| Fluxograma de blocos | só retângulos e setas: a visão geral, sem o detalhe |
| Fluxograma vertical (carta de processo) | operação, transporte, inspeção, espera e armazenagem, com tempo, distância e a folha de análise |
| Mapofluxograma | os passos do vertical em cima da planta, com o caminho e a distância medida |
| Raias por responsável | mostrar quem faz cada passo; também chamado de multicolunas ou funcional |
| Processo de negócio | eventos, tarefas e desvios, inclusive caminhos ao mesmo tempo |
| SIPOC | o processo numa folha: fornecedores, entradas, etapas, saídas e clientes |

## Desenhar

- **Pôr uma forma:** arraste o símbolo da esquerda para a folha. Com uma forma escolhida, um
  clique no símbolo põe o próximo passo já ligado a ela.
- **Escrever:** dois cliques na forma ou na seta. Enter termina, Shift+Enter pula linha e Esc
  desiste. A forma cresce para caber o texto.
- **Ligar:** passe o mouse na forma e puxe uma das bolinhas da borda até outra forma. Se
  soltar no vazio, nasce um passo novo já ligado.
- **As setas se ajustam sozinhas:** elas dão a volta nas formas. Se quiser fixar o lado de onde
  uma seta sai ou aonde chega, escolha a seta e mude no painel da direita.
- **Mover:** arraste. Para mover várias, marque uma área na folha ou use Shift com clique.
- **Mudar a direção:** no básico e no de blocos, sem nada escolhido, o painel da direita troca entre **Para
  baixo** e **Para a direita**. O desenho é arrumado de novo na direção escolhida.
- **Arrumar:** põe tudo em ordem, seguindo as setas. Ctrl+Z desfaz.

| Tecla | Faz |
|---|---|
| Ctrl+Z, Ctrl+Y | desfaz, refaz |
| Ctrl+C, Ctrl+X, Ctrl+V | copia, recorta, cola |
| Ctrl+D | duplica |
| Ctrl+A | escolhe todas as formas |
| Del | apaga |
| F2 ou Enter | escreve na forma escolhida |
| Setas | movem a forma escolhida (com Shift, de ponto em ponto) |
| Ctrl+0 | mostra o desenho inteiro |
| Ctrl com a roda, + e - | zoom |
| Roda, botão do meio, ou Espaço com arraste | anda pela folha |

## Raias

Sem nada escolhido, o painel da direita tem a lista de raias: dê o nome, suba, desça, tire ou
crie uma nova. A forma pertence à raia em que está. Arraste a linha entre duas raias para mudar
a altura. O processo de negócio também aceita raias.

## Fluxograma vertical (carta de processo)

Escolha uma forma e escreva o **tempo** e a **distância** no painel. A unidade é a que você
quiser: ela fica nas propriedades do desenho. Embaixo aparecem os totais por símbolo do caminho
principal (o que segue sempre a primeira seta de cada passo; os ramos ficam de fora) e quanto
do tempo é de operação.

### A folha de análise

O botão **Folha de análise**, em cima do desenho, mostra a folha do estudo de métodos, em A4:
o cabeçalho, uma linha por passo com o símbolo marcado e a linha que liga um ao outro, e o
quadro-resumo com passos, tempo e distância de cada símbolo.

1. Preencha no painel da direita o produto, o setor, quem fez e a data, e diga se é o método
   atual ou o proposto. A quantidade e as observações de cada passo são escritas no desenho, com
   a forma escolhida.
2. Exporte em **PDF**, **HTML** ou **Planilha**. Na planilha o resumo é feito com fórmulas: mude
   um tempo e a conta acompanha.

**Para comparar dois métodos**, abra o atual, clique em **Criar o método proposto**, mude o que
quiser e salve com outro nome. O quadro-resumo passa a mostrar o atual, o proposto e a economia.
Se os dois desenhos já existem, use **Escolher o outro desenho**. O exemplo
`industrial_proposto.fluxo` já vem ligado ao `industrial.fluxo`.

### O mapofluxograma

O botão **Mapofluxograma**, em cima do desenho, põe os passos do vertical na planta. Nada é
digitado de novo: são os mesmos passos.

1. **Escolher a imagem** abre a planta em PNG ou JPG; uma foto do desenho também serve. A imagem
   fica guardada dentro do arquivo `.fluxo`.
2. **Marcar a escala**: clique em dois pontos cuja distância você conhece, por exemplo as pontas de
   uma parede, e escreva quanto a linha vermelha mede.
3. Clique na planta onde acontece cada passo. O app pede um de cada vez, na ordem. O transporte não
   precisa de lugar: ele fica no meio do caminho entre o passo anterior e o seguinte.
4. Puxe a linha do caminho para fazê-la passar pelo corredor. Dois cliques numa dobra a tiram.
5. **Usar estas distâncias no desenho** escreve em cada transporte a distância medida. A folha de
   análise acompanha.

Arraste um símbolo para mudá-lo de lugar, ou escolha-o e aperte Del para tirá-lo da planta.
Uma imagem de outro tamanho começa de novo; com uma do mesmo tamanho, os lugares ficam.

Se dois passos ficam longe um do outro e não há transporte entre eles, o painel avisa: falta um
passo no desenho.

**Com um modelo do UTSim:** **Usar a planta de um modelo** desenha as máquinas do arquivo `.ron` no
lugar delas, já na escala, e põe os passos que têm o mesmo nome. Um modelo importado como vertical
ou como mapofluxograma já vem assim.

Exporte em **PDF**, **HTML** ou **Planilha** no painel da direita. Com o mapa na tela, **SVG** e
**PNG** do menu Exportar levam o mapa. O relatório do vertical também o inclui.

## O relatório

O botão **Relatório**, em cima do desenho, mostra as folhas A4 prontas para imprimir. Todos os tipos
têm o seu, com o resumo, o desenho, a conferência e a parte própria:

| Tipo | O relatório traz |
|---|---|
| Básico e horizontal | os passos em ordem, cada decisão com as respostas, os caminhos do início ao fim e as voltas |
| Blocos | os passos e quais blocos começam, juntam, dividem e terminam |
| Vertical | a folha de análise, com a comparação dos dois métodos, e o mapofluxograma |
| Raias | os passos, o que cada responsável faz e as trocas de mão de um para outro |
| Processo de negócio | os passos, os desvios e, quando há raias, os responsáveis e as trocas de mão |
| SIPOC | as cinco colunas em tabela |

O nome, o produto, o setor, quem fez e a data são escritos no painel da direita. Um desenho grande
sai dividido em folhas, cortado entre as formas, para o texto continuar legível. Exporte em **PDF**,
**HTML** ou **Planilha**.

Num básico com muitas decisões, a tabela de caminhos mostra os 40 primeiros.

## Conferência

O painel da direita diz o que está errado ou faltando e o que fazer, por exemplo uma decisão
sem duas saídas, um passo solto ou um fluxo sem fim. Clique num aviso para ir até a forma.

## Importar um modelo do UTSim

**Importar um modelo do UTSim** abre um arquivo `.ron` e pergunta em que tipo de desenho ele
vira. O desenho é uma cópia: mudar o desenho não muda o modelo.

O modelo não diz a unidade de tempo nem a de distância. Escreva as suas nas propriedades.

## Exportar

No menu **Exportar**:

- **SVG** para colocar num documento e aumentar sem perder a nitidez;
- **PNG** para colar em qualquer lugar;
- **HTML** para abrir no navegador e imprimir; o fluxograma vertical sai com a carta de processo;
- **Mermaid**, um texto que vira diagrama em páginas e documentos. O SIPOC não tem essa saída.

A folha de análise, o mapofluxograma e o relatório têm as suas saídas no mesmo menu.

## O arquivo

Cada desenho é um arquivo `.fluxo`, em texto. Depois do primeiro salvamento, as mudanças são
gravadas sozinhas; desligue na barra de cima, se preferir.

## Créditos

O botão **Créditos**, no rodapé, ao lado da língua, abre a lista das fontes e das bibliotecas
que o programa usa, com a autoria, a licença, o endereço e o texto da licença. Há busca, e
**Copiar tudo** leva a lista para a área de transferência. Esc fecha.
