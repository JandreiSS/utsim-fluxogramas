# UTSim Fluxogramas (es). Mesmas chaves nas cinco línguas.

## Abertura e arquivos

app-inicio = Inicio
app-inicio_ajuda = Vuelve a la pantalla inicial
app-arquivo = Archivo
app-novo = Nuevo dibujo
app-abrir = Abrir…
app-importar = Importar modelo de UTSim…
app-salvar_como = Guardar como…
app-salvar_titulo = Guardar el dibujo
app-filtro = Dibujo de UTSim Fluxogramas
app-sem_nome = Dibujo
app-salvo = Dibujo guardado.
app-consertos = El archivo tenía partes dañadas, que se repararon o se quitaron ({ $n }). Revise el dibujo antes de guardar.
app-importado = El modelo se convirtió en un dibujo con { $n } formas. Ahora es suyo: cambie lo que quiera y guárdelo.
app-raia_n = Responsable { $n }
app-erro_config = No se pudieron guardar las preferencias: { $e }
app-erro_abrir = No se abrió { $arquivo }. { $e }
app-erro_importar = No se importó { $arquivo }. { $e }
app-erro_salvar = No se guardó { $arquivo }. { $e }
app-dica_mesa = Doble clic para escribir en la forma. Arrastre un punto del borde para conectar. La rueda mueve la hoja y Ctrl con la rueda cambia el zoom.
app-subtitulo = Dibuje, revise y comparta el flujo del proceso
app-recentes = Dibujos recientes
app-onde_explicacao = Cada dibujo queda en un archivo .fluxo, en la carpeta que usted elija.
app-acao_novo = Nuevo dibujo
app-acao_novo_desc = Elija el tipo y comience con un modelo listo o en blanco
app-acao_abrir = Abrir un dibujo
app-acao_abrir_desc = Continúe un archivo .fluxo
app-acao_importar = Importar un modelo de UTSim
app-acao_importar_desc = La fábrica simulada (.ron) se convierte en un diagrama que usted edita
app-voltar = Volver
app-tipo_titulo = ¿Qué tipo de dibujo?
app-virar_titulo = ¿En qué tipo de dibujo se convierte el modelo?
app-virar = Convertir en este tipo
app-pronto = Modelo listo
app-em_branco = En blanco

## Erros de arquivo

erro-disco = El archivo no se pudo leer o escribir: { $e }
erro-conteudo = El contenido no es el esperado: { $e }
erro-mais_novo = Se hizo en una versión más nueva del programa. Actualice e inténtelo de nuevo ({ $e }).
erro-grande = El archivo es demasiado grande para ser un dibujo ({ $e }).

## Exportar

exp-menu = Exportar
exp-titulo = Exportar el dibujo
exp-svg = Imagen SVG
exp-png = Imagen PNG
exp-html = Página para imprimir (HTML)
exp-mermaid = Texto Mermaid
exp-copiar_mermaid = Copiar el texto Mermaid
exp-copiado = Texto copiado.
exp-vazio = El dibujo está vacío: no hay nada que exportar.
exp-sem_mermaid = El SIPOC es una tabla y no cabe en el texto Mermaid. Use SVG, PNG o HTML.
exp-feito = Exportado: { $arquivo }
exp-erro = No se exportó: { $e }

## Ferramentas

fer-desfazer = Deshacer
fer-desfazer_ajuda = Revierte el último cambio (Ctrl+Z)
fer-refazer = Rehacer
fer-refazer_ajuda = Repone el cambio deshecho (Ctrl+Y)
fer-arrumar = Ordenar
fer-arrumar_ajuda = Pone todas las formas en orden, siguiendo las flechas. Se puede deshacer.
fer-grade = Cuadrícula
fer-grade_ajuda = Muestra los puntos de la hoja y ajusta las formas a ellos
fer-papel_claro = Papel claro
fer-papel_claro_ajuda = Muestra la hoja clara, como en las imágenes exportadas
alinhar-esquerda = Alinear a la izquierda
alinhar-centro = Alinear por el centro
alinhar-direita = Alinear a la derecha
alinhar-topo = Alinear por arriba
alinhar-meio = Alinear por el medio
alinhar-base = Alinear por abajo
alinhar-espacar_x = Espaciar por igual en horizontal
alinhar-espacar_y = Espaciar por igual en vertical

## A mesa

mesa-vazia = Arrastre un símbolo de la izquierda hasta aquí.
mesa-enquadrar = Ver todo
mesa-enquadrar_ajuda = Muestra el dibujo completo (Ctrl+0)
mesa-zoom_ajuda = Volver al tamaño normal
mesa-escrever = Escribir (F2)
mesa-duplicar = Duplicar (Ctrl+D)
mesa-apagar = Borrar (Supr)
pal-ajuda = Arrastre a la hoja. Con una forma elegida, un clic continúa el flujo desde ella.

## Propriedades

prop-desenho = El dibujo
prop-nome = Nombre
prop-unidade_tempo = Unidad de tiempo
prop-unidade_distancia = Unidad de distancia
prop-forma = La forma elegida
prop-texto = Texto
prop-tempo = Tiempo ({ $u })
prop-distancia = Distancia ({ $u })
prop-seta = La flecha elegida
prop-texto_seta = Texto de la flecha
prop-sai = lado de salida
prop-chega = lado de llegada
prop-inverter = Invertir
prop-apagar_seta = Borrar
prop-varias = Varios elegidos
prop-varias_quantas = Formas: { $formas }. Flechas: { $setas }.
prop-varias_ajuda = Arrastre una para mover todas, o use los botones de alinear.
prop-raias = Carriles
prop-raias_ajuda = Una franja por responsable. La forma pertenece al carril donde está.
prop-raia_nova = Nuevo carril
prop-raia_sobe = Subir el carril, con lo que contiene
prop-raia_desce = Bajar el carril, con lo que contiene
prop-raia_tira = Quitar el carril. Las formas quedan en el dibujo.
lado-auto = automático
lado-cima = arriba
lado-direita = a la derecha
lado-baixo = abajo
lado-esquerda = a la izquierda

## Carta de processo

carta-titulo = Diagrama de proceso
carta-simbolo = Símbolo
carta-passo = Paso
carta-passos = Pasos
carta-tempo = Tiempo
carta-distancia = Distancia
carta-total = Total
carta-valor = Del tiempo total, { $pct } % es de operación.
carta-minimo = Pasos sin tiempo escrito: { $n }. El total es el mínimo.
carta-fora = Pasos fuera del camino principal: { $n }. No entran en los totales.

## Tipos de desenho

tipo-basico = Diagrama de flujo básico
tipo-basico-desc = Pasos, decisiones y documentos, de arriba abajo. Sirve para casi todo.
tipo-industrial = Cursograma analítico (diagrama de proceso)
tipo-industrial-desc = El estudio de un proceso, símbolo por símbolo, con tiempo, distancia y la hoja de análisis lista para imprimir.
tipo-raias = Carriles por responsable
tipo-raias-desc = Una franja por persona o sector: quién hace qué y dónde el trabajo cambia de manos. También llamado multicolumna o funcional.
tipo-negocio = Proceso de negocio
tipo-negocio-desc = Eventos, tareas y compuertas: caminos que se eligen y caminos que avanzan juntos.
tipo-sipoc = SIPOC
tipo-sipoc-desc = El proceso en una hoja: proveedores, entradas, etapas, salidas y clientes.

## Símbolos

simb-inicio = Inicio
simb-inicio-ajuda = Donde comienza el flujo. Solo tiene salida.
simb-fim = Fin
simb-fim-ajuda = Donde termina el flujo. Solo tiene entrada.
simb-processo = Proceso
simb-processo-ajuda = Un paso de trabajo. Comience el texto con un verbo.
simb-decisao = Decisión
simb-decisao-ajuda = Una pregunta con dos salidas o más. Escriba la respuesta en cada flecha.
simb-documento = Documento
simb-documento-ajuda = Un papel o archivo que el proceso usa o produce.
simb-dados = Datos
simb-dados-ajuda = Una información que entra o sale.
simb-conector = Conector
simb-conector-ajuda = Continúa en otro lugar: dos conectores con el mismo texto son el mismo punto.
simb-operacao = Operación
simb-operacao-ajuda = Cambia la pieza o el material.
simb-transporte = Transporte
simb-transporte-ajuda = Lleva de un lugar a otro. Anote el tiempo y la distancia.
simb-inspecao = Inspección
simb-inspecao-ajuda = Mide, cuenta o verifica.
simb-espera = Espera
simb-espera-ajuda = La pieza queda detenida hasta el próximo paso.
simb-armazenagem = Almacenamiento
simb-armazenagem-ajuda = Guardado en el almacén, a propósito.
simb-evento_inicio = Evento de inicio
simb-evento_inicio-ajuda = Lo que hace comenzar el proceso.
simb-evento_meio = Evento intermedio
simb-evento_meio-ajuda = Algo que se espera en el camino, como una respuesta o un plazo.
simb-evento_fim = Evento de fin
simb-evento_fim-ajuda = Una manera de terminar el proceso. Puede haber varias.
simb-tarefa = Tarea
simb-tarefa-ajuda = Un trabajo hecho por alguien o por un sistema.
simb-subprocesso = Subproceso
simb-subprocesso-ajuda = Una tarea con su propio flujo, dibujado aparte.
simb-desvio_exclusivo = Compuerta: un camino
simb-desvio_exclusivo-ajuda = Sigue por uno solo de los caminos. Escriba la condición en cada flecha.
simb-desvio_paralelo = Compuerta: todos juntos
simb-desvio_paralelo-ajuda = Sigue por todos los caminos a la vez. Otra igual espera a que lleguen todos.
simb-desvio_inclusivo = Compuerta: uno o más
simb-desvio_inclusivo-ajuda = Sigue por todos los caminos cuya condición se cumple.
simb-fornecedor = Proveedor
simb-fornecedor-ajuda = Quien entrega lo que el proceso necesita.
simb-entrada = Entrada
simb-entrada-ajuda = Material o información que el proceso usa.
simb-etapa = Etapa
simb-etapa-ajuda = Uno de los cuatro a siete grandes pasos del proceso.
simb-saida = Salida
simb-saida-ajuda = Lo que el proceso entrega.
simb-cliente = Cliente
simb-cliente-ajuda = Quien recibe la salida, dentro o fuera de la empresa.
simb-nota = Observación
simb-nota-ajuda = Un comentario. No forma parte del flujo.
coluna-fornecedor = Proveedores
coluna-entrada = Entradas
coluna-etapa = Proceso
coluna-saida = Salidas
coluna-cliente = Clientes

## Conferência: o problema e o que fazer

conf-titulo = Revisión
conf-tudo_certo = Nada que corregir.
conf-sem_nome = sin nombre
conf-vazio = El dibujo todavía no tiene pasos.
conf-vazio-fazer = Arrastre un símbolo de la paleta a la hoja.
conf-sem_inicio = El flujo no tiene inicio.
conf-sem_inicio-fazer = Ponga un símbolo de inicio y conéctelo al primer paso.
conf-varios_inicios = El flujo tiene { $n } inicios.
conf-varios_inicios-fazer = Deje uno solo, o separe en dos dibujos si son procesos distintos.
conf-sem_fim = El flujo no tiene fin.
conf-sem_fim-fazer = Ponga un símbolo de fin y conecte a él el último paso.
conf-solto = “{ $quem }” no está conectado a nada.
conf-solto-fazer = Lleve una flecha hasta él, o bórrelo si sobra.
conf-sem_texto = “{ $quem }” no tiene texto.
conf-sem_texto-fazer = Haga doble clic en la forma y escriba lo que ocurre ahí.
conf-inicio_com_entrada = Una flecha llega al inicio “{ $quem }”.
conf-inicio_com_entrada-fazer = Lleve la flecha al primer paso después del inicio.
conf-fim_com_saida = Una flecha sale del fin “{ $quem }”.
conf-fim_com_saida-fazer = Borre la flecha, o cambie el símbolo si el flujo continúa.
conf-nao_chega_ao_fim = El flujo se detiene en “{ $quem }” y no llega al fin.
conf-nao_chega_ao_fim-fazer = Conéctelo al próximo paso o a un fin.
conf-nunca_alcancado = Ningún camino desde el inicio llega a “{ $quem }”.
conf-nunca_alcancado-fazer = Conecte a él el paso que viene antes.
conf-sobrepostas = “{ $quem }” está encima de otra forma.
conf-sobrepostas-fazer = Sepárelas, o use Ordenar.
conf-seta_presa = La flecha que sale de “{ $quem }” pasa por encima de una forma.
conf-seta_presa-fazer = Deje espacio entre las formas, o use Ordenar.
conf-seta_repetida = Dos flechas iguales salen de “{ $quem }” al mismo lugar.
conf-seta_repetida-fazer = Borre una de ellas.
conf-decisao_saidas = La decisión “{ $quem }” tiene menos de dos salidas ({ $n }).
conf-decisao_saidas-fazer = Trace una flecha por respuesta, o cámbiela por un proceso si no hay elección.
conf-decisao_sem_rotulo = Salidas de la decisión “{ $quem }” sin respuesta escrita: { $n }.
conf-decisao_sem_rotulo-fazer = Haga doble clic en la flecha y escriba la respuesta, como Sí o No.
conf-decisao_rotulo_igual = Dos salidas de “{ $quem }” tienen la misma respuesta.
conf-decisao_rotulo_igual-fazer = Escriba una respuesta distinta en cada flecha.
conf-duas_saidas = “{ $quem }” tiene { $n } salidas y no es una decisión.
conf-duas_saidas-fazer = Ponga una decisión después, con la pregunta que elige el camino.
conf-conector_sem_par = El conector “{ $quem }” no tiene par.
conf-conector_sem_par-fazer = Ponga otro conector con el mismo texto donde el flujo continúa.
conf-sem_tempo = “{ $quem }” no tiene tiempo.
conf-sem_tempo-fazer = Mida o estime el tiempo y escríbalo en el panel de la forma.
conf-sem_distancia = El transporte “{ $quem }” no tiene distancia.
conf-sem_distancia-fazer = Escriba la distancia en el panel de la forma.
conf-espera_domina = Espera y almacenamiento son { $n } % del tiempo.
conf-espera_domina-fazer = Empiece la mejora por ahí: vea qué deja la pieza detenida.
conf-sem_raias = El dibujo no tiene carriles.
conf-sem_raias-fazer = Sin nada elegido, use Nuevo carril en este panel.
conf-fora_das_raias = “{ $quem }” está fuera de los carriles.
conf-fora_das_raias-fazer = Arrástrelo al carril de quien lo hace.
conf-raia_vazia = El carril “{ $quem }” no tiene ningún paso.
conf-raia_vazia-fazer = Ponga en él lo que hace ese responsable, o quite el carril.
conf-raia_sem_nome = El carril { $n } no tiene nombre.
conf-raia_sem_nome-fazer = Escriba el cargo o el sector responsable.
conf-raia_repetida = Dos carriles se llaman “{ $quem }”.
conf-raia_repetida-fazer = Una las dos, o cambie el nombre de una.
conf-desvio_sem_funcao = La compuerta “{ $quem }” no separa ni une caminos.
conf-desvio_sem_funcao-fazer = Trace la segunda flecha, o borre la compuerta y conecte directo.
conf-desvio_sem_condicao = Salidas de la compuerta “{ $quem }” sin condición escrita: { $n }.
conf-desvio_sem_condicao-fazer = Haga doble clic en la flecha y escriba cuándo se sigue por ella.
conf-paralelo_nao_junta = Los caminos paralelos que salen de “{ $quem }” no se reencuentran.
conf-paralelo_nao_junta-fazer = Llévelos todos a otra compuerta igual, que espera a que terminen.
conf-tarefa_duas_saidas = “{ $quem }” tiene { $n } salidas y no es una compuerta.
conf-tarefa_duas_saidas-fazer = Ponga después una compuerta, que dice si se sigue un camino o todos.
conf-coluna_vazia = La columna “{ $quem }” está vacía.
conf-coluna_vazia-fazer = Arrastre el símbolo de esa columna a la hoja.
conf-poucas_etapas = Cantidad de etapas: { $n }. Es poco para un SIPOC.
conf-poucas_etapas-fazer = Un SIPOC suele tener de cuatro a siete etapas. Vea si falta alguna.
conf-muitas_etapas = El proceso tiene { $n } etapas.
conf-muitas_etapas-fazer = Una pasos hasta quedar con siete o menos. El detalle va en otro diagrama.
conf-entrada_sem_fornecedor = La entrada “{ $quem }” no tiene proveedor.
conf-entrada_sem_fornecedor-fazer = Conecte a ella a quien la entrega.
conf-fornecedor_sem_entrada = El proveedor “{ $quem }” no entrega nada.
conf-fornecedor_sem_entrada-fazer = Conéctelo a la entrada que entrega.
conf-saida_sem_cliente = La salida “{ $quem }” no tiene cliente.
conf-saida_sem_cliente-fazer = Conéctela a quien la recibe. Si nadie la recibe, quizá no haga falta.
conf-cliente_sem_saida = El cliente “{ $quem }” no recibe nada.
conf-cliente_sem_saida-fazer = Conecte a él la salida que recibe.
conf-simbolo_estranho = “{ $quem }” usa un símbolo de otro tipo de dibujo.
conf-simbolo_estranho-fazer = Elija la forma y cambie el símbolo en el panel.

## Importar um modelo

imp-unidade_tempo = tiempo
imp-unidade_distancia = distancia
imp-levar = Llevar hasta %
imp-para_onde = ¿Adónde?
imp-itens_de = Ítems de %
imp-itens_para = Ítems para %

## Modelos prontos

mod-sim = Sí
mod-nao = No
mod-basico = Atender un pedido
mod-basico-inicio = Inicio
mod-basico-receber = Recibir el pedido
mod-basico-estoque = ¿Hay en stock?
mod-basico-separar = Separar los artículos
mod-basico-comprar = Comprar lo que falta
mod-basico-nota = Emitir la factura
mod-basico-fim = Fin
mod-industrial = Eje mecanizado
mod-industrial-inicio = Barra de acero
mod-industrial-almox = Guardar en el almacén
mod-industrial-levar = Llevar a la sierra
mod-industrial-cortar = Cortar la barra
mod-industrial-fila = Esperar el torno
mod-industrial-usinar = Tornear el eje
mod-industrial-medir = Medir el diámetro
mod-industrial-expedir = Llevar a expedición
mod-industrial-embalar = Embalar el eje
mod-industrial-fim = Eje terminado
mod-raias = Del pedido a la entrega
mod-raias-cliente = Cliente
mod-raias-vendas = Ventas
mod-raias-producao = Producción
mod-raias-expedicao = Expedición
mod-raias-inicio = Necesita el producto
mod-raias-pedido = Enviar el pedido
mod-raias-analisar = Analizar el plazo
mod-raias-prazo = ¿El plazo alcanza?
mod-raias-negociar = Negociar otra fecha
mod-raias-programar = Programar la producción
mod-raias-produzir = Producir
mod-raias-entregar = Embalar y entregar
mod-raias-fim = Producto recibido
mod-negocio = Comprar un equipo
mod-negocio-inicio = Solicitud hecha
mod-negocio-avaliar = Evaluar la solicitud
mod-negocio-aprovado = ¿Aprobado?
mod-negocio-comprar = Comprar al proveedor
mod-negocio-reservar = Reservar el lugar
mod-negocio-chegou = Equipo recibido
mod-negocio-pagar = Pagar la factura
mod-negocio-fim = Compra cerrada
mod-negocio-avisar = Avisar a quien pidió
mod-negocio-recusado = Solicitud rechazada
mod-sipoc = Pizzería
mod-sipoc-moinho = Molino
mod-sipoc-laticinio = Lechería
mod-sipoc-farinha = Harina
mod-sipoc-queijo = Queso
mod-sipoc-pedido = Preparar la masa
mod-sipoc-montar = Armar la pizza
mod-sipoc-assar = Hornear
mod-sipoc-embalar = Empacar
mod-sipoc-entregar = Entregar
mod-sipoc-pizza = Pizza caliente
mod-sipoc-nota = Factura
mod-sipoc-cliente = Cliente en casa
mod-sipoc-caixa = Sector financiero

## Hojas e informes

folha-titulo = Hoja de análisis del diagrama de proceso
folha-sub = Cursograma analítico: un paso por línea, con el símbolo, la distancia y el tiempo
folha-processo = Proceso
folha-produto = Producto o pieza
folha-setor = Sector
folha-metodo = Método
folha-autor = Hecho por
folha-data = Fecha
folha-comeca = Empieza en
folha-termina = Termina en
folha-folha = Hoja
folha-resumo = Resumen
folha-descricao = Descripción del paso
folha-dist = Dist.
folha-quant = Cant.
folha-obs = Observaciones
folha-reducao = Ahorro del método propuesto.
folha-unidades_diferentes = Los dos dibujos usan unidades diferentes: lo que no está en la misma unidad no se comparó.
folha-valor = Parte del tiempo total que es de operación: %.
folha-minimo = Pasos sin tiempo escrito: %. El tiempo total es el mínimo.
folha-fora = Pasos fuera del camino principal: %. No están en esta hoja ni en los totales.
metodo-atual = Actual
metodo-proposto = Propuesto
metodo-economia = Ahorro
prop-quantidade = Cantidad
prop-obs = Observaciones
rel-desenho = Dibujo
rel-folha = Hoja de análisis
rel-folha_ajuda = Muestra la hoja lista para imprimir, con el encabezado, los pasos y el resumen
rel-exportar = Exportar la hoja
rel-pdf = PDF
rel-html = HTML
rel-planilha = Hoja de cálculo
rel-cabecalho = Encabezado
rel-comparar = Comparar dos métodos
rel-comparar_ajuda = El resumen muestra el actual, el propuesto y el ahorro. Cada método es un dibujo.
rel-escolher_outro = Elegir el otro dibujo…
rel-trocar_outro = Cambiar…
rel-tirar_outro = Quitar
rel-criar_proposto = Crear el método propuesto
rel-criar_proposto_ajuda = Copia este dibujo en uno nuevo, ya vinculado a este para comparar
rel-outro_tipo = El otro dibujo no es un diagrama de proceso vertical.
rel-mesmo_metodo = Los dos dibujos dicen ser el mismo método. Marque uno como propuesto.
rel-proposto_criado = Este es el método propuesto. Cambie lo que quiera y guárdelo con otro nombre.
mod-industrial-produto = Eje de acero, 20 mm
mod-industrial-setor = Mecanizado
mod-industrial-lote = 1 barra
mod-industrial-obs_fila = Siempre hay piezas delante
mod-industrial-obs_levar = La sierra está en otro edificio
mod-industrial-obs_perto = Sierra junto al almacén
mod-industrial-obs_medir = Lo hace el operador del torno

## Dirección del flujo

tipo-horizontal = Diagrama de flujo horizontal
tipo-horizontal-desc = Los mismos pasos y decisiones del básico, de izquierda a derecha. Bueno para hojas apaisadas y diapositivas.
prop-direcao = Dirección
prop-direcao_baixo = Hacia abajo
prop-direcao_direita = Hacia la derecha
prop-direcao_ajuda = Cambiar la dirección reordena el dibujo. Se puede deshacer.

## Diagrama de bloques

tipo-blocos = Diagrama de bloques
tipo-blocos-desc = Solo rectángulos y flechas: la visión general del proceso, de un vistazo, sin entrar en detalle.
conf-blocos_demais = El dibujo tiene { $n } bloques.
conf-blocos_demais-fazer = Para una visión general, junte pasos hasta quedar con doce o menos. El detalle va en otro diagrama.
conf-blocos_separados = El dibujo tiene { $n } partes que no se conectan.
conf-blocos_separados-fazer = Trace una flecha entre ellas, o haga un dibujo para cada proceso.
mod-blocos = Fábrica de mesas
mod-blocos-madeira = Recibir la madera
mod-blocos-cortar = Cortar las piezas
mod-blocos-lixar = Lijar y pintar
mod-blocos-ferragens = Comprar los herrajes
mod-blocos-montar = Montar la mesa
mod-blocos-embalar = Embalar
mod-blocos-expedir = Despachar

## El informe

rel-relatorio = Informe
rel-relatorio_ajuda = Muestra el informe listo para imprimir: el dibujo, los pasos, el análisis de este tipo y la revisión
rel-desenho_ajuda = Vuelve a la mesa de dibujo
rel-exportar_relatorio = Exportar el informe
rel-passos = Pasos en orden
rel-responsavel = Responsable
rel-raia = Carril
rel-vai_para = Va a
rel-decisoes = Decisiones
rel-saidas = Salidas
rel-resposta_destino = Respuesta y adónde va
rel-caminhos = Caminos posibles
rel-caminhos_nota = Del inicio a un fin, sin repetir pasos. Los retornos tienen su propia tabla.
rel-caminhos_mais = Los primeros % caminos del inicio a un fin, sin repetir pasos. El dibujo tiene más.
rel-caminho_unico = Ninguna elección
rel-escolhas = Elecciones en el camino
rel-termina = Termina en
rel-voltas = Retornos
rel-voltas_nota = Flechas que devuelven el trabajo a un paso ya hecho: en general, retrabajo o corrección.
rel-de = De
rel-para = A
rel-resposta = Respuesta
rel-volta_para = Vuelve a
rel-responsaveis = Responsables
rel-recebe = Recibe
rel-entrega = Entrega
rel-o_que_faz = Qué hace
rel-trocas = Cambios de manos
rel-trocas_nota = Cada flecha que pasa de un responsable a otro. Son los puntos en que el trabajo suele esperar.
rel-depois_de = Después de
rel-que_faz = Que hace
rel-visao = Visión general
rel-papel = En el proceso
rel-quantos = Cuántos
rel-blocos = Bloques
rel-comecos = Empiezan
rel-fins = Terminan
rel-juntam = Unen caminos
rel-dividem = Dividen caminos
rel-peso = Peso
rel-peso_erro = Error
rel-peso_aviso = Aviso
rel-peso_dica = Consejo
rel-problema = Problema
rel-o_que_fazer = Qué hacer
