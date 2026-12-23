# UTSim Fluxogramas (it). Mesmas chaves nas cinco línguas.

## Abertura e arquivos

app-inicio = Inizio
app-inicio_ajuda = Torna alla schermata iniziale
app-arquivo = File
app-novo = Nuovo disegno
app-abrir = Apri…
app-importar = Importa un modello UTSim…
app-salvar_como = Salva con nome…
app-salvar_titulo = Salva il disegno
app-filtro = Disegno di UTSim Fluxogramas
app-sem_nome = Disegno
app-salvo = Disegno salvato.
app-consertos = Il file aveva parti danneggiate, riparate o tolte ({ $n }). Controlla il disegno prima di salvare.
app-importado = Il modello è diventato un disegno con { $n } forme. Ora è tuo: cambia ciò che vuoi e salvalo.
app-raia_n = Responsabile { $n }
app-erro_config = Impossibile salvare le preferenze: { $e }
app-erro_abrir = Impossibile aprire { $arquivo }. { $e }
app-erro_importar = Impossibile importare { $arquivo }. { $e }
app-erro_salvar = Impossibile salvare { $arquivo }. { $e }
app-dica_mesa = Doppio clic per scrivere nella forma. Trascina un punto del bordo per collegare. La rotella sposta il foglio e Ctrl con la rotella cambia lo zoom.
app-subtitulo = Disegna, controlla e condividi il flusso del processo
app-recentes = Disegni recenti
app-onde_explicacao = Ogni disegno è un file .fluxo, nella cartella che scegli.
app-acao_novo = Nuovo disegno
app-acao_novo_desc = Scegli il tipo e parti da un modello pronto o da zero
app-acao_abrir = Apri un disegno
app-acao_abrir_desc = Continua un file .fluxo
app-acao_importar = Importa un modello UTSim
app-acao_importar_desc = La fabbrica simulata (.ron) diventa un diagramma modificabile
app-voltar = Indietro
app-tipo_titulo = Che tipo di disegno?
app-virar_titulo = In che tipo di disegno trasformare il modello?
app-virar = Trasforma in questo tipo
app-pronto = Modello pronto
app-em_branco = Da zero

## Erros de arquivo

erro-disco = Non è stato possibile leggere o scrivere il file: { $e }
erro-conteudo = Il contenuto non è quello previsto: { $e }
erro-mais_novo = È stato creato con una versione più recente del programma. Aggiorna e riprova ({ $e }).
erro-grande = Il file è troppo grande per essere un disegno ({ $e }).

## Exportar

exp-menu = Esporta
exp-titulo = Esporta il disegno
exp-svg = Immagine SVG
exp-png = Immagine PNG
exp-html = Pagina da stampare (HTML)
exp-mermaid = Testo Mermaid
exp-copiar_mermaid = Copia il testo Mermaid
exp-copiado = Testo copiato.
exp-vazio = Il disegno è vuoto: non c’è nulla da esportare.
exp-sem_mermaid = Il SIPOC è una tabella e non entra nel testo Mermaid. Usa SVG, PNG o HTML.
exp-feito = Esportato: { $arquivo }
exp-erro = Esportazione non riuscita: { $e }

## Ferramentas

fer-desfazer = Annulla
fer-desfazer_ajuda = Annulla l’ultima modifica (Ctrl+Z)
fer-refazer = Ripeti
fer-refazer_ajuda = Rimette la modifica annullata (Ctrl+Y)
fer-arrumar = Riordina
fer-arrumar_ajuda = Mette in ordine tutte le forme seguendo le frecce. Si può annullare.
fer-grade = Griglia
fer-grade_ajuda = Mostra i punti del foglio e vi aggancia le forme
fer-papel_claro = Foglio chiaro
fer-papel_claro_ajuda = Mostra il foglio chiaro, come nelle immagini esportate
alinhar-esquerda = Allinea a sinistra
alinhar-centro = Allinea al centro
alinhar-direita = Allinea a destra
alinhar-topo = Allinea in alto
alinhar-meio = Allinea a metà
alinhar-base = Allinea in basso
alinhar-espacar_x = Distanzia in orizzontale
alinhar-espacar_y = Distanzia in verticale

## A mesa

mesa-vazia = Trascina qui un simbolo da sinistra.
mesa-enquadrar = Vedi tutto
mesa-enquadrar_ajuda = Mostra tutto il disegno (Ctrl+0)
mesa-zoom_ajuda = Torna alla dimensione normale
mesa-escrever = Scrivi (F2)
mesa-duplicar = Duplica (Ctrl+D)
mesa-apagar = Elimina (Canc)
pal-ajuda = Trascina sul foglio. Con una forma scelta, un clic continua il flusso da lì.

## Propriedades

prop-desenho = Il disegno
prop-nome = Nome
prop-unidade_tempo = Unità di tempo
prop-unidade_distancia = Unità di distanza
prop-forma = La forma scelta
prop-texto = Testo
prop-tempo = Tempo ({ $u })
prop-distancia = Distanza ({ $u })
prop-seta = La freccia scelta
prop-texto_seta = Testo della freccia
prop-sai = lato di partenza
prop-chega = lato di arrivo
prop-inverter = Inverti
prop-apagar_seta = Elimina
prop-varias = Più elementi scelti
prop-varias_quantas = Forme: { $formas }. Frecce: { $setas }.
prop-varias_ajuda = Trascinane una per spostarle tutte, o usa i pulsanti di allineamento.
prop-raias = Corsie
prop-raias_ajuda = Una fascia per responsabile. La forma appartiene alla corsia in cui si trova.
prop-raia_nova = Nuova corsia
prop-raia_sobe = Sposta su la corsia con il suo contenuto
prop-raia_desce = Sposta giù la corsia con il suo contenuto
prop-raia_tira = Togli la corsia. Le forme restano nel disegno.
lado-auto = automatico
lado-cima = in alto
lado-direita = a destra
lado-baixo = in basso
lado-esquerda = a sinistra

## Carta de processo

carta-titulo = Carta di processo
carta-simbolo = Simbolo
carta-passo = Passo
carta-passos = Passi
carta-tempo = Tempo
carta-distancia = Distanza
carta-total = Totale
carta-valor = Le operazioni sono il { $pct } % del tempo totale.
carta-minimo = Passi senza tempo scritto: { $n }. Il totale è il minimo.
carta-fora = Passi fuori dal percorso principale: { $n }. Non entrano nei totali.

## Tipos de desenho

tipo-basico = Diagramma di flusso semplice
tipo-basico-desc = Passi, decisioni e documenti, dall’alto in basso. Va bene per quasi tutto.
tipo-industrial = Diagramma verticale (carta del processo)
tipo-industrial-desc = Lo studio di un processo, simbolo per simbolo, con tempo, distanza e il foglio di analisi pronto da stampare.
tipo-raias = Corsie per responsabile
tipo-raias-desc = Una fascia per persona o reparto: chi fa cosa e dove il lavoro cambia mani. Detto anche multicolonna o funzionale.
tipo-negocio = Processo aziendale
tipo-negocio-desc = Eventi, attività e diramazioni: percorsi a scelta e percorsi in parallelo.
tipo-sipoc = SIPOC
tipo-sipoc-desc = Il processo in un foglio: fornitori, input, fasi, output e clienti.

## Símbolos

simb-inicio = Inizio
simb-inicio-ajuda = Dove comincia il flusso. Ha solo l’uscita.
simb-fim = Fine
simb-fim-ajuda = Dove finisce il flusso. Ha solo l’entrata.
simb-processo = Processo
simb-processo-ajuda = Un passo di lavoro. Inizia il testo con un verbo.
simb-decisao = Decisione
simb-decisao-ajuda = Una domanda con due o più uscite. Scrivi la risposta su ogni freccia.
simb-documento = Documento
simb-documento-ajuda = Un foglio o file che il processo usa o produce.
simb-dados = Dati
simb-dados-ajuda = Un’informazione che entra o esce.
simb-conector = Connettore
simb-conector-ajuda = Continua altrove: due connettori con lo stesso testo sono lo stesso punto.
simb-operacao = Operazione
simb-operacao-ajuda = Trasforma il pezzo o il materiale.
simb-transporte = Trasporto
simb-transporte-ajuda = Porta da un luogo a un altro. Annota il tempo e la distanza.
simb-inspecao = Ispezione
simb-inspecao-ajuda = Misura, conta o controlla.
simb-espera = Attesa
simb-espera-ajuda = Il pezzo resta fermo fino al passo successivo.
simb-armazenagem = Stoccaggio
simb-armazenagem-ajuda = Tenuto a magazzino, di proposito.
simb-evento_inicio = Evento di inizio
simb-evento_inicio-ajuda = Ciò che fa partire il processo.
simb-evento_meio = Evento intermedio
simb-evento_meio-ajuda = Qualcosa che si attende lungo il percorso, come una risposta o una scadenza.
simb-evento_fim = Evento di fine
simb-evento_fim-ajuda = Un modo in cui il processo finisce. Possono essercene diversi.
simb-tarefa = Attività
simb-tarefa-ajuda = Un lavoro fatto da qualcuno o da un sistema.
simb-subprocesso = Sottoprocesso
simb-subprocesso-ajuda = Un’attività con un proprio flusso, disegnato a parte.
simb-desvio_exclusivo = Diramazione: un percorso
simb-desvio_exclusivo-ajuda = Segue uno solo dei percorsi. Scrivi la condizione su ogni freccia.
simb-desvio_paralelo = Diramazione: tutti insieme
simb-desvio_paralelo-ajuda = Segue tutti i percorsi insieme. Un’altra uguale aspetta che arrivino tutti.
simb-desvio_inclusivo = Diramazione: uno o più
simb-desvio_inclusivo-ajuda = Segue tutti i percorsi la cui condizione è vera.
simb-fornecedor = Fornitore
simb-fornecedor-ajuda = Chi consegna ciò che serve al processo.
simb-entrada = Input
simb-entrada-ajuda = Materiale o informazione usata dal processo.
simb-etapa = Fase
simb-etapa-ajuda = Una delle quattro-sette grandi fasi del processo.
simb-saida = Output
simb-saida-ajuda = Ciò che il processo consegna.
simb-cliente = Cliente
simb-cliente-ajuda = Chi riceve l’output, dentro o fuori dall’azienda.
simb-nota = Nota
simb-nota-ajuda = Un commento. Non fa parte del flusso.
coluna-fornecedor = Fornitori
coluna-entrada = Input
coluna-etapa = Processo
coluna-saida = Output
coluna-cliente = Clienti

## Conferência: o problema e o que fazer

conf-titulo = Controllo
conf-tudo_certo = Niente da correggere.
conf-sem_nome = senza nome
conf-vazio = Il disegno non ha ancora passi.
conf-vazio-fazer = Trascina un simbolo dalla tavolozza al foglio.
conf-sem_inicio = Il flusso non ha un inizio.
conf-sem_inicio-fazer = Metti un simbolo di inizio e collegalo al primo passo.
conf-varios_inicios = Il flusso ha { $n } inizi.
conf-varios_inicios-fazer = Lasciane uno solo, o separa in due disegni se sono processi diversi.
conf-sem_fim = Il flusso non ha una fine.
conf-sem_fim-fazer = Metti un simbolo di fine e collega a esso l’ultimo passo.
conf-solto = “{ $quem }” non è collegato a nulla.
conf-solto-fazer = Porta una freccia fino a lui, o eliminalo se è di troppo.
conf-sem_texto = “{ $quem }” è senza testo.
conf-sem_texto-fazer = Fai doppio clic sulla forma e scrivi che cosa succede lì.
conf-inicio_com_entrada = Una freccia arriva all’inizio “{ $quem }”.
conf-inicio_com_entrada-fazer = Porta la freccia al primo passo dopo l’inizio.
conf-fim_com_saida = Una freccia esce dalla fine “{ $quem }”.
conf-fim_com_saida-fazer = Elimina la freccia, o cambia il simbolo se il flusso continua.
conf-nao_chega_ao_fim = Il flusso si ferma in “{ $quem }” e non arriva alla fine.
conf-nao_chega_ao_fim-fazer = Collegalo al passo successivo o a una fine.
conf-nunca_alcancado = Nessun percorso dall’inizio arriva a “{ $quem }”.
conf-nunca_alcancado-fazer = Collega a esso il passo che viene prima.
conf-sobrepostas = “{ $quem }” sta sopra un’altra forma.
conf-sobrepostas-fazer = Allontanale, o usa Riordina.
conf-seta_presa = La freccia che esce da “{ $quem }” passa sopra una forma.
conf-seta_presa-fazer = Lascia spazio tra le forme, o usa Riordina.
conf-seta_repetida = Due frecce uguali vanno da “{ $quem }” allo stesso posto.
conf-seta_repetida-fazer = Eliminane una.
conf-decisao_saidas = La decisione “{ $quem }” ha meno di due uscite ({ $n }).
conf-decisao_saidas-fazer = Traccia una freccia per ogni risposta, o cambiala in processo se non c’è scelta.
conf-decisao_sem_rotulo = Uscite della decisione “{ $quem }” senza risposta scritta: { $n }.
conf-decisao_sem_rotulo-fazer = Fai doppio clic sulla freccia e scrivi la risposta, come Sì o No.
conf-decisao_rotulo_igual = Due uscite di “{ $quem }” hanno la stessa risposta.
conf-decisao_rotulo_igual-fazer = Scrivi una risposta diversa su ogni freccia.
conf-duas_saidas = “{ $quem }” ha { $n } uscite e non è una decisione.
conf-duas_saidas-fazer = Metti dopo una decisione, con la domanda che sceglie il percorso.
conf-conector_sem_par = Il connettore “{ $quem }” non ha il suo pari.
conf-conector_sem_par-fazer = Metti un altro connettore con lo stesso testo dove il flusso continua.
conf-sem_tempo = “{ $quem }” è senza tempo.
conf-sem_tempo-fazer = Misura o stima il tempo e scrivilo nel pannello della forma.
conf-sem_distancia = Il trasporto “{ $quem }” è senza distanza.
conf-sem_distancia-fazer = Scrivi la distanza nel pannello della forma.
conf-espera_domina = Attesa e stoccaggio sono il { $n } % del tempo.
conf-espera_domina-fazer = Comincia a migliorare da lì: guarda che cosa tiene fermo il pezzo.
conf-sem_raias = Il disegno non ha corsie.
conf-sem_raias-fazer = Senza niente di scelto, usa Nuova corsia in questo pannello.
conf-fora_das_raias = “{ $quem }” è fuori dalle corsie.
conf-fora_das_raias-fazer = Trascinalo nella corsia di chi lo fa.
conf-raia_vazia = La corsia “{ $quem }” non ha nessun passo.
conf-raia_vazia-fazer = Mettici ciò che fa quel responsabile, o togli la corsia.
conf-raia_sem_nome = La corsia { $n } è senza nome.
conf-raia_sem_nome-fazer = Scrivi il ruolo o il reparto responsabile.
conf-raia_repetida = Due corsie si chiamano “{ $quem }”.
conf-raia_repetida-fazer = Uniscile, o cambia nome a una.
conf-desvio_sem_funcao = La diramazione “{ $quem }” non separa né unisce percorsi.
conf-desvio_sem_funcao-fazer = Traccia la seconda freccia, o elimina la diramazione e collega direttamente.
conf-desvio_sem_condicao = Uscite della diramazione “{ $quem }” senza condizione scritta: { $n }.
conf-desvio_sem_condicao-fazer = Fai doppio clic sulla freccia e scrivi quando si segue.
conf-paralelo_nao_junta = I percorsi paralleli che escono da “{ $quem }” non si ritrovano.
conf-paralelo_nao_junta-fazer = Portali tutti a un’altra diramazione uguale, che aspetta la fine di tutti.
conf-tarefa_duas_saidas = “{ $quem }” ha { $n } uscite e non è una diramazione.
conf-tarefa_duas_saidas-fazer = Metti dopo una diramazione, che dice se si segue un percorso o tutti.
conf-coluna_vazia = La colonna “{ $quem }” è vuota.
conf-coluna_vazia-fazer = Trascina sul foglio il simbolo di quella colonna.
conf-poucas_etapas = Numero di fasi: { $n }. È poco per un SIPOC.
conf-poucas_etapas-fazer = Un SIPOC ha di solito da quattro a sette fasi. Vedi se ne manca una.
conf-muitas_etapas = Il processo ha { $n } fasi.
conf-muitas_etapas-fazer = Unisci passi fino ad averne sette o meno. I dettagli vanno in un altro diagramma.
conf-entrada_sem_fornecedor = L’input “{ $quem }” non ha un fornitore.
conf-entrada_sem_fornecedor-fazer = Collega chi lo consegna.
conf-fornecedor_sem_entrada = Il fornitore “{ $quem }” non consegna nulla.
conf-fornecedor_sem_entrada-fazer = Collegalo all’input che consegna.
conf-saida_sem_cliente = L’output “{ $quem }” non ha un cliente.
conf-saida_sem_cliente-fazer = Collegalo a chi lo riceve. Se nessuno lo riceve, forse non serve.
conf-cliente_sem_saida = Il cliente “{ $quem }” non riceve nulla.
conf-cliente_sem_saida-fazer = Collega l’output che riceve.
conf-simbolo_estranho = “{ $quem }” usa un simbolo di un altro tipo di disegno.
conf-simbolo_estranho-fazer = Scegli la forma e cambia il simbolo nel pannello.

## Importar um modelo

imp-unidade_tempo = tempo
imp-unidade_distancia = distanza
imp-levar = Portare a %
imp-para_onde = Dove?
imp-itens_de = Articoli da %
imp-itens_para = Articoli per %

## Modelos prontos

mod-sim = Sì
mod-nao = No
mod-basico = Evadere un ordine
mod-basico-inicio = Inizio
mod-basico-receber = Ricevere l’ordine
mod-basico-estoque = È a magazzino?
mod-basico-separar = Prelevare gli articoli
mod-basico-comprar = Comprare ciò che manca
mod-basico-nota = Emettere la fattura
mod-basico-fim = Fine
mod-industrial = Albero lavorato
mod-industrial-inicio = Barra d’acciaio
mod-industrial-almox = Tenere in magazzino
mod-industrial-levar = Portare alla sega
mod-industrial-cortar = Tagliare la barra
mod-industrial-fila = Attendere il tornio
mod-industrial-usinar = Tornire l’albero
mod-industrial-medir = Misurare il diametro
mod-industrial-expedir = Portare alla spedizione
mod-industrial-embalar = Imballare l’albero
mod-industrial-fim = Albero finito
mod-raias = Dall’ordine alla consegna
mod-raias-cliente = Cliente
mod-raias-vendas = Vendite
mod-raias-producao = Produzione
mod-raias-expedicao = Spedizione
mod-raias-inicio = Serve il prodotto
mod-raias-pedido = Inviare l’ordine
mod-raias-analisar = Valutare la scadenza
mod-raias-prazo = Si può fare?
mod-raias-negociar = Concordare un’altra data
mod-raias-programar = Programmare la produzione
mod-raias-produzir = Produrre
mod-raias-entregar = Imballare e consegnare
mod-raias-fim = Prodotto ricevuto
mod-negocio = Acquistare un’attrezzatura
mod-negocio-inicio = Richiesta fatta
mod-negocio-avaliar = Valutare la richiesta
mod-negocio-aprovado = Approvato?
mod-negocio-comprar = Acquistare dal fornitore
mod-negocio-reservar = Riservare lo spazio
mod-negocio-chegou = Attrezzatura arrivata
mod-negocio-pagar = Pagare la fattura
mod-negocio-fim = Acquisto concluso
mod-negocio-avisar = Avvisare chi ha chiesto
mod-negocio-recusado = Richiesta respinta
mod-sipoc = Pizzeria
mod-sipoc-moinho = Mulino
mod-sipoc-laticinio = Caseificio
mod-sipoc-farinha = Farina
mod-sipoc-queijo = Formaggio
mod-sipoc-pedido = Preparare l’impasto
mod-sipoc-montar = Farcire la pizza
mod-sipoc-assar = Cuocere
mod-sipoc-embalar = Confezionare
mod-sipoc-entregar = Consegnare
mod-sipoc-pizza = Pizza calda
mod-sipoc-nota = Scontrino
mod-sipoc-cliente = Cliente a casa
mod-sipoc-caixa = Ufficio contabile

## Fogli e relazioni

folha-titulo = Foglio di analisi del processo
folha-sub = Un passo per riga, con il simbolo, la distanza e il tempo
folha-processo = Processo
folha-produto = Prodotto o pezzo
folha-setor = Reparto
folha-metodo = Metodo
folha-autor = Fatto da
folha-data = Data
folha-comeca = Inizia da
folha-termina = Finisce a
folha-folha = Foglio
folha-resumo = Riepilogo
folha-descricao = Descrizione del passo
folha-dist = Dist.
folha-quant = Q.tà
folha-obs = Osservazioni
folha-reducao = Risparmio del metodo proposto.
folha-unidades_diferentes = I due disegni usano unità diverse: ciò che non è nella stessa unità non è stato confrontato.
folha-valor = Parte del tempo totale dedicata alle operazioni: %.
folha-minimo = Passi senza tempo scritto: %. Il tempo totale è il minimo.
folha-fora = Passi fuori dal percorso principale: %. Non sono in questo foglio né nei totali.
metodo-atual = Attuale
metodo-proposto = Proposto
metodo-economia = Risparmio
prop-quantidade = Quantità
prop-obs = Osservazioni
rel-desenho = Disegno
rel-folha = Foglio di analisi
rel-folha_ajuda = Mostra il foglio pronto per la stampa, con intestazione, passi e riepilogo
rel-exportar = Esporta il foglio
rel-pdf = PDF
rel-html = HTML
rel-planilha = Foglio di calcolo
rel-cabecalho = Intestazione
rel-comparar = Confronta due metodi
rel-comparar_ajuda = Il riepilogo mostra il metodo attuale, il proposto e il risparmio. Ogni metodo è un disegno.
rel-escolher_outro = Scegli l’altro disegno…
rel-trocar_outro = Cambia…
rel-tirar_outro = Togli
rel-criar_proposto = Crea il metodo proposto
rel-criar_proposto_ajuda = Copia questo disegno in uno nuovo, già collegato a questo per il confronto
rel-outro_tipo = L’altro disegno non è un diagramma verticale.
rel-mesmo_metodo = I due disegni indicano lo stesso metodo. Segna uno dei due come proposto.
rel-proposto_criado = Questo è il metodo proposto. Cambia ciò che vuoi e salvalo con un altro nome.
mod-industrial-produto = Albero in acciaio, 20 mm
mod-industrial-setor = Lavorazione
mod-industrial-lote = 1 barra
mod-industrial-obs_fila = Ci sono sempre pezzi davanti
mod-industrial-obs_levar = La sega è in un altro edificio
mod-industrial-obs_perto = Sega accanto al magazzino
mod-industrial-obs_medir = Fatto dall’operatore del tornio

## Direzione del flusso

tipo-horizontal = Diagramma di flusso orizzontale
tipo-horizontal-desc = Gli stessi passi e decisioni di quello semplice, da sinistra a destra. Adatto a pagine orizzontali e diapositive.
prop-direcao = Direzione
prop-direcao_baixo = Verso il basso
prop-direcao_direita = Verso destra
prop-direcao_ajuda = Cambiare direzione riordina il disegno. Si può annullare.

## Diagramma a blocchi

tipo-blocos = Diagramma a blocchi
tipo-blocos-desc = Solo rettangoli e frecce: il processo in un colpo d’occhio, senza entrare nel dettaglio.
conf-blocos_demais = Il disegno ha { $n } blocchi.
conf-blocos_demais-fazer = Per una visione d’insieme, unisci i passi fino ad averne dodici o meno. Il dettaglio va in un altro diagramma.
conf-blocos_separados = Il disegno ha { $n } parti non collegate.
conf-blocos_separados-fazer = Traccia una freccia tra loro, o fai un disegno per ogni processo.
mod-blocos = Fabbrica di tavoli
mod-blocos-madeira = Ricevere il legno
mod-blocos-cortar = Tagliare i pezzi
mod-blocos-lixar = Levigare e verniciare
mod-blocos-ferragens = Comprare la ferramenta
mod-blocos-montar = Montare il tavolo
mod-blocos-embalar = Imballare
mod-blocos-expedir = Spedire

## Il rapporto

rel-relatorio = Rapporto
rel-relatorio_ajuda = Mostra il rapporto pronto per la stampa: il disegno, i passi, l’analisi di questo tipo e la verifica
rel-desenho_ajuda = Torna al tavolo da disegno
rel-exportar_relatorio = Esporta il rapporto
rel-passos = Passi in ordine
rel-responsavel = Responsabile
rel-raia = Corsia
rel-vai_para = Va a
rel-decisoes = Decisioni
rel-saidas = Uscite
rel-resposta_destino = Risposta e dove va
rel-caminhos = Percorsi possibili
rel-caminhos_nota = Dall’inizio a una fine, senza ripetere passi. I ritorni hanno una tabella propria.
rel-caminhos_mais = I primi % percorsi dall’inizio a una fine, senza ripetere passi. Il disegno ne ha altri.
rel-caminho_unico = Nessuna scelta
rel-escolhas = Scelte lungo il percorso
rel-termina = Finisce in
rel-voltas = Ritorni
rel-voltas_nota = Frecce che rimandano il lavoro a un passo già fatto: di solito rilavorazione o correzione.
rel-de = Da
rel-para = A
rel-resposta = Risposta
rel-volta_para = Torna a
rel-responsaveis = Responsabili
rel-recebe = Riceve
rel-entrega = Consegna
rel-o_que_faz = Che cosa fa
rel-trocas = Passaggi di mano
rel-trocas_nota = Ogni freccia che passa da un responsabile a un altro. Sono i punti in cui il lavoro spesso aspetta.
rel-depois_de = Dopo
rel-que_faz = Che fa
rel-visao = Visione d’insieme
rel-papel = Nel processo
rel-quantos = Quanti
rel-blocos = Blocchi
rel-comecos = Iniziano
rel-fins = Finiscono
rel-juntam = Uniscono percorsi
rel-dividem = Dividono percorsi
rel-peso = Peso
rel-peso_erro = Errore
rel-peso_aviso = Avviso
rel-peso_dica = Consiglio
rel-problema = Problema
rel-o_que_fazer = Che cosa fare
