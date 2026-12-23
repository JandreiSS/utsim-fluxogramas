//! As rotas das setas: trechos retos, horizontais e verticais, que desviam das formas. A
//! busca é a do menor caminho (A*) numa grade feita das bordas das formas por perto, com
//! preço para curva, para passar rente, para cruzar e para andar em cima de outra seta.

use std::cmp::Ordering;
use std::collections::{BTreeSet, BinaryHeap};

use crate::P;
use crate::forma::{self, Lado, Ret};
use crate::formato::{Documento, Forma, Ligacao, Simbolo};
use crate::texto;

/// A folga entre a seta e as formas.
const FOLGA: f64 = 15.0;
const CURVA: f64 = 40.0;
const CRUZAR: f64 = 30.0;
/// Na mesma linha, a ponta de uma seta e o começo de outra a menos disto parecem uma só.
const EMENDA: f64 = 14.0;
const PORTA_DIVIDIDA: f64 = 60.0;
/// Uma seta que chega por onde outra sai se confunde com ela: só quando não há outro jeito.
const PORTA_MISTA: f64 = 500.0;
/// O tamanho da letra e a altura do rótulo da seta.
pub const LETRA_ROTULO: f64 = 14.0;
const ALTURA_ROTULO: f64 = 16.0;

/// O caminho de uma ligação.
#[derive(Clone, Debug, PartialEq)]
pub struct Rota {
    pub id: u32,
    pub pontos: Vec<P>,
    pub sai: Lado,
    pub chega: Lado,
    /// Onde vai o texto da seta.
    pub rotulo: Option<Ret>,
    /// `false`: não há caminho livre (formas sobrepostas ou encostadas) e a seta vai reta.
    pub livre: bool,
}

/// O que as setas não atravessam: as formas e os rótulos de fora delas.
fn obstaculos(doc: &Documento) -> Vec<Ret> {
    let formas = doc.formas.iter().map(Forma::ret);
    formas
        .chain(doc.formas.iter().filter_map(forma::rotulo_fora))
        .collect()
}

/// Todas as rotas do documento, na ordem das ligações. O mesmo documento dá as mesmas rotas.
pub fn calcular(doc: &Documento) -> Vec<Rota> {
    recalcular(doc, &[], None)
}

/// Refaz só as rotas que as formas `mexidas` afetam (as delas e as que passam por cima
/// delas); as outras ficam. `None` refaz todas.
pub fn recalcular(doc: &Documento, antes: &[Rota], mexidas: Option<&BTreeSet<u32>>) -> Vec<Rota> {
    let obst = obstaculos(doc);
    let novas: Vec<Ret> = mexidas
        .into_iter()
        .flatten()
        .filter_map(|id| doc.forma(*id))
        .flat_map(|f| std::iter::once(f.ret()).chain(forma::rotulo_fora(f)))
        .map(|r| r.crescer(2.0))
        .collect();
    let mut prontas: Vec<Option<Rota>> = doc
        .ligacoes
        .iter()
        .map(|l| {
            let m = mexidas?;
            if m.contains(&l.de) || m.contains(&l.para) {
                return None;
            }
            let r = antes.iter().find(|r| r.id == l.id)?;
            let livre = r
                .pontos
                .windows(2)
                .all(|s| novas.iter().all(|n| !n.cortado(s[0], s[1])));
            livre.then(|| r.clone())
        })
        .collect();
    // As ligações curtas primeiro: o caminho principal sai reto e as voltas desviam dele.
    let mut ordem: Vec<usize> = (0..doc.ligacoes.len())
        .filter(|&i| prontas[i].is_none())
        .collect();
    let distancia = |l: &Ligacao| match (doc.forma(l.de), doc.forma(l.para)) {
        (Some(a), Some(b)) => {
            let (a, b) = (a.centro(), b.centro());
            (a.0 - b.0).abs() + (a.1 - b.1).abs()
        }
        _ => 0.0,
    };
    ordem.sort_by(|&a, &b| {
        let (la, lb) = (&doc.ligacoes[a], &doc.ligacoes[b]);
        distancia(la).total_cmp(&distancia(lb)).then(a.cmp(&b))
    });
    for i in ordem {
        let l = &doc.ligacoes[i];
        let (Some(a), Some(b)) = (doc.forma(l.de), doc.forma(l.para)) else {
            continue;
        };
        let usadas: Vec<(&Ligacao, &Rota)> = doc
            .ligacoes
            .iter()
            .zip(&prontas)
            .filter_map(|(l, r)| r.as_ref().map(|r| (l, r)))
            .collect();
        let nova = uma(doc, l, a, b, &obst, &usadas);
        prontas[i] = Some(nova);
    }
    let mut rotas: Vec<Rota> = prontas.into_iter().flatten().collect();
    rotular(doc, &mut rotas, &obst);
    rotas
}

/// O preço de sair (ou chegar) por um lado, pela direção do fluxo.
fn preco_lado(doc: &Documento, f: &Forma, lado: Lado, saindo: bool) -> f64 {
    use Lado::*;
    let escolhe = saindo && (f.simbolo == Simbolo::Decisao || f.simbolo.e_desvio());
    let base = if doc.tipo.deitado() || doc.tipo == crate::Tipo::Sipoc {
        match (lado, saindo) {
            (Direita, true) | (Esquerda, false) => 0.0,
            (Cima | Baixo, true) if escolhe => 5.0,
            (Cima | Baixo, _) => 25.0,
            _ => 70.0,
        }
    } else {
        match (lado, saindo) {
            (Baixo, true) | (Cima, false) => 0.0,
            (Direita, true) if escolhe => 5.0,
            (Esquerda, true) if escolhe => 8.0,
            (Direita | Esquerda, _) => 30.0,
            _ => 90.0,
        }
    };
    // O texto de fora fica no caminho deste lado.
    let texto = match (forma::rotulo_fora(f), lado) {
        (Some(_), Cima) if f.simbolo.e_desvio() => 200.0,
        (Some(_), Baixo) if f.simbolo.e_evento() => 200.0,
        _ => 0.0,
    };
    base + texto
}

/// Uma ponta possível: o lado, a porta, o ponto fora da forma e o preço.
struct Ponta {
    lado: Lado,
    porta: P,
    fora: P,
    preco: f64,
}

fn pontas(
    doc: &Documento,
    l: &Ligacao,
    f: &Forma,
    saindo: bool,
    obst: &[Ret],
    usadas: &[(&Ligacao, &Rota)],
) -> Vec<Ponta> {
    let fixo = if saindo { l.sai } else { l.chega };
    let proprio = f.ret();
    let do_proprio = forma::rotulo_fora(f);
    Lado::TODOS
        .into_iter()
        .filter(|x| fixo.is_none_or(|y| y == *x))
        .map(|lado| {
            let porta = forma::porta(f, lado);
            let rumo = lado.rumo();
            // A borda do retângulo da forma: a porta de um documento fica um pouco dentro.
            let borda = match lado {
                Lado::Cima => (porta.0, proprio.y0),
                Lado::Baixo => (porta.0, proprio.y1),
                Lado::Direita => (proprio.x1, porta.1),
                Lado::Esquerda => (proprio.x0, porta.1),
            };
            // O rótulo de fora da própria forma não prende a seta que sai por cima dele.
            let pula = match do_proprio {
                Some(r) if lado == Lado::Cima && r.y1 <= proprio.y0 => proprio.y0 - r.y0,
                Some(r) if lado == Lado::Baixo && r.y0 >= proprio.y1 => r.y1 - proprio.y1,
                _ => 0.0,
            };
            // Metade da distância até a próxima forma, para as folgas não se cruzarem.
            let mut livre = FOLGA;
            for o in obst.iter().filter(|o| **o != proprio) {
                if do_proprio.as_ref() == Some(o) {
                    continue;
                }
                let longe = (
                    borda.0 + rumo.0 * 2.0 * FOLGA,
                    borda.1 + rumo.1 * 2.0 * FOLGA,
                );
                if o.cortado(borda, longe) {
                    let d = match lado {
                        Lado::Cima => borda.1 - o.y1,
                        Lado::Baixo => o.y0 - borda.1,
                        Lado::Direita => o.x0 - borda.0,
                        Lado::Esquerda => borda.0 - o.x1,
                    };
                    livre = livre.min((d / 2.0).max(0.0));
                }
            }
            let passo = livre + pula;
            let mut preco = preco_lado(doc, f, lado, saindo);
            for (o, r) in usadas {
                if o.de == f.id && r.sai == lado {
                    preco += if saindo { PORTA_DIVIDIDA } else { PORTA_MISTA };
                }
                if o.para == f.id && r.chega == lado {
                    preco += if saindo { PORTA_MISTA } else { 0.0 };
                }
            }
            Ponta {
                lado,
                porta,
                fora: (borda.0 + rumo.0 * passo, borda.1 + rumo.1 * passo),
                preco,
            }
        })
        .collect()
}

fn uma(
    doc: &Documento,
    l: &Ligacao,
    a: &Forma,
    b: &Forma,
    obst: &[Ret],
    usadas: &[(&Ligacao, &Rota)],
) -> Rota {
    let sai = pontas(doc, l, a, true, obst, usadas);
    let chega = pontas(doc, l, b, false, obst, usadas);
    let caixa = a.ret().unir(&b.ret()).crescer(90.0);
    let perto: Vec<Ret> = obst.iter().copied().filter(|o| o.cruza(&caixa)).collect();
    let achada = buscar(l, &sai, &chega, &perto, obst, usadas).or_else(|| {
        // Um muro por perto fecha o caminho: olha o desenho inteiro.
        (perto.len() < obst.len())
            .then(|| buscar(l, &sai, &chega, obst, obst, usadas))
            .flatten()
    });
    achada.unwrap_or_else(|| {
        let melhor = sai
            .iter()
            .flat_map(|s| chega.iter().map(move |c| (s, c)))
            .min_by(|x, y| {
                let d = |(s, c): &(&Ponta, &Ponta)| {
                    (s.porta.0 - c.porta.0).abs() + (s.porta.1 - c.porta.1).abs()
                };
                d(x).total_cmp(&d(y))
            });
        let (s, c) = melhor.expect("cada ponta tem ao menos um lado");
        Rota {
            id: l.id,
            pontos: vec![s.porta, c.porta],
            sai: s.lado,
            chega: c.lado,
            rotulo: None,
            livre: false,
        }
    })
}

#[derive(PartialEq)]
struct Item {
    f: f64,
    g: f64,
    estado: usize,
}

impl Eq for Item {}
impl PartialOrd for Item {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Item {
    fn cmp(&self, o: &Self) -> Ordering {
        // O menor primeiro; o empate pelo estado deixa a rota sempre igual.
        o.f.total_cmp(&self.f).then(o.estado.cmp(&self.estado))
    }
}

/// As coordenadas em ordem, sem as quase iguais.
fn eixo(mut v: Vec<f64>) -> Vec<f64> {
    v.sort_by(f64::total_cmp);
    v.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    v
}

fn indice(eixo: &[f64], v: f64) -> usize {
    let i = eixo.partition_point(|x| *x < v - 0.02);
    i.min(eixo.len() - 1)
}

/// Os preços dos trechos da grade num sentido. `inf` é proibido.
struct Trechos {
    /// Trecho de `(i, j)` a `(i + 1, j)`.
    h: Vec<f64>,
    /// Trecho de `(i, j)` a `(i, j + 1)`.
    v: Vec<f64>,
}

fn precos(
    l: &Ligacao,
    xs: &[f64],
    ys: &[f64],
    obst: &[Ret],
    usadas: &[(&Ligacao, &Rota)],
) -> Trechos {
    let (nx, ny) = (xs.len(), ys.len());
    let mut t = Trechos {
        h: vec![0.0; nx * ny],
        v: vec![0.0; nx * ny],
    };
    for j in 0..ny {
        for i in 0..nx {
            if i + 1 < nx {
                t.h[j * nx + i] = xs[i + 1] - xs[i];
            }
            if j + 1 < ny {
                t.v[j * nx + i] = ys[j + 1] - ys[j];
            }
        }
    }
    // Os índices de `e` com o trecho `[e[i], e[i + 1]]` tocando o interior de `(a, b)`.
    let trechos = |e: &[f64], a: f64, b: f64| {
        let ini = e.partition_point(|x| *x <= a + 0.05).saturating_sub(1);
        let fim = e.partition_point(|x| *x < b - 0.05).min(e.len() - 1);
        ini..fim.max(ini)
    };
    let linhas = |e: &[f64], a: f64, b: f64| {
        let ini = e.partition_point(|x| *x <= a + 0.05);
        ini..e.partition_point(|x| *x < b - 0.05).max(ini)
    };
    for o in obst {
        let rente = o.crescer(FOLGA / 2.0);
        for (r, extra) in [(&rente, 1.5), (o, f64::INFINITY)] {
            if r.x1 < xs[0] || r.x0 > xs[nx - 1] || r.y1 < ys[0] || r.y0 > ys[ny - 1] {
                continue;
            }
            for j in linhas(ys, r.y0, r.y1) {
                for i in trechos(xs, r.x0, r.x1) {
                    if xs[i + 1] > r.x0 + 0.05 && xs[i] < r.x1 - 0.05 {
                        t.h[j * nx + i] += extra * (xs[i + 1] - xs[i]);
                    }
                }
            }
            for i in linhas(xs, r.x0, r.x1) {
                for j in trechos(ys, r.y0, r.y1) {
                    if ys[j + 1] > r.y0 + 0.05 && ys[j] < r.y1 - 0.05 {
                        t.v[j * nx + i] += extra * (ys[j + 1] - ys[j]);
                    }
                }
            }
        }
    }
    for (o, r) in usadas {
        // Setas que chegam na mesma forma podem se juntar.
        let junta = o.para == l.para;
        for s in r.pontos.windows(2) {
            let (a, b) = (s[0], s[1]);
            let c = Ret {
                x0: a.0.min(b.0),
                x1: a.0.max(b.0),
                y0: a.1.min(b.1),
                y1: a.1.max(b.1),
            };
            let deitado = (a.1 - b.1).abs() < 0.01;
            if deitado {
                if !junta {
                    for j in linhas(ys, c.y0 - 6.0, c.y0 + 6.0) {
                        for i in trechos(xs, c.x0 - EMENDA, c.x1 + EMENDA) {
                            t.h[j * nx + i] += 20.0 + 4.0 * (xs[i + 1] - xs[i]);
                        }
                    }
                }
                let j = ys.partition_point(|y| *y < c.y0 - 0.05);
                if j > 0 && j < ny {
                    for i in linhas(xs, c.x0, c.x1) {
                        t.v[(j - 1) * nx + i] += CRUZAR;
                    }
                }
            } else {
                if !junta {
                    for i in linhas(xs, c.x0 - 6.0, c.x0 + 6.0) {
                        for j in trechos(ys, c.y0 - EMENDA, c.y1 + EMENDA) {
                            t.v[j * nx + i] += 20.0 + 4.0 * (ys[j + 1] - ys[j]);
                        }
                    }
                }
                let i = xs.partition_point(|x| *x < c.x0 - 0.05);
                if i > 0 && i < nx {
                    for j in linhas(ys, c.y0, c.y1) {
                        t.h[j * nx + i - 1] += CRUZAR;
                    }
                }
            }
        }
    }
    t
}

fn buscar(
    l: &Ligacao,
    sai: &[Ponta],
    chega: &[Ponta],
    perto: &[Ret],
    obst: &[Ret],
    usadas: &[(&Ligacao, &Rota)],
) -> Option<Rota> {
    let (mut xs, mut ys) = (Vec::new(), Vec::new());
    for o in perto {
        for k in [1.0, 2.0] {
            xs.extend([o.x0 - k * FOLGA, o.x1 + k * FOLGA]);
            ys.extend([o.y0 - k * FOLGA, o.y1 + k * FOLGA]);
        }
    }
    for p in sai.iter().chain(chega) {
        xs.push(p.fora.0);
        ys.push(p.fora.1);
    }
    for s in sai {
        for c in chega {
            xs.push((s.fora.0 + c.fora.0) / 2.0);
            ys.push((s.fora.1 + c.fora.1) / 2.0);
        }
    }
    let (xs, ys) = (eixo(xs), eixo(ys));
    let (nx, ny) = (xs.len(), ys.len());
    let t = precos(l, &xs, &ys, obst, usadas);
    let no = |p: P| indice(&ys, p.1) * nx + indice(&xs, p.0);
    let bloqueada = |p: &Ponta| {
        obst.iter().any(|o| {
            p.fora.0 > o.x0 + 0.05
                && p.fora.0 < o.x1 - 0.05
                && p.fora.1 > o.y0 + 0.05
                && p.fora.1 < o.y1 - 0.05
        })
    };
    let fins: Vec<(usize, &Ponta)> = chega
        .iter()
        .filter(|p| !bloqueada(p))
        .map(|p| (no(p.fora), p))
        .collect();
    let menor_fim = fins
        .iter()
        .map(|(_, p)| p.preco)
        .fold(f64::INFINITY, f64::min);
    if fins.is_empty() {
        return None;
    }
    let falta = |n: usize| {
        let (x, y) = (xs[n % nx], ys[n / nx]);
        fins.iter()
            .map(|(_, p)| (p.fora.0 - x).abs() + (p.fora.1 - y).abs())
            .fold(f64::INFINITY, f64::min)
            + menor_fim
    };
    // O estado é o ponto da grade e o rumo de chegada (na ordem de `Lado::TODOS`); um estado
    // a mais, no fim, é a chegada.
    let total = nx * ny * 4 + 1;
    let fim = total - 1;
    let mut custo = vec![f64::INFINITY; total];
    let mut veio = vec![usize::MAX; total];
    let mut fila = BinaryHeap::new();
    for p in sai.iter().filter(|p| !bloqueada(p)) {
        let e = no(p.fora) * 4 + p.lado as usize;
        if p.preco < custo[e] {
            custo[e] = p.preco;
            fila.push(Item {
                f: p.preco + falta(e / 4),
                g: p.preco,
                estado: e,
            });
        }
    }
    let mut chegou: Option<Lado> = None;
    while let Some(it) = fila.pop() {
        if it.estado == fim {
            break;
        }
        if it.g > custo[it.estado] {
            continue;
        }
        let (n, d) = (it.estado / 4, it.estado % 4);
        for (alvo, p) in &fins {
            // Entrar por um lado é andar no rumo contrário ao dele.
            let entra = (p.lado as usize + 2) % 4;
            if *alvo == n && (d + 2) % 4 != entra {
                let g = it.g + p.preco + if d == entra { 0.0 } else { CURVA };
                if g < custo[fim] {
                    custo[fim] = g;
                    veio[fim] = it.estado;
                    chegou = Some(p.lado);
                    fila.push(Item {
                        f: g,
                        g,
                        estado: fim,
                    });
                }
            }
        }
        let (i, j) = (n % nx, n / nx);
        for (nd, lado) in Lado::TODOS.into_iter().enumerate() {
            if (d + 2) % 4 == nd {
                continue;
            }
            let (m, preco) = match lado {
                Lado::Cima if j > 0 => (n - nx, t.v[n - nx]),
                Lado::Baixo if j + 1 < ny => (n + nx, t.v[n]),
                Lado::Direita if i + 1 < nx => (n + 1, t.h[n]),
                Lado::Esquerda if i > 0 => (n - 1, t.h[n - 1]),
                _ => continue,
            };
            let g = it.g + preco + if nd == d { 0.0 } else { CURVA };
            let e = m * 4 + nd;
            if g < custo[e] {
                custo[e] = g;
                veio[e] = it.estado;
                fila.push(Item {
                    f: g + falta(m),
                    g,
                    estado: e,
                });
            }
        }
    }
    let chegou = chegou?;
    let mut nos = Vec::new();
    let mut e = veio[fim];
    while e != usize::MAX {
        nos.push(e);
        e = veio[e];
    }
    nos.reverse();
    let inicio = *nos.first()?;
    let s = sai
        .iter()
        .filter(|p| !bloqueada(p))
        .find(|p| no(p.fora) * 4 + p.lado as usize == inicio)?;
    let c = chega.iter().find(|p| p.lado == chegou)?;
    let mut pts = vec![s.porta, s.fora];
    pts.extend(nos.iter().map(|e| (xs[e / 4 % nx], ys[e / 4 / nx])));
    pts.extend([c.fora, c.porta]);
    Some(Rota {
        id: l.id,
        pontos: enxugar(pts),
        sai: s.lado,
        chega: chegou,
        rotulo: None,
        livre: true,
    })
}

/// Tira os pontos repetidos e os do meio de um trecho reto.
fn enxugar(pts: Vec<P>) -> Vec<P> {
    let mut v: Vec<P> = Vec::with_capacity(pts.len());
    for p in pts {
        if v.last()
            .is_some_and(|u| (u.0 - p.0).abs() < 0.05 && (u.1 - p.1).abs() < 0.05)
        {
            continue;
        }
        if v.len() >= 2 {
            let (a, b) = (v[v.len() - 2], v[v.len() - 1]);
            let reto = ((a.0 - b.0).abs() < 0.05 && (b.0 - p.0).abs() < 0.05)
                || ((a.1 - b.1).abs() < 0.05 && (b.1 - p.1).abs() < 0.05);
            if reto {
                v.pop();
            }
        }
        v.push(p);
    }
    v
}

/// Escolhe o lugar do texto de cada seta: ao lado do começo dela, sem cair em cima de uma
/// forma, de outro texto ou de outra seta.
fn rotular(doc: &Documento, rotas: &mut [Rota], obst: &[Ret]) {
    let mut postos: Vec<Ret> = Vec::new();
    for k in 0..rotas.len() {
        let texto = doc.ligacao(rotas[k].id).map_or("", |l| l.texto.trim());
        if texto.is_empty() {
            rotas[k].rotulo = None;
            continue;
        }
        let w = texto::largura(texto, LETRA_ROTULO) + 6.0;
        let h = ALTURA_ROTULO;
        let mut melhor: Option<(f64, Ret)> = None;
        for (i, s) in rotas[k].pontos.windows(2).enumerate() {
            let (a, b) = (s[0], s[1]);
            let comp = (a.0 - b.0).abs() + (a.1 - b.1).abs();
            let deitado = (a.1 - b.1).abs() < 0.05;
            let meio = if deitado { w / 2.0 } else { h / 2.0 };
            for (n, d) in [meio + 4.0, comp / 2.0, comp - meio - 14.0]
                .into_iter()
                .enumerate()
            {
                let t = (d / comp.max(1.0)).clamp(0.0, 1.0);
                let c = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                for lado in [1.0, -1.0] {
                    let r = if deitado {
                        let y = c.1 - lado * (h / 2.0 + 2.0);
                        Ret::novo(c.0 - w / 2.0, y - h / 2.0, w, h)
                    } else {
                        let x = c.0 + lado * (w / 2.0 + 4.0);
                        Ret::novo(x - w / 2.0, c.1 - h / 2.0, w, h)
                    };
                    let mut nota = i as f64 * 3.0 + n as f64 + if lado < 0.0 { 0.5 } else { 0.0 };
                    nota += 100.0 * obst.iter().filter(|o| o.cruza(&r)).count() as f64;
                    nota += 60.0 * postos.iter().filter(|o| o.cruza(&r)).count() as f64;
                    if deitado && comp < w {
                        nota += 8.0;
                    }
                    for o in rotas.iter() {
                        let corta = o.pontos.windows(2).any(|s| r.cortado(s[0], s[1]));
                        nota += if corta { 20.0 } else { 0.0 };
                    }
                    if melhor.as_ref().is_none_or(|(m, _)| nota < *m) {
                        melhor = Some((nota, r));
                    }
                }
            }
        }
        rotas[k].rotulo = melhor.map(|(_, r)| r);
        postos.extend(rotas[k].rotulo);
    }
}

/// As formas (menos as das pontas) que cada rota atravessa: `(ligação, forma)`. Vazio num
/// desenho bom; os testes e a conferência usam.
pub fn atravessadas(doc: &Documento, rotas: &[Rota]) -> Vec<(u32, u32)> {
    let mut v = Vec::new();
    for r in rotas {
        let Some(l) = doc.ligacao(r.id) else { continue };
        for f in &doc.formas {
            let dentro = f.ret().crescer(-1.0);
            // Nas formas das pontas só o primeiro e o último trecho encostam.
            let trechos: Vec<&[P]> = r.pontos.windows(2).collect();
            let n = trechos.len();
            let corta = trechos.iter().enumerate().any(|(i, s)| {
                let ponta = (f.id == l.de && i == 0) || (f.id == l.para && i + 1 == n);
                !ponta && dentro.cortado(s[0], s[1])
            });
            if corta {
                v.push((l.id, f.id));
            }
        }
    }
    v
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::Tipo;

    fn doc(tipo: Tipo, formas: &[(f64, f64)], ligs: &[(u32, u32)]) -> Documento {
        let mut d = Documento::novo(tipo);
        for (x, y) in formas {
            d.por_forma(Simbolo::Processo, "Passo", *x, *y);
        }
        for (a, b) in ligs {
            d.ligar(*a, *b, "").unwrap();
        }
        d
    }

    #[test]
    fn reta_quando_da() {
        let d = doc(Tipo::Basico, &[(0.0, 0.0), (0.0, 120.0)], &[(1, 2)]);
        let r = calcular(&d);
        assert_eq!(r[0].pontos, [(0.0, 30.0), (0.0, 90.0)]);
        assert!(r[0].livre);
    }

    #[test]
    fn desvia_da_forma_do_meio() {
        let d = doc(
            Tipo::Basico,
            &[(0.0, 0.0), (0.0, 120.0), (0.0, 240.0)],
            &[(1, 2), (2, 3), (1, 3), (3, 1)],
        );
        let r = calcular(&d);
        assert!(atravessadas(&d, &r).is_empty(), "{r:?}");
        assert!(r.iter().all(|r| r.livre));
        assert!(r[2].pontos.len() > 2);
        // Só trechos retos.
        for r in &r {
            for s in r.pontos.windows(2) {
                assert!(
                    (s[0].0 - s[1].0).abs() < 0.05 || (s[0].1 - s[1].1).abs() < 0.05,
                    "{r:?}"
                );
            }
        }
    }

    #[test]
    fn formas_encostadas_e_sobrepostas_nao_derrubam() {
        for dy in [0.0, 5.0, 30.0, 60.0, 61.0, 70.0] {
            let d = doc(Tipo::Basico, &[(0.0, 0.0), (0.0, dy)], &[(1, 2), (2, 1)]);
            let r = calcular(&d);
            assert_eq!(r.len(), 2);
            assert!(r.iter().all(|r| r.pontos.iter().all(|p| p.0.is_finite())));
        }
    }

    #[test]
    fn o_lado_escolhido_vale() {
        let mut d = doc(Tipo::Basico, &[(0.0, 0.0), (0.0, 200.0)], &[(1, 2)]);
        d.ligacoes[0].sai = Some(Lado::Esquerda);
        d.ligacoes[0].chega = Some(Lado::Direita);
        let r = calcular(&d);
        assert_eq!((r[0].sai, r[0].chega), (Lado::Esquerda, Lado::Direita));
        assert!(atravessadas(&d, &r).is_empty(), "{r:?}");
    }

    #[test]
    fn refazer_uma_parte_nao_mexe_no_resto() {
        let mut d = doc(
            Tipo::Basico,
            &[(0.0, 0.0), (0.0, 120.0), (400.0, 0.0), (400.0, 120.0)],
            &[(1, 2), (3, 4)],
        );
        let antes = calcular(&d);
        d.formas[1].x += 60.0;
        let depois = recalcular(&d, &antes, Some(&BTreeSet::from([2])));
        assert_eq!(depois[1], antes[1]);
        assert_ne!(depois[0], antes[0]);
        assert!(atravessadas(&d, &depois).is_empty());
    }
}
