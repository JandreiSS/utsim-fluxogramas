//! A conferência: o que está errado ou faltando no desenho, por tipo. Cada achado tem uma
//! chave; a tela mostra `conf-<chave>` (o problema) e `conf-<chave>-fazer` (o que fazer).

use std::collections::{BTreeMap, BTreeSet};

use crate::formato::{Documento, Forma, Ligacao, Simbolo, Tipo};
use crate::rota::{self, Rota};

/// O quanto pesa, do mais grave ao mais leve.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Peso {
    /// O fluxo está errado.
    Erro,
    /// Provavelmente está errado ou incompleto.
    Aviso,
    /// Pode ficar melhor.
    Dica,
}

/// Onde está o problema.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Alvo {
    Forma(u32),
    Ligacao(u32),
    Raia(u32),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Achado {
    pub peso: Peso,
    pub chave: &'static str,
    pub alvo: Option<Alvo>,
    /// O texto da forma, da seta ou da raia, para dizer qual é.
    pub nome: String,
    /// Uma quantidade, quando a frase usa.
    pub n: usize,
}

/// Todas as chaves possíveis e o peso de cada uma (os testes conferem os textos).
pub const CHAVES: [(&str, Peso); 40] = [
    ("vazio", Peso::Dica),
    ("sem_inicio", Peso::Erro),
    ("varios_inicios", Peso::Aviso),
    ("sem_fim", Peso::Erro),
    ("solto", Peso::Erro),
    ("sem_texto", Peso::Aviso),
    ("inicio_com_entrada", Peso::Erro),
    ("fim_com_saida", Peso::Erro),
    ("nao_chega_ao_fim", Peso::Erro),
    ("nunca_alcancado", Peso::Erro),
    ("sobrepostas", Peso::Aviso),
    ("seta_presa", Peso::Aviso),
    ("seta_repetida", Peso::Aviso),
    ("decisao_saidas", Peso::Erro),
    ("decisao_sem_rotulo", Peso::Aviso),
    ("decisao_rotulo_igual", Peso::Aviso),
    ("duas_saidas", Peso::Aviso),
    ("conector_sem_par", Peso::Erro),
    ("sem_tempo", Peso::Aviso),
    ("sem_distancia", Peso::Aviso),
    ("espera_domina", Peso::Dica),
    ("sem_raias", Peso::Erro),
    ("fora_das_raias", Peso::Erro),
    ("raia_vazia", Peso::Aviso),
    ("raia_sem_nome", Peso::Aviso),
    ("raia_repetida", Peso::Aviso),
    ("desvio_sem_funcao", Peso::Aviso),
    ("desvio_sem_condicao", Peso::Aviso),
    ("paralelo_nao_junta", Peso::Aviso),
    ("tarefa_duas_saidas", Peso::Aviso),
    ("coluna_vazia", Peso::Erro),
    ("poucas_etapas", Peso::Dica),
    ("muitas_etapas", Peso::Aviso),
    ("entrada_sem_fornecedor", Peso::Aviso),
    ("fornecedor_sem_entrada", Peso::Aviso),
    ("saida_sem_cliente", Peso::Aviso),
    ("cliente_sem_saida", Peso::Aviso),
    ("simbolo_estranho", Peso::Aviso),
    ("blocos_demais", Peso::Dica),
    ("blocos_separados", Peso::Aviso),
];

fn peso(chave: &str) -> Peso {
    CHAVES
        .iter()
        .find(|(c, _)| *c == chave)
        .map_or(Peso::Aviso, |(_, p)| *p)
}

struct Lista(Vec<Achado>);

impl Lista {
    fn por(&mut self, chave: &'static str, alvo: Option<Alvo>, nome: &str, n: usize) {
        self.0.push(Achado {
            peso: peso(chave),
            chave,
            alvo,
            nome: nome.trim().to_string(),
            n,
        });
    }

    fn forma(&mut self, chave: &'static str, f: &Forma) {
        self.por(chave, Some(Alvo::Forma(f.id)), &f.texto, 0);
    }
}

/// O fluxo sem as observações, com os conectores de mesmo texto emendados.
struct Fluxo<'a> {
    passos: Vec<&'a Forma>,
    sai: BTreeMap<u32, Vec<&'a Ligacao>>,
    entra: BTreeMap<u32, Vec<&'a Ligacao>>,
    /// Do conector que recebe para os que continuam.
    salto: Vec<(u32, u32)>,
}

impl<'a> Fluxo<'a> {
    fn de(doc: &'a Documento) -> Fluxo<'a> {
        let passos: Vec<&Forma> = doc
            .formas
            .iter()
            .filter(|f| f.simbolo != Simbolo::Nota)
            .collect();
        let ids: BTreeSet<u32> = passos.iter().map(|f| f.id).collect();
        let (mut sai, mut entra) = (BTreeMap::new(), BTreeMap::new());
        for l in &doc.ligacoes {
            if ids.contains(&l.de) && ids.contains(&l.para) {
                sai.entry(l.de).or_insert_with(Vec::new).push(l);
                entra.entry(l.para).or_insert_with(Vec::new).push(l);
            }
        }
        let mut f = Fluxo {
            passos,
            sai,
            entra,
            salto: Vec::new(),
        };
        let conectores: Vec<&Forma> = f
            .passos
            .iter()
            .copied()
            .filter(|p| p.simbolo == Simbolo::Conector && !p.texto.trim().is_empty())
            .collect();
        for a in &conectores {
            for b in &conectores {
                if a.id != b.id
                    && a.texto.trim().eq_ignore_ascii_case(b.texto.trim())
                    && f.n_sai(a.id) == 0
                    && f.n_entra(b.id) == 0
                {
                    f.salto.push((a.id, b.id));
                }
            }
        }
        f
    }

    fn n_sai(&self, id: u32) -> usize {
        self.sai.get(&id).map_or(0, Vec::len)
    }

    fn n_entra(&self, id: u32) -> usize {
        self.entra.get(&id).map_or(0, Vec::len)
    }

    /// Quem se alcança a partir de `de`, para a frente ou para trás.
    fn alcanca(&self, de: impl Iterator<Item = u32>, frente: bool) -> BTreeSet<u32> {
        let mut visto: BTreeSet<u32> = de.collect();
        let mut fila: Vec<u32> = visto.iter().copied().collect();
        while let Some(v) = fila.pop() {
            let ligs = if frente { &self.sai } else { &self.entra };
            let por_seta = ligs
                .get(&v)
                .into_iter()
                .flatten()
                .map(|l| if frente { l.para } else { l.de });
            let por_salto = self.salto.iter().filter_map(|&(a, b)| match frente {
                true if a == v => Some(b),
                false if b == v => Some(a),
                _ => None,
            });
            for w in por_seta.chain(por_salto).collect::<Vec<_>>() {
                if visto.insert(w) {
                    fila.push(w);
                }
            }
        }
        visto
    }
}

/// Confere o desenho. Os mais graves vêm primeiro.
pub fn conferir(doc: &Documento, rotas: &[Rota]) -> Vec<Achado> {
    let mut l = Lista(Vec::new());
    let fluxo = Fluxo::de(doc);
    if fluxo.passos.is_empty() {
        l.por("vazio", None, "", 0);
        return l.0;
    }
    comuns(doc, rotas, &fluxo, &mut l);
    if doc.tipo == Tipo::Sipoc {
        sipoc(doc, &fluxo, &mut l);
    } else if doc.tipo == Tipo::Blocos {
        blocos(&fluxo, &mut l);
    } else {
        caminhos(&fluxo, &mut l);
        match doc.tipo {
            Tipo::Industrial => industrial(doc, &fluxo, &mut l),
            Tipo::Negocio => negocio(&fluxo, &mut l),
            _ => decisoes(&fluxo, &mut l),
        }
        if doc.tipo == Tipo::Raias || !doc.raias.is_empty() {
            raias(doc, &fluxo, &mut l);
        }
    }
    l.0.sort_by_key(|a| a.peso);
    l.0
}

fn comuns(doc: &Documento, rotas: &[Rota], fluxo: &Fluxo<'_>, l: &mut Lista) {
    for f in &fluxo.passos {
        let dispensa = f.simbolo.e_evento() || f.simbolo.e_desvio();
        if f.texto.trim().is_empty() && !dispensa {
            l.forma("sem_texto", f);
        }
        if !doc.tipo.simbolos().contains(&f.simbolo) {
            l.forma("simbolo_estranho", f);
        }
    }
    for (i, a) in doc.formas.iter().enumerate() {
        let ra = a.ret().crescer(-2.0);
        if let Some(b) = doc.formas[i + 1..].iter().find(|b| ra.cruza(&b.ret())) {
            l.por("sobrepostas", Some(Alvo::Forma(b.id)), &b.texto, 0);
        }
    }
    let nome = |id: u32| doc.forma(id).map_or(String::new(), |f| f.texto.clone());
    let mut vistas = BTreeSet::new();
    for x in &doc.ligacoes {
        if !vistas.insert((x.de, x.para)) {
            l.por("seta_repetida", Some(Alvo::Ligacao(x.id)), &nome(x.de), 0);
        }
    }
    let atravessa = rota::atravessadas(doc, rotas);
    for r in rotas {
        if !r.livre || atravessa.iter().any(|(id, _)| *id == r.id) {
            let de = doc.ligacao(r.id).map_or(0, |x| x.de);
            l.por("seta_presa", Some(Alvo::Ligacao(r.id)), &nome(de), 0);
        }
    }
}

fn caminhos(fluxo: &Fluxo<'_>, l: &mut Lista) {
    let de = |q: fn(Simbolo) -> bool| {
        fluxo
            .passos
            .iter()
            .filter(move |f| q(f.simbolo))
            .map(|f| f.id)
    };
    let inicios = de(Simbolo::e_inicio).count();
    let fins = de(Simbolo::e_fim).count();
    if inicios == 0 {
        l.por("sem_inicio", None, "", 0);
    } else if inicios > 1 {
        l.por("varios_inicios", None, "", inicios);
    }
    if fins == 0 {
        l.por("sem_fim", None, "", 0);
    }
    let do_inicio = fluxo.alcanca(de(Simbolo::e_inicio), true);
    let ao_fim = fluxo.alcanca(de(Simbolo::e_fim), false);
    for f in &fluxo.passos {
        let emendado = fluxo.salto.iter().any(|&(a, b)| a == f.id || b == f.id);
        let (sai, entra) = (fluxo.n_sai(f.id), fluxo.n_entra(f.id));
        if sai + entra == 0 && !emendado {
            if fluxo.passos.len() > 1 {
                l.forma("solto", f);
            }
            continue;
        }
        if f.simbolo.e_inicio() && entra > 0 {
            l.forma("inicio_com_entrada", f);
        }
        if f.simbolo.e_fim() && sai > 0 {
            l.forma("fim_com_saida", f);
        }
        if inicios > 0 && !do_inicio.contains(&f.id) {
            l.forma("nunca_alcancado", f);
        }
        // Sem nenhum fim, o "sem fim" já diz tudo; senão cada beco aparece uma vez.
        if fins > 0 && !ao_fim.contains(&f.id) {
            let sem_saida = sai == 0 && !fluxo.salto.iter().any(|&(a, _)| a == f.id);
            let segue_ruim = fluxo
                .sai
                .get(&f.id)
                .into_iter()
                .flatten()
                .any(|x| fluxo.n_sai(x.para) == 0);
            // Um laço fechado não tem beco: aponta o primeiro passo dele.
            let laco = !sem_saida
                && !segue_ruim
                && !fluxo
                    .alcanca(std::iter::once(f.id), true)
                    .iter()
                    .any(|id| fluxo.n_sai(*id) == 0 || *id < f.id);
            if sem_saida || laco {
                l.forma("nao_chega_ao_fim", f);
            }
        }
    }
}

fn rotulos(f: &Forma, saidas: &[&Ligacao], sem: &'static str, l: &mut Lista) {
    let vazios = saidas.iter().filter(|x| x.texto.trim().is_empty()).count();
    if vazios > 0 {
        l.por(sem, Some(Alvo::Forma(f.id)), &f.texto, vazios);
    }
    let mut vistos = BTreeSet::new();
    let repete = saidas
        .iter()
        .map(|x| x.texto.trim().to_lowercase())
        .filter(|t| !t.is_empty())
        .any(|t| !vistos.insert(t));
    if repete {
        l.forma("decisao_rotulo_igual", f);
    }
}

fn decisoes(fluxo: &Fluxo<'_>, l: &mut Lista) {
    for f in &fluxo.passos {
        let sai = fluxo.n_sai(f.id);
        match f.simbolo {
            Simbolo::Decisao => {
                if sai < 2 {
                    l.por("decisao_saidas", Some(Alvo::Forma(f.id)), &f.texto, sai);
                } else {
                    rotulos(f, &fluxo.sai[&f.id], "decisao_sem_rotulo", l);
                }
            }
            Simbolo::Conector => {
                let passa = sai > 0 && fluxo.n_entra(f.id) > 0;
                let par = fluxo.salto.iter().any(|&(a, b)| a == f.id || b == f.id);
                if !passa && !par && sai + fluxo.n_entra(f.id) > 0 {
                    l.forma("conector_sem_par", f);
                }
            }
            _ if sai > 1 => l.por("duas_saidas", Some(Alvo::Forma(f.id)), &f.texto, sai),
            _ => {}
        }
    }
}

/// A visão geral não pede início nem fim: basta que tudo se ligue e caiba numa olhada.
fn blocos(fluxo: &Fluxo<'_>, l: &mut Lista) {
    let n = fluxo.passos.len();
    if n > 12 {
        l.por("blocos_demais", None, "", n);
    }
    let mut visto = BTreeSet::new();
    let mut partes = 0;
    for f in &fluxo.passos {
        if n > 1 && fluxo.n_sai(f.id) + fluxo.n_entra(f.id) == 0 {
            l.forma("solto", f);
            continue;
        }
        if !visto.insert(f.id) {
            continue;
        }
        partes += 1;
        let mut fila = vec![f.id];
        while let Some(v) = fila.pop() {
            let frente = fluxo.sai.get(&v).into_iter().flatten().map(|x| x.para);
            let tras = fluxo.entra.get(&v).into_iter().flatten().map(|x| x.de);
            for w in frente.chain(tras) {
                if visto.insert(w) {
                    fila.push(w);
                }
            }
        }
    }
    if partes > 1 {
        l.por("blocos_separados", None, "", partes);
    }
}

fn industrial(doc: &Documento, fluxo: &Fluxo<'_>, l: &mut Lista) {
    for f in &fluxo.passos {
        if f.simbolo.industrial() && f.simbolo != Simbolo::Armazenagem && f.tempo.is_none() {
            l.forma("sem_tempo", f);
        }
        if f.simbolo == Simbolo::Transporte && f.distancia.is_none() {
            l.forma("sem_distancia", f);
        }
    }
    let c = crate::carta::carta(doc);
    let parado: f64 = c
        .totais
        .iter()
        .filter(|t| matches!(t.simbolo, Simbolo::Espera | Simbolo::Armazenagem))
        .map(|t| t.tempo)
        .sum();
    if c.tempo > 0.0 && parado > c.tempo / 2.0 {
        let pct = (100.0 * parado / c.tempo).round() as usize;
        l.por("espera_domina", None, "", pct);
    }
}

fn negocio(fluxo: &Fluxo<'_>, l: &mut Lista) {
    let (mut abre, mut junta) = (Vec::new(), 0);
    for f in &fluxo.passos {
        let (sai, entra) = (fluxo.n_sai(f.id), fluxo.n_entra(f.id));
        if f.simbolo.e_desvio() {
            if sai + entra > 0 && sai < 2 && entra < 2 {
                l.forma("desvio_sem_funcao", f);
            }
            if f.simbolo == Simbolo::DesvioParalelo {
                if sai > 1 {
                    abre.push(*f);
                }
                junta += usize::from(entra > 1);
            } else if sai > 1 {
                rotulos(f, &fluxo.sai[&f.id], "desvio_sem_condicao", l);
            }
        } else if sai > 1 {
            l.por("tarefa_duas_saidas", Some(Alvo::Forma(f.id)), &f.texto, sai);
        }
    }
    for f in abre.iter().skip(junta) {
        l.forma("paralelo_nao_junta", f);
    }
}

fn raias(doc: &Documento, fluxo: &Fluxo<'_>, l: &mut Lista) {
    if doc.raias.is_empty() {
        l.por("sem_raias", None, "", 0);
        return;
    }
    let mut cheias = BTreeSet::new();
    for f in &fluxo.passos {
        match doc.raia_da(f) {
            Some(r) => {
                cheias.insert(r);
            }
            None => l.forma("fora_das_raias", f),
        }
    }
    let mut nomes = BTreeSet::new();
    for (i, r) in doc.raias.iter().enumerate() {
        let alvo = Some(Alvo::Raia(r.id));
        if r.nome.trim().is_empty() {
            l.por("raia_sem_nome", alvo, "", i + 1);
        } else if !nomes.insert(r.nome.trim().to_lowercase()) {
            l.por("raia_repetida", alvo, &r.nome, 0);
        }
        if !cheias.contains(&i) {
            l.por("raia_vazia", alvo, &r.nome, 0);
        }
    }
}

fn sipoc(doc: &Documento, fluxo: &Fluxo<'_>, l: &mut Lista) {
    use Simbolo::*;
    let conta = |s: Simbolo| fluxo.passos.iter().filter(|f| f.simbolo == s).count();
    for s in Simbolo::COLUNAS {
        if conta(s) == 0 {
            l.por("coluna_vazia", None, s.chave(), 0);
        }
    }
    let etapas = conta(Etapa);
    if (1..4).contains(&etapas) {
        l.por("poucas_etapas", None, "", etapas);
    }
    if etapas > 7 {
        l.por("muitas_etapas", None, "", etapas);
    }
    let vizinho = |f: &Forma, s: Simbolo| {
        doc.ligacoes.iter().any(|x| {
            let outro = match (x.de == f.id, x.para == f.id) {
                (true, _) => x.para,
                (_, true) => x.de,
                _ => return false,
            };
            doc.forma(outro).is_some_and(|o| o.simbolo == s)
        })
    };
    for f in &fluxo.passos {
        let (falta, chave) = match f.simbolo {
            Entrada => (Fornecedor, "entrada_sem_fornecedor"),
            Fornecedor => (Entrada, "fornecedor_sem_entrada"),
            Saida => (Cliente, "saida_sem_cliente"),
            Cliente => (Saida, "cliente_sem_saida"),
            _ => continue,
        };
        if !vizinho(f, falta) {
            l.forma(chave, f);
        }
    }
}
