//! O relatório de cada tipo: o resumo, o desenho, os passos em ordem, a análise própria do
//! tipo e a conferência. As mesmas tabelas vão para as folhas e para a planilha.

use std::collections::{BTreeMap, BTreeSet};

use crate::arrumar;
use crate::carta::carta;
use crate::desenho::{self, Estilo, Paleta, Traco};
use crate::folhas::{Coluna, FRACO, Folhas, Pagina, TINTA};
use crate::forma::Ret;
use crate::formato::{Documento, Forma, Ligacao, Simbolo, Tipo};
use crate::mapa;
use crate::rota::Rota;
use crate::saida::colunas_sipoc;
use crate::vertical::{self, Pedido};
use crate::{P, Traduz};

/// Um achado da conferência, já em palavras.
pub struct Achado {
    pub peso: String,
    pub problema: String,
    pub fazer: String,
}

/// Uma parte do relatório em tabela.
#[derive(Clone, Debug)]
pub struct Tabela {
    pub titulo: String,
    /// O que explica a tabela, debaixo do título.
    pub nota: String,
    pub colunas: Vec<Coluna>,
    pub corpo: Vec<Vec<String>>,
}

/// Quantos caminhos entram na tabela; um desenho com muitas decisões tem milhares.
const MAX_CAMINHOS: usize = 40;

/// O texto da forma numa linha; sem texto, o nome do símbolo.
fn nome(f: &Forma, t: Traduz<'_>) -> String {
    let s = f.texto.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.is_empty() {
        t(&format!("simb-{}", f.simbolo.chave()))
    } else {
        s
    }
}

/// Os passos e as setas entre eles.
struct Fluxo<'a> {
    doc: &'a Documento,
    t: Traduz<'a>,
    /// Em ordem de leitura: o que vem antes no fluxo, antes.
    passos: Vec<&'a Forma>,
    sai: BTreeMap<u32, Vec<&'a Ligacao>>,
    /// As setas que voltam para um passo anterior.
    voltas: Vec<&'a Ligacao>,
}

impl<'a> Fluxo<'a> {
    fn de(doc: &'a Documento, t: Traduz<'a>) -> Fluxo<'a> {
        let (ordem, volta) = arrumar::ordem(doc);
        let passos: Vec<&Forma> = ordem.into_iter().map(|i| &doc.formas[i]).collect();
        let ids: BTreeSet<u32> = passos.iter().map(|f| f.id).collect();
        let mut sai: BTreeMap<u32, Vec<&Ligacao>> = BTreeMap::new();
        for l in &doc.ligacoes {
            if ids.contains(&l.de) && ids.contains(&l.para) {
                sai.entry(l.de).or_default().push(l);
            }
        }
        let voltas = doc
            .ligacoes
            .iter()
            .filter(|l| volta.contains(&(l.de, l.para)))
            .collect();
        Fluxo {
            doc,
            t,
            passos,
            sai,
            voltas,
        }
    }

    fn saidas(&self, id: u32) -> &[&'a Ligacao] {
        self.sai.get(&id).map_or(&[], Vec::as_slice)
    }

    fn nome(&self, id: u32) -> String {
        self.doc
            .forma(id)
            .map(|f| nome(f, self.t))
            .unwrap_or_default()
    }

    /// "Sim: Separar os itens", ou só o nome quando a seta não tem texto.
    fn destino(&self, l: &Ligacao) -> String {
        let r = l.texto.trim();
        if r.is_empty() {
            self.nome(l.para)
        } else {
            format!("{r}: {}", self.nome(l.para))
        }
    }

    fn escolhas(&self) -> Vec<&'a Forma> {
        let de_escolha = |f: &&&Forma| {
            f.simbolo == Simbolo::Decisao || f.simbolo.e_desvio() && self.saidas(f.id).len() > 1
        };
        self.passos.iter().filter(de_escolha).copied().collect()
    }

    fn chega(&self) -> BTreeMap<u32, usize> {
        let mut n = BTreeMap::new();
        for l in self.sai.values().flatten() {
            *n.entry(l.para).or_default() += 1;
        }
        n
    }
}

/// As tabelas do tipo, na ordem do relatório.
pub fn tabelas(p: &Pedido<'_>, conferencia: &[Achado]) -> Vec<Tabela> {
    let t = p.t;
    let f = Fluxo::de(p.doc, t);
    let mut v = Vec::new();
    match p.doc.tipo {
        Tipo::Sipoc => v.push(sipoc(p.doc, t)),
        Tipo::Industrial => {}
        _ => v.push(passos(&f)),
    }
    match p.doc.tipo {
        Tipo::Basico => {
            v.extend(decisoes(&f));
            v.extend(caminhos(&f));
            v.extend(voltas(&f));
        }
        Tipo::Raias | Tipo::Negocio => {
            v.extend(responsaveis(&f));
            v.extend(trocas(&f));
            v.extend(decisoes(&f));
            v.extend(voltas(&f));
        }
        Tipo::Blocos => v.extend(encontros(&f)),
        Tipo::Industrial | Tipo::Sipoc => {}
    }
    v.push(da_conferencia(conferencia, t));
    v
}

fn passos(f: &Fluxo<'_>) -> Tabela {
    let t = f.t;
    let com_raia = !f.doc.raias.is_empty();
    let mut colunas = vec![
        Coluna::numero("#".into(), 0.5),
        Coluna::texto(t("carta-passo"), 3.6),
    ];
    if f.doc.tipo != Tipo::Blocos {
        colunas.push(Coluna::texto(t("carta-simbolo"), 1.6));
    }
    if com_raia {
        colunas.push(Coluna::texto(t("rel-responsavel"), 1.8));
    }
    colunas.push(Coluna::texto(t("rel-vai_para"), 3.8));
    let corpo = f
        .passos
        .iter()
        .enumerate()
        .map(|(i, x)| {
            let mut l = vec![(i + 1).to_string(), nome(x, t)];
            if f.doc.tipo != Tipo::Blocos {
                l.push(t(&format!("simb-{}", x.simbolo.chave())));
            }
            if com_raia {
                l.push(raia(f, x).unwrap_or_else(|| "–".into()));
            }
            let vai: Vec<String> = f.saidas(x.id).iter().map(|s| f.destino(s)).collect();
            l.push(vai.join("\n"));
            l
        })
        .collect();
    Tabela {
        titulo: t("rel-passos"),
        nota: String::new(),
        colunas,
        corpo,
    }
}

fn raia(f: &Fluxo<'_>, x: &Forma) -> Option<String> {
    let i = f.doc.raia_da(x)?;
    let n = f.doc.raias[i].nome.trim();
    Some(if n.is_empty() {
        format!("{} {}", (f.t)("rel-raia"), i + 1)
    } else {
        n.to_string()
    })
}

fn decisoes(f: &Fluxo<'_>) -> Option<Tabela> {
    let t = f.t;
    let corpo: Vec<Vec<String>> = f
        .escolhas()
        .into_iter()
        .map(|x| {
            let vai: Vec<String> = f.saidas(x.id).iter().map(|s| f.destino(s)).collect();
            vec![nome(x, t), vai.len().to_string(), vai.join("\n")]
        })
        .collect();
    (!corpo.is_empty()).then(|| Tabela {
        titulo: t("rel-decisoes"),
        nota: String::new(),
        colunas: vec![
            Coluna::texto(t("simb-decisao"), 3.0),
            Coluna::numero(t("rel-saidas"), 0.8),
            Coluna::texto(t("rel-resposta_destino"), 4.5),
        ],
        corpo,
    })
}

/// Um caminho do início a um fim, sem repetir passo.
struct Caminho {
    escolhas: Vec<String>,
    passos: usize,
    fim: u32,
}

/// Os caminhos do início até onde o fluxo acaba, até o limite; diz se havia mais.
fn achar_caminhos(f: &Fluxo<'_>) -> (Vec<Caminho>, bool) {
    let mut out = Vec::new();
    // Um desenho cheio de decisões não pode prender a tela.
    let mut folego = 20_000usize;
    let inicios: Vec<u32> = f
        .passos
        .iter()
        .filter(|x| x.simbolo.e_inicio())
        .map(|x| x.id)
        .collect();
    for ini in inicios {
        // Cada nível guarda o passo e a próxima saída a tentar.
        let mut pilha: Vec<(u32, usize)> = vec![(ini, 0)];
        let mut no_caminho = BTreeSet::from([ini]);
        while let Some(&(id, k)) = pilha.last() {
            let sai = f.saidas(id);
            if sai.is_empty() {
                if out.len() == MAX_CAMINHOS {
                    return (out, true);
                }
                let escolhas = pilha
                    .iter()
                    .filter(|(id, _)| f.saidas(*id).len() > 1)
                    .map(|(id, k)| {
                        let r = f.saidas(*id)[k - 1].texto.trim().to_string();
                        let r = if r.is_empty() { "?".into() } else { r };
                        format!("{} {r}", f.nome(*id))
                    })
                    .collect();
                out.push(Caminho {
                    escolhas,
                    passos: pilha.len(),
                    fim: id,
                });
            }
            match sai.get(k) {
                Some(l) => {
                    if let Some(ultimo) = pilha.last_mut() {
                        ultimo.1 += 1;
                    }
                    folego -= 1;
                    if folego == 0 {
                        return (out, true);
                    }
                    if no_caminho.insert(l.para) {
                        pilha.push((l.para, 0));
                    }
                }
                None => {
                    no_caminho.remove(&id);
                    pilha.pop();
                }
            }
        }
    }
    (out, false)
}

fn caminhos(f: &Fluxo<'_>) -> Option<Tabela> {
    let t = f.t;
    let (v, mais) = achar_caminhos(f);
    let corpo: Vec<Vec<String>> = v
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let escolhas = if c.escolhas.is_empty() {
                t("rel-caminho_unico")
            } else {
                c.escolhas.join(" · ")
            };
            vec![
                (i + 1).to_string(),
                escolhas,
                c.passos.to_string(),
                f.nome(c.fim),
            ]
        })
        .collect();
    let nota = if mais {
        t("rel-caminhos_mais").replace('%', &v.len().to_string())
    } else {
        t("rel-caminhos_nota")
    };
    (!corpo.is_empty()).then(|| Tabela {
        titulo: t("rel-caminhos"),
        nota,
        colunas: vec![
            Coluna::numero("#".into(), 0.5),
            Coluna::texto(t("rel-escolhas"), 5.0),
            Coluna::numero(t("carta-passos"), 0.9),
            Coluna::texto(t("rel-termina"), 2.6),
        ],
        corpo,
    })
}

fn voltas(f: &Fluxo<'_>) -> Option<Tabela> {
    let t = f.t;
    let corpo: Vec<Vec<String>> = f
        .voltas
        .iter()
        .map(|l| vec![f.nome(l.de), l.texto.trim().to_string(), f.nome(l.para)])
        .collect();
    (!corpo.is_empty()).then(|| Tabela {
        titulo: t("rel-voltas"),
        nota: t("rel-voltas_nota"),
        colunas: vec![
            Coluna::texto(t("rel-de"), 3.0),
            Coluna::texto(t("rel-resposta"), 1.5),
            Coluna::texto(t("rel-volta_para"), 3.0),
        ],
        corpo,
    })
}

fn responsaveis(f: &Fluxo<'_>) -> Option<Tabela> {
    if f.doc.raias.is_empty() {
        return None;
    }
    let t = f.t;
    let mut corpo = Vec::new();
    for (i, _) in f.doc.raias.iter().enumerate() {
        let dela: Vec<&&Forma> = f
            .passos
            .iter()
            .filter(|x| f.doc.raia_da(x) == Some(i))
            .collect();
        let nome_raia = dela.first().and_then(|x| raia(f, x));
        let nome_raia = nome_raia.unwrap_or_else(|| f.doc.raias[i].nome.trim().to_string());
        let trocas = |sai: bool| {
            pares(f)
                .into_iter()
                .filter(|(a, b, _)| if sai { *a == i } else { *b == i })
                .count()
                .to_string()
        };
        let nomes: Vec<String> = dela.iter().map(|x| nome(x, t)).collect();
        corpo.push(vec![
            nome_raia,
            dela.len().to_string(),
            trocas(false),
            trocas(true),
            nomes.join(", "),
        ]);
    }
    Some(Tabela {
        titulo: t("rel-responsaveis"),
        nota: String::new(),
        colunas: vec![
            Coluna::texto(t("rel-responsavel"), 2.0),
            Coluna::numero(t("carta-passos"), 0.9),
            Coluna::numero(t("rel-recebe"), 0.9),
            Coluna::numero(t("rel-entrega"), 0.9),
            Coluna::texto(t("rel-o_que_faz"), 5.0),
        ],
        corpo,
    })
}

/// As setas que passam de uma raia para outra: de, para e a seta.
fn pares<'a>(f: &Fluxo<'a>) -> Vec<(usize, usize, &'a Ligacao)> {
    let onde = |id: u32| f.doc.forma(id).and_then(|x| f.doc.raia_da(x));
    f.passos
        .iter()
        .flat_map(|x| f.saidas(x.id))
        .filter_map(|l| match (onde(l.de), onde(l.para)) {
            (Some(a), Some(b)) if a != b => Some((a, b, *l)),
            _ => None,
        })
        .collect()
}

fn trocas(f: &Fluxo<'_>) -> Option<Tabela> {
    let t = f.t;
    let quem = |id: u32| f.doc.forma(id).and_then(|x| raia(f, x)).unwrap_or_default();
    let corpo: Vec<Vec<String>> = pares(f)
        .into_iter()
        .enumerate()
        .map(|(i, (_, _, l))| {
            vec![
                (i + 1).to_string(),
                quem(l.de),
                f.nome(l.de),
                quem(l.para),
                f.nome(l.para),
            ]
        })
        .collect();
    (!corpo.is_empty()).then(|| Tabela {
        titulo: t("rel-trocas"),
        nota: t("rel-trocas_nota"),
        colunas: vec![
            Coluna::numero("#".into(), 0.5),
            Coluna::texto(t("rel-de"), 1.8),
            Coluna::texto(t("rel-depois_de"), 2.8),
            Coluna::texto(t("rel-para"), 1.8),
            Coluna::texto(t("rel-que_faz"), 2.8),
        ],
        corpo,
    })
}

/// Onde o processo começa, termina e junta caminhos.
fn encontros(f: &Fluxo<'_>) -> Option<Tabela> {
    let t = f.t;
    let chega = f.chega();
    let n = |x: &Forma| chega.get(&x.id).copied().unwrap_or(0);
    let mut corpo = Vec::new();
    let mut por = |k: &str, serve: &dyn Fn(&Forma) -> bool| {
        let v: Vec<String> = f
            .passos
            .iter()
            .filter(|x| serve(x))
            .map(|x| nome(x, t))
            .collect();
        if !v.is_empty() {
            corpo.push(vec![t(k), v.len().to_string(), v.join(", ")]);
        }
    };
    por("rel-comecos", &|x| n(x) == 0);
    por("rel-juntam", &|x| n(x) > 1);
    por("rel-dividem", &|x| f.saidas(x.id).len() > 1);
    por("rel-fins", &|x| f.saidas(x.id).is_empty());
    (!corpo.is_empty()).then(|| Tabela {
        titulo: t("rel-visao"),
        nota: String::new(),
        colunas: vec![
            Coluna::texto(t("rel-papel"), 2.4),
            Coluna::numero(t("rel-quantos"), 0.9),
            Coluna::texto(t("rel-blocos"), 5.0),
        ],
        corpo,
    })
}

fn sipoc(doc: &Documento, t: Traduz<'_>) -> Tabela {
    let c = colunas_sipoc(doc);
    let n = c.iter().map(Vec::len).max().unwrap_or(0);
    let corpo = (0..n)
        .map(|i| {
            c.iter()
                .map(|v| v.get(i).map_or(String::new(), |s| s.to_string()))
                .collect()
        })
        .collect();
    Tabela {
        titulo: t("tipo-sipoc"),
        nota: String::new(),
        colunas: Simbolo::COLUNAS
            .map(|s| Coluna::texto(t(&format!("coluna-{}", s.chave())), 1.0))
            .into(),
        corpo,
    }
}

fn da_conferencia(v: &[Achado], t: Traduz<'_>) -> Tabela {
    Tabela {
        titulo: t("conf-titulo"),
        nota: if v.is_empty() {
            t("conf-tudo_certo")
        } else {
            String::new()
        },
        colunas: vec![
            Coluna::texto(t("rel-peso"), 1.0),
            Coluna::texto(t("rel-problema"), 3.6),
            Coluna::texto(t("rel-o_que_fazer"), 4.2),
        ],
        corpo: v
            .iter()
            .map(|a| vec![a.peso.clone(), a.problema.clone(), a.fazer.clone()])
            .collect(),
    }
}

/// O relatório em folhas A4: em pé, ou deitado quando o desenho é largo.
pub fn folhas(p: &Pedido<'_>, rotas: &[Rota], conferencia: &[Achado]) -> Vec<Pagina> {
    let (doc, t) = (p.doc, p.t);
    let e = Estilo {
        paleta: Paleta::CLARA,
        decimal: p.decimal,
        t,
    };
    let tracos = desenho::desenhar(doc, rotas, &e);
    let quadro = desenho::limites(&tracos);
    let deitada =
        doc.tipo != Tipo::Industrial && quadro.is_some_and(|r| r.largura() > 1.2 * r.altura());
    let mut f = Folhas::novas(deitada, &doc.nome);
    let tipo = if doc.tipo == Tipo::Basico && doc.horizontal {
        t("tipo-horizontal")
    } else {
        t(&format!("tipo-{}", doc.tipo.chave()))
    };
    let nome = if doc.nome.trim().is_empty() {
        &tipo
    } else {
        &doc.nome
    };
    f.titulo(nome, &tipo);
    cabecalho(p, conferencia.is_empty(), &mut f);
    if let Some(r) = quadro {
        f.parte(&t("prop-desenho"));
        por_desenho(doc, &tracos, r, &mut f);
    }
    if doc.tipo == Tipo::Industrial {
        f.nova_folha();
        f.paragrafo(&t("folha-titulo"), 11.5, TINTA, true);
        f.y += 3.0;
        vertical::corpo(p, &carta(doc), &mut f);
        if doc.mapa.tem_planta() {
            f.parte(&t("rel-mapa"));
            mapa::no_papel(doc, &e, &mut f);
        }
    }
    let mut partes = tabelas(p, conferencia);
    if conferencia.is_empty() {
        // Sem nada a corrigir, o resumo já diz: não vale uma parte, às vezes numa folha só dela.
        partes.pop();
    }
    for x in partes {
        f.parte(&x.titulo);
        if !x.nota.is_empty() {
            f.paragrafo(&x.nota, 9.0, FRACO, false);
            f.y += 3.0;
        }
        if !x.corpo.is_empty() {
            f.tabela(&x.colunas, &x.corpo, &[]);
        }
    }
    f.terminar("UTSim Fluxogramas", |n, total| {
        format!("{} {n}/{total}", t("folha-folha"))
    })
}

fn cabecalho(p: &Pedido<'_>, certo: bool, f: &mut Folhas) {
    let (doc, t) = (p.doc, p.t);
    let e = &doc.estudo;
    let campos: Vec<(String, String, f64)> = [
        ("folha-produto", &e.produto, 2.0),
        ("folha-setor", &e.setor, 2.0),
        ("folha-autor", &e.autor, 2.0),
        ("folha-data", &e.data, 1.0),
    ]
    .into_iter()
    .filter(|c| !c.1.trim().is_empty())
    .map(|(k, v, parte)| (t(k), v.clone(), parte))
    .collect();
    if !campos.is_empty() {
        f.quadros(&campos);
    }
    let x = Fluxo::de(doc, t);
    let mut numeros = vec![("carta-passos", x.passos.len())];
    if !matches!(doc.tipo, Tipo::Industrial | Tipo::Sipoc | Tipo::Blocos) {
        numeros.push(("rel-decisoes", x.escolhas().len()));
        numeros.push(("rel-voltas", x.voltas.len()));
    }
    if !doc.raias.is_empty() {
        numeros.push(("rel-responsaveis", doc.raias.len()));
        numeros.push(("rel-trocas", pares(&x).len()));
    }
    let mut numeros: Vec<(String, String, f64)> = numeros
        .into_iter()
        .map(|(k, n)| (t(k), n.to_string(), 1.0))
        .collect();
    if certo {
        numeros.push((t("conf-titulo"), t("conf-tudo_certo"), 1.5));
    }
    f.quadros(&numeros);
}

/// A menor escala em que o texto das formas ainda se lê no papel.
const MENOR_ESCALA: f64 = 0.5;
/// Um pouco menor ainda vale, para não deixar uma sobra sozinha na folha seguinte.
const PARA_CABER: f64 = 0.42;

/// O desenho, inteiro se der para ler; senão em pedaços, cortado entre as formas.
fn por_desenho(doc: &Documento, tracos: &[Traco], r: Ret, f: &mut Folhas) {
    // O que sobra desta folha, se é bastante; senão, uma folha inteira.
    let sobra = f.fundo() - f.y;
    let inteira = f.fundo() - crate::folhas::MARGEM - 16.0;
    let em_pe = r.altura() / f.fundo() >= r.largura() / f.largura();
    let escala = |alto: f64| (f.largura() / r.largura()).min(alto / r.altura());
    if escala(sobra) >= MENOR_ESCALA.min(escala(inteira).max(PARA_CABER)) {
        f.desenho(tracos, r, sobra);
        return;
    }
    if escala(inteira) >= PARA_CABER {
        f.nova_folha();
        f.desenho(tracos, r, inteira);
        return;
    }
    if sobra < inteira * 0.75 {
        f.nova_folha();
    }
    // Todos os pedaços na mesma altura, para saírem na mesma escala.
    let alto = f.fundo() - f.y;
    // A escala que cabe no sentido que não se corta.
    let k = if em_pe {
        f.largura() / r.largura()
    } else {
        alto / r.altura()
    }
    .min(MENOR_ESCALA);
    let cabe = if em_pe { alto } else { f.largura() } / k;
    for (i, q) in cortes(doc, r, em_pe, cabe).into_iter().enumerate() {
        if i > 0 {
            f.nova_folha();
        }
        f.desenho(&recorte(tracos, q), q, alto);
    }
}

/// Os pedaços de `cabe` no sentido do corte, de preferência sem passar por dentro de forma.
fn cortes(doc: &Documento, r: Ret, em_pe: bool, cabe: f64) -> Vec<Ret> {
    let (ini, fim) = if em_pe { (r.y0, r.y1) } else { (r.x0, r.x1) };
    let vaos: Vec<(f64, f64)> = doc
        .formas
        .iter()
        .map(|f| {
            // O nome que fica fora da forma vai junto.
            let q = crate::forma::rotulo_fora(f).map_or(f.ret(), |x| x.unir(&f.ret()));
            if em_pe { (q.y0, q.y1) } else { (q.x0, q.x1) }
        })
        .collect();
    let livre = |c: f64| vaos.iter().all(|(a, b)| c <= a - 6.0 || c >= b + 14.0);
    let mut v = Vec::new();
    let mut a = ini;
    while fim - a > cabe {
        // Pedaços parecidos: procura o vão mais perto do tamanho igual, sem passar do que cabe.
        let igual = (fim - a) / ((fim - a) / cabe).ceil();
        let b = (0..)
            .map(|i| f64::from(i) * 4.0)
            .take_while(|d| *d < cabe * 0.5)
            .flat_map(|d| [a + igual + d, a + igual - d])
            .filter(|c| *c <= a + cabe && *c > a + cabe * 0.3)
            .find(|c| livre(*c))
            .unwrap_or(a + igual);
        v.push((a, b));
        a = b;
    }
    v.push((a, fim));
    v.into_iter()
        .map(|(a, b)| {
            if em_pe {
                Ret { y0: a, y1: b, ..r }
            } else {
                Ret { x0: a, x1: b, ..r }
            }
        })
        .collect()
}

/// Só o que está dentro do quadro: linhas e fundos cortados na borda, textos inteiros de
/// quem tem o meio dentro.
fn recorte(tracos: &[Traco], q: Ret) -> Vec<Traco> {
    let mut v = Vec::new();
    for t in tracos {
        match t {
            Traco::Texto { x, y, .. } => {
                if (q.x0..q.x1).contains(x) && (q.y0..q.y1).contains(y) {
                    v.push(t.clone());
                }
            }
            Traco::Linha {
                pts,
                cor,
                esp,
                tracejada,
            } => {
                for s in pts.windows(2) {
                    if let Some((a, b)) = cortar_linha(s[0], s[1], q) {
                        v.push(Traco::Linha {
                            pts: vec![a, b],
                            cor: *cor,
                            esp: *esp,
                            tracejada: *tracejada,
                        });
                    }
                }
            }
            // Só o mapofluxograma tem imagem, e ele sai inteiro.
            Traco::Imagem { .. } => v.push(t.clone()),
            Traco::Poligono { pts, fundo, borda } => {
                let pts = cortar_poligono(pts, q);
                if pts.len() > 2 {
                    v.push(Traco::Poligono {
                        pts,
                        fundo: *fundo,
                        borda: *borda,
                    });
                }
            }
        }
    }
    v
}

/// O pedaço do segmento dentro do quadro.
fn cortar_linha(a: P, b: P, q: Ret) -> Option<(P, P)> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let (mut t0, mut t1) = (0.0_f64, 1.0_f64);
    for (d, falta) in [
        (-dx, a.0 - q.x0),
        (dx, q.x1 - a.0),
        (-dy, a.1 - q.y0),
        (dy, q.y1 - a.1),
    ] {
        if d == 0.0 {
            if falta < 0.0 {
                return None;
            }
        } else if d < 0.0 {
            t0 = t0.max(falta / d);
        } else {
            t1 = t1.min(falta / d);
        }
    }
    let em = |t: f64| (a.0 + t * dx, a.1 + t * dy);
    (t0 < t1).then(|| (em(t0), em(t1)))
}

/// O polígono cortado nas quatro bordas do quadro, uma de cada vez.
fn cortar_poligono(pts: &[P], q: Ret) -> Vec<P> {
    let bordas: [fn(P, Ret) -> f64; 4] = [
        |p, q| p.0 - q.x0,
        |p, q| q.x1 - p.0,
        |p, q| p.1 - q.y0,
        |p, q| q.y1 - p.1,
    ];
    let mut v = pts.to_vec();
    for d in bordas {
        let antes = std::mem::take(&mut v);
        for (i, &a) in antes.iter().enumerate() {
            let b = antes[(i + 1) % antes.len()];
            let (da, db) = (d(a, q), d(b, q));
            if da >= 0.0 {
                v.push(a);
            }
            if (da >= 0.0) != (db >= 0.0) {
                let t = da / (da - db);
                v.push((a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1)));
            }
        }
    }
    v
}
