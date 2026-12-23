//! De um modelo do UTSim (`.ron`) para um fluxograma que se pode editar. A `utsim-diagram`
//! lê o modelo e dá os passos, os símbolos, os tempos, os transportes e as raias; aqui eles
//! viram formas e setas do tipo escolhido, já arrumadas.

use std::collections::BTreeMap;
use std::path::Path;

use utsim_diagram::graph::NodeKind;
use utsim_diagram::{FlowGraph, Options, Symbol};
use utsim_model::Model;

use crate::arrumar;
use crate::forma;
use crate::formato::{Documento, ErroArquivo, Simbolo, Tipo};
use crate::mapa::{self, Mapa};
use crate::{P, Traduz};

/// Um passo tirado do modelo, antes de virar forma.
struct Passo {
    nome: String,
    simbolo: Symbol,
    raia: String,
    tempo: Option<f64>,
    distancia: Option<f64>,
}

struct Seta {
    de: usize,
    para: usize,
    texto: String,
}

/// "caixa_do_gerente" vira "Caixa do gerente".
fn legivel(nome: &str) -> String {
    let s = nome.replace('_', " ");
    let s = s.trim();
    let mut c = s.chars();
    match c.next() {
        Some(p) => p.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

fn arredondar(v: Option<f64>) -> Option<f64> {
    v.filter(|x| x.is_finite() && *x >= 0.0)
        .map(|x| (x * 100.0).round() / 100.0)
}

/// Lê o modelo e monta o fluxograma do tipo pedido.
pub fn importar(caminho: &Path, tipo: Tipo, t: Traduz<'_>) -> Result<Documento, ErroArquivo> {
    let model = Model::load(caminho).map_err(|e| ErroArquivo::Conteudo(e.to_string()))?;
    let mut d = do_modelo(&model, tipo, t);
    if d.nome.trim().is_empty()
        && let Some(s) = caminho.file_stem()
    {
        d.nome = legivel(&s.to_string_lossy());
    }
    Ok(d)
}

pub fn do_modelo(model: &Model, tipo: Tipo, t: Traduz<'_>) -> Documento {
    let g = utsim_diagram::flowchart(model, &Options::default());
    let mut d = Documento::novo(tipo);
    d.nome = g.name.trim().to_string();
    // O modelo não diz a unidade: a pessoa escreve a dela.
    d.unidade_tempo = t("imp-unidade_tempo");
    d.unidade_distancia = t("imp-unidade_distancia");
    if tipo == Tipo::Sipoc {
        sipoc(&g, &mut d, t);
    } else {
        fluxo(model, &g, &mut d, t);
    }
    arrumar::arrumar(&mut d);
    if tipo == Tipo::Industrial {
        d.mapa = planta(model);
        mapa::casar_nomes(&mut d);
    }
    d
}

/// A planta do modelo: cada objeto no lugar dele.
fn planta(model: &Model) -> Mapa {
    let objetos: Vec<(String, P)> = model
        .objects
        .iter()
        .map(|o| (legivel(&o.name), (o.position[0], o.position[1])))
        .collect();
    mapa::do_modelo(&objetos)
}

/// Lê só a planta de um modelo, para um desenho que já existe.
pub fn importar_planta(caminho: &Path) -> Result<Mapa, ErroArquivo> {
    let model = Model::load(caminho).map_err(|e| ErroArquivo::Conteudo(e.to_string()))?;
    Ok(planta(&model))
}

fn fluxo(model: &Model, g: &FlowGraph, d: &mut Documento, t: Traduz<'_>) {
    // As raias dão um passo por nó, na mesma ordem, e depois um por transporte, na ordem
    // das ligações.
    let areas = utsim_diagram::areas(model, &BTreeMap::new());
    let raias = utsim_diagram::raias::montar(g, &areas);
    let raia = |i: usize| {
        let p = raias.passos.get(i);
        p.and_then(|p| raias.raias.get(p.raia))
            .cloned()
            .unwrap_or_default()
    };
    let mut passos: Vec<Passo> = g
        .nodes
        .iter()
        .enumerate()
        .map(|(i, n)| Passo {
            nome: legivel(&n.name),
            simbolo: n.symbol,
            raia: raia(i),
            tempo: arredondar(n.time),
            distancia: None,
        })
        .collect();
    let mut setas = Vec::new();
    for e in &g.edges {
        let texto = e.label.clone().unwrap_or_default();
        match (&e.transport, e.rework) {
            (Some(tr), false) => {
                let k = passos.len();
                passos.push(Passo {
                    nome: t("imp-levar").replace("%", &legivel(&g.nodes[e.to].name)),
                    simbolo: Symbol::Transporte,
                    raia: raia(k),
                    tempo: arredondar(tr.time),
                    distancia: arredondar(tr.distance),
                });
                setas.push(Seta {
                    de: e.from,
                    para: k,
                    texto,
                });
                setas.push(Seta {
                    de: k,
                    para: e.to,
                    texto: String::new(),
                });
            }
            _ => setas.push(Seta {
                de: e.from,
                para: e.to,
                texto,
            }),
        }
    }
    let mut centro_raia: BTreeMap<String, f64> = BTreeMap::new();
    if d.tipo == Tipo::Raias {
        for p in &passos {
            if !centro_raia.contains_key(&p.raia) {
                d.por_raia(&p.raia);
                let (a, b) = d.faixa(d.raias.len() - 1);
                centro_raia.insert(p.raia.clone(), (a + b) / 2.0);
            }
        }
    }
    let y = |p: &Passo| centro_raia.get(&p.raia).copied().unwrap_or(0.0);
    let ids: Vec<u32> = passos
        .iter()
        .map(|p| {
            let id = d.por_forma(simbolo(d.tipo, p.simbolo), &p.nome, 0.0, y(p));
            if let Some(f) = d.forma_mut(id) {
                (f.tempo, f.distancia) = (p.tempo, p.distancia);
                forma::ajustar(f);
                f.centrar(0.0, y(p));
            }
            id
        })
        .collect();
    // Fora da carta de processo, um passo com mais de uma saída ganha a decisão que escolhe.
    let escolha = match d.tipo {
        Tipo::Basico | Tipo::Raias => Some(Simbolo::Decisao),
        Tipo::Negocio => Some(Simbolo::DesvioExclusivo),
        _ => None,
    };
    let mut sai_de = ids.clone();
    if let Some(s) = escolha {
        for (i, p) in passos.iter().enumerate() {
            if setas.iter().filter(|s| s.de == i).count() > 1 {
                let id = d.por_forma(s, &t("imp-para_onde"), 0.0, y(p));
                d.ligar(ids[i], id, "");
                sai_de[i] = id;
            }
        }
    }
    for s in &setas {
        d.ligar(sai_de[s.de], ids[s.para], &s.texto);
    }
}

fn simbolo(tipo: Tipo, s: Symbol) -> Simbolo {
    match (tipo, s) {
        (Tipo::Blocos, _) => Simbolo::Processo,
        (Tipo::Negocio, Symbol::Inicio) => Simbolo::EventoInicio,
        (Tipo::Negocio, Symbol::Fim) => Simbolo::EventoFim,
        (Tipo::Negocio, _) => Simbolo::Tarefa,
        (_, Symbol::Inicio) => Simbolo::Inicio,
        (_, Symbol::Fim) => Simbolo::Fim,
        (Tipo::Industrial, Symbol::Operacao) => Simbolo::Operacao,
        (Tipo::Industrial, Symbol::Transporte) => Simbolo::Transporte,
        (Tipo::Industrial, Symbol::Inspecao) => Simbolo::Inspecao,
        (Tipo::Industrial, Symbol::Espera) => Simbolo::Espera,
        (Tipo::Industrial, Symbol::Armazenagem) => Simbolo::Armazenagem,
        _ => Simbolo::Processo,
    }
}

fn sipoc(g: &FlowGraph, d: &mut Documento, t: Traduz<'_>) {
    let de = |k: &str, n: &str| t(k).replace("%", &legivel(n));
    let mut y = 100.0;
    let mut por = |d: &mut Documento, s: Simbolo, texto: &str| {
        y += 1.0;
        d.por_forma(s, texto, 0.0, y)
    };
    let (mut entradas, mut saidas) = (Vec::new(), Vec::new());
    for n in &g.nodes {
        match n.kind {
            NodeKind::Source => {
                let f = por(d, Simbolo::Fornecedor, &legivel(&n.name));
                let e = por(d, Simbolo::Entrada, &de("imp-itens_de", &n.name));
                d.ligar(f, e, "");
                entradas.push(e);
            }
            NodeKind::Sink => {
                let s = por(d, Simbolo::Saida, &de("imp-itens_para", &n.name));
                let c = por(d, Simbolo::Cliente, &legivel(&n.name));
                d.ligar(s, c, "");
                saidas.push(s);
            }
            _ => {}
        }
    }
    let mut antes = None;
    let mut primeira = None;
    for i in utsim_diagram::carta::main_path(g) {
        let n = &g.nodes[i];
        if !matches!(n.symbol, Symbol::Operacao | Symbol::Inspecao) {
            continue;
        }
        let id = por(d, Simbolo::Etapa, &legivel(&n.name));
        primeira.get_or_insert(id);
        if let Some(a) = antes.replace(id) {
            d.ligar(a, id, "");
        }
    }
    if let (Some(p), Some(u)) = (primeira, antes) {
        for e in entradas {
            d.ligar(e, p, "");
        }
        for s in saidas {
            d.ligar(u, s, "");
        }
    }
}
