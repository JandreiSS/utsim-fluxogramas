# UTSim Fluxogramas (en). Mesmas chaves nas cinco línguas.

## Abertura e arquivos

app-inicio = Home
app-inicio_ajuda = Go back to the opening screen
app-arquivo = File
app-novo = New drawing
app-abrir = Open…
app-importar = Import a UTSim model…
app-salvar_como = Save as…
app-salvar_titulo = Save the drawing
app-filtro = UTSim Fluxogramas drawing
app-sem_nome = Drawing
app-salvo = Drawing saved.
app-consertos = The file had bad parts, which were repaired or removed ({ $n }). Check the drawing before saving.
app-importado = The model became a drawing with { $n } shapes. It is yours now: change anything and save it.
app-raia_n = Owner { $n }
app-erro_config = Could not save the preferences: { $e }
app-erro_abrir = Could not open { $arquivo }. { $e }
app-erro_importar = Could not import { $arquivo }. { $e }
app-erro_salvar = Could not save { $arquivo }. { $e }
app-dica_mesa = Double-click to write in a shape. Drag a dot on its edge to connect. The wheel moves the sheet and Ctrl with the wheel zooms.
app-subtitulo = Draw, check and share how a process flows
app-recentes = Recent drawings
app-onde_explicacao = Each drawing is a .fluxo file in the folder you choose.
app-acao_novo = New drawing
app-acao_novo_desc = Choose the type and start from a ready example or from blank
app-acao_abrir = Open a drawing
app-acao_abrir_desc = Continue a .fluxo file
app-acao_importar = Import a UTSim model
app-acao_importar_desc = The simulated factory (.ron) becomes a flowchart you can edit
app-voltar = Back
app-tipo_titulo = What kind of drawing?
app-virar_titulo = What kind of drawing should the model become?
app-virar = Turn into this type
app-pronto = Ready example
app-em_branco = Blank

## Erros de arquivo

erro-disco = The file could not be read or written: { $e }
erro-conteudo = The content is not what was expected: { $e }
erro-mais_novo = It was made in a newer version of the program. Update and try again ({ $e }).
erro-grande = The file is too big to be a drawing ({ $e }).

## Exportar

exp-menu = Export
exp-titulo = Export the drawing
exp-svg = SVG image
exp-png = PNG image
exp-html = Page to print (HTML)
exp-mermaid = Mermaid text
exp-copiar_mermaid = Copy the Mermaid text
exp-copiado = Text copied.
exp-vazio = The drawing is empty: there is nothing to export.
exp-sem_mermaid = SIPOC is a table and does not fit in Mermaid text. Use SVG, PNG or HTML.
exp-feito = Exported: { $arquivo }
exp-erro = Could not export: { $e }

## Ferramentas

fer-desfazer = Undo
fer-desfazer_ajuda = Takes back the last change (Ctrl+Z)
fer-refazer = Redo
fer-refazer_ajuda = Puts the undone change back (Ctrl+Y)
fer-arrumar = Tidy up
fer-arrumar_ajuda = Puts every shape in order, following the arrows. You can undo it.
fer-grade = Grid
fer-grade_ajuda = Shows the dots on the sheet and snaps shapes to them
fer-papel_claro = Light paper
fer-papel_claro_ajuda = Shows a light sheet, as in exported images
alinhar-esquerda = Align left
alinhar-centro = Align centres
alinhar-direita = Align right
alinhar-topo = Align tops
alinhar-meio = Align middles
alinhar-base = Align bottoms
alinhar-espacar_x = Space evenly across
alinhar-espacar_y = Space evenly down

## A mesa

mesa-vazia = Drag a symbol from the left to here.
mesa-enquadrar = See all
mesa-enquadrar_ajuda = Shows the whole drawing (Ctrl+0)
mesa-zoom_ajuda = Back to normal size
mesa-escrever = Write (F2)
mesa-duplicar = Duplicate (Ctrl+D)
mesa-apagar = Delete (Del)
pal-ajuda = Drag onto the sheet. With a shape selected, one click continues the flow from it.

## Propriedades

prop-desenho = The drawing
prop-nome = Name
prop-unidade_tempo = Time unit
prop-unidade_distancia = Distance unit
prop-forma = The selected shape
prop-texto = Text
prop-tempo = Time ({ $u })
prop-distancia = Distance ({ $u })
prop-seta = The selected arrow
prop-texto_seta = Arrow text
prop-sai = side it leaves from
prop-chega = side it arrives at
prop-inverter = Reverse
prop-apagar_seta = Delete
prop-varias = Several selected
prop-varias_quantas = Shapes: { $formas }. Arrows: { $setas }.
prop-varias_ajuda = Drag one to move them all, or use the align buttons.
prop-raias = Lanes
prop-raias_ajuda = One band per owner. A shape belongs to the lane it sits in.
prop-raia_nova = New lane
prop-raia_sobe = Move the lane up, with what is in it
prop-raia_desce = Move the lane down, with what is in it
prop-raia_tira = Remove the lane. Its shapes stay in the drawing.
lado-auto = automatic
lado-cima = top
lado-direita = right
lado-baixo = bottom
lado-esquerda = left

## Carta de processo

carta-titulo = Process chart
carta-simbolo = Symbol
carta-passo = Step
carta-passos = Steps
carta-tempo = Time
carta-distancia = Distance
carta-total = Total
carta-valor = Operations take { $pct } % of the total time.
carta-minimo = Steps with no time written: { $n }. The total is a minimum.
carta-fora = Steps off the main path: { $n }. They are not in the totals.

## Tipos de desenho

tipo-basico = Basic flowchart
tipo-basico-desc = Steps, decisions and documents, from top to bottom. Good for almost anything.
tipo-industrial = Flow process chart
tipo-industrial-desc = A process studied symbol by symbol, with time, distance and the chart sheet ready to print.
tipo-raias = Lanes by owner
tipo-raias-desc = One band per person or department: who does what and where work changes hands. Also called a cross-functional or swimlane chart.
tipo-negocio = Business process
tipo-negocio-desc = Events, tasks and gateways: paths you choose between and paths that run together.
tipo-sipoc = SIPOC
tipo-sipoc-desc = The process on one page: suppliers, inputs, steps, outputs and customers.

## Símbolos

simb-inicio = Start
simb-inicio-ajuda = Where the flow begins. It only has a way out.
simb-fim = End
simb-fim-ajuda = Where the flow ends. It only has a way in.
simb-processo = Process
simb-processo-ajuda = A work step. Start the text with a verb.
simb-decisao = Decision
simb-decisao-ajuda = A question with two or more ways out. Write the answer on each arrow.
simb-documento = Document
simb-documento-ajuda = A paper or file the process uses or makes.
simb-dados = Data
simb-dados-ajuda = Information that comes in or goes out.
simb-conector = Connector
simb-conector-ajuda = Continues elsewhere: two connectors with the same text are the same point.
simb-operacao = Operation
simb-operacao-ajuda = Changes the part or the material.
simb-transporte = Transport
simb-transporte-ajuda = Moves it from one place to another. Note the time and the distance.
simb-inspecao = Inspection
simb-inspecao-ajuda = Measures, counts or checks.
simb-espera = Delay
simb-espera-ajuda = The part waits for the next step.
simb-armazenagem = Storage
simb-armazenagem-ajuda = Kept in stock, on purpose.
simb-evento_inicio = Start event
simb-evento_inicio-ajuda = What makes the process begin.
simb-evento_meio = Middle event
simb-evento_meio-ajuda = Something you wait for along the way, such as an answer or a deadline.
simb-evento_fim = End event
simb-evento_fim-ajuda = One way the process can end. There can be several.
simb-tarefa = Task
simb-tarefa-ajuda = Work done by a person or a system.
simb-subprocesso = Subprocess
simb-subprocesso-ajuda = A task with its own flow, drawn separately.
simb-desvio_exclusivo = Gateway: one path
simb-desvio_exclusivo-ajuda = Follows only one of the paths. Write the condition on each arrow.
simb-desvio_paralelo = Gateway: all together
simb-desvio_paralelo-ajuda = Follows every path at the same time. Another one like it waits for all to arrive.
simb-desvio_inclusivo = Gateway: one or more
simb-desvio_inclusivo-ajuda = Follows every path whose condition holds.
simb-fornecedor = Supplier
simb-fornecedor-ajuda = Who provides what the process needs.
simb-entrada = Input
simb-entrada-ajuda = Material or information the process uses.
simb-etapa = Step
simb-etapa-ajuda = One of the four to seven main steps of the process.
simb-saida = Output
simb-saida-ajuda = What the process delivers.
simb-cliente = Customer
simb-cliente-ajuda = Who receives the output, inside or outside the company.
simb-nota = Note
simb-nota-ajuda = A comment. It is not part of the flow.
coluna-fornecedor = Suppliers
coluna-entrada = Inputs
coluna-etapa = Process
coluna-saida = Outputs
coluna-cliente = Customers

## Conferência: o problema e o que fazer

conf-titulo = Check
conf-tudo_certo = Nothing to fix.
conf-sem_nome = unnamed
conf-vazio = The drawing has no steps yet.
conf-vazio-fazer = Drag a symbol from the palette onto the sheet.
conf-sem_inicio = The flow has no start.
conf-sem_inicio-fazer = Add a start symbol and connect it to the first step.
conf-varios_inicios = The flow has { $n } starts.
conf-varios_inicios-fazer = Keep only one, or split into two drawings if they are different processes.
conf-sem_fim = The flow has no end.
conf-sem_fim-fazer = Add an end symbol and connect the last step to it.
conf-solto = “{ $quem }” is not connected to anything.
conf-solto-fazer = Drag an arrow to it, or delete it if it is left over.
conf-sem_texto = “{ $quem }” has no text.
conf-sem_texto-fazer = Double-click the shape and write what happens there.
conf-inicio_com_entrada = An arrow arrives at the start “{ $quem }”.
conf-inicio_com_entrada-fazer = Take the arrow to the first step after the start.
conf-fim_com_saida = An arrow leaves the end “{ $quem }”.
conf-fim_com_saida-fazer = Delete the arrow, or change the symbol if the flow goes on.
conf-nao_chega_ao_fim = The flow stops at “{ $quem }” and never reaches the end.
conf-nao_chega_ao_fim-fazer = Connect it to the next step or to an end.
conf-nunca_alcancado = No path from the start reaches “{ $quem }”.
conf-nunca_alcancado-fazer = Connect the step that comes before to it.
conf-sobrepostas = “{ $quem }” sits on top of another shape.
conf-sobrepostas-fazer = Move them apart, or use Tidy up.
conf-seta_presa = The arrow leaving “{ $quem }” crosses over a shape.
conf-seta_presa-fazer = Make room between the shapes, or use Tidy up.
conf-seta_repetida = Two equal arrows leave “{ $quem }” for the same place.
conf-seta_repetida-fazer = Delete one of them.
conf-decisao_saidas = The decision “{ $quem }” has fewer than two ways out ({ $n }).
conf-decisao_saidas-fazer = Drag one arrow per answer, or change it to a process if there is no choice.
conf-decisao_sem_rotulo = Ways out of the decision “{ $quem }” with no answer written: { $n }.
conf-decisao_sem_rotulo-fazer = Double-click the arrow and write the answer, such as Yes or No.
conf-decisao_rotulo_igual = Two ways out of “{ $quem }” have the same answer.
conf-decisao_rotulo_igual-fazer = Write a different answer on each arrow.
conf-duas_saidas = “{ $quem }” has { $n } ways out and is not a decision.
conf-duas_saidas-fazer = Put a decision after it, with the question that picks the path.
conf-conector_sem_par = The connector “{ $quem }” has no match.
conf-conector_sem_par-fazer = Put another connector with the same text where the flow goes on.
conf-sem_tempo = “{ $quem }” has no time.
conf-sem_tempo-fazer = Measure or estimate the time and write it in the shape panel.
conf-sem_distancia = The transport “{ $quem }” has no distance.
conf-sem_distancia-fazer = Write the distance in the shape panel.
conf-espera_domina = Delay and storage take { $n } % of the time.
conf-espera_domina-fazer = Start improving there: find out what keeps the part waiting.
conf-sem_raias = The drawing has no lanes.
conf-sem_raias-fazer = With nothing selected, use New lane in this panel.
conf-fora_das_raias = “{ $quem }” is outside the lanes.
conf-fora_das_raias-fazer = Drag it to the lane of whoever does it.
conf-raia_vazia = The lane “{ $quem }” has no steps.
conf-raia_vazia-fazer = Put in it what this owner does, or remove the lane.
conf-raia_sem_nome = Lane { $n } has no name.
conf-raia_sem_nome-fazer = Write the role or the department in charge.
conf-raia_repetida = Two lanes are called “{ $quem }”.
conf-raia_repetida-fazer = Merge them, or rename one.
conf-desvio_sem_funcao = The gateway “{ $quem }” neither splits nor joins paths.
conf-desvio_sem_funcao-fazer = Drag the second arrow, or delete the gateway and connect directly.
conf-desvio_sem_condicao = Ways out of the gateway “{ $quem }” with no condition written: { $n }.
conf-desvio_sem_condicao-fazer = Double-click the arrow and write when that path is taken.
conf-paralelo_nao_junta = The parallel paths leaving “{ $quem }” never meet again.
conf-paralelo_nao_junta-fazer = Take them all to another gateway like it, which waits for all to finish.
conf-tarefa_duas_saidas = “{ $quem }” has { $n } ways out and is not a gateway.
conf-tarefa_duas_saidas-fazer = Put a gateway after it, to say if one path or all are followed.
conf-coluna_vazia = The column “{ $quem }” is empty.
conf-coluna_vazia-fazer = Drag the symbol of that column onto the sheet.
conf-poucas_etapas = Number of steps: { $n }. That is few for a SIPOC.
conf-poucas_etapas-fazer = A SIPOC usually has four to seven steps. See if one is missing.
conf-muitas_etapas = The process has { $n } steps.
conf-muitas_etapas-fazer = Merge steps until there are seven or fewer. Details go in another flowchart.
conf-entrada_sem_fornecedor = The input “{ $quem }” has no supplier.
conf-entrada_sem_fornecedor-fazer = Connect whoever provides it.
conf-fornecedor_sem_entrada = The supplier “{ $quem }” provides nothing.
conf-fornecedor_sem_entrada-fazer = Connect it to the input it provides.
conf-saida_sem_cliente = The output “{ $quem }” has no customer.
conf-saida_sem_cliente-fazer = Connect it to whoever receives it. If nobody does, it may not be needed.
conf-cliente_sem_saida = The customer “{ $quem }” receives nothing.
conf-cliente_sem_saida-fazer = Connect the output it receives.
conf-simbolo_estranho = “{ $quem }” uses a symbol from another type of drawing.
conf-simbolo_estranho-fazer = Select the shape and change the symbol in the panel.

## Importar um modelo

imp-unidade_tempo = time
imp-unidade_distancia = distance
imp-levar = Take to %
imp-para_onde = Where to?
imp-itens_de = Items from %
imp-itens_para = Items for %

## Modelos prontos

mod-sim = Yes
mod-nao = No
mod-basico = Fill an order
mod-basico-inicio = Start
mod-basico-receber = Receive the order
mod-basico-estoque = In stock?
mod-basico-separar = Pick the items
mod-basico-comprar = Buy what is missing
mod-basico-nota = Issue the invoice
mod-basico-fim = End
mod-industrial = Machined shaft
mod-industrial-inicio = Steel bar
mod-industrial-almox = Keep in the storeroom
mod-industrial-levar = Take to the saw
mod-industrial-cortar = Cut the bar
mod-industrial-fila = Wait for the lathe
mod-industrial-usinar = Turn the shaft
mod-industrial-medir = Measure the diameter
mod-industrial-expedir = Take to shipping
mod-industrial-embalar = Pack the shaft
mod-industrial-fim = Finished shaft
mod-raias = From order to delivery
mod-raias-cliente = Customer
mod-raias-vendas = Sales
mod-raias-producao = Production
mod-raias-expedicao = Shipping
mod-raias-inicio = Needs the product
mod-raias-pedido = Send the order
mod-raias-analisar = Review the deadline
mod-raias-prazo = Is it feasible?
mod-raias-negociar = Agree on a new date
mod-raias-programar = Schedule production
mod-raias-produzir = Produce
mod-raias-entregar = Pack and deliver
mod-raias-fim = Product received
mod-negocio = Buy equipment
mod-negocio-inicio = Request made
mod-negocio-avaliar = Review the request
mod-negocio-aprovado = Approved?
mod-negocio-comprar = Buy from the supplier
mod-negocio-reservar = Book the place
mod-negocio-chegou = Equipment arrived
mod-negocio-pagar = Pay the invoice
mod-negocio-fim = Purchase closed
mod-negocio-avisar = Tell the requester
mod-negocio-recusado = Request refused
mod-sipoc = Pizza shop
mod-sipoc-moinho = Flour mill
mod-sipoc-laticinio = Dairy
mod-sipoc-farinha = Flour
mod-sipoc-queijo = Cheese
mod-sipoc-pedido = Prepare the dough
mod-sipoc-montar = Assemble the pizza
mod-sipoc-assar = Bake
mod-sipoc-embalar = Pack
mod-sipoc-entregar = Deliver
mod-sipoc-pizza = Hot pizza
mod-sipoc-nota = Receipt
mod-sipoc-cliente = Customer at home
mod-sipoc-caixa = Finance team

## Sheets and reports

folha-titulo = Flow process chart
folha-sub = One step per line, with its symbol, distance and time
folha-processo = Process
folha-produto = Product or part
folha-setor = Department
folha-metodo = Method
folha-autor = Charted by
folha-data = Date
folha-comeca = Starts at
folha-termina = Ends at
folha-folha = Sheet
folha-resumo = Summary
folha-descricao = Step description
folha-dist = Dist.
folha-quant = Qty
folha-obs = Notes
folha-reducao = Savings with the proposed method.
folha-unidades_diferentes = The two drawings use different units: what is not in the same unit was not compared.
folha-valor = Share of the total time spent on operations: %.
folha-minimo = Steps with no time written: %. The total time is a minimum.
folha-fora = Steps off the main path: %. They are not on this sheet or in the totals.
metodo-atual = Present
metodo-proposto = Proposed
metodo-economia = Savings
prop-quantidade = Quantity
prop-obs = Notes
rel-desenho = Drawing
rel-folha = Process chart sheet
rel-folha_ajuda = Shows the sheet ready to print, with the header, the steps and the summary
rel-exportar = Export the sheet
rel-pdf = PDF
rel-html = HTML
rel-planilha = Spreadsheet
rel-cabecalho = Header
rel-comparar = Compare two methods
rel-comparar_ajuda = The summary shows the present method, the proposed one and the savings. Each method is a drawing.
rel-escolher_outro = Choose the other drawing…
rel-trocar_outro = Change…
rel-tirar_outro = Remove
rel-criar_proposto = Create the proposed method
rel-criar_proposto_ajuda = Copies this drawing into a new one, already linked to this one for comparison
rel-outro_tipo = The other drawing is not a flow process chart.
rel-mesmo_metodo = Both drawings say they are the same method. Mark one of them as proposed.
rel-proposto_criado = This is the proposed method. Change what you like and save it with another name.
mod-industrial-produto = Steel shaft, 20 mm
mod-industrial-setor = Machining
mod-industrial-lote = 1 bar
mod-industrial-obs_fila = There are always parts ahead
mod-industrial-obs_levar = The saw is in another building
mod-industrial-obs_perto = Saw next to the storeroom
mod-industrial-obs_medir = Done by the lathe operator

## Flow direction

tipo-horizontal = Horizontal flowchart
tipo-horizontal-desc = The same steps and decisions as the basic one, from left to right. Good for landscape pages and slides.
prop-direcao = Direction
prop-direcao_baixo = Downwards
prop-direcao_direita = To the right
prop-direcao_ajuda = Changing the direction rearranges the drawing. You can undo it.

## Block diagram

tipo-blocos = Block flowchart
tipo-blocos-desc = Only rectangles and arrows: the whole process at a glance, without the detail.
conf-blocos_demais = The drawing has { $n } blocks.
conf-blocos_demais-fazer = For an overview, merge steps until you have twelve or fewer. The detail goes in another flowchart.
conf-blocos_separados = The drawing has { $n } parts that are not connected.
conf-blocos_separados-fazer = Draw an arrow between them, or make one drawing per process.
mod-blocos = Table factory
mod-blocos-madeira = Receive the wood
mod-blocos-cortar = Cut the parts
mod-blocos-lixar = Sand and paint
mod-blocos-ferragens = Buy the hardware
mod-blocos-montar = Assemble the table
mod-blocos-embalar = Pack
mod-blocos-expedir = Ship

## The report

rel-relatorio = Report
rel-relatorio_ajuda = Shows the report ready to print: the drawing, the steps, the analysis for this type and the check
rel-desenho_ajuda = Goes back to the drawing board
rel-exportar_relatorio = Export the report
rel-passos = Steps in order
rel-responsavel = Responsible
rel-raia = Lane
rel-vai_para = Goes to
rel-decisoes = Decisions
rel-saidas = Exits
rel-resposta_destino = Answer and where it goes
rel-caminhos = Possible paths
rel-caminhos_nota = From the start to an end, without repeating a step. Loops have their own table.
rel-caminhos_mais = The first % paths from the start to an end, without repeating a step. The drawing has more.
rel-caminho_unico = No choice
rel-escolhas = Choices on the way
rel-termina = Ends at
rel-voltas = Loops
rel-voltas_nota = Arrows that send work back to a step already done: usually rework or correction.
rel-de = From
rel-para = To
rel-resposta = Answer
rel-volta_para = Goes back to
rel-responsaveis = Responsibles
rel-recebe = Receives
rel-entrega = Hands over
rel-o_que_faz = What they do
rel-trocas = Handoffs
rel-trocas_nota = Each arrow that goes from one responsible to another. These are the points where work tends to wait.
rel-depois_de = After
rel-que_faz = Who does
rel-visao = Overview
rel-papel = In the process
rel-quantos = How many
rel-blocos = Blocks
rel-comecos = Start
rel-fins = End
rel-juntam = Join paths
rel-dividem = Split paths
rel-peso = Weight
rel-peso_erro = Error
rel-peso_aviso = Warning
rel-peso_dica = Tip
rel-problema = Problem
rel-o_que_fazer = What to do
