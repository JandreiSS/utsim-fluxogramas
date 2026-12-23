//! O desenho como uma lista de traços simples (polígono, linha e texto). A tela, o PNG e o
//! SVG pintam a mesma lista, então saem iguais.

use crate::arrumar::{CABECALHO, COLUNA, centro_coluna};
use crate::figura::Figura;
use crate::forma::{self, AREA_SIMBOLO, LETRA, LETRA_MENOR, LINHA, Ret};
use crate::formato::{Documento, Forma, Simbolo, Tipo};
use crate::rota::{LETRA_ROTULO, Rota};
use crate::texto::{largura, numero, quebrar};
use crate::{P, Traduz};

/// Vermelho, verde e azul.
pub type Cor = [u8; 3];

/// A largura do nome da raia, à esquerda do zero.
pub const NOME_RAIA: f64 = 140.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Traco {
    Poligono {
        pts: Vec<P>,
        fundo: Option<Cor>,
        borda: Option<(Cor, f64)>,
    },
    Linha {
        pts: Vec<P>,
        cor: Cor,
        esp: f64,
        tracejada: bool,
    },
    /// `y` é o meio da linha de texto.
    Texto {
        x: f64,
        y: f64,
        ancora: Ancora,
        tam: f64,
        negrito: bool,
        cor: Cor,
        texto: String,
    },
    /// Uma imagem esticada no quadro.
    Imagem { ret: Ret, figura: Figura },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ancora {
    Esquerda,
    Meio,
    Direita,
}

/// As cores do papel claro (saídas) e do escuro.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paleta {
    pub fundo: Cor,
    pub grade: Cor,
    pub texto: Cor,
    pub fraco: Cor,
    pub borda: Cor,
    pub seta: Cor,
    pub faixa: Cor,
    pub faixa_nome: Cor,
    cinza: Cor,
    azul: Cor,
    verde: Cor,
    amarelo: Cor,
    vermelho: Cor,
    roxo: Cor,
    nota: Cor,
}

impl Paleta {
    pub const CLARA: Paleta = Paleta {
        fundo: [255, 255, 255],
        grade: [226, 230, 236],
        texto: [28, 31, 36],
        fraco: [93, 102, 114],
        borda: [71, 85, 105],
        seta: [55, 65, 81],
        faixa: [200, 206, 214],
        faixa_nome: [241, 244, 248],
        cinza: [229, 231, 235],
        azul: [219, 234, 254],
        verde: [220, 252, 231],
        amarelo: [254, 243, 199],
        vermelho: [254, 226, 226],
        roxo: [237, 233, 254],
        nota: [255, 251, 235],
    };

    pub const ESCURA: Paleta = Paleta {
        fundo: [20, 23, 28],
        grade: [40, 45, 54],
        texto: [230, 233, 238],
        fraco: [160, 170, 184],
        borda: [148, 163, 184],
        seta: [178, 190, 206],
        faixa: [62, 70, 84],
        faixa_nome: [31, 35, 43],
        cinza: [49, 56, 67],
        azul: [30, 58, 95],
        verde: [23, 68, 44],
        amarelo: [82, 66, 20],
        vermelho: [88, 36, 36],
        roxo: [56, 45, 88],
        nota: [52, 48, 32],
    };

    pub fn fundo_de(&self, s: Simbolo) -> Cor {
        use Simbolo::*;
        match s {
            Inicio | Fim | Conector | Fornecedor => self.cinza,
            Processo | Operacao | Tarefa | Subprocesso | Etapa => self.azul,
            Dados | Transporte | EventoInicio | Entrada => self.verde,
            Decisao | Inspecao | DesvioExclusivo | DesvioParalelo | DesvioInclusivo
            | EventoMeio => self.amarelo,
            Espera | EventoFim | Cliente => self.vermelho,
            Documento | Armazenagem | Saida => self.roxo,
            Nota => self.nota,
        }
    }
}

/// Como pintar: as cores, a marca decimal e os textos dos cabeçalhos.
pub struct Estilo<'a> {
    pub paleta: Paleta,
    pub decimal: char,
    pub t: Traduz<'a>,
}

fn poligono(pts: Vec<P>, fundo: Option<Cor>, borda: Option<(Cor, f64)>) -> Traco {
    Traco::Poligono { pts, fundo, borda }
}

fn linha(pts: Vec<P>, cor: Cor, esp: f64) -> Traco {
    Traco::Linha {
        pts,
        cor,
        esp,
        tracejada: false,
    }
}

fn texto(x: f64, y: f64, ancora: Ancora, tam: f64, cor: Cor, t: &str) -> Traco {
    Traco::Texto {
        x,
        y,
        ancora,
        tam,
        negrito: false,
        cor,
        texto: t.to_string(),
    }
}

/// O símbolo da carta de processo, com o centro em `(cx, cy)` e raio `r`.
pub fn simbolo_industrial(s: Simbolo, cx: f64, cy: f64, r: f64) -> Vec<P> {
    match s {
        Simbolo::Transporte => vec![
            (cx - r, cy - r * 0.45),
            (cx + r * 0.1, cy - r * 0.45),
            (cx + r * 0.1, cy - r),
            (cx + r, cy),
            (cx + r * 0.1, cy + r),
            (cx + r * 0.1, cy + r * 0.45),
            (cx - r, cy + r * 0.45),
        ],
        Simbolo::Inspecao => vec![
            (cx - r, cy - r),
            (cx + r, cy - r),
            (cx + r, cy + r),
            (cx - r, cy + r),
        ],
        Simbolo::Espera => {
            let mut p = vec![(cx - r * 0.8, cy - r)];
            for k in 0..=20 {
                let a = std::f64::consts::PI * (k as f64 / 20.0 - 0.5);
                p.push((cx + r * a.cos(), cy + r * a.sin()));
            }
            p.push((cx - r * 0.8, cy + r));
            p
        }
        Simbolo::Armazenagem => vec![
            (cx - r, cy - r * 0.85),
            (cx + r, cy - r * 0.85),
            (cx, cy + r),
        ],
        _ => forma::elipse(cx, cy, r, r),
    }
}

/// "12 min · 30 m", o que houver.
pub fn medida(doc: &Documento, f: &Forma, decimal: char) -> String {
    let com = |v: Option<f64>, u: &str| v.map(|v| format!("{} {u}", numero(v, decimal)));
    [
        com(f.tempo, &doc.unidade_tempo),
        com(f.distancia, &doc.unidade_distancia),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" · ")
}

/// Os traços de uma forma.
pub fn forma(doc: &Documento, f: &Forma, e: &Estilo<'_>) -> Vec<Traco> {
    let p = &e.paleta;
    let s = f.simbolo;
    let (cx, cy) = f.centro();
    let grosso = match s {
        Simbolo::EventoFim => 3.0,
        Simbolo::EventoMeio => 1.2,
        _ => 1.4,
    };
    let mut v = vec![poligono(
        forma::contorno(f),
        Some(p.fundo_de(s)),
        Some((p.borda, grosso)),
    )];
    match s {
        Simbolo::EventoMeio => v.push(poligono(
            forma::elipse(cx, cy, f.w / 2.0 - 4.0, f.h / 2.0 - 4.0),
            None,
            Some((p.borda, 1.2)),
        )),
        Simbolo::DesvioExclusivo => {
            let r = f.w * 0.14;
            v.push(linha(
                vec![(cx - r, cy - r), (cx + r, cy + r)],
                p.borda,
                3.0,
            ));
            v.push(linha(
                vec![(cx - r, cy + r), (cx + r, cy - r)],
                p.borda,
                3.0,
            ));
        }
        Simbolo::DesvioParalelo => {
            let r = f.w * 0.2;
            v.push(linha(vec![(cx - r, cy), (cx + r, cy)], p.borda, 3.0));
            v.push(linha(vec![(cx, cy - r), (cx, cy + r)], p.borda, 3.0));
        }
        Simbolo::DesvioInclusivo => v.push(poligono(
            forma::elipse(cx, cy, f.w * 0.19, f.w * 0.19),
            None,
            Some((p.borda, 2.6)),
        )),
        Simbolo::Subprocesso => {
            let (y, r) = (f.y + f.h - 9.0, 6.0);
            v.push(poligono(
                vec![
                    (cx - r, y - r),
                    (cx + r, y - r),
                    (cx + r, y + r),
                    (cx - r, y + r),
                ],
                None,
                Some((p.borda, 1.0)),
            ));
            v.push(linha(vec![(cx - 3.5, y), (cx + 3.5, y)], p.borda, 1.2));
            v.push(linha(vec![(cx, y - 3.5), (cx, y + 3.5)], p.borda, 1.2));
        }
        Simbolo::Nota => {
            let d = 12.0_f64.min(f.w / 3.0).min(f.h / 3.0);
            let (x1, y0) = (f.x + f.w, f.y);
            v.push(linha(
                vec![(x1 - d, y0), (x1 - d, y0 + d), (x1, y0 + d)],
                p.borda,
                1.0,
            ));
        }
        s if s.industrial() => v.push(poligono(
            simbolo_industrial(s, f.x + AREA_SIMBOLO / 2.0 + 3.0, cy, 12.0),
            Some(p.fundo),
            Some((p.borda, 1.8)),
        )),
        _ => {}
    }
    textos(doc, f, e, &mut v);
    v
}

fn textos(doc: &Documento, f: &Forma, e: &Estilo<'_>, v: &mut Vec<Traco>) {
    let p = &e.paleta;
    let linhas = forma::linhas(f);
    let (cx, cy) = f.centro();
    if let Some(r) = forma::rotulo_fora(f) {
        let passo = LINHA - 2.0;
        for (i, l) in linhas.iter().enumerate() {
            let y = r.y0 + 1.0 + passo * (i as f64 + 0.5);
            v.push(texto(cx, y, Ancora::Meio, LETRA_MENOR, p.texto, l));
        }
        return;
    }
    let com_medida = forma::tem_medida(f);
    let n = linhas.len() + usize::from(com_medida);
    let sobe = match f.simbolo {
        Simbolo::Documento => 6.0,
        Simbolo::Subprocesso => 8.0,
        _ => 0.0,
    };
    let y0 = cy - sobe - LINHA * (n as f64 - 1.0) / 2.0;
    let (x, ancora) = match f.simbolo {
        s if s.industrial() => (f.x + AREA_SIMBOLO + 4.0, Ancora::Esquerda),
        Simbolo::Nota => (f.x + 8.0, Ancora::Esquerda),
        _ => (cx, Ancora::Meio),
    };
    let tam = if f.simbolo == Simbolo::Nota {
        LETRA_MENOR
    } else {
        LETRA
    };
    for (i, l) in linhas.iter().enumerate() {
        v.push(texto(x, y0 + LINHA * i as f64, ancora, tam, p.texto, l));
    }
    if com_medida {
        let y = y0 + LINHA * linhas.len() as f64;
        let m = medida(doc, f, e.decimal);
        v.push(texto(x, y, ancora, LETRA_MENOR, p.fraco, &m));
    }
}

/// Os traços de uma seta. `cor` troca a cor (a escolhida, na tela).
pub fn seta(doc: &Documento, r: &Rota, cor: Cor) -> Vec<Traco> {
    let nota = doc.ligacao(r.id).is_some_and(|l| {
        [l.de, l.para]
            .iter()
            .any(|id| doc.forma(*id).is_some_and(|f| f.simbolo == Simbolo::Nota))
    });
    let mut pts = r.pontos.clone();
    if nota {
        return vec![Traco::Linha {
            pts,
            cor,
            esp: 1.2,
            tracejada: true,
        }];
    }
    let n = pts.len();
    if n < 2 {
        return Vec::new();
    }
    let (a, b) = (pts[n - 2], pts[n - 1]);
    let d = (b.0 - a.0).hypot(b.1 - a.1).max(0.001);
    let u = ((b.0 - a.0) / d, (b.1 - a.1) / d);
    let (comp, meia) = (10.0, 4.5);
    let base = (b.0 - u.0 * comp, b.1 - u.1 * comp);
    // A linha acaba na base da ponta, para não furar o bico.
    pts[n - 1] = (b.0 - u.0 * comp.min(d) * 0.9, b.1 - u.1 * comp.min(d) * 0.9);
    vec![
        linha(pts, cor, 1.5),
        poligono(
            vec![
                b,
                (base.0 - u.1 * meia, base.1 + u.0 * meia),
                (base.0 + u.1 * meia, base.1 - u.0 * meia),
            ],
            Some(cor),
            None,
        ),
    ]
}

/// O texto de uma seta, no lugar que a rota escolheu.
pub fn rotulo(doc: &Documento, r: &Rota, e: &Estilo<'_>) -> Option<Traco> {
    let ret = r.rotulo?;
    let l = doc.ligacao(r.id)?;
    let (x, y) = ret.centro();
    Some(texto(
        x,
        y,
        Ancora::Meio,
        LETRA_ROTULO,
        e.paleta.fraco,
        l.texto.trim(),
    ))
}

/// Até onde vão as raias: `(começo, fim)` em `x`.
pub fn largura_raias(doc: &Documento, rotas: &[Rota]) -> (f64, f64) {
    let formas = doc.formas.iter().map(|f| f.x + f.w);
    let setas = rotas.iter().flat_map(|r| r.pontos.iter().map(|p| p.0));
    let fim = formas.chain(setas).fold(800.0, f64::max);
    let formas = doc.formas.iter().map(|f| f.x);
    let setas = rotas.iter().flat_map(|r| r.pontos.iter().map(|p| p.0));
    let ini = formas.chain(setas).fold(0.0, f64::min);
    let folga = if ini < 0.0 { 20.0 } else { 0.0 };
    (ini - folga, fim + 40.0)
}

/// O retângulo do nome da raia `i`.
pub fn nome_da_raia(doc: &Documento, i: usize, x0: f64) -> Ret {
    let (y0, y1) = doc.faixa(i);
    Ret {
        x0: x0 - NOME_RAIA,
        y0,
        x1: x0,
        y1,
    }
}

/// As raias e as colunas do SIPOC, atrás de tudo.
pub fn fundo(doc: &Documento, rotas: &[Rota], e: &Estilo<'_>) -> Vec<Traco> {
    let p = &e.paleta;
    let mut v = Vec::new();
    let caixa = |r: &Ret| vec![(r.x0, r.y0), (r.x1, r.y0), (r.x1, r.y1), (r.x0, r.y1)];
    if !doc.raias.is_empty() {
        let (x0, x1) = largura_raias(doc, rotas);
        for (i, raia) in doc.raias.iter().enumerate() {
            let nome = nome_da_raia(doc, i, x0);
            let faixa = Ret { x1, ..nome };
            v.push(poligono(caixa(&faixa), None, Some((p.faixa, 1.2))));
            v.push(poligono(
                caixa(&nome),
                Some(p.faixa_nome),
                Some((p.faixa, 1.2)),
            ));
            let linhas = quebrar(&raia.nome, NOME_RAIA - 16.0, LETRA);
            let (cx, cy) = nome.centro();
            let y0 = cy - LINHA * (linhas.len() as f64 - 1.0) / 2.0;
            for (k, l) in linhas.iter().enumerate() {
                v.push(Traco::Texto {
                    x: cx,
                    y: y0 + LINHA * k as f64,
                    ancora: Ancora::Meio,
                    tam: LETRA,
                    negrito: true,
                    cor: p.texto,
                    texto: l.clone(),
                });
            }
        }
    }
    if doc.tipo == Tipo::Sipoc {
        let fim = doc.formas.iter().map(|f| f.y + f.h).fold(300.0, f64::max) + 30.0;
        for (k, s) in Simbolo::COLUNAS.into_iter().enumerate() {
            let x = centro_coluna(k) - COLUNA / 2.0;
            let col = Ret::novo(x, 0.0, COLUNA, fim);
            v.push(poligono(caixa(&col), None, Some((p.faixa, 1.2))));
            let topo = Ret::novo(x, 0.0, COLUNA, CABECALHO);
            v.push(poligono(
                caixa(&topo),
                Some(p.faixa_nome),
                Some((p.faixa, 1.2)),
            ));
            v.push(Traco::Texto {
                x: x + COLUNA / 2.0,
                y: CABECALHO / 2.0,
                ancora: Ancora::Meio,
                tam: LETRA,
                negrito: true,
                cor: p.texto,
                texto: (e.t)(&format!("coluna-{}", s.chave())),
            });
        }
    }
    v
}

/// O desenho inteiro, de trás para a frente.
pub fn desenhar(doc: &Documento, rotas: &[Rota], e: &Estilo<'_>) -> Vec<Traco> {
    let mut v = fundo(doc, rotas, e);
    for r in rotas {
        v.extend(seta(doc, r, e.paleta.seta));
    }
    for f in &doc.formas {
        v.extend(forma(doc, f, e));
    }
    v.extend(rotas.iter().filter_map(|r| rotulo(doc, r, e)));
    v
}

/// O retângulo que contém os traços, com uma folga; `None` sem traços.
pub fn limites(tracos: &[Traco]) -> Option<Ret> {
    let mut r: Option<Ret> = None;
    let mut por = |p: Ret| r = Some(r.map_or(p, |r| r.unir(&p)));
    for t in tracos {
        match t {
            Traco::Poligono { pts, .. } | Traco::Linha { pts, .. } => {
                for p in pts {
                    por(Ret::novo(p.0, p.1, 0.0, 0.0));
                }
            }
            Traco::Texto {
                x,
                y,
                ancora,
                tam,
                texto,
                ..
            } => {
                let w = largura(texto, *tam);
                let x0 = match ancora {
                    Ancora::Esquerda => *x,
                    Ancora::Meio => x - w / 2.0,
                    Ancora::Direita => x - w,
                };
                por(Ret::novo(x0, y - tam * 0.7, w, tam * 1.4));
            }
            Traco::Imagem { ret, .. } => por(*ret),
        }
    }
    r.map(|r| r.crescer(20.0))
}

/// Um polígono simples em triângulos (corte de orelhas): a tela só enche forma convexa.
pub fn triangulos(pts: &[P]) -> Vec<[usize; 3]> {
    let n = pts.len();
    if n < 3 {
        return Vec::new();
    }
    let cruz = |a: P, b: P, c: P| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    let area: f64 = (0..n)
        .map(|i| {
            let (a, b) = (pts[i], pts[(i + 1) % n]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum();
    let sinal = if area >= 0.0 { 1.0 } else { -1.0 };
    let mut resta: Vec<usize> = (0..n).collect();
    let mut out = Vec::with_capacity(n);
    while resta.len() > 3 {
        let m = resta.len();
        let orelha = (0..m).find(|&i| {
            let (a, b, c) = (resta[(i + m - 1) % m], resta[i], resta[(i + 1) % m]);
            let (pa, pb, pc) = (pts[a], pts[b], pts[c]);
            sinal * cruz(pa, pb, pc) >= 0.0
                && !resta.iter().any(|&k| {
                    k != a && k != b && k != c && {
                        let q = pts[k];
                        sinal * cruz(pa, pb, q) > 0.0
                            && sinal * cruz(pb, pc, q) > 0.0
                            && sinal * cruz(pc, pa, q) > 0.0
                    }
                })
        });
        let i = orelha.unwrap_or(0);
        out.push([resta[(i + m - 1) % m], resta[i], resta[(i + 1) % m]]);
        resta.remove(i);
    }
    out.push([resta[0], resta[1], resta[2]]);
    out
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn triangulos_cobrem_a_area() {
        let area = |p: &[P]| {
            (0..p.len())
                .map(|i| {
                    let (a, b) = (p[i], p[(i + 1) % p.len()]);
                    a.0 * b.1 - b.0 * a.1
                })
                .sum::<f64>()
                .abs()
                / 2.0
        };
        let seta = simbolo_industrial(Simbolo::Transporte, 0.0, 0.0, 10.0);
        let papel = forma::contorno(&Forma::nova(1, Simbolo::Documento, "", 0.0, 0.0));
        for p in [seta, papel] {
            let soma: f64 = triangulos(&p).iter().map(|t| area(&t.map(|i| p[i]))).sum();
            assert!((soma - area(&p)).abs() < 1e-6 * area(&p));
        }
    }
}
