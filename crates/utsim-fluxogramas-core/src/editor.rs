//! O documento aberto com desfazer e refazer, e as mudanças que o editor faz. Cada passo de
//! desfazer guarda o documento inteiro: um desenho grande tem poucas dezenas de kB.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::arrumar::{self, na_grade};
use crate::forma::{self, Lado, Ret};
use crate::formato::{Documento, Forma, Ligacao, Simbolo, Tipo};

/// Quantos passos dá para desfazer.
const PASSOS: usize = 200;

/// Como alinhar as formas escolhidas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alinhar {
    Esquerda,
    Centro,
    Direita,
    Topo,
    Meio,
    Base,
    /// O mesmo vão entre elas, na horizontal.
    EspacarX,
    /// O mesmo vão entre elas, na vertical.
    EspacarY,
}

impl Alinhar {
    pub const TODOS: [Alinhar; 8] = [
        Alinhar::Esquerda,
        Alinhar::Centro,
        Alinhar::Direita,
        Alinhar::Topo,
        Alinhar::Meio,
        Alinhar::Base,
        Alinhar::EspacarX,
        Alinhar::EspacarY,
    ];

    pub fn chave(self) -> &'static str {
        match self {
            Alinhar::Esquerda => "esquerda",
            Alinhar::Centro => "centro",
            Alinhar::Direita => "direita",
            Alinhar::Topo => "topo",
            Alinhar::Meio => "meio",
            Alinhar::Base => "base",
            Alinhar::EspacarX => "espacar_x",
            Alinhar::EspacarY => "espacar_y",
        }
    }

    /// Quantas formas precisa.
    pub fn minimo(self) -> usize {
        match self {
            Alinhar::EspacarX | Alinhar::EspacarY => 3,
            _ => 2,
        }
    }
}

/// O que vai para a área de transferência: um texto que só este app entende.
#[derive(Serialize, Deserialize)]
struct Recorte {
    utsim_fluxogramas: u32,
    formas: Vec<Forma>,
    ligacoes: Vec<Ligacao>,
}

#[derive(Clone, Debug)]
pub struct Editor {
    pub doc: Documento,
    desfazer: Vec<Documento>,
    refazer: Vec<Documento>,
    /// O documento no começo de uma mudança em andamento (arrastar, digitar).
    antes: Option<Documento>,
}

impl Editor {
    pub fn novo(doc: Documento) -> Editor {
        Editor {
            doc,
            desfazer: Vec::new(),
            refazer: Vec::new(),
            antes: None,
        }
    }

    /// Faz uma mudança como um passo de desfazer. Sem mudança de fato, não há passo.
    pub fn mudar<T>(&mut self, f: impl FnOnce(&mut Documento) -> T) -> T {
        self.terminar();
        self.comecar();
        let r = f(&mut self.doc);
        self.terminar();
        r
    }

    /// Começa uma mudança contínua: o que vier até [`Editor::terminar`] é um passo só.
    pub fn comecar(&mut self) {
        if self.antes.is_none() {
            self.antes = Some(self.doc.clone());
        }
    }

    pub fn terminar(&mut self) {
        if let Some(a) = self.antes.take()
            && a != self.doc
        {
            self.desfazer.push(a);
            if self.desfazer.len() > PASSOS {
                self.desfazer.remove(0);
            }
            self.refazer.clear();
        }
    }

    /// Larga a mudança em andamento e volta ao começo dela (Esc no meio de um arrasto).
    pub fn cancelar(&mut self) {
        if let Some(a) = self.antes.take() {
            self.doc = a;
        }
    }

    pub fn pode_desfazer(&self) -> bool {
        !self.desfazer.is_empty()
    }

    pub fn pode_refazer(&self) -> bool {
        !self.refazer.is_empty()
    }

    pub fn desfazer(&mut self) -> bool {
        self.terminar();
        let Some(a) = self.desfazer.pop() else {
            return false;
        };
        self.refazer.push(std::mem::replace(&mut self.doc, a));
        true
    }

    pub fn refazer(&mut self) -> bool {
        self.terminar();
        let Some(a) = self.refazer.pop() else {
            return false;
        };
        self.desfazer.push(std::mem::replace(&mut self.doc, a));
        true
    }

    pub fn arrumar(&mut self) {
        self.mudar(arrumar::arrumar);
    }

    /// As formas escolhidas (e as setas entre elas) como texto; `None` sem formas.
    pub fn copiar(&self, ids: &BTreeSet<u32>) -> Option<String> {
        let formas: Vec<Forma> = self
            .doc
            .formas
            .iter()
            .filter(|f| ids.contains(&f.id))
            .cloned()
            .collect();
        if formas.is_empty() {
            return None;
        }
        let ligacoes = self
            .doc
            .ligacoes
            .iter()
            .filter(|l| ids.contains(&l.de) && ids.contains(&l.para))
            .cloned()
            .collect();
        serde_json::to_string(&Recorte {
            utsim_fluxogramas: 1,
            formas,
            ligacoes,
        })
        .ok()
    }

    /// Cola o que [`Editor::copiar`] deu, com o centro em `onde` ou um pouco ao lado do
    /// original. Devolve as formas novas; vazio se o texto não é um recorte deste app.
    pub fn colar(&mut self, texto: &str, onde: Option<(f64, f64)>) -> BTreeSet<u32> {
        let Ok(r) = serde_json::from_str::<Recorte>(texto) else {
            return BTreeSet::new();
        };
        let mut d = Documento::novo(self.doc.tipo);
        d.formas = r.formas;
        d.ligacoes = r.ligacoes;
        // Pela mesma peneira do arquivo: o texto pode ter vindo de qualquer lugar.
        let Ok((d, _)) = Documento::de_texto(&d.em_texto()) else {
            return BTreeSet::new();
        };
        let Some(caixa) = d.formas.iter().map(Forma::ret).reduce(|a, b| a.unir(&b)) else {
            return BTreeSet::new();
        };
        let (dx, dy) = match onde {
            Some((x, y)) => (
                na_grade(x - caixa.centro().0),
                na_grade(y - caixa.centro().1),
            ),
            None => (20.0, 20.0),
        };
        self.mudar(|doc| {
            let mut novo: BTreeMap<u32, u32> = BTreeMap::new();
            let mut id = doc.id_livre();
            for mut f in d.formas {
                novo.insert(f.id, id);
                f.id = id;
                f.x += dx;
                f.y += dy;
                doc.formas.push(f);
                id += 1;
            }
            for mut l in d.ligacoes {
                (l.id, l.de, l.para) = (id, novo[&l.de], novo[&l.para]);
                doc.ligacoes.push(l);
                id += 1;
            }
            let ids: BTreeSet<u32> = novo.into_values().collect();
            encaixar(doc, &ids);
            ids
        })
    }

    /// Apaga formas (com as setas delas) e setas.
    pub fn apagar(&mut self, ids: &BTreeSet<u32>) {
        self.mudar(|d| {
            d.formas.retain(|f| !ids.contains(&f.id));
            d.ligacoes
                .retain(|l| !ids.contains(&l.id) && !ids.contains(&l.de) && !ids.contains(&l.para));
            d.mapa.lugares.retain(|id, _| !ids.contains(id));
            d.mapa.dobras.retain(|id, _| !ids.contains(id));
        });
    }

    pub fn alinhar(&mut self, ids: &BTreeSet<u32>, como: Alinhar) {
        if ids.len() < como.minimo() {
            return;
        }
        self.mudar(|d| alinhar(d, ids, como));
    }

    /// Põe um passo depois de `de`, já ligado, no primeiro lugar livre na direção do fluxo.
    pub fn continuar(&mut self, de: u32, simbolo: Simbolo) -> Option<u32> {
        let f = self.doc.forma(de)?.clone();
        self.mudar(|d| {
            let (w, h) = forma::tamanho_padrao(simbolo);
            let (cx, cy) = f.centro();
            let deitado = d.deitado();
            let (mut x, mut y) = if deitado {
                (f.x + f.w + 60.0 + w / 2.0, cy)
            } else {
                (cx, f.y + f.h + 40.0 + h / 2.0)
            };
            for _ in 0..50 {
                let r = Ret::novo(x - w / 2.0, y - h / 2.0, w, h).crescer(10.0);
                if !d.formas.iter().any(|o| o.ret().cruza(&r)) {
                    break;
                }
                if deitado {
                    y += h + 40.0;
                } else {
                    x += w + 60.0;
                }
            }
            let id = d.por_forma(simbolo, "", x, y);
            encaixar(d, &BTreeSet::from([id]));
            d.ligar(de, id, "");
            Some(id)
        })
    }
}

/// Depois de mover ou criar: no SIPOC, cada cartão fica preso na coluna mais perto e vira o
/// cartão dela.
pub fn encaixar(doc: &mut Documento, ids: &BTreeSet<u32>) {
    if doc.tipo != Tipo::Sipoc {
        return;
    }
    for f in doc.formas.iter_mut().filter(|f| ids.contains(&f.id)) {
        if f.simbolo == Simbolo::Nota {
            continue;
        }
        let k = arrumar::coluna_em(f.centro().0);
        f.simbolo = Simbolo::COLUNAS[k];
        f.x = arrumar::centro_coluna(k) - f.w / 2.0;
        f.y = f.y.max(arrumar::CABECALHO + 10.0);
    }
}

fn alinhar(d: &mut Documento, ids: &BTreeSet<u32>, como: Alinhar) {
    let mut fs: Vec<&mut Forma> = d
        .formas
        .iter_mut()
        .filter(|f| ids.contains(&f.id))
        .collect();
    let Some(c) = fs.iter().map(|f| f.ret()).reduce(|a, b| a.unir(&b)) else {
        return;
    };
    let espacar = |fs: &mut Vec<&mut Forma>, deitado: bool| {
        let tam = |f: &Forma| if deitado { f.w } else { f.h };
        let ini = |f: &Forma| if deitado { f.x } else { f.y };
        fs.sort_by(|a, b| ini(a).total_cmp(&ini(b)));
        let total = if deitado { c.largura() } else { c.altura() };
        let soma: f64 = fs.iter().map(|f| tam(f)).sum();
        let vao = (total - soma) / (fs.len() as f64 - 1.0).max(1.0);
        let mut at = if deitado { c.x0 } else { c.y0 };
        for f in fs.iter_mut() {
            if deitado {
                f.x = at;
            } else {
                f.y = at;
            }
            at += tam(f) + vao;
        }
    };
    match como {
        Alinhar::EspacarX => return espacar(&mut fs, true),
        Alinhar::EspacarY => return espacar(&mut fs, false),
        _ => {}
    }
    let (cx, cy) = (na_grade(c.centro().0), na_grade(c.centro().1));
    for f in fs {
        match como {
            Alinhar::Esquerda => f.x = c.x0,
            Alinhar::Direita => f.x = c.x1 - f.w,
            Alinhar::Centro => f.x = cx - f.w / 2.0,
            Alinhar::Topo => f.y = c.y0,
            Alinhar::Base => f.y = c.y1 - f.h,
            Alinhar::Meio => f.y = cy - f.h / 2.0,
            Alinhar::EspacarX | Alinhar::EspacarY => {}
        }
    }
}

/// Inverte uma seta; os lados escolhidos trocam junto.
pub fn inverter(l: &mut Ligacao) {
    std::mem::swap(&mut l.de, &mut l.para);
    std::mem::swap(&mut l.sai, &mut l.chega);
}

/// Muda a altura de uma raia e leva junto as formas das raias de baixo.
pub fn altura_da_raia(d: &mut Documento, i: usize, altura: f64) {
    let Some(r) = d.raias.get(i) else { return };
    let nova = altura.clamp(forma::MENOR_RAIA, 4000.0);
    let dif = nova - r.altura;
    let fim = d.faixa(i).1;
    for f in &mut d.formas {
        if f.centro().1 >= fim {
            f.y += dif;
        }
    }
    d.raias[i].altura = nova;
}

/// Leva a raia `i` uma posição para cima ou para baixo, com as formas dela.
pub fn mover_raia(d: &mut Documento, i: usize, para_cima: bool) {
    let j = if para_cima {
        i.checked_sub(1)
    } else {
        Some(i + 1)
    };
    let Some(j) = j.filter(|j| *j < d.raias.len() && i < d.raias.len()) else {
        return;
    };
    let (a, b) = (i.min(j), i.max(j));
    let (ha, hb) = (d.raias[a].altura, d.raias[b].altura);
    let da_raia: Vec<Option<usize>> = d.formas.iter().map(|f| d.raia_da(f)).collect();
    for (f, r) in d.formas.iter_mut().zip(da_raia) {
        if r == Some(a) {
            f.y += hb;
        } else if r == Some(b) {
            f.y -= ha;
        }
    }
    d.raias.swap(a, b);
}

/// Tira a raia `i`; as formas dela ficam na de cima (ou na de baixo, se era a primeira).
pub fn tirar_raia(d: &mut Documento, i: usize) {
    if i >= d.raias.len() {
        return;
    }
    let (ini, _) = d.faixa(i);
    let h = d.raias[i].altura;
    let da_raia: Vec<Option<usize>> = d.formas.iter().map(|f| d.raia_da(f)).collect();
    let tem = da_raia.contains(&Some(i));
    if tem && d.raias.len() > 1 {
        // A vizinha cresce e fica com as formas, sem ninguém mudar de lugar.
        let v = if i > 0 { i - 1 } else { 1 };
        d.raias[v].altura += h;
    } else {
        for f in &mut d.formas {
            if f.centro().1 >= ini + h {
                f.y -= h;
            }
        }
    }
    d.raias.remove(i);
}

/// O lado de `f` mais perto do ponto, para prender uma seta.
pub fn lado_perto(f: &Forma, p: (f64, f64), alcance: f64) -> Option<Lado> {
    Lado::TODOS
        .into_iter()
        .map(|l| {
            let q = forma::porta(f, l);
            ((q.0 - p.0).hypot(q.1 - p.1), l)
        })
        .filter(|(d, _)| *d <= alcance)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, l)| l)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn editor() -> Editor {
        let mut d = Documento::novo(Tipo::Basico);
        let a = d.por_forma(Simbolo::Inicio, "a", 0.0, 0.0);
        let b = d.por_forma(Simbolo::Processo, "b", 33.0, 100.0);
        let c = d.por_forma(Simbolo::Fim, "c", 70.0, 300.0);
        d.ligar(a, b, "");
        d.ligar(b, c, "");
        Editor::novo(d)
    }

    #[test]
    fn desfazer_e_refazer_voltam_ao_mesmo_desenho() {
        let mut e = editor();
        let zero = e.doc.clone();
        e.mudar(|d| d.formas[0].x += 50.0);
        e.mudar(|_| ());
        e.apagar(&BTreeSet::from([2]));
        assert_eq!((e.doc.formas.len(), e.doc.ligacoes.len()), (2, 0));
        let fim = e.doc.clone();
        assert!(e.desfazer() && e.desfazer());
        assert!(!e.desfazer());
        assert_eq!(e.doc, zero);
        assert!(e.refazer() && e.refazer() && !e.refazer());
        assert_eq!(e.doc, fim);
        // Um arrasto de muitos quadros é um passo só; cancelar volta ao começo.
        for _ in 0..5 {
            e.comecar();
            e.doc.formas[0].x += 1.0;
        }
        e.cancelar();
        assert_eq!(e.doc, fim);
    }

    #[test]
    fn copiar_e_colar_leva_as_setas_de_dentro() {
        let mut e = editor();
        let t = e.copiar(&BTreeSet::from([1, 2])).unwrap();
        let ids = e.colar(&t, None);
        assert_eq!(ids.len(), 2);
        assert_eq!((e.doc.formas.len(), e.doc.ligacoes.len()), (5, 3));
        assert!(e.colar("qualquer texto", None).is_empty());
        assert!(e.colar("{\"formas\":[]}", None).is_empty());
        assert!(e.copiar(&BTreeSet::new()).is_none());
    }

    #[test]
    fn alinhar_e_espacar() {
        let mut e = editor();
        let todos = BTreeSet::from([1, 2, 3]);
        e.alinhar(&todos, Alinhar::Centro);
        let xs: BTreeSet<i64> = e.doc.formas.iter().map(|f| f.centro().0 as i64).collect();
        assert_eq!(xs.len(), 1);
        e.alinhar(&todos, Alinhar::EspacarY);
        let f = &e.doc.formas;
        let v1 = f[1].y - (f[0].y + f[0].h);
        let v2 = f[2].y - (f[1].y + f[1].h);
        assert!((v1 - v2).abs() < 1e-6);
    }

    #[test]
    fn as_raias_levam_as_formas() {
        let mut d = Documento::novo(Tipo::Raias);
        d.por_raia("A");
        d.por_raia("B");
        let a = d.por_forma(Simbolo::Processo, "a", 100.0, 70.0);
        let b = d.por_forma(Simbolo::Processo, "b", 100.0, 210.0);
        let nome = |d: &Documento, id| {
            let f = d.forma(id).unwrap();
            d.raia_da(f).map(|r| d.raias[r].nome.clone())
        };
        altura_da_raia(&mut d, 0, 200.0);
        assert_eq!(nome(&d, a).as_deref(), Some("A"));
        assert_eq!(nome(&d, b).as_deref(), Some("B"));
        mover_raia(&mut d, 1, true);
        assert_eq!(d.raias[0].nome, "B");
        assert_eq!(nome(&d, a).as_deref(), Some("A"));
        assert_eq!(nome(&d, b).as_deref(), Some("B"));
        tirar_raia(&mut d, 0);
        assert!(nome(&d, a).is_some() && nome(&d, b).is_some());
    }

    #[test]
    fn continuar_acha_lugar_livre() {
        let mut e = editor();
        let x = e.continuar(1, Simbolo::Decisao).unwrap();
        let r = e.doc.forma(x).unwrap().ret();
        assert!(e.doc.formas.iter().all(|f| f.id == x || !f.ret().cruza(&r)));
        assert!(e.doc.ligacoes.iter().any(|l| l.de == 1 && l.para == x));
    }
}
