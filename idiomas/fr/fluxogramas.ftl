# UTSim Fluxogramas (fr). Mesmas chaves nas cinco línguas.

## Abertura e arquivos

app-inicio = Accueil
app-inicio_ajuda = Revient à l’écran d’accueil
app-arquivo = Fichier
app-novo = Nouveau dessin
app-abrir = Ouvrir…
app-importar = Importer un modèle UTSim…
app-salvar_como = Enregistrer sous…
app-salvar_titulo = Enregistrer le dessin
app-filtro = Dessin UTSim Fluxogramas
app-sem_nome = Dessin
app-salvo = Dessin enregistré.
app-consertos = Le fichier avait des parties abîmées, réparées ou retirées ({ $n }). Vérifiez le dessin avant d’enregistrer.
app-importado = Le modèle est devenu un dessin de { $n } formes. Il est à vous : modifiez ce que vous voulez et enregistrez.
app-raia_n = Responsable { $n }
app-erro_config = Impossible d’enregistrer les préférences : { $e }
app-erro_abrir = Impossible d’ouvrir { $arquivo }. { $e }
app-erro_importar = Impossible d’importer { $arquivo }. { $e }
app-erro_salvar = Impossible d’enregistrer { $arquivo }. { $e }
app-dica_mesa = Double-cliquez pour écrire dans la forme. Tirez un point du bord pour relier. La molette déplace la feuille et Ctrl avec la molette change le zoom.
app-subtitulo = Dessinez, vérifiez et partagez le flux du processus
app-recentes = Dessins récents
app-onde_explicacao = Chaque dessin est un fichier .fluxo, dans le dossier de votre choix.
app-acao_novo = Nouveau dessin
app-acao_novo_desc = Choisissez le type et partez d’un modèle prêt ou d’une page blanche
app-acao_abrir = Ouvrir un dessin
app-acao_abrir_desc = Reprenez un fichier .fluxo
app-acao_importar = Importer un modèle UTSim
app-acao_importar_desc = L’usine simulée (.ron) devient un logigramme modifiable
app-voltar = Retour
app-tipo_titulo = Quel type de dessin ?
app-virar_titulo = En quel type de dessin transformer le modèle ?
app-virar = Transformer en ce type
app-pronto = Modèle prêt
app-em_branco = Page blanche

## Erros de arquivo

erro-disco = Le fichier n’a pas pu être lu ou écrit : { $e }
erro-conteudo = Le contenu n’est pas celui attendu : { $e }
erro-mais_novo = Il a été créé avec une version plus récente du programme. Mettez à jour et réessayez ({ $e }).
erro-grande = Le fichier est trop gros pour être un dessin ({ $e }).

## Exportar

exp-menu = Exporter
exp-titulo = Exporter le dessin
exp-svg = Image SVG
exp-png = Image PNG
exp-html = Page à imprimer (HTML)
exp-mermaid = Texte Mermaid
exp-copiar_mermaid = Copier le texte Mermaid
exp-copiado = Texte copié.
exp-vazio = Le dessin est vide : il n’y a rien à exporter.
exp-sem_mermaid = Le SIPOC est un tableau et n’entre pas dans le texte Mermaid. Utilisez SVG, PNG ou HTML.
exp-feito = Exporté : { $arquivo }
exp-erro = Échec de l’export : { $e }

## Ferramentas

fer-desfazer = Annuler
fer-desfazer_ajuda = Annule la dernière modification (Ctrl+Z)
fer-refazer = Rétablir
fer-refazer_ajuda = Remet la modification annulée (Ctrl+Y)
fer-arrumar = Ranger
fer-arrumar_ajuda = Met toutes les formes en ordre en suivant les flèches. Vous pouvez annuler.
fer-grade = Grille
fer-grade_ajuda = Affiche les points de la feuille et y aligne les formes
fer-papel_claro = Papier clair
fer-papel_claro_ajuda = Affiche la feuille claire, comme dans les images exportées
alinhar-esquerda = Aligner à gauche
alinhar-centro = Aligner au centre
alinhar-direita = Aligner à droite
alinhar-topo = Aligner en haut
alinhar-meio = Aligner au milieu
alinhar-base = Aligner en bas
alinhar-espacar_x = Espacer régulièrement en largeur
alinhar-espacar_y = Espacer régulièrement en hauteur

## A mesa

mesa-vazia = Faites glisser un symbole de la gauche jusqu’ici.
mesa-enquadrar = Tout voir
mesa-enquadrar_ajuda = Affiche tout le dessin (Ctrl+0)
mesa-zoom_ajuda = Revenir à la taille normale
mesa-escrever = Écrire (F2)
mesa-duplicar = Dupliquer (Ctrl+D)
mesa-apagar = Supprimer (Suppr)
pal-ajuda = Faites glisser sur la feuille. Avec une forme choisie, un clic poursuit le flux à partir d’elle.

## Propriedades

prop-desenho = Le dessin
prop-nome = Nom
prop-unidade_tempo = Unité de temps
prop-unidade_distancia = Unité de distance
prop-forma = La forme choisie
prop-texto = Texte
prop-tempo = Temps ({ $u })
prop-distancia = Distance ({ $u })
prop-seta = La flèche choisie
prop-texto_seta = Texte de la flèche
prop-sai = côté de départ
prop-chega = côté d’arrivée
prop-inverter = Inverser
prop-apagar_seta = Supprimer
prop-varias = Plusieurs choisis
prop-varias_quantas = Formes : { $formas }. Flèches : { $setas }.
prop-varias_ajuda = Faites-en glisser une pour toutes les déplacer, ou utilisez les boutons d’alignement.
prop-raias = Couloirs
prop-raias_ajuda = Une bande par responsable. La forme appartient au couloir où elle se trouve.
prop-raia_nova = Nouveau couloir
prop-raia_sobe = Monter le couloir, avec son contenu
prop-raia_desce = Descendre le couloir, avec son contenu
prop-raia_tira = Retirer le couloir. Ses formes restent dans le dessin.
lado-auto = automatique
lado-cima = en haut
lado-direita = à droite
lado-baixo = en bas
lado-esquerda = à gauche

## Carta de processo

carta-titulo = Carte de processus
carta-simbolo = Symbole
carta-passo = Étape
carta-passos = Étapes
carta-tempo = Temps
carta-distancia = Distance
carta-total = Total
carta-valor = Les opérations prennent { $pct } % du temps total.
carta-minimo = Étapes sans temps indiqué : { $n }. Le total est un minimum.
carta-fora = Étapes hors du chemin principal : { $n }. Elles ne sont pas dans les totaux.

## Tipos de desenho

tipo-basico = Logigramme simple
tipo-basico-desc = Étapes, décisions et documents, de haut en bas. Convient à presque tout.
tipo-industrial = Graphique de déroulement (carte de processus)
tipo-industrial-desc = Un processus étudié symbole par symbole, avec temps, distance et la feuille d’analyse prête à imprimer.
tipo-raias = Couloirs par responsable
tipo-raias-desc = Une bande par personne ou service : qui fait quoi et où le travail change de mains. Aussi appelé multicolonne ou fonctionnel.
tipo-negocio = Processus métier
tipo-negocio-desc = Événements, tâches et branchements : des chemins au choix et des chemins en parallèle.
tipo-sipoc = SIPOC
tipo-sipoc-desc = Le processus en une page : fournisseurs, entrées, étapes, sorties et clients.

## Símbolos

simb-inicio = Début
simb-inicio-ajuda = Là où le flux commence. Il n’a qu’une sortie.
simb-fim = Fin
simb-fim-ajuda = Là où le flux se termine. Il n’a qu’une entrée.
simb-processo = Processus
simb-processo-ajuda = Une étape de travail. Commencez le texte par un verbe.
simb-decisao = Décision
simb-decisao-ajuda = Une question avec au moins deux sorties. Écrivez la réponse sur chaque flèche.
simb-documento = Document
simb-documento-ajuda = Un papier ou un fichier utilisé ou produit par le processus.
simb-dados = Données
simb-dados-ajuda = Une information qui entre ou qui sort.
simb-conector = Connecteur
simb-conector-ajuda = Continue ailleurs : deux connecteurs de même texte sont le même point.
simb-operacao = Opération
simb-operacao-ajuda = Transforme la pièce ou la matière.
simb-transporte = Transport
simb-transporte-ajuda = Déplace d’un endroit à un autre. Notez le temps et la distance.
simb-inspecao = Contrôle
simb-inspecao-ajuda = Mesure, compte ou vérifie.
simb-espera = Attente
simb-espera-ajuda = La pièce attend l’étape suivante.
simb-armazenagem = Stockage
simb-armazenagem-ajuda = Rangé en stock, volontairement.
simb-evento_inicio = Événement de début
simb-evento_inicio-ajuda = Ce qui fait démarrer le processus.
simb-evento_meio = Événement intermédiaire
simb-evento_meio-ajuda = Quelque chose que l’on attend en chemin, comme une réponse ou un délai.
simb-evento_fim = Événement de fin
simb-evento_fim-ajuda = Une façon de terminer le processus. Il peut y en avoir plusieurs.
simb-tarefa = Tâche
simb-tarefa-ajuda = Un travail fait par une personne ou un système.
simb-subprocesso = Sous-processus
simb-subprocesso-ajuda = Une tâche qui a son propre flux, dessiné à part.
simb-desvio_exclusivo = Branchement : un chemin
simb-desvio_exclusivo-ajuda = Suit un seul des chemins. Écrivez la condition sur chaque flèche.
simb-desvio_paralelo = Branchement : tous ensemble
simb-desvio_paralelo-ajuda = Suit tous les chemins en même temps. Un autre identique attend que tous arrivent.
simb-desvio_inclusivo = Branchement : un ou plusieurs
simb-desvio_inclusivo-ajuda = Suit tous les chemins dont la condition est remplie.
simb-fornecedor = Fournisseur
simb-fornecedor-ajuda = Qui fournit ce dont le processus a besoin.
simb-entrada = Entrée
simb-entrada-ajuda = Matière ou information utilisée par le processus.
simb-etapa = Étape
simb-etapa-ajuda = L’une des quatre à sept grandes étapes du processus.
simb-saida = Sortie
simb-saida-ajuda = Ce que le processus livre.
simb-cliente = Client
simb-cliente-ajuda = Qui reçoit la sortie, dans l’entreprise ou en dehors.
simb-nota = Remarque
simb-nota-ajuda = Un commentaire. Il ne fait pas partie du flux.
coluna-fornecedor = Fournisseurs
coluna-entrada = Entrées
coluna-etapa = Processus
coluna-saida = Sorties
coluna-cliente = Clients

## Conferência: o problema e o que fazer

conf-titulo = Vérification
conf-tudo_certo = Rien à corriger.
conf-sem_nome = sans nom
conf-vazio = Le dessin n’a pas encore d’étapes.
conf-vazio-fazer = Faites glisser un symbole de la palette sur la feuille.
conf-sem_inicio = Le flux n’a pas de début.
conf-sem_inicio-fazer = Ajoutez un symbole de début et reliez-le à la première étape.
conf-varios_inicios = Le flux a { $n } débuts.
conf-varios_inicios-fazer = N’en gardez qu’un, ou faites deux dessins si ce sont des processus différents.
conf-sem_fim = Le flux n’a pas de fin.
conf-sem_fim-fazer = Ajoutez un symbole de fin et reliez-y la dernière étape.
conf-solto = « { $quem } » n’est relié à rien.
conf-solto-fazer = Tirez une flèche jusqu’à lui, ou supprimez-le s’il est en trop.
conf-sem_texto = « { $quem } » n’a pas de texte.
conf-sem_texto-fazer = Double-cliquez sur la forme et écrivez ce qui s’y passe.
conf-inicio_com_entrada = Une flèche arrive au début « { $quem } ».
conf-inicio_com_entrada-fazer = Amenez la flèche à la première étape après le début.
conf-fim_com_saida = Une flèche part de la fin « { $quem } ».
conf-fim_com_saida-fazer = Supprimez la flèche, ou changez le symbole si le flux continue.
conf-nao_chega_ao_fim = Le flux s’arrête à « { $quem } » et n’atteint pas la fin.
conf-nao_chega_ao_fim-fazer = Reliez-le à l’étape suivante ou à une fin.
conf-nunca_alcancado = Aucun chemin depuis le début n’atteint « { $quem } ».
conf-nunca_alcancado-fazer = Reliez-y l’étape qui précède.
conf-sobrepostas = « { $quem } » recouvre une autre forme.
conf-sobrepostas-fazer = Écartez-les, ou utilisez Ranger.
conf-seta_presa = La flèche qui part de « { $quem } » passe sur une forme.
conf-seta_presa-fazer = Faites de la place entre les formes, ou utilisez Ranger.
conf-seta_repetida = Deux flèches identiques partent de « { $quem } » vers le même endroit.
conf-seta_repetida-fazer = Supprimez l’une d’elles.
conf-decisao_saidas = La décision « { $quem } » a moins de deux sorties ({ $n }).
conf-decisao_saidas-fazer = Tirez une flèche par réponse, ou changez-la en processus s’il n’y a pas de choix.
conf-decisao_sem_rotulo = Sorties de la décision « { $quem } » sans réponse écrite : { $n }.
conf-decisao_sem_rotulo-fazer = Double-cliquez sur la flèche et écrivez la réponse, comme Oui ou Non.
conf-decisao_rotulo_igual = Deux sorties de « { $quem } » ont la même réponse.
conf-decisao_rotulo_igual-fazer = Écrivez une réponse différente sur chaque flèche.
conf-duas_saidas = « { $quem } » a { $n } sorties et n’est pas une décision.
conf-duas_saidas-fazer = Placez une décision après, avec la question qui choisit le chemin.
conf-conector_sem_par = Le connecteur « { $quem } » n’a pas de pendant.
conf-conector_sem_par-fazer = Placez un autre connecteur de même texte là où le flux continue.
conf-sem_tempo = « { $quem } » n’a pas de temps.
conf-sem_tempo-fazer = Mesurez ou estimez le temps et écrivez-le dans le panneau de la forme.
conf-sem_distancia = Le transport « { $quem } » n’a pas de distance.
conf-sem_distancia-fazer = Écrivez la distance dans le panneau de la forme.
conf-espera_domina = Attente et stockage représentent { $n } % du temps.
conf-espera_domina-fazer = Commencez l’amélioration par là : voyez ce qui fait attendre la pièce.
conf-sem_raias = Le dessin n’a pas de couloirs.
conf-sem_raias-fazer = Sans rien choisir, utilisez Nouveau couloir dans ce panneau.
conf-fora_das_raias = « { $quem } » est en dehors des couloirs.
conf-fora_das_raias-fazer = Faites-le glisser dans le couloir de qui le fait.
conf-raia_vazia = Le couloir « { $quem } » n’a aucune étape.
conf-raia_vazia-fazer = Placez-y ce que fait ce responsable, ou retirez le couloir.
conf-raia_sem_nome = Le couloir { $n } n’a pas de nom.
conf-raia_sem_nome-fazer = Écrivez la fonction ou le service responsable.
conf-raia_repetida = Deux couloirs s’appellent « { $quem } ».
conf-raia_repetida-fazer = Réunissez-les, ou renommez-en une.
conf-desvio_sem_funcao = Le branchement « { $quem } » ne sépare ni ne réunit de chemins.
conf-desvio_sem_funcao-fazer = Tirez la seconde flèche, ou supprimez le branchement et reliez directement.
conf-desvio_sem_condicao = Sorties du branchement « { $quem } » sans condition écrite : { $n }.
conf-desvio_sem_condicao-fazer = Double-cliquez sur la flèche et écrivez quand on la suit.
conf-paralelo_nao_junta = Les chemins parallèles partant de « { $quem } » ne se rejoignent pas.
conf-paralelo_nao_junta-fazer = Amenez-les tous à un autre branchement identique, qui attend qu’ils finissent.
conf-tarefa_duas_saidas = « { $quem } » a { $n } sorties et n’est pas un branchement.
conf-tarefa_duas_saidas-fazer = Placez ensuite un branchement, qui dit si l’on suit un chemin ou tous.
conf-coluna_vazia = La colonne « { $quem } » est vide.
conf-coluna_vazia-fazer = Faites glisser le symbole de cette colonne sur la feuille.
conf-poucas_etapas = Nombre d’étapes : { $n }. C’est peu pour un SIPOC.
conf-poucas_etapas-fazer = Un SIPOC a d’habitude de quatre à sept étapes. Voyez s’il en manque une.
conf-muitas_etapas = Le processus a { $n } étapes.
conf-muitas_etapas-fazer = Regroupez des étapes pour en garder sept au plus. Le détail va dans un autre logigramme.
conf-entrada_sem_fornecedor = L’entrée « { $quem } » n’a pas de fournisseur.
conf-entrada_sem_fornecedor-fazer = Reliez-y qui la fournit.
conf-fornecedor_sem_entrada = Le fournisseur « { $quem } » ne fournit rien.
conf-fornecedor_sem_entrada-fazer = Reliez-le à l’entrée qu’il fournit.
conf-saida_sem_cliente = La sortie « { $quem } » n’a pas de client.
conf-saida_sem_cliente-fazer = Reliez-la à qui la reçoit. Si personne ne la reçoit, elle est peut-être inutile.
conf-cliente_sem_saida = Le client « { $quem } » ne reçoit rien.
conf-cliente_sem_saida-fazer = Reliez-y la sortie qu’il reçoit.
conf-simbolo_estranho = « { $quem } » utilise un symbole d’un autre type de dessin.
conf-simbolo_estranho-fazer = Choisissez la forme et changez le symbole dans le panneau.

## Importar um modelo

imp-unidade_tempo = temps
imp-unidade_distancia = distance
imp-levar = Amener à %
imp-para_onde = Vers où ?
imp-itens_de = Articles de %
imp-itens_para = Articles pour %

## Modelos prontos

mod-sim = Oui
mod-nao = Non
mod-basico = Traiter une commande
mod-basico-inicio = Début
mod-basico-receber = Recevoir la commande
mod-basico-estoque = En stock ?
mod-basico-separar = Préparer les articles
mod-basico-comprar = Acheter ce qui manque
mod-basico-nota = Établir la facture
mod-basico-fim = Fin
mod-industrial = Arbre usiné
mod-industrial-inicio = Barre d’acier
mod-industrial-almox = Ranger au magasin
mod-industrial-levar = Amener à la scie
mod-industrial-cortar = Couper la barre
mod-industrial-fila = Attendre le tour
mod-industrial-usinar = Tourner l’arbre
mod-industrial-medir = Mesurer le diamètre
mod-industrial-expedir = Amener à l’expédition
mod-industrial-embalar = Emballer l’arbre
mod-industrial-fim = Arbre fini
mod-raias = De la commande à la livraison
mod-raias-cliente = Client
mod-raias-vendas = Ventes
mod-raias-producao = Production
mod-raias-expedicao = Expédition
mod-raias-inicio = A besoin du produit
mod-raias-pedido = Envoyer la commande
mod-raias-analisar = Étudier le délai
mod-raias-prazo = Délai tenable ?
mod-raias-negociar = Négocier une autre date
mod-raias-programar = Planifier la production
mod-raias-produzir = Produire
mod-raias-entregar = Emballer et livrer
mod-raias-fim = Produit reçu
mod-negocio = Acheter un équipement
mod-negocio-inicio = Demande faite
mod-negocio-avaliar = Étudier la demande
mod-negocio-aprovado = Approuvé ?
mod-negocio-comprar = Acheter au fournisseur
mod-negocio-reservar = Réserver l’emplacement
mod-negocio-chegou = Équipement arrivé
mod-negocio-pagar = Payer la facture
mod-negocio-fim = Achat terminé
mod-negocio-avisar = Prévenir le demandeur
mod-negocio-recusado = Demande refusée
mod-sipoc = Pizzeria
mod-sipoc-moinho = Moulin
mod-sipoc-laticinio = Laiterie
mod-sipoc-farinha = Farine
mod-sipoc-queijo = Fromage
mod-sipoc-pedido = Préparer la pâte
mod-sipoc-montar = Garnir la pizza
mod-sipoc-assar = Cuire
mod-sipoc-embalar = Emballer
mod-sipoc-entregar = Livrer
mod-sipoc-pizza = Pizza chaude
mod-sipoc-nota = Facture
mod-sipoc-cliente = Client à domicile
mod-sipoc-caixa = Service financier

## Feuilles et rapports

folha-titulo = Feuille d’analyse de déroulement
folha-sub = Une étape par ligne, avec le symbole, la distance et le temps
folha-processo = Processus
folha-produto = Produit ou pièce
folha-setor = Service
folha-metodo = Méthode
folha-autor = Fait par
folha-data = Date
folha-comeca = Commence à
folha-termina = Se termine à
folha-folha = Feuille
folha-resumo = Résumé
folha-descricao = Description de l’étape
folha-dist = Dist.
folha-quant = Qté
folha-obs = Remarques
folha-reducao = Gain de la méthode proposée.
folha-unidades_diferentes = Les deux dessins utilisent des unités différentes : ce qui n’est pas dans la même unité n’a pas été comparé.
folha-valor = Part du temps total consacrée aux opérations : %.
folha-minimo = Étapes sans temps indiqué : %. Le temps total est un minimum.
folha-fora = Étapes hors du chemin principal : %. Elles ne sont ni sur cette feuille ni dans les totaux.
metodo-atual = Actuelle
metodo-proposto = Proposée
metodo-economia = Gain
prop-quantidade = Quantité
prop-obs = Remarques
rel-desenho = Dessin
rel-folha = Feuille d’analyse
rel-folha_ajuda = Affiche la feuille prête à imprimer, avec l’en-tête, les étapes et le résumé
rel-exportar = Exporter la feuille
rel-pdf = PDF
rel-html = HTML
rel-planilha = Classeur
rel-cabecalho = En-tête
rel-comparar = Comparer deux méthodes
rel-comparar_ajuda = Le résumé montre la méthode actuelle, la proposée et le gain. Chaque méthode est un dessin.
rel-escolher_outro = Choisir l’autre dessin…
rel-trocar_outro = Changer…
rel-tirar_outro = Retirer
rel-criar_proposto = Créer la méthode proposée
rel-criar_proposto_ajuda = Copie ce dessin dans un nouveau, déjà lié à celui-ci pour comparer
rel-outro_tipo = L’autre dessin n’est pas une carte de processus.
rel-mesmo_metodo = Les deux dessins indiquent la même méthode. Marquez l’un d’eux comme proposée.
rel-proposto_criado = Voici la méthode proposée. Changez ce que vous voulez et enregistrez sous un autre nom.
mod-industrial-produto = Arbre en acier, 20 mm
mod-industrial-setor = Usinage
mod-industrial-lote = 1 barre
mod-industrial-obs_fila = Il y a toujours des pièces devant
mod-industrial-obs_levar = La scie est dans un autre bâtiment
mod-industrial-obs_perto = Scie à côté du magasin
mod-industrial-obs_medir = Fait par l’opérateur du tour

## Sens du flux

tipo-horizontal = Logigramme horizontal
tipo-horizontal-desc = Les mêmes étapes et décisions que le simple, de gauche à droite. Bien pour les pages en paysage et les diapositives.
prop-direcao = Sens
prop-direcao_baixo = Vers le bas
prop-direcao_direita = Vers la droite
prop-direcao_ajuda = Changer de sens réorganise le dessin. Vous pouvez annuler.

## Schéma de blocs

tipo-blocos = Schéma de blocs
tipo-blocos-desc = Seulement des rectangles et des flèches : le processus d’un coup d’œil, sans le détail.
conf-blocos_demais = Le dessin a { $n } blocs.
conf-blocos_demais-fazer = Pour une vue d’ensemble, regroupez les étapes jusqu’à douze ou moins. Le détail va dans un autre logigramme.
conf-blocos_separados = Le dessin a { $n } parties non reliées.
conf-blocos_separados-fazer = Tracez une flèche entre elles, ou faites un dessin par processus.
mod-blocos = Fabrique de tables
mod-blocos-madeira = Recevoir le bois
mod-blocos-cortar = Couper les pièces
mod-blocos-lixar = Poncer et peindre
mod-blocos-ferragens = Acheter la quincaillerie
mod-blocos-montar = Assembler la table
mod-blocos-embalar = Emballer
mod-blocos-expedir = Expédier

## Le rapport

rel-relatorio = Rapport
rel-relatorio_ajuda = Affiche le rapport prêt à imprimer : le dessin, les étapes, l’analyse de ce type et la vérification
rel-desenho_ajuda = Revient à la planche de dessin
rel-exportar_relatorio = Exporter le rapport
rel-passos = Étapes dans l’ordre
rel-responsavel = Responsable
rel-raia = Couloir
rel-vai_para = Va vers
rel-decisoes = Décisions
rel-saidas = Sorties
rel-resposta_destino = Réponse et destination
rel-caminhos = Chemins possibles
rel-caminhos_nota = Du début à une fin, sans répéter d’étape. Les retours ont leur propre tableau.
rel-caminhos_mais = Les % premiers chemins du début à une fin, sans répéter d’étape. Le dessin en a d’autres.
rel-caminho_unico = Aucun choix
rel-escolhas = Choix en chemin
rel-termina = Se termine à
rel-voltas = Retours
rel-voltas_nota = Flèches qui renvoient le travail à une étape déjà faite : en général, reprise ou correction.
rel-de = De
rel-para = À
rel-resposta = Réponse
rel-volta_para = Revient à
rel-responsaveis = Responsables
rel-recebe = Reçoit
rel-entrega = Transmet
rel-o_que_faz = Ce qu’il fait
rel-trocas = Passages de main
rel-trocas_nota = Chaque flèche qui passe d’un responsable à un autre. Ce sont les points où le travail attend souvent.
rel-depois_de = Après
rel-que_faz = Qui fait
rel-visao = Vue d’ensemble
rel-papel = Dans le processus
rel-quantos = Combien
rel-blocos = Blocs
rel-comecos = Commencent
rel-fins = Terminent
rel-juntam = Réunissent des chemins
rel-dividem = Divisent des chemins
rel-peso = Poids
rel-peso_erro = Erreur
rel-peso_aviso = Avertissement
rel-peso_dica = Conseil
rel-problema = Problème
rel-o_que_fazer = Que faire
