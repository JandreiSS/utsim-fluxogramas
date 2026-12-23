//! A folha de análise do fluxograma vertical: o cabeçalho do estudo, o quadro-resumo e uma
//! linha por passo, com as cinco colunas de símbolos e a linha que liga um passo ao outro.
//! Com um segundo desenho, o resumo compara o método atual, o proposto e a economia.

use crate::Traduz;
use crate::carta::{Carta, SIMBOLOS, carta};
use crate::desenho::{Ancora, Paleta, Traco, simbolo_industrial};
use crate::folhas::{self, Coluna, FIO, FRACO, FUNDO, Folhas, MARGEM, Pagina, TINTA, escrito};
use crate::forma::Ret;
use crate::formato::{Documento, Forma, Metodo, Simbolo};
use crate::texto::numero;

/// O que a folha precisa além do desenho.
pub struct Pedido<'a> {
    pub doc: &'a Documento,
    /// O desenho do outro método, para comparar.
    pub outro: Option<&'a Documento>,
    pub decimal: char,
    pub t: Traduz<'a>,
}

/// O antes e o depois, na ordem do tempo.
pub struct Comparacao {
    pub atual: Carta,
    pub proposto: Carta,
    /// Tempo e distância só se comparam na mesma unidade.
    pub mesmo_tempo: bool,
    pub mesma_distancia: bool,
}

/// O par em ordem: quem se diz proposto é o depois. Se os dois dizem o mesmo, `doc` é o
/// atual.
pub fn comparar(doc: &Documento, outro: &Documento) -> Comparacao {
    let troca = doc.estudo.metodo == Metodo::Proposto && outro.estudo.metodo == Metodo::Atual;
    let (a, b) = if troca { (outro, doc) } else { (doc, outro) };
    let igual = |x: &str, y: &str| x.trim().to_lowercase() == y.trim().to_lowercase();
    Comparacao {
        atual: carta(a),
        proposto: carta(b),
        mesmo_tempo: igual(&a.unidade_tempo, &b.unidade_tempo),
        mesma_distancia: igual(&a.unidade_distancia, &b.unidade_distancia),
    }
}

/// Os passos da folha: os do caminho principal com símbolo da carta, em ordem.
pub fn passos<'a>(doc: &'a Documento, c: &Carta) -> Vec<&'a Forma> {
    c.passos
        .iter()
        .filter_map(|id| doc.forma(*id))
        .filter(|f| f.simbolo.industrial())
        .collect()
}

/// Onde o estudo começa e termina: os textos do primeiro e do último símbolo do caminho.
fn pontas(doc: &Documento, c: &Carta) -> (String, String) {
    let texto = |id: Option<&u32>, serve: fn(Simbolo) -> bool| {
        id.and_then(|id| doc.forma(*id))
            .filter(|f| serve(f.simbolo))
            .map(|f| f.texto.trim().to_string())
            .unwrap_or_default()
    };
    (
        texto(c.passos.first(), Simbolo::e_inicio),
        texto(c.passos.last(), Simbolo::e_fim),
    )
}

/// As folhas A4 em pé.
pub fn folhas(p: &Pedido<'_>) -> Vec<Pagina> {
    let (doc, t) = (p.doc, p.t);
    let c = carta(doc);
    let mut f = Folhas::novas(false, &doc.nome);
    f.titulo(&t("folha-titulo"), &t("folha-sub"));
    cabecalho(p, &c, &mut f);
    f.y += 8.0;
    corpo(p, &c, &mut f);
    f.terminar("UTSim Fluxogramas", |n, total| {
        format!("{} {n}/{total}", t("folha-folha"))
    })
}

/// O quadro-resumo, os passos e os avisos.
pub fn corpo(p: &Pedido<'_>, c: &Carta, f: &mut Folhas) {
    match p.outro {
        Some(o) => comparado(p, &comparar(p.doc, o), f),
        None => resumo(p, c, f),
    }
    tabela(p, &passos(p.doc, c), f);
    avisos(p, c, f);
}

fn cabecalho(p: &Pedido<'_>, c: &Carta, f: &mut Folhas) {
    let (doc, t) = (p.doc, p.t);
    let e = &doc.estudo;
    let campo = |k: &str, v: &str, parte: f64| (t(k), v.to_string(), parte);
    let metodo = t(&format!("metodo-{}", e.metodo.chave()));
    f.quadros(&[
        campo("folha-processo", &doc.nome, 3.0),
        campo("folha-produto", &e.produto, 2.0),
        campo("folha-metodo", &metodo, 1.0),
    ]);
    f.quadros(&[
        campo("folha-setor", &e.setor, 3.0),
        campo("folha-autor", &e.autor, 2.0),
        campo("folha-data", &e.data, 1.0),
    ]);
    let (de, ate) = pontas(doc, c);
    if !de.is_empty() || !ate.is_empty() {
        f.quadros(&[
            campo("folha-comeca", &de, 1.0),
            campo("folha-termina", &ate, 1.0),
        ]);
    }
}

fn com_unidade(nome: String, unidade: &str) -> String {
    if unidade.trim().is_empty() {
        nome
    } else {
        format!("{nome} ({})", unidade.trim())
    }
}

fn soma_passos(c: &Carta) -> usize {
    c.totais.iter().map(|x| x.passos).sum()
}

fn resumo(p: &Pedido<'_>, c: &Carta, f: &mut Folhas) {
    let t = p.t;
    let num = |x: f64| numero(x, p.decimal);
    let colunas = [
        Coluna::texto(t("folha-resumo"), 3.0),
        Coluna::numero(t("carta-passos"), 1.0),
        Coluna::numero(com_unidade(t("carta-tempo"), &p.doc.unidade_tempo), 1.3),
        Coluna::numero(
            com_unidade(t("carta-distancia"), &p.doc.unidade_distancia),
            1.3,
        ),
    ];
    let mut corpo: Vec<Vec<String>> = c
        .totais
        .iter()
        .map(|x| {
            vec![
                t(&format!("simb-{}", x.simbolo.chave())),
                x.passos.to_string(),
                num(x.tempo),
                num(x.distancia),
            ]
        })
        .collect();
    corpo.push(vec![
        t("carta-total"),
        soma_passos(c).to_string(),
        num(c.tempo),
        num(c.distancia),
    ]);
    f.tabela(&colunas, &corpo, &[SIMBOLOS.len()]);
}

fn comparado(p: &Pedido<'_>, c: &Comparacao, f: &mut Folhas) {
    let t = p.t;
    let num = |x: f64| numero(x, p.decimal);
    let mut colunas = vec![Coluna::texto(t("folha-resumo"), 1.75)];
    let curtos = [t("carta-passos"), t("carta-tempo"), t("folha-dist")];
    for quem in ["atual", "proposto", "economia"] {
        for nome in &curtos {
            let quem = t(&format!("metodo-{quem}"));
            colunas.push(Coluna::numero(format!("{quem}\n{nome}"), 1.0));
        }
    }
    let linha = |nome: String, a: (usize, f64, f64), b: (usize, f64, f64)| {
        let so_se = |pode: bool, x: f64| if pode { num(x) } else { "–".into() };
        vec![
            nome,
            a.0.to_string(),
            num(a.1),
            num(a.2),
            b.0.to_string(),
            num(b.1),
            num(b.2),
            num(a.0 as f64 - b.0 as f64),
            so_se(c.mesmo_tempo, a.1 - b.1),
            so_se(c.mesma_distancia, a.2 - b.2),
        ]
    };
    let mut corpo: Vec<Vec<String>> = (c.atual.totais.iter().zip(&c.proposto.totais))
        .map(|(a, b)| {
            linha(
                t(&format!("simb-{}", a.simbolo.chave())),
                (a.passos, a.tempo, a.distancia),
                (b.passos, b.tempo, b.distancia),
            )
        })
        .collect();
    let (na, nb) = (soma_passos(&c.atual), soma_passos(&c.proposto));
    corpo.push(linha(
        t("carta-total"),
        (na, c.atual.tempo, c.atual.distancia),
        (nb, c.proposto.tempo, c.proposto.distancia),
    ));
    f.tabela(&colunas, &corpo, &[SIMBOLOS.len()]);
    let pct = |antes: f64, depois: f64, pode: bool| {
        (pode && antes > 0.0).then(|| num((1000.0 * (antes - depois) / antes).round() / 10.0))
    };
    let partes: Vec<String> = [
        ("carta-passos", pct(na as f64, nb as f64, true)),
        (
            "carta-tempo",
            pct(c.atual.tempo, c.proposto.tempo, c.mesmo_tempo),
        ),
        (
            "carta-distancia",
            pct(c.atual.distancia, c.proposto.distancia, c.mesma_distancia),
        ),
    ]
    .into_iter()
    .filter_map(|(k, v)| v.map(|v| format!("{}: {v} %", t(k))))
    .collect();
    if !partes.is_empty() {
        let s = format!("{} {}", t("folha-reducao"), partes.join(" · "));
        f.paragrafo(&s, 9.0, TINTA, true);
    }
    if !c.mesmo_tempo || !c.mesma_distancia {
        f.paragrafo(&t("folha-unidades_diferentes"), 8.0, FRACO, false);
    }
    f.y += 4.0;
}

const TAM: f64 = 8.5;
const PASSO: f64 = 10.5;
/// A largura de uma coluna de símbolo.
const SIMBOLO: f64 = 22.0;
/// A altura do cabeçalho da tabela.
const CABECA: f64 = 30.0;

/// Onde cada coluna começa: número, descrição, cinco símbolos, distância, tempo,
/// quantidade, observações e o fim.
fn colunas(largura: f64) -> [f64; 12] {
    const NUMERO: f64 = 20.0;
    let resto = largura - NUMERO - 5.0 * SIMBOLO;
    let livres = [0.40, 0.12, 0.12, 0.13, 0.23].map(|p| p * resto);
    let mut x = [MARGEM; 12];
    let larguras = [
        NUMERO, livres[0], SIMBOLO, SIMBOLO, SIMBOLO, SIMBOLO, SIMBOLO, livres[1], livres[2],
        livres[3], livres[4],
    ];
    for (i, w) in larguras.iter().enumerate() {
        x[i + 1] = x[i] + w;
    }
    x
}

fn cabeca(p: &Pedido<'_>, f: &mut Folhas) {
    let t = p.t;
    let x = colunas(f.largura());
    let y = f.y;
    let r = Ret::novo(x[0], y, x[11] - x[0], CABECA);
    f.ret(r, Some(FUNDO), None);
    let unidade = |k: &str, u: &str| (t(k), u.trim().to_string());
    let titulos = [
        (0, ("#".to_string(), String::new())),
        (1, (t("folha-descricao"), String::new())),
        (7, unidade("folha-dist", &p.doc.unidade_distancia)),
        (8, unidade("carta-tempo", &p.doc.unidade_tempo)),
        (9, (t("folha-quant"), String::new())),
        (10, (t("folha-obs"), String::new())),
    ];
    for (i, (nome, u)) in titulos {
        let ys = if u.is_empty() {
            [y + CABECA / 2.0, 0.0]
        } else {
            [y + 10.0, y + 21.0]
        };
        let l = folhas::linhas(&nome, x[i + 1] - x[i] - 6.0, 8.0, true);
        let n = l.first().map_or("", |s| s.as_str());
        f.texto(x[i] + 4.0, ys[0], 8.0, TINTA, true, n);
        if !u.is_empty() {
            let l = folhas::linhas(&u, x[i + 1] - x[i] - 6.0, 7.5, false);
            f.texto(x[i] + 4.0, ys[1], 7.5, FRACO, false, &l[0]);
        }
    }
    for (k, s) in SIMBOLOS.into_iter().enumerate() {
        let cx = x[2 + k] + SIMBOLO / 2.0;
        f.por(Traco::Poligono {
            pts: simbolo_industrial(s, cx, y + CABECA / 2.0, 6.5),
            fundo: Some(Paleta::CLARA.fundo_de(s)),
            borda: Some((TINTA, 0.9)),
        });
    }
    grade(f, y, CABECA);
    f.y += CABECA;
}

/// Os fios de uma linha da tabela.
fn grade(f: &mut Folhas, y: f64, h: f64) {
    let x = colunas(f.largura());
    f.ret(Ret::novo(x[0], y, x[11] - x[0], h), None, Some((FIO, 0.7)));
    for v in &x[1..11] {
        f.linha(vec![(*v, y), (*v, y + h)], FIO, 0.7);
    }
}

fn tabela(p: &Pedido<'_>, passos: &[&Forma], f: &mut Folhas) {
    let num = |v: Option<f64>| v.map(|v| numero(v, p.decimal)).unwrap_or_default();
    f.y += 4.0;
    f.precisa(CABECA + 40.0);
    cabeca(p, f);
    let x = colunas(f.largura());
    let coluna = |s: Simbolo| SIMBOLOS.iter().position(|q| *q == s).unwrap_or(0);
    let centro = |s: Simbolo| x[2 + coluna(s)] + SIMBOLO / 2.0;
    // Os textos e a altura de cada linha vêm antes, para a linha entre os símbolos saber
    // onde a folha quebra.
    let feitas: Vec<([Vec<String>; 2], f64)> = passos
        .iter()
        .map(|q| {
            let larg = |i: usize| x[i + 1] - x[i] - 8.0;
            let textos = [
                folhas::linhas(&q.texto, larg(1), TAM, false),
                folhas::linhas(&q.obs, larg(10), TAM, false),
            ];
            let qtd = folhas::linhas(&q.quantidade, larg(9), TAM, false).len();
            let n = textos[0].len().max(textos[1].len()).max(qtd).max(1);
            (textos, (n as f64 * PASSO + 7.0).max(20.0))
        })
        .collect();
    let mut antes: Option<(f64, f64)> = None;
    for (i, (q, (textos, h))) in passos.iter().zip(&feitas).enumerate() {
        let c = centro(q.simbolo);
        if f.y + h > f.fundo() {
            // A linha segue até a borda da tabela e continua na folha seguinte.
            let meio = antes.map(|(ax, ay)| {
                let mx = (ax + c) / 2.0;
                f.linha(vec![(ax, ay), (mx, f.y)], TINTA, 1.3);
                mx
            });
            f.nova_folha();
            cabeca(p, f);
            antes = meio.map(|mx| (mx, f.y));
        }
        let y = f.y;
        let cy = y + h / 2.0;
        grade(f, y, *h);
        f.texto(x[0] + 4.0, cy, TAM, FRACO, false, &(i + 1).to_string());
        for (k, ls) in [(1, &textos[0]), (10, &textos[1])] {
            escrever(f, x[k] + 4.0, cy, Ancora::Esquerda, ls);
        }
        for (k, v) in [(7, num(q.distancia)), (8, num(q.tempo))] {
            f.por(escrito(
                x[k + 1] - 4.0,
                cy,
                Ancora::Direita,
                TAM,
                TINTA,
                false,
                &v,
            ));
        }
        let qtd = folhas::linhas(&q.quantidade, x[10] - x[9] - 8.0, TAM, false);
        escrever(f, x[9] + 4.0, cy, Ancora::Esquerda, &qtd);
        for (k, s) in SIMBOLOS.into_iter().enumerate() {
            if s != q.simbolo {
                f.por(Traco::Poligono {
                    pts: simbolo_industrial(s, x[2 + k] + SIMBOLO / 2.0, cy, 5.5),
                    fundo: None,
                    borda: Some((FIO, 0.7)),
                });
            }
        }
        if let Some(a) = antes {
            f.linha(vec![a, (c, cy)], TINTA, 1.3);
        }
        antes = Some((c, cy));
        f.y += h;
        marcar(f, q.simbolo, c, cy);
    }
    f.y += 6.0;
}

fn marcar(f: &mut Folhas, s: Simbolo, cx: f64, cy: f64) {
    f.por(Traco::Poligono {
        pts: simbolo_industrial(s, cx, cy, 6.0),
        fundo: Some(TINTA),
        borda: Some((TINTA, 0.9)),
    });
}

fn escrever(f: &mut Folhas, x: f64, meio: f64, a: Ancora, ls: &[String]) {
    let y0 = meio - PASSO * (ls.len() as f64 - 1.0) / 2.0;
    for (i, l) in ls.iter().enumerate() {
        f.por(escrito(x, y0 + PASSO * i as f64, a, TAM, TINTA, false, l));
    }
}

/// O que quem lê a folha precisa saber: a parte de operação e o que ficou de fora.
fn avisos(p: &Pedido<'_>, c: &Carta, f: &mut Folhas) {
    let t = p.t;
    let com = |k: &str, marca: &str, v: String| t(k).replace(marca, &v);
    if let Some(v) = c.valor() {
        let pct = numero((1000.0 * v).round() / 10.0, p.decimal);
        f.paragrafo(
            &com("folha-valor", "%", format!("{pct} %")),
            9.0,
            TINTA,
            false,
        );
    }
    for (k, n) in [("folha-minimo", c.sem_tempo), ("folha-fora", c.fora)] {
        if n > 0 {
            f.paragrafo(&com(k, "%", n.to_string()), 8.5, FRACO, false);
        }
    }
}
