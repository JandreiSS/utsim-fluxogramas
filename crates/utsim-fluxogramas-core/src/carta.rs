//! A carta de processo do fluxograma industrial: os passos do caminho principal, em ordem,
//! e os totais por símbolo, de tempo e de distância.

use std::collections::BTreeSet;

use crate::formato::{Documento, Forma, Simbolo};

/// Os símbolos da carta, na ordem de costume.
pub const SIMBOLOS: [Simbolo; 5] = [
    Simbolo::Operacao,
    Simbolo::Transporte,
    Simbolo::Inspecao,
    Simbolo::Espera,
    Simbolo::Armazenagem,
];

#[derive(Clone, Debug, PartialEq)]
pub struct Total {
    pub simbolo: Simbolo,
    pub passos: usize,
    pub tempo: f64,
    pub distancia: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Carta {
    /// Os ids dos passos do caminho principal, em ordem.
    pub passos: Vec<u32>,
    pub totais: Vec<Total>,
    pub tempo: f64,
    pub distancia: f64,
    /// Passos do caminho sem tempo: o total é um mínimo.
    pub sem_tempo: usize,
    /// Passos com símbolo da carta que ficam fora do caminho principal (ramos).
    pub fora: usize,
}

impl Carta {
    /// A parte do tempo que é operação, de 0 a 1.
    pub fn valor(&self) -> Option<f64> {
        (self.tempo > 0.0).then(|| self.totais[0].tempo / self.tempo)
    }
}

/// O caminho principal: do início, sempre pela primeira seta que não volta.
fn caminho(doc: &Documento) -> Vec<u32> {
    let chega: BTreeSet<u32> = doc.ligacoes.iter().map(|l| l.para).collect();
    let passo = |f: &&Forma| f.simbolo != Simbolo::Nota;
    let inicio = doc
        .formas
        .iter()
        .filter(passo)
        .find(|f| f.simbolo.e_inicio())
        .or_else(|| {
            doc.formas
                .iter()
                .filter(passo)
                .find(|f| !chega.contains(&f.id))
        })
        .or_else(|| doc.formas.iter().find(passo));
    let mut v = Vec::new();
    let mut vistos = BTreeSet::new();
    let mut agora = inicio.map(|f| f.id);
    while let Some(id) = agora {
        vistos.insert(id);
        v.push(id);
        agora = doc
            .ligacoes
            .iter()
            .filter(|l| l.de == id && !vistos.contains(&l.para))
            .find(|l| doc.forma(l.para).as_ref().is_some_and(passo))
            .map(|l| l.para);
    }
    v
}

pub fn carta(doc: &Documento) -> Carta {
    let passos = caminho(doc);
    let no_caminho: Vec<&Forma> = passos
        .iter()
        .filter_map(|id| doc.forma(*id))
        .filter(|f| f.simbolo.industrial())
        .collect();
    let totais: Vec<Total> = SIMBOLOS
        .into_iter()
        .map(|simbolo| {
            let destes = || no_caminho.iter().filter(move |f| f.simbolo == simbolo);
            Total {
                simbolo,
                passos: destes().count(),
                tempo: destes().filter_map(|f| f.tempo).sum(),
                distancia: destes().filter_map(|f| f.distancia).sum(),
            }
        })
        .collect();
    let todos = doc.formas.iter().filter(|f| f.simbolo.industrial()).count();
    Carta {
        tempo: totais.iter().map(|t| t.tempo).sum(),
        distancia: totais.iter().map(|t| t.distancia).sum(),
        sem_tempo: no_caminho.iter().filter(|f| f.tempo.is_none()).count(),
        fora: todos - no_caminho.len(),
        passos,
        totais,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::Tipo;

    #[test]
    fn soma_o_caminho_e_nao_se_perde_no_retrabalho() {
        let mut d = Documento::novo(Tipo::Industrial);
        let i = d.por_forma(Simbolo::Inicio, "i", 0.0, 0.0);
        let a = d.por_forma(Simbolo::Operacao, "a", 0.0, 100.0);
        let b = d.por_forma(Simbolo::Transporte, "b", 0.0, 200.0);
        let c = d.por_forma(Simbolo::Operacao, "ramo", 300.0, 200.0);
        for (x, y) in [(i, a), (a, b), (b, a), (a, c)] {
            d.ligar(x, y, "");
        }
        d.forma_mut(a).unwrap().tempo = Some(6.0);
        d.forma_mut(b).unwrap().tempo = Some(2.0);
        d.forma_mut(b).unwrap().distancia = Some(30.0);
        let k = carta(&d);
        assert_eq!(k.passos, [i, a, b]);
        assert_eq!(
            (k.tempo, k.distancia, k.fora, k.sem_tempo),
            (8.0, 30.0, 1, 0)
        );
        assert_eq!(k.valor(), Some(0.75));
        assert!(carta(&Documento::novo(Tipo::Industrial)).passos.is_empty());
    }
}
