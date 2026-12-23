//! O mapofluxograma: os passos do fluxograma vertical no lugar da planta em que acontecem, o
//! caminho por cima e a distância medida pela escala.
//!
//! A planta é uma imagem ou os lugares de um modelo do UTSim. Só o que não é transporte precisa
//! de lugar: o transporte fica no meio do caminho que ele faz, a não ser que a pessoa o mova.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::carta::carta;
use crate::desenho::{Ancora, Cor, Estilo, Traco, simbolo_industrial};
use crate::figura::{self, Figura};
use crate::folhas::{Coluna, FRACO, Folhas, Pagina, TINTA};
use crate::forma::Ret;
use crate::formato::{Documento, Forma, Simbolo};
use crate::relatorio::Tabela;
use crate::texto::{largura, numero};
use crate::vertical::{Pedido, passos};
use crate::{P, Traduz};

/// Quantos pontos da planta tem um metro, numa planta tirada de um modelo.
const PONTOS_POR_METRO: f64 = 40.0;
/// A cor do caminho.
const CAMINHO: Cor = [37, 99, 235];

/// Dois pontos da planta e a distância real entre eles, na unidade do desenho.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Escala {
    pub a: P,
    pub b: P,
    pub mede: f64,
}

impl Escala {
    /// Quanto vale um ponto da planta.
    pub fn por_ponto(&self) -> Option<f64> {
        let d = dist(self.a, self.b);
        (d > 0.5 && self.mede.is_finite() && self.mede > 0.0).then(|| self.mede / d)
    }
}

/// Um lugar da planta com nome: uma máquina, uma fila, um depósito.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Local {
    pub nome: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Local {
    pub fn ret(&self) -> Ret {
        Ret::novo(self.x, self.y, self.w, self.h)
    }
}

/// A planta e onde está cada passo nela.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mapa {
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "figura::se_boa"
    )]
    pub figura: Option<Figura>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub locais: Vec<Local>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub escala: Option<Escala>,
    /// O lugar de cada passo, pelo id da forma.
    pub lugares: BTreeMap<u32, P>,
    /// As dobras do caminho que chega a um passo, na ordem em que se anda.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub dobras: BTreeMap<u32, Vec<P>>,
}

fn dist(a: P, b: P) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

fn comprimento(pts: &[P]) -> f64 {
    pts.windows(2).map(|p| dist(p[0], p[1])).sum()
}

/// O meio do trecho reto mais comprido: longe das dobras.
fn no_maior(pts: &[P]) -> P {
    let tam = |w: &&[P]| dist(w[0], w[1]);
    match pts.windows(2).max_by(|a, b| tam(a).total_cmp(&tam(b))) {
        Some(w) => ((w[0].0 + w[1].0) / 2.0, (w[0].1 + w[1].1) / 2.0),
        None => pts[0],
    }
}

/// O ponto a `d` do começo da linha.
fn ao_longo(pts: &[P], mut d: f64) -> P {
    for p in pts.windows(2) {
        let c = dist(p[0], p[1]);
        if d <= c && c > 0.0 {
            let k = d / c;
            return (
                p[0].0 + k * (p[1].0 - p[0].0),
                p[0].1 + k * (p[1].1 - p[0].1),
            );
        }
        d -= c;
    }
    pts.last().copied().unwrap_or_default()
}

impl Mapa {
    pub fn vazio(&self) -> bool {
        *self == Mapa::default()
    }

    pub fn tem_planta(&self) -> bool {
        self.figura.is_some() || !self.locais.is_empty()
    }

    /// O quadro da planta.
    pub fn quadro(&self) -> Ret {
        if let Some(f) = &self.figura {
            return Ret::novo(0.0, 0.0, f64::from(f.largura), f64::from(f.altura));
        }
        let todos = self.locais.iter().map(Local::ret);
        todos
            .reduce(|a, b| a.unir(&b))
            .map_or(Ret::novo(0.0, 0.0, 1000.0, 600.0), |r| {
                r.crescer(PONTOS_POR_METRO)
            })
    }

    /// O raio dos símbolos, pelo tamanho da planta.
    pub fn raio(&self) -> f64 {
        let q = self.quadro();
        (q.largura().max(q.altura()) * 0.016).max(6.0)
    }

    /// Troca a imagem. Numa planta de outro tamanho a escala e os lugares velhos não valem.
    pub fn trocar_figura(&mut self, f: Figura) {
        if let Some(v) = &mut self.figura
            && (v.largura, v.altura) == (f.largura, f.altura)
        {
            *v = f;
            return;
        }
        *self = Mapa {
            figura: Some(f),
            ..Mapa::default()
        };
    }

    /// Conserta números ruins e tira o que é de formas que não existem. Devolve quantos.
    pub fn sanear(&mut self, existe: impl Fn(u32) -> bool) -> usize {
        let bom = |p: &P| p.0.is_finite() && p.1.is_finite() && p.0.abs() < 1e6 && p.1.abs() < 1e6;
        let conta = |m: &Mapa| m.lugares.len() + m.dobras.len() + m.locais.len();
        let antes = conta(self);
        self.lugares.retain(|id, p| existe(*id) && bom(p));
        self.dobras
            .retain(|id, v| existe(*id) && v.iter().all(bom) && !v.is_empty());
        self.locais
            .retain(|l| bom(&(l.x, l.y)) && bom(&(l.w, l.h)) && l.w >= 1.0 && l.h >= 1.0);
        let mut n = antes - conta(self);
        if self
            .escala
            .is_some_and(|e| !bom(&e.a) || !bom(&e.b) || !e.mede.is_finite() || e.mede < 0.0)
        {
            self.escala = None;
            n += 1;
        }
        n
    }
}

/// O caminho de um passo com lugar até o seguinte.
#[derive(Clone, Debug, PartialEq)]
pub struct Trecho {
    pub de: u32,
    pub para: u32,
    /// Do lugar de um ao do outro, com as dobras no meio.
    pub pts: Vec<P>,
    /// Na unidade do desenho; `None` sem escala.
    pub distancia: Option<f64>,
}

/// O que o mapa diz dos passos.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Percurso {
    /// Os passos com lugar, na ordem: o id, o número na lista e onde. `true` se foi a pessoa
    /// que pôs; senão o app o pôs no meio do caminho.
    pub postos: Vec<(u32, usize, P, bool)>,
    pub trechos: Vec<Trecho>,
    /// Quem ainda precisa de lugar.
    pub faltam: Vec<u32>,
    /// A distância que cabe a cada transporte.
    pub distancias: BTreeMap<u32, f64>,
    /// Trechos com distância e sem nenhum transporte: `(de, para)`.
    pub sem_transporte: Vec<(u32, u32)>,
    /// O total medido.
    pub total: Option<f64>,
}

/// Segue os passos do caminho principal sobre a planta.
pub fn percurso(doc: &Documento) -> Percurso {
    let c = carta(doc);
    let lista = passos(doc, &c);
    let m = &doc.mapa;
    let e = m.escala.and_then(|e| e.por_ponto());
    let transporte = |f: &Forma| f.simbolo == Simbolo::Transporte;
    let mut r = Percurso {
        total: e.map(|_| 0.0),
        ..Percurso::default()
    };
    // O último passo com lugar e os transportes sem lugar depois dele.
    let mut antes: Option<(&Forma, P)> = None;
    let mut meio: Vec<(&Forma, usize)> = Vec::new();
    for (i, f) in lista.iter().enumerate() {
        let Some(&onde) = m.lugares.get(&f.id) else {
            if transporte(f) {
                meio.push((f, i + 1));
            } else {
                r.faltam.push(f.id);
            }
            continue;
        };
        if let Some((a, de)) = antes {
            let mut pts = vec![de];
            pts.extend(m.dobras.get(&f.id).into_iter().flatten());
            pts.push(onde);
            let total = comprimento(&pts);
            let d = e.map(|e| total * e);
            for (k, (x, n)) in meio.iter().enumerate() {
                let p = if meio.len() == 1 {
                    no_maior(&pts)
                } else {
                    ao_longo(&pts, total * (k + 1) as f64 / (meio.len() + 1) as f64)
                };
                r.postos.push((x.id, *n, p, false));
            }
            // Lado a lado é o mesmo posto, não um movimento.
            let perto =
                meio.is_empty() && !transporte(f) && !transporte(a) && total <= m.raio() * 5.0;
            let donos: Vec<u32> = if !meio.is_empty() {
                meio.iter().map(|x| x.0.id).collect()
            } else if transporte(f) {
                vec![f.id]
            } else if transporte(a) {
                vec![a.id]
            } else {
                if !perto {
                    r.sem_transporte.push((a.id, f.id));
                }
                Vec::new()
            };
            if let Some(d) = d {
                for id in &donos {
                    *r.distancias.entry(*id).or_default() += d / donos.len() as f64;
                }
                if let Some(t) = &mut r.total
                    && !perto
                {
                    *t += d;
                }
            }
            r.trechos.push(Trecho {
                de: a.id,
                para: f.id,
                pts,
                distancia: d,
            });
        } else {
            // Um transporte antes do primeiro lugar não tem de onde sair.
            r.faltam.extend(meio.iter().map(|x| x.0.id));
        }
        meio.clear();
        r.postos.push((f.id, i + 1, onde, true));
        antes = Some((f, onde));
    }
    r.faltam.extend(meio.iter().map(|x| x.0.id));
    let ordem = |id: &u32| lista.iter().position(|f| f.id == *id);
    r.faltam.sort_by_key(ordem);
    r
}

fn arredondar(d: f64) -> f64 {
    (d * 10.0).round() / 10.0
}

/// Os transportes cuja distância no desenho não é a do mapa: o id e a do mapa.
pub fn diferentes(doc: &Documento, p: &Percurso) -> Vec<(u32, f64)> {
    p.distancias
        .iter()
        .map(|(id, d)| (*id, arredondar(*d)))
        .filter(|(id, d)| doc.forma(*id).is_some_and(|f| f.distancia != Some(*d)))
        .collect()
}

/// Escreve no desenho as distâncias medidas no mapa.
pub fn usar_distancias(doc: &mut Documento) {
    let p = percurso(doc);
    for (id, d) in diferentes(doc, &p) {
        if let Some(f) = doc.forma_mut(id) {
            f.distancia = Some(d);
            crate::forma::ajustar(f);
        }
    }
}

fn caixa(r: Ret) -> Vec<P> {
    vec![(r.x0, r.y0), (r.x1, r.y0), (r.x1, r.y1), (r.x0, r.y1)]
}

/// Um comprimento redondo perto de `x`: 1, 2 ou 5 vezes uma potência de dez.
fn redondo(x: f64) -> f64 {
    let base = 10f64.powf(x.log10().floor());
    let k = [5.0, 2.0, 1.0].into_iter().find(|k| k * base <= x);
    k.unwrap_or(1.0) * base
}

/// A planta, sem os passos.
pub fn planta(m: &Mapa, e: &Estilo<'_>) -> Vec<Traco> {
    let q = m.quadro();
    let p = &e.paleta;
    let mut v = Vec::new();
    let raio = m.raio();
    match &m.figura {
        Some(f) => v.push(Traco::Imagem {
            ret: q,
            figura: f.clone(),
        }),
        None => v.push(Traco::Poligono {
            pts: caixa(q),
            fundo: Some(p.faixa_nome),
            borda: Some((p.faixa, raio * 0.08)),
        }),
    }
    for l in &m.locais {
        let r = l.ret();
        v.push(Traco::Poligono {
            pts: caixa(r),
            fundo: Some(p.fundo),
            borda: Some((p.borda, raio * 0.08)),
        });
        let tam = raio * 0.95;
        // No alto da caixa, longe dos símbolos; se não couber, debaixo dela.
        let cabe = r.altura() > raio * 6.0 && largura(&l.nome, tam) < r.largura() - raio;
        let (x, y, ancora) = if cabe {
            (r.x0 + raio * 0.5, r.y0 + raio * 0.9, Ancora::Esquerda)
        } else {
            (r.centro().0, r.y1 + raio * 0.8, Ancora::Meio)
        };
        v.push(Traco::Texto {
            x,
            y,
            ancora,
            tam,
            negrito: false,
            cor: p.fraco,
            texto: l.nome.clone(),
        });
    }
    v
}

/// A barra com um comprimento redondo, debaixo da planta.
fn barra(doc: &Documento, e: &Estilo<'_>) -> Vec<Traco> {
    let m = &doc.mapa;
    let Some(k) = m.escala.and_then(|x| x.por_ponto()) else {
        return Vec::new();
    };
    let q = m.quadro();
    let raio = m.raio();
    let mede = redondo(q.largura() * 0.2 * k);
    let w = mede / k;
    let y = q.y1 + raio * 1.3;
    let (x0, x1) = (q.x0 + raio * 0.5, q.x0 + raio * 0.5 + w);
    let h = raio * 0.35;
    vec![
        Traco::Linha {
            pts: vec![(x0, y - h), (x0, y), (x1, y), (x1, y - h)],
            cor: e.paleta.texto,
            esp: raio * 0.12,
            tracejada: false,
        },
        Traco::Texto {
            x: x1 + raio * 0.6,
            y: y - h * 0.4,
            ancora: Ancora::Esquerda,
            tam: raio * 0.95,
            negrito: false,
            cor: e.paleta.texto,
            texto: format!(
                "{} {}",
                numero(mede, e.decimal),
                doc.unidade_distancia.trim()
            ),
        },
    ]
}

/// O caminho e os símbolos numerados.
pub fn por_cima(doc: &Documento, p: &Percurso, e: &Estilo<'_>) -> Vec<Traco> {
    let raio = doc.mapa.raio();
    let mut v = Vec::new();
    for t in &p.trechos {
        // Um contorno claro separa o caminho do que houver na planta.
        for (cor, esp) in [([255, 255, 255], 0.42), (CAMINHO, 0.2)] {
            v.push(Traco::Linha {
                pts: t.pts.clone(),
                cor,
                esp: raio * esp,
                tracejada: false,
            });
        }
        let n = t.pts.len();
        let (a, b) = (t.pts[n - 2], t.pts[n - 1]);
        let d = dist(a, b);
        // A ponta encosta no símbolo de chegada.
        if d > raio * 2.4 {
            let u = ((b.0 - a.0) / d, (b.1 - a.1) / d);
            let bico = (b.0 - u.0 * raio * 1.1, b.1 - u.1 * raio * 1.1);
            let base = (bico.0 - u.0 * raio * 0.9, bico.1 - u.1 * raio * 0.9);
            let h = raio * 0.45;
            v.push(Traco::Poligono {
                pts: vec![
                    bico,
                    (base.0 - u.1 * h, base.1 + u.0 * h),
                    (base.0 + u.1 * h, base.1 - u.0 * h),
                ],
                fundo: Some(CAMINHO),
                borda: Some(([255, 255, 255], raio * 0.06)),
            });
        }
    }
    for &(id, n, onde, _) in &p.postos {
        if let Some(f) = doc.forma(id) {
            v.extend(simbolo(f.simbolo, n, onde, raio, e));
        }
    }
    v
}

/// Um símbolo da carta com o número do passo dentro.
pub fn simbolo(s: Simbolo, n: usize, (x, y): P, raio: f64, e: &Estilo<'_>) -> Vec<Traco> {
    // A seta e o triângulo têm menos espaço no meio.
    let (r, dx, dy) = match s {
        Simbolo::Transporte => (raio * 1.25, -raio * 0.12, 0.0),
        Simbolo::Armazenagem => (raio * 1.2, 0.0, -raio * 0.3),
        _ => (raio, 0.0, 0.0),
    };
    vec![
        Traco::Poligono {
            pts: simbolo_industrial(s, x, y, r),
            fundo: Some(e.paleta.fundo_de(s)),
            borda: Some((e.paleta.texto, raio * 0.12)),
        },
        Traco::Texto {
            x: x + dx,
            y: y + dy,
            ancora: Ancora::Meio,
            tam: raio * 0.95,
            negrito: true,
            cor: e.paleta.texto,
            texto: n.to_string(),
        },
    ]
}

/// O mapa inteiro como uma lista de traços.
pub fn desenhar(doc: &Documento, e: &Estilo<'_>) -> Vec<Traco> {
    let mut v = planta(&doc.mapa, e);
    v.extend(barra(doc, e));
    v.extend(por_cima(doc, &percurso(doc), e));
    v
}

/// Cada passo com a distância do mapa.
pub fn tabela(doc: &Documento, decimal: char, t: Traduz<'_>) -> Tabela {
    let p = percurso(doc);
    let c = carta(doc);
    let corpo = passos(doc, &c)
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let d = p.distancias.get(&f.id);
            vec![
                (i + 1).to_string(),
                f.texto.split_whitespace().collect::<Vec<_>>().join(" "),
                t(&format!("simb-{}", f.simbolo.chave())),
                d.map_or(String::new(), |d| numero(arredondar(*d), decimal)),
                f.tempo.map_or(String::new(), |x| numero(x, decimal)),
            ]
        })
        .collect();
    let com = |k: &str, u: &str| format!("{} ({})", t(k), u.trim());
    Tabela {
        titulo: t("rel-mapa"),
        nota: String::new(),
        colunas: vec![
            Coluna::numero("#".into(), 0.5),
            Coluna::texto(t("carta-passo"), 4.5),
            Coluna::texto(t("carta-simbolo"), 2.0),
            Coluna::numero(com("carta-distancia", &doc.unidade_distancia), 1.5),
            Coluna::numero(com("carta-tempo", &doc.unidade_tempo), 1.5),
        ],
        corpo,
    }
}

/// O mapa inteiro na folha, no que sobra dela ou na seguinte.
pub fn no_papel(doc: &Documento, e: &Estilo<'_>, f: &mut Folhas) {
    let tracos = desenhar(doc, e);
    let Some(r) = crate::desenho::limites(&tracos) else {
        return;
    };
    let r = r.crescer(-14.0);
    let pede = (f.largura() / r.largura()).min(0.75) * r.altura();
    let sobra = f.fundo() - f.y;
    let alto = if sobra >= pede.min(260.0) {
        sobra
    } else {
        f.nova_folha();
        f.fundo() - f.y
    };
    f.desenho(&tracos, r, alto);
}

/// O mapa em folhas A4: o desenho na primeira e os passos em seguida.
pub fn folhas(p: &Pedido<'_>) -> Vec<Pagina> {
    let (doc, t) = (p.doc, p.t);
    let e = Estilo {
        paleta: crate::desenho::Paleta::CLARA,
        decimal: p.decimal,
        t,
    };
    let q = doc.mapa.quadro();
    let deitada = q.largura() > q.altura();
    let mut f = Folhas::novas(deitada, &doc.nome);
    let nome = if doc.nome.trim().is_empty() {
        t("rel-mapa")
    } else {
        doc.nome.clone()
    };
    f.titulo(&nome, &t("mapa-sub"));
    let caminho = percurso(doc);
    let metodo = t(&format!("metodo-{}", doc.estudo.metodo.chave()));
    let total = caminho.total.map_or(t("mapa-sem_escala"), |d| {
        let u = doc.unidade_distancia.trim();
        format!("{} {u}", numero(arredondar(d), p.decimal))
    });
    let campos: Vec<(String, String, f64)> = [
        ("folha-produto", &doc.estudo.produto, 2.0),
        ("folha-setor", &doc.estudo.setor, 2.0),
        ("folha-metodo", &metodo, 1.0),
        ("mapa-total", &total, 1.2),
        ("folha-autor", &doc.estudo.autor, 1.6),
        ("folha-data", &doc.estudo.data, 1.0),
    ]
    .into_iter()
    .map(|(k, v, parte)| (t(k), v.clone(), parte))
    .collect();
    f.quadros(&campos);
    f.y += 8.0;
    no_papel(doc, &e, &mut f);
    let x = tabela(doc, p.decimal, t);
    if !x.corpo.is_empty() {
        f.parte(&t("rel-passos"));
        f.tabela(&x.colunas, &x.corpo, &[]);
    }
    for a in avisos(doc, &caminho, t) {
        f.paragrafo(&a, 9.0, FRACO, false);
    }
    if let Some(d) = caminho.total {
        let u = doc.unidade_distancia.trim();
        let s = format!(
            "{}: {} {u}",
            t("mapa-total"),
            numero(arredondar(d), p.decimal)
        );
        f.paragrafo(&s, 10.5, TINTA, true);
    }
    f.terminar("UTSim Fluxogramas", |n, total| {
        format!("{} {n}/{total}", t("folha-folha"))
    })
}

/// Quem a pessoa precisa pôr agora. O transporte espera os passos em volta dele: em geral, eles
/// já dizem por onde ele vai.
pub fn a_por(doc: &Documento, p: &Percurso) -> Vec<u32> {
    let parado = |id: &&u32| {
        doc.forma(**id)
            .is_some_and(|f| f.simbolo != Simbolo::Transporte)
    };
    let v: Vec<u32> = p.faltam.iter().filter(parado).copied().collect();
    if v.is_empty() { p.faltam.clone() } else { v }
}

/// O que falta para o mapa estar certo.
pub fn avisos(doc: &Documento, p: &Percurso, t: Traduz<'_>) -> Vec<String> {
    let nome = |id: &u32| {
        doc.forma(*id)
            .map(|f| f.texto.split_whitespace().collect::<Vec<_>>().join(" "))
            .unwrap_or_default()
    };
    let mut v = Vec::new();
    if doc.mapa.tem_planta() && p.total.is_none() {
        v.push(t("mapa-aviso_escala"));
    }
    if !p.faltam.is_empty() {
        let nomes: Vec<String> = a_por(doc, p).iter().map(nome).collect();
        v.push(t("mapa-aviso_faltam").replace('%', &nomes.join(", ")));
    }
    for (a, b) in &p.sem_transporte {
        let par = format!("{} → {}", nome(a), nome(b));
        v.push(t("mapa-aviso_sem_transporte").replace('%', &par));
    }
    v
}

/// Uma planta com os objetos de um modelo: os nomes e o centro de cada um, em metros, com o
/// `y` para cima. Sem planta se está tudo no mesmo ponto.
pub fn do_modelo(objetos: &[(String, P)]) -> Mapa {
    let mut perto = f64::MAX;
    for (i, a) in objetos.iter().enumerate() {
        for b in &objetos[i + 1..] {
            let d = dist(a.1, b.1);
            if d > 0.01 {
                perto = perto.min(d);
            }
        }
    }
    if perto == f64::MAX {
        return Mapa::default();
    }
    // A caixa não encosta na do vizinho mais perto.
    let lado = PONTOS_POR_METRO * (perto * 0.6).clamp(0.5, 2.0);
    // Um lugar por ponto: o que está no mesmo lugar divide a caixa.
    let mut locais: Vec<Local> = Vec::new();
    let y_max = objetos.iter().map(|o| o.1.1).fold(f64::MIN, f64::max);
    for (nome, (x, y)) in objetos {
        let (x, y) = (x * PONTOS_POR_METRO, (y_max - y) * PONTOS_POR_METRO);
        let r = Ret::novo(x - lado / 2.0, y - lado / 2.0, lado, lado);
        if let Some(l) = locais.iter_mut().find(|l| l.ret() == r) {
            l.nome = format!("{}, {nome}", l.nome);
            continue;
        }
        locais.push(Local {
            nome: nome.clone(),
            x: r.x0,
            y: r.y0,
            w: lado,
            h: lado,
        });
    }
    let mut m = Mapa {
        locais,
        ..Mapa::default()
    };
    let q = m.quadro();
    m.escala = Some(Escala {
        a: (q.x0, q.y1),
        b: (q.x0 + 10.0 * PONTOS_POR_METRO, q.y1),
        mede: 10.0,
    });
    m
}

/// Põe cada passo ainda sem lugar no local de mesmo nome.
pub fn casar_nomes(doc: &mut Documento) -> usize {
    let igual = |a: &str, b: &str| a.trim().to_lowercase() == b.trim().to_lowercase();
    let mut n = 0;
    for f in doc.formas.iter().filter(|f| f.simbolo.industrial()) {
        if doc.mapa.lugares.contains_key(&f.id) {
            continue;
        }
        let texto = f.texto.split_whitespace().collect::<Vec<_>>().join(" ");
        let achou = doc
            .mapa
            .locais
            .iter()
            .find(|l| l.nome.split(", ").any(|x| igual(x, &texto)));
        if let Some(l) = achou {
            let onde = l.ret().centro();
            doc.mapa.lugares.insert(f.id, onde);
            n += 1;
        }
    }
    n
}
