//! O "arrumar": põe cada passo na sua camada (a da `utsim-diagram`) e os ramos em trilhos
//! lado a lado, para baixo ou para a direita, dentro da raia quando há raias. No SIPOC,
//! empilha os cartões de cada coluna.

use std::collections::{BTreeMap, BTreeSet};

use crate::forma::{self, GRADE};
use crate::formato::{ALTURA_RAIA, Documento, Forma, Simbolo, Tipo};
use crate::rota::LETRA_ROTULO;
use crate::texto;

/// A largura de uma coluna do SIPOC, o vão entre elas e a altura do cabeçalho.
pub const COLUNA: f64 = 220.0;
pub const VAO: f64 = 60.0;
pub const CABECALHO: f64 = 40.0;
/// O maior vão que o texto de uma seta abre.
const MAIOR_VAO: f64 = 260.0;

/// O centro (em `x`) da coluna `k` do SIPOC.
pub fn centro_coluna(k: usize) -> f64 {
    COLUNA / 2.0 + k as f64 * (COLUNA + VAO)
}

/// A coluna do SIPOC mais perto de `x`.
pub fn coluna_em(x: f64) -> usize {
    let k = (x - COLUNA / 2.0) / (COLUNA + VAO);
    k.round().clamp(0.0, 4.0) as usize
}

pub fn na_grade(v: f64) -> f64 {
    (v / GRADE).round() * GRADE
}

fn acima(v: f64) -> f64 {
    (v / (2.0 * GRADE)).ceil() * 2.0 * GRADE
}

/// Os passos ligados, sem as observações e sem as setas que voltam (retrabalho).
struct Grafo {
    /// As posições em `doc.formas`.
    nos: Vec<usize>,
    /// Os seguintes de cada nó (posições em `nos`), na ordem das ligações.
    segue: Vec<Vec<usize>>,
    antes: Vec<Vec<usize>>,
    camada: Vec<usize>,
    /// O maior caminho até um fim.
    resto: Vec<usize>,
}

fn grafo(doc: &Documento) -> Grafo {
    let nos: Vec<usize> = (0..doc.formas.len())
        .filter(|&i| doc.formas[i].simbolo != Simbolo::Nota)
        .collect();
    let pos: BTreeMap<u32, usize> = nos
        .iter()
        .enumerate()
        .map(|(k, &i)| (doc.formas[i].id, k))
        .collect();
    let n = nos.len();
    let mut todos: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut entra = vec![0usize; n];
    for l in &doc.ligacoes {
        if let (Some(&a), Some(&b)) = (pos.get(&l.de), pos.get(&l.para)) {
            todos[a].push(b);
            entra[b] += 1;
        }
    }
    // As voltas: setas para um passo que ainda está aberto na descida em profundidade.
    let mut ordem: Vec<usize> = (0..n).collect();
    ordem.sort_by_key(|&k| (!doc.formas[nos[k]].simbolo.e_inicio(), entra[k] > 0, k));
    let mut volta = BTreeSet::new();
    let mut cor = vec![0u8; n];
    for raiz in ordem {
        if cor[raiz] != 0 {
            continue;
        }
        cor[raiz] = 1;
        let mut pilha = vec![(raiz, 0usize)];
        while let Some((v, k)) = pilha.last_mut() {
            let v = *v;
            if let Some(&w) = todos[v].get(*k) {
                *k += 1;
                match cor[w] {
                    0 => {
                        cor[w] = 1;
                        pilha.push((w, 0));
                    }
                    1 => {
                        volta.insert((v, w));
                    }
                    _ => {}
                }
            } else {
                cor[v] = 2;
                pilha.pop();
            }
        }
    }
    let mut segue = vec![Vec::new(); n];
    let mut antes = vec![Vec::new(); n];
    let mut pares = Vec::new();
    for (a, s) in todos.iter().enumerate() {
        for &b in s {
            if !volta.contains(&(a, b)) {
                segue[a].push(b);
                antes[b].push(a);
                pares.push((a, b));
            }
        }
    }
    let camada = utsim_diagram::layout::layers(n, &pares);
    let mut de_baixo: Vec<usize> = (0..n).collect();
    de_baixo.sort_by_key(|&k| std::cmp::Reverse(camada[k]));
    let mut resto = vec![0usize; n];
    for k in de_baixo {
        resto[k] = segue[k].iter().map(|&s| resto[s] + 1).max().unwrap_or(0);
    }
    Grafo {
        nos,
        segue,
        antes,
        camada,
        resto,
    }
}

/// Os passos na ordem de leitura (posições em `doc.formas`) e os pares de setas que voltam.
pub fn ordem(doc: &Documento) -> (Vec<usize>, BTreeSet<(u32, u32)>) {
    let g = grafo(doc);
    let id = |k: usize| doc.formas[g.nos[k]].id;
    let mut nos: Vec<usize> = (0..g.nos.len()).collect();
    // Numa mesma altura do fluxo, quem segue pelo caminho mais longo vem antes.
    nos.sort_by_key(|&k| (g.camada[k], std::cmp::Reverse(g.resto[k]), k));
    let segue: BTreeSet<(u32, u32)> = (0..g.nos.len())
        .flat_map(|a| g.segue[a].iter().map(move |&b| (a, b)))
        .map(|(a, b)| (id(a), id(b)))
        .collect();
    let passos: BTreeSet<u32> = (0..g.nos.len()).map(id).collect();
    let volta = doc
        .ligacoes
        .iter()
        .filter(|l| passos.contains(&l.de) && passos.contains(&l.para))
        .map(|l| (l.de, l.para))
        .filter(|x| !segue.contains(x))
        .collect();
    (nos.into_iter().map(|k| g.nos[k]).collect(), volta)
}

impl Grafo {
    /// O seguinte que continua reto: o do caminho mais longo; no empate, o primeiro.
    fn principal(&self, k: usize) -> Option<usize> {
        let mut m: Option<usize> = None;
        for &s in &self.segue[k] {
            if m.is_none_or(|m| self.resto[s] > self.resto[m]) {
                m = Some(s);
            }
        }
        m
    }

    /// O trilho de cada nó. `faixa` separa quem não disputa lugar (a raia); sem raias,
    /// cada pedaço solto do desenho começa num trilho novo.
    fn trilhos(&self, faixa: &[usize], juntos: bool) -> Vec<usize> {
        let n = self.nos.len();
        let mut trilho = vec![0usize; n];
        let mut ocupado: BTreeSet<(usize, usize, usize)> = BTreeSet::new();
        let mut base = 0;
        for grupo in self.pedacos(juntos) {
            let mut maior = base;
            for k in grupo {
                let quer = self.antes[k]
                    .iter()
                    .filter(|&&p| faixa[p] == faixa[k])
                    .map(|&p| trilho[p] + usize::from(self.principal(p) != Some(k)))
                    .min()
                    .unwrap_or(base);
                let mut t = quer;
                while !ocupado.insert((faixa[k], self.camada[k], t)) {
                    t += 1;
                }
                trilho[k] = t;
                maior = maior.max(t);
            }
            if !juntos {
                base = maior + 1;
            }
        }
        trilho
    }

    /// Os pedaços ligados, cada um em ordem de camada.
    fn pedacos(&self, juntos: bool) -> Vec<Vec<usize>> {
        let n = self.nos.len();
        let ordenar = |v: &mut Vec<usize>| v.sort_by_key(|&k| (self.camada[k], k));
        if juntos {
            let mut v: Vec<usize> = (0..n).collect();
            ordenar(&mut v);
            return vec![v];
        }
        let mut visto = vec![false; n];
        let mut out = Vec::new();
        for raiz in 0..n {
            if visto[raiz] {
                continue;
            }
            visto[raiz] = true;
            let mut grupo = vec![raiz];
            let mut i = 0;
            while i < grupo.len() {
                let k = grupo[i];
                i += 1;
                for &v in self.segue[k].iter().chain(&self.antes[k]) {
                    if !visto[v] {
                        visto[v] = true;
                        grupo.push(v);
                    }
                }
            }
            ordenar(&mut grupo);
            out.push(grupo);
        }
        out
    }
}

/// O espaço que a forma ocupa, com o rótulo de fora: `(largura, altura)` em volta do centro.
fn espaco(f: &Forma) -> (f64, f64) {
    match forma::rotulo_fora(f) {
        Some(r) => (f.w.max(r.largura()), f.h + 2.0 * r.altura()),
        None => (f.w, f.h),
    }
}

/// Os centros de cada faixa, dado o tamanho de cada uma e o vão depois de cada uma.
fn centros(tamanhos: &[f64], vao: impl Fn(usize) -> f64, inicio: f64) -> Vec<f64> {
    let mut at = inicio;
    tamanhos
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let t = acima(*t);
            let c = at + t / 2.0;
            at += t + if t > 0.0 { vao(i) } else { 0.0 };
            c
        })
        .collect()
}

/// O vão depois de cada faixa em que cabe o texto das setas que saem dela. `faixa` diz a
/// faixa de cada nó do grafo.
fn vaos(doc: &Documento, g: &Grafo, faixa: &[usize], n: usize, menor: f64) -> Vec<f64> {
    let mut v = vec![menor; n];
    for (k, &i) in g.nos.iter().enumerate() {
        let id = doc.formas[i].id;
        for l in doc.ligacoes.iter().filter(|l| l.de == id) {
            let texto = l.texto.trim();
            if !texto.is_empty() {
                let w = texto::largura(texto, LETRA_ROTULO) + 26.0;
                v[faixa[k]] = v[faixa[k]].max(acima(w.min(MAIOR_VAO)));
            }
        }
    }
    v
}

/// Arruma o desenho inteiro.
pub fn arrumar(doc: &mut Documento) {
    if doc.tipo == Tipo::Sipoc {
        arrumar_sipoc(doc);
    } else if doc.raias.is_empty() {
        arrumar_livre(doc);
    } else {
        arrumar_raias(doc);
    }
    por_notas(doc);
}

fn arrumar_livre(doc: &mut Documento) {
    let g = grafo(doc);
    if g.nos.is_empty() {
        return;
    }
    let deitado = doc.deitado();
    let trilho = g.trilhos(&vec![0; g.nos.len()], false);
    let mut por_camada = vec![0.0; g.camada.iter().max().map_or(0, |m| m + 1)];
    let mut por_trilho = vec![0.0; trilho.iter().max().map_or(0, |m| m + 1)];
    for (k, &i) in g.nos.iter().enumerate() {
        let (w, h) = espaco(&doc.formas[i]);
        let (ao_longo, atravessado) = if deitado { (w, h) } else { (h, w) };
        por_camada[g.camada[k]] = f64::max(por_camada[g.camada[k]], ao_longo);
        por_trilho[trilho[k]] = f64::max(por_trilho[trilho[k]], atravessado);
    }
    // O texto da seta fica no vão que anda na horizontal: o das camadas quando o fluxo é
    // deitado, o dos trilhos quando ele desce.
    let (cc, ct) = if deitado {
        let v = vaos(doc, &g, &g.camada, por_camada.len(), 60.0);
        (
            centros(&por_camada, |i| v[i], 0.0),
            centros(&por_trilho, |_| 40.0, 0.0),
        )
    } else {
        let v = vaos(doc, &g, &trilho, por_trilho.len(), 80.0);
        (
            centros(&por_camada, |_| 40.0, 0.0),
            centros(&por_trilho, |i| v[i], 0.0),
        )
    };
    for (k, &i) in g.nos.iter().enumerate() {
        let (a, b) = (cc[g.camada[k]], ct[trilho[k]]);
        let (x, y) = if deitado { (a, b) } else { (b, a) };
        doc.formas[i].centrar(x, y);
    }
}

fn arrumar_raias(doc: &mut Documento) {
    let g = grafo(doc);
    let ultima = doc.raias.len() - 1;
    let raia: Vec<usize> = g
        .nos
        .iter()
        .map(|&i| {
            let f = &doc.formas[i];
            doc.raia_da(f)
                .unwrap_or(if f.centro().1 < 0.0 { 0 } else { ultima })
        })
        .collect();
    // As observações seguem na raia em que estavam.
    let notas: Vec<(usize, usize, f64)> = (0..doc.formas.len())
        .filter(|&i| doc.formas[i].simbolo == Simbolo::Nota)
        .filter_map(|i| {
            let r = doc.raia_da(&doc.formas[i])?;
            Some((i, r, doc.formas[i].y - doc.faixa(r).0))
        })
        .collect();
    let trilho = g.trilhos(&raia, true);
    let mut por_camada = vec![0.0; g.camada.iter().max().map_or(0, |m| m + 1)];
    let mut alto: Vec<BTreeMap<usize, f64>> = vec![BTreeMap::new(); doc.raias.len()];
    for (k, &i) in g.nos.iter().enumerate() {
        let (w, h) = espaco(&doc.formas[i]);
        por_camada[g.camada[k]] = f64::max(por_camada[g.camada[k]], w);
        let a = alto[raia[k]].entry(trilho[k]).or_default();
        *a = a.max(h);
    }
    let v = vaos(doc, &g, &g.camada, por_camada.len(), 60.0);
    let cc = centros(&por_camada, |i| v[i], 40.0);
    let mut onde: Vec<BTreeMap<usize, f64>> = Vec::new();
    for (r, linhas) in alto.iter().enumerate() {
        let tamanhos: Vec<f64> = linhas.values().copied().collect();
        let soma: f64 = tamanhos.iter().map(|t| acima(*t)).sum::<f64>()
            + 30.0 * tamanhos.len().saturating_sub(1) as f64;
        doc.raias[r].altura = acima(soma + 60.0).max(ALTURA_RAIA);
        let sobra = na_grade((doc.raias[r].altura - soma) / 2.0);
        let cs = centros(&tamanhos, |_| 30.0, sobra);
        onde.push(linhas.keys().copied().zip(cs).collect());
    }
    for (k, &i) in g.nos.iter().enumerate() {
        let y = doc.faixa(raia[k]).0 + onde[raia[k]][&trilho[k]];
        doc.formas[i].centrar(cc[g.camada[k]], y);
    }
    for (i, r, dy) in notas {
        doc.formas[i].y = doc.faixa(r).0 + dy;
    }
}

fn arrumar_sipoc(doc: &mut Documento) {
    for (k, s) in Simbolo::COLUNAS.into_iter().enumerate() {
        let mut da_coluna: Vec<usize> = (0..doc.formas.len())
            .filter(|&i| doc.formas[i].simbolo == s)
            .collect();
        da_coluna.sort_by(|&a, &b| doc.formas[a].y.total_cmp(&doc.formas[b].y).then(a.cmp(&b)));
        let mut y = CABECALHO + 20.0;
        for i in da_coluna {
            let f = &mut doc.formas[i];
            f.x = centro_coluna(k) - f.w / 2.0;
            f.y = y;
            y += f.h + 30.0;
        }
    }
}

/// Põe as observações do lado do passo a que estão ligadas; as soltas, à direita de tudo.
fn por_notas(doc: &mut Documento) {
    let mut direita = doc
        .formas
        .iter()
        .filter(|f| f.simbolo != Simbolo::Nota)
        .map(|f| f.x + f.w.max(espaco(f).0))
        .fold(f64::NEG_INFINITY, f64::max);
    if !direita.is_finite() {
        direita = 0.0;
    }
    if !doc.raias.is_empty() {
        // Nas raias a observação fica na sua faixa, depois do último passo.
        let notas: Vec<usize> = (0..doc.formas.len())
            .filter(|&i| doc.formas[i].simbolo == Simbolo::Nota)
            .collect();
        let mut usado: BTreeMap<usize, f64> = BTreeMap::new();
        for i in notas {
            let r = doc.raia_da(&doc.formas[i]).unwrap_or(0);
            let x = usado.entry(r).or_insert(direita + 60.0);
            let f = &mut doc.formas[i];
            f.x = na_grade(*x);
            *x += f.w + 40.0;
        }
        return;
    }
    let mut fim = f64::NEG_INFINITY;
    for i in 0..doc.formas.len() {
        if doc.formas[i].simbolo != Simbolo::Nota {
            continue;
        }
        let id = doc.formas[i].id;
        let dono = doc
            .ligacoes
            .iter()
            .find_map(|l| match (l.de == id, l.para == id) {
                (true, _) => Some(l.para),
                (_, true) => Some(l.de),
                _ => None,
            })
            .and_then(|d| doc.forma(d))
            .map_or(0.0, |f| f.centro().1 - doc.formas[i].h / 2.0);
        let f = &mut doc.formas[i];
        f.x = na_grade(direita + 60.0);
        f.y = na_grade(dono.max(fim + 20.0));
        fim = f.y + f.h;
    }
}
