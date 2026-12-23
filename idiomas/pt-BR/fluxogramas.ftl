# UTSim Fluxogramas (pt-BR). Mesmas chaves nas cinco línguas.

## Abertura e arquivos

app-inicio = Início
app-inicio_ajuda = Volta para a abertura do programa
app-arquivo = Arquivo
app-novo = Novo desenho
app-abrir = Abrir…
app-importar = Importar modelo do UTSim…
app-salvar_como = Salvar como…
app-salvar_titulo = Salvar o desenho
app-filtro = Desenho do UTSim Fluxogramas
app-sem_nome = Desenho
app-salvo = Desenho salvo.
app-consertos = O arquivo tinha partes ruins, que foram consertadas ou tiradas ({ $n }). Confira o desenho antes de salvar.
app-importado = O modelo virou um desenho com { $n } formas. Agora ele é seu: mude o que quiser e salve.
app-raia_n = Responsável { $n }
app-erro_config = Não deu para guardar as preferências: { $e }
app-erro_abrir = Não abriu { $arquivo }. { $e }
app-erro_importar = Não importou { $arquivo }. { $e }
app-erro_salvar = Não salvou { $arquivo }. { $e }
app-dica_mesa = Dois cliques escrevem na forma. Puxe uma bolinha da borda para ligar. A roda anda pela folha e Ctrl com a roda muda o zoom.
app-subtitulo = Desenhe, confira e compartilhe o fluxo do processo
app-recentes = Desenhos recentes
app-onde_explicacao = Cada desenho fica num arquivo .fluxo, na pasta que você escolher.
app-acao_novo = Novo desenho
app-acao_novo_desc = Escolha o tipo e comece de um modelo pronto ou em branco
app-acao_abrir = Abrir um desenho
app-acao_abrir_desc = Continue um arquivo .fluxo
app-acao_importar = Importar um modelo do UTSim
app-acao_importar_desc = A fábrica simulada (.ron) vira um fluxograma que você edita
app-voltar = Voltar
app-tipo_titulo = Que tipo de desenho?
app-virar_titulo = O modelo vira que tipo de desenho?
app-virar = Virar este tipo
app-pronto = Modelo pronto
app-em_branco = Em branco

## Erros de arquivo

erro-disco = O arquivo não pôde ser lido ou gravado: { $e }
erro-conteudo = O conteúdo não é o esperado: { $e }
erro-mais_novo = Ele foi feito numa versão mais nova do programa. Atualize e tente de novo ({ $e }).
erro-grande = O arquivo é grande demais para ser um desenho ({ $e }).

## Exportar

exp-menu = Exportar
exp-titulo = Exportar o desenho
exp-svg = Imagem SVG
exp-png = Imagem PNG
exp-html = Página para imprimir (HTML)
exp-mermaid = Texto Mermaid
exp-copiar_mermaid = Copiar o texto Mermaid
exp-copiado = Texto copiado.
exp-vazio = O desenho está vazio: não há o que exportar.
exp-sem_mermaid = O SIPOC é uma tabela e não cabe no texto Mermaid. Use SVG, PNG ou HTML.
exp-feito = Exportado: { $arquivo }
exp-erro = Não exportou: { $e }

## Ferramentas

fer-desfazer = Desfazer
fer-desfazer_ajuda = Volta a última mudança (Ctrl+Z)
fer-refazer = Refazer
fer-refazer_ajuda = Repõe a mudança desfeita (Ctrl+Y)
fer-arrumar = Arrumar
fer-arrumar_ajuda = Põe todas as formas em ordem, seguindo as setas. Dá para desfazer.
fer-grade = Grade
fer-grade_ajuda = Mostra os pontos da folha e encaixa as formas neles
fer-papel_claro = Papel claro
fer-papel_claro_ajuda = Mostra a folha clara, como sai nas imagens exportadas
alinhar-esquerda = Alinhar pela esquerda
alinhar-centro = Alinhar pelo centro
alinhar-direita = Alinhar pela direita
alinhar-topo = Alinhar pelo alto
alinhar-meio = Alinhar pelo meio
alinhar-base = Alinhar pela base
alinhar-espacar_x = Espaçar por igual na horizontal
alinhar-espacar_y = Espaçar por igual na vertical

## A mesa

mesa-vazia = Arraste um símbolo da esquerda para cá.
mesa-enquadrar = Ver tudo
mesa-enquadrar_ajuda = Mostra o desenho inteiro (Ctrl+0)
mesa-zoom_ajuda = Voltar ao tamanho normal
mesa-escrever = Escrever (F2)
mesa-duplicar = Duplicar (Ctrl+D)
mesa-apagar = Apagar (Del)
pal-ajuda = Arraste para a folha. Com uma forma escolhida, um clique continua o fluxo a partir dela.

## Propriedades

prop-desenho = O desenho
prop-nome = Nome
prop-unidade_tempo = Unidade de tempo
prop-unidade_distancia = Unidade de distância
prop-forma = A forma escolhida
prop-texto = Texto
prop-tempo = Tempo ({ $u })
prop-distancia = Distância ({ $u })
prop-seta = A seta escolhida
prop-texto_seta = Texto da seta
prop-sai = lado de onde sai
prop-chega = lado aonde chega
prop-inverter = Inverter
prop-apagar_seta = Apagar
prop-varias = Vários escolhidos
prop-varias_quantas = Formas: { $formas }. Setas: { $setas }.
prop-varias_ajuda = Arraste uma para mover todas, ou use os botões de alinhar.
prop-raias = Raias
prop-raias_ajuda = Uma faixa por responsável. A forma pertence à raia em que está.
prop-raia_nova = Nova raia
prop-raia_sobe = Subir a raia, com o que está nela
prop-raia_desce = Descer a raia, com o que está nela
prop-raia_tira = Tirar a raia. As formas ficam no desenho.
lado-auto = automático
lado-cima = em cima
lado-direita = à direita
lado-baixo = embaixo
lado-esquerda = à esquerda

## Carta de processo

carta-titulo = Carta de processo
carta-simbolo = Símbolo
carta-passo = Passo
carta-passos = Passos
carta-tempo = Tempo
carta-distancia = Distância
carta-total = Total
carta-valor = Do tempo total, { $pct } % é de operação.
carta-minimo = Passos sem tempo escrito: { $n }. O total é o mínimo.
carta-fora = Passos fora do caminho principal: { $n }. Eles não entram nos totais.

## Tipos de desenho

tipo-basico = Fluxograma básico
tipo-basico-desc = Passos, decisões e documentos, de cima para baixo. Serve para quase tudo.
tipo-industrial = Fluxograma vertical (carta de processo)
tipo-industrial-desc = O estudo de um processo, símbolo por símbolo, com tempo, distância e a folha de análise pronta para imprimir.
tipo-raias = Raias por responsável
tipo-raias-desc = Uma faixa para cada pessoa ou setor: quem faz e onde o trabalho troca de mãos. Também chamado de multicolunas ou funcional.
tipo-negocio = Processo de negócio
tipo-negocio-desc = Eventos, tarefas e desvios: caminhos que se escolhem e caminhos que andam juntos.
tipo-sipoc = SIPOC
tipo-sipoc-desc = O processo numa folha: fornecedores, entradas, etapas, saídas e clientes.

## Símbolos

simb-inicio = Início
simb-inicio-ajuda = Onde o fluxo começa. Só tem saída.
simb-fim = Fim
simb-fim-ajuda = Onde o fluxo termina. Só tem entrada.
simb-processo = Processo
simb-processo-ajuda = Um passo de trabalho. Comece o texto com um verbo.
simb-decisao = Decisão
simb-decisao-ajuda = Uma pergunta com duas saídas ou mais. Escreva a resposta em cada seta.
simb-documento = Documento
simb-documento-ajuda = Um papel ou arquivo que o processo usa ou produz.
simb-dados = Dados
simb-dados-ajuda = Uma informação que entra ou sai.
simb-conector = Conector
simb-conector-ajuda = Continua em outro lugar: dois conectores com o mesmo texto são o mesmo ponto.
simb-operacao = Operação
simb-operacao-ajuda = Muda a peça ou o material.
simb-transporte = Transporte
simb-transporte-ajuda = Leva de um lugar a outro. Anote o tempo e a distância.
simb-inspecao = Inspeção
simb-inspecao-ajuda = Mede, conta ou confere.
simb-espera = Espera
simb-espera-ajuda = A peça fica parada até o próximo passo.
simb-armazenagem = Armazenagem
simb-armazenagem-ajuda = Guardado no estoque, de propósito.
simb-evento_inicio = Evento de início
simb-evento_inicio-ajuda = O que faz o processo começar.
simb-evento_meio = Evento no meio
simb-evento_meio-ajuda = Algo que se espera acontecer no caminho, como uma resposta ou um prazo.
simb-evento_fim = Evento de fim
simb-evento_fim-ajuda = Um jeito de o processo terminar. Pode haver vários.
simb-tarefa = Tarefa
simb-tarefa-ajuda = Um trabalho feito por alguém ou por um sistema.
simb-subprocesso = Subprocesso
simb-subprocesso-ajuda = Uma tarefa que tem o próprio fluxo, desenhado à parte.
simb-desvio_exclusivo = Desvio: um caminho
simb-desvio_exclusivo-ajuda = Segue por um só dos caminhos. Escreva a condição em cada seta.
simb-desvio_paralelo = Desvio: todos juntos
simb-desvio_paralelo-ajuda = Segue por todos os caminhos ao mesmo tempo. Outro igual espera todos chegarem.
simb-desvio_inclusivo = Desvio: um ou mais
simb-desvio_inclusivo-ajuda = Segue por todos os caminhos cuja condição vale.
simb-fornecedor = Fornecedor
simb-fornecedor-ajuda = Quem entrega o que o processo precisa.
simb-entrada = Entrada
simb-entrada-ajuda = Material ou informação que o processo usa.
simb-etapa = Etapa
simb-etapa-ajuda = Um dos quatro a sete grandes passos do processo.
simb-saida = Saída
simb-saida-ajuda = O que o processo entrega.
simb-cliente = Cliente
simb-cliente-ajuda = Quem recebe a saída, dentro ou fora da empresa.
simb-nota = Observação
simb-nota-ajuda = Um comentário. Não faz parte do fluxo.
coluna-fornecedor = Fornecedores
coluna-entrada = Entradas
coluna-etapa = Processo
coluna-saida = Saídas
coluna-cliente = Clientes

## Conferência: o problema e o que fazer

conf-titulo = Conferência
conf-tudo_certo = Nada a corrigir.
conf-sem_nome = sem nome
conf-vazio = O desenho ainda não tem passos.
conf-vazio-fazer = Arraste um símbolo da paleta para a folha.
conf-sem_inicio = O fluxo não tem início.
conf-sem_inicio-fazer = Ponha um símbolo de início e ligue-o ao primeiro passo.
conf-varios_inicios = O fluxo tem { $n } inícios.
conf-varios_inicios-fazer = Deixe um só, ou separe em dois desenhos se forem processos diferentes.
conf-sem_fim = O fluxo não tem fim.
conf-sem_fim-fazer = Ponha um símbolo de fim e ligue o último passo a ele.
conf-solto = “{ $quem }” não está ligado a nada.
conf-solto-fazer = Puxe uma seta até ele, ou apague-o se sobrou.
conf-sem_texto = “{ $quem }” está sem texto.
conf-sem_texto-fazer = Dê dois cliques na forma e escreva o que acontece ali.
conf-inicio_com_entrada = Uma seta chega ao início “{ $quem }”.
conf-inicio_com_entrada-fazer = Leve a seta para o primeiro passo depois do início.
conf-fim_com_saida = Uma seta sai do fim “{ $quem }”.
conf-fim_com_saida-fazer = Apague a seta, ou troque o símbolo se o fluxo continua.
conf-nao_chega_ao_fim = O fluxo para em “{ $quem }” e não chega ao fim.
conf-nao_chega_ao_fim-fazer = Ligue-o ao próximo passo ou a um fim.
conf-nunca_alcancado = Nenhum caminho do início chega a “{ $quem }”.
conf-nunca_alcancado-fazer = Ligue a ele o passo que vem antes.
conf-sobrepostas = “{ $quem }” está em cima de outra forma.
conf-sobrepostas-fazer = Afaste as duas, ou use Arrumar.
conf-seta_presa = A seta que sai de “{ $quem }” passa por cima de uma forma.
conf-seta_presa-fazer = Abra espaço entre as formas, ou use Arrumar.
conf-seta_repetida = Duas setas iguais saem de “{ $quem }” para o mesmo lugar.
conf-seta_repetida-fazer = Apague uma delas.
conf-decisao_saidas = A decisão “{ $quem }” tem menos de duas saídas ({ $n }).
conf-decisao_saidas-fazer = Puxe uma seta para cada resposta, ou troque por um processo se não há escolha.
conf-decisao_sem_rotulo = Saídas da decisão “{ $quem }” sem resposta escrita: { $n }.
conf-decisao_sem_rotulo-fazer = Dê dois cliques na seta e escreva a resposta, como Sim ou Não.
conf-decisao_rotulo_igual = Duas saídas de “{ $quem }” têm a mesma resposta.
conf-decisao_rotulo_igual-fazer = Escreva uma resposta diferente em cada seta.
conf-duas_saidas = “{ $quem }” tem { $n } saídas e não é uma decisão.
conf-duas_saidas-fazer = Ponha uma decisão depois dele, com a pergunta que escolhe o caminho.
conf-conector_sem_par = O conector “{ $quem }” não tem par.
conf-conector_sem_par-fazer = Ponha outro conector com o mesmo texto onde o fluxo continua.
conf-sem_tempo = “{ $quem }” está sem tempo.
conf-sem_tempo-fazer = Meça ou estime o tempo e escreva no painel da forma.
conf-sem_distancia = O transporte “{ $quem }” está sem distância.
conf-sem_distancia-fazer = Escreva a distância no painel da forma.
conf-espera_domina = Espera e armazenagem são { $n } % do tempo.
conf-espera_domina-fazer = Comece a melhoria por aí: veja o que faz a peça ficar parada.
conf-sem_raias = O desenho não tem raias.
conf-sem_raias-fazer = Sem nada escolhido, use Nova raia neste painel.
conf-fora_das_raias = “{ $quem }” está fora das raias.
conf-fora_das_raias-fazer = Arraste-o para a raia de quem faz.
conf-raia_vazia = A raia “{ $quem }” não tem nenhum passo.
conf-raia_vazia-fazer = Ponha nela o que esse responsável faz, ou tire a raia.
conf-raia_sem_nome = A raia { $n } está sem nome.
conf-raia_sem_nome-fazer = Escreva o cargo ou o setor responsável.
conf-raia_repetida = Duas raias se chamam “{ $quem }”.
conf-raia_repetida-fazer = Junte as duas, ou mude o nome de uma.
conf-desvio_sem_funcao = O desvio “{ $quem }” não separa nem junta caminhos.
conf-desvio_sem_funcao-fazer = Puxe a segunda seta, ou apague o desvio e ligue direto.
conf-desvio_sem_condicao = Saídas do desvio “{ $quem }” sem condição escrita: { $n }.
conf-desvio_sem_condicao-fazer = Dê dois cliques na seta e escreva quando se segue por ela.
conf-paralelo_nao_junta = Os caminhos juntos que saem de “{ $quem }” não se reencontram.
conf-paralelo_nao_junta-fazer = Leve todos a outro desvio igual, que espera todos terminarem.
conf-tarefa_duas_saidas = “{ $quem }” tem { $n } saídas e não é um desvio.
conf-tarefa_duas_saidas-fazer = Ponha depois um desvio, que diz se segue um caminho ou todos.
conf-coluna_vazia = A coluna “{ $quem }” está vazia.
conf-coluna_vazia-fazer = Arraste o símbolo dessa coluna para a folha.
conf-poucas_etapas = Quantidade de etapas: { $n }. É pouco para um SIPOC.
conf-poucas_etapas-fazer = Um SIPOC costuma ter de quatro a sete etapas. Veja se falta alguma.
conf-muitas_etapas = O processo tem { $n } etapas.
conf-muitas_etapas-fazer = Junte passos até ficar com sete ou menos. O detalhe vai em outro fluxograma.
conf-entrada_sem_fornecedor = A entrada “{ $quem }” não tem fornecedor.
conf-entrada_sem_fornecedor-fazer = Ligue a ela quem a entrega.
conf-fornecedor_sem_entrada = O fornecedor “{ $quem }” não entrega nada.
conf-fornecedor_sem_entrada-fazer = Ligue-o à entrada que ele entrega.
conf-saida_sem_cliente = A saída “{ $quem }” não tem cliente.
conf-saida_sem_cliente-fazer = Ligue-a a quem a recebe. Se ninguém recebe, talvez não precise existir.
conf-cliente_sem_saida = O cliente “{ $quem }” não recebe nada.
conf-cliente_sem_saida-fazer = Ligue a ele a saída que ele recebe.
conf-simbolo_estranho = “{ $quem }” usa um símbolo de outro tipo de desenho.
conf-simbolo_estranho-fazer = Escolha a forma e troque o símbolo no painel.

## Importar um modelo

imp-unidade_tempo = tempo
imp-unidade_distancia = distância
imp-levar = Levar até %
imp-para_onde = Para onde?
imp-itens_de = Itens de %
imp-itens_para = Itens para %

## Modelos prontos

mod-sim = Sim
mod-nao = Não
mod-basico = Atender um pedido
mod-basico-inicio = Início
mod-basico-receber = Receber o pedido
mod-basico-estoque = Tem em estoque?
mod-basico-separar = Separar os itens
mod-basico-comprar = Comprar o que falta
mod-basico-nota = Emitir a nota
mod-basico-fim = Fim
mod-industrial = Eixo usinado
mod-industrial-inicio = Barra de aço
mod-industrial-almox = Guardar no almoxarifado
mod-industrial-levar = Levar até a serra
mod-industrial-cortar = Cortar a barra
mod-industrial-fila = Esperar o torno
mod-industrial-usinar = Tornear o eixo
mod-industrial-medir = Medir o diâmetro
mod-industrial-expedir = Levar à expedição
mod-industrial-embalar = Embalar o eixo
mod-industrial-fim = Eixo pronto
mod-raias = Do pedido à entrega
mod-raias-cliente = Cliente
mod-raias-vendas = Vendas
mod-raias-producao = Produção
mod-raias-expedicao = Expedição
mod-raias-inicio = Precisa do produto
mod-raias-pedido = Enviar o pedido
mod-raias-analisar = Analisar o prazo
mod-raias-prazo = O prazo cabe?
mod-raias-negociar = Negociar outra data
mod-raias-programar = Programar a produção
mod-raias-produzir = Produzir
mod-raias-entregar = Embalar e entregar
mod-raias-fim = Produto recebido
mod-negocio = Comprar um equipamento
mod-negocio-inicio = Pedido feito
mod-negocio-avaliar = Avaliar o pedido
mod-negocio-aprovado = Aprovado?
mod-negocio-comprar = Comprar do fornecedor
mod-negocio-reservar = Reservar o local
mod-negocio-chegou = Equipamento chegou
mod-negocio-pagar = Pagar a fatura
mod-negocio-fim = Compra encerrada
mod-negocio-avisar = Avisar quem pediu
mod-negocio-recusado = Pedido recusado
mod-sipoc = Pizzaria
mod-sipoc-moinho = Moinho
mod-sipoc-laticinio = Laticínio
mod-sipoc-farinha = Farinha
mod-sipoc-queijo = Queijo
mod-sipoc-pedido = Preparar a massa
mod-sipoc-montar = Montar a pizza
mod-sipoc-assar = Assar
mod-sipoc-embalar = Embalar
mod-sipoc-entregar = Entregar
mod-sipoc-pizza = Pizza quente
mod-sipoc-nota = Nota fiscal
mod-sipoc-cliente = Cliente em casa
mod-sipoc-caixa = Setor financeiro

## Folhas e relatórios

folha-titulo = Folha de análise do fluxograma vertical
folha-sub = Carta de processo: um passo por linha, com o símbolo, a distância e o tempo
folha-processo = Processo
folha-produto = Produto ou peça
folha-setor = Setor
folha-metodo = Método
folha-autor = Feito por
folha-data = Data
folha-comeca = Começa em
folha-termina = Termina em
folha-folha = Folha
folha-resumo = Quadro-resumo
folha-descricao = Descrição do passo
folha-dist = Dist.
folha-quant = Quant.
folha-obs = Observações
folha-reducao = Economia do método proposto.
folha-unidades_diferentes = Os dois desenhos usam unidades diferentes: o que não está na mesma unidade não foi comparado.
folha-valor = Parte do tempo total que é de operação: %.
folha-minimo = Passos sem tempo escrito: %. O total de tempo é o mínimo.
folha-fora = Passos fora do caminho principal: %. Eles não estão nesta folha nem nos totais.
metodo-atual = Atual
metodo-proposto = Proposto
metodo-economia = Economia
prop-quantidade = Quantidade
prop-obs = Observações
rel-desenho = Desenho
rel-folha = Folha de análise
rel-folha_ajuda = Mostra a folha pronta para imprimir, com o cabeçalho, os passos e o quadro-resumo
rel-exportar = Exportar a folha
rel-pdf = PDF
rel-html = HTML
rel-planilha = Planilha
rel-cabecalho = Cabeçalho
rel-comparar = Comparar dois métodos
rel-comparar_ajuda = O quadro-resumo mostra o atual, o proposto e a economia. Cada método é um desenho.
rel-escolher_outro = Escolher o outro desenho…
rel-trocar_outro = Trocar…
rel-tirar_outro = Tirar
rel-criar_proposto = Criar o método proposto
rel-criar_proposto_ajuda = Copia este desenho para um novo, já ligado a este para comparar
rel-outro_tipo = O outro desenho não é um fluxograma vertical.
rel-mesmo_metodo = Os dois desenhos dizem ser o mesmo método. Marque um deles como proposto.
rel-proposto_criado = Este é o método proposto. Mude o que quiser e salve com outro nome.
mod-industrial-produto = Eixo de aço, 20 mm
mod-industrial-setor = Usinagem
mod-industrial-lote = 1 barra
mod-industrial-obs_fila = Há sempre peças na frente
mod-industrial-obs_levar = A serra fica em outro prédio
mod-industrial-obs_perto = Serra ao lado do almoxarifado
mod-industrial-obs_medir = Feito pelo operador do torno

## Direção do fluxo

tipo-horizontal = Fluxograma horizontal
tipo-horizontal-desc = Os mesmos passos e decisões do básico, da esquerda para a direita. Bom para folhas deitadas e slides.
prop-direcao = Direção
prop-direcao_baixo = Para baixo
prop-direcao_direita = Para a direita
prop-direcao_ajuda = Mudar a direção arruma o desenho de novo. Dá para desfazer.

## Fluxograma de blocos

tipo-blocos = Fluxograma de blocos
tipo-blocos-desc = Só retângulos e setas: a visão geral do processo, numa olhada, sem entrar no detalhe.
conf-blocos_demais = O desenho tem { $n } blocos.
conf-blocos_demais-fazer = Para uma visão geral, junte passos até ficar com doze ou menos. O detalhe vai em outro fluxograma.
conf-blocos_separados = O desenho tem { $n } partes que não se ligam.
conf-blocos_separados-fazer = Puxe uma seta entre elas, ou faça um desenho para cada processo.
mod-blocos = Fábrica de mesas
mod-blocos-madeira = Receber a madeira
mod-blocos-cortar = Cortar as peças
mod-blocos-lixar = Lixar e pintar
mod-blocos-ferragens = Comprar as ferragens
mod-blocos-montar = Montar a mesa
mod-blocos-embalar = Embalar
mod-blocos-expedir = Expedir

## O relatório

rel-relatorio = Relatório
rel-relatorio_ajuda = Mostra o relatório pronto para imprimir: o desenho, os passos, a análise deste tipo e a conferência
rel-desenho_ajuda = Volta para a mesa de desenho
rel-exportar_relatorio = Exportar o relatório
rel-passos = Passos em ordem
rel-responsavel = Responsável
rel-raia = Raia
rel-vai_para = Vai para
rel-decisoes = Decisões
rel-saidas = Saídas
rel-resposta_destino = Resposta e para onde vai
rel-caminhos = Caminhos possíveis
rel-caminhos_nota = Do início até um fim, sem repetir passo. As voltas estão numa tabela própria.
rel-caminhos_mais = Os primeiros % caminhos do início até um fim, sem repetir passo. O desenho tem mais.
rel-caminho_unico = Nenhuma escolha
rel-escolhas = Escolhas no caminho
rel-termina = Termina em
rel-voltas = Voltas
rel-voltas_nota = Setas que mandam o trabalho de volta a um passo já feito: em geral, retrabalho ou correção.
rel-de = De
rel-para = Para
rel-resposta = Resposta
rel-volta_para = Volta para
rel-responsaveis = Responsáveis
rel-recebe = Recebe
rel-entrega = Entrega
rel-o_que_faz = O que faz
rel-trocas = Trocas de mão
rel-trocas_nota = Cada seta que passa de um responsável para outro. São os pontos em que o trabalho costuma esperar.
rel-depois_de = Depois de
rel-que_faz = Que faz
rel-visao = Visão geral
rel-papel = No processo
rel-quantos = Quantos
rel-blocos = Blocos
rel-comecos = Começam
rel-fins = Terminam
rel-juntam = Juntam caminhos
rel-dividem = Dividem caminhos
rel-peso = Peso
rel-peso_erro = Erro
rel-peso_aviso = Aviso
rel-peso_dica = Dica
rel-problema = Problema
rel-o_que_fazer = O que fazer
