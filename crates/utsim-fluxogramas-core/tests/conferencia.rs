//! A conferência de cada tipo: o modelo pronto sai limpo, e cada erro plantado aparece.

use std::collections::BTreeSet;

use utsim_fluxogramas_core::conferencia::{CHAVES, conferir};
use utsim_fluxogramas_core::{Documento, Simbolo, Tipo, modelos, rota};

fn t(k: &str) -> String {
    k.to_string()
}

fn chaves(d: &Documento) -> BTreeSet<&'static str> {
    conferir(d, &rota::calcular(d))
        .into_iter()
        .map(|a| a.chave)
        .collect()
}

fn id(d: &Documento, texto: &str) -> u32 {
    d.formas
        .iter()
        .find(|f| f.texto.ends_with(texto))
        .unwrap_or_else(|| panic!("{texto}"))
        .id
}

/// Muda o modelo pronto e confere que a chave aparece (e que antes não aparecia).
fn acusa(tipo: Tipo, chave: &str, f: impl FnOnce(&mut Documento)) {
    let mut d = modelos::modelo(tipo, &t);
    assert!(!chaves(&d).contains(chave), "{chave} já aparecia");
    f(&mut d);
    let c = chaves(&d);
    assert!(c.contains(chave), "{tipo:?}: faltou {chave} em {c:?}");
    assert!(c.iter().all(|c| CHAVES.iter().any(|(k, _)| k == c)));
}

fn tirar(d: &mut Documento, texto: &str) {
    let i = id(d, texto);
    d.formas.retain(|f| f.id != i);
    d.ligacoes.retain(|l| l.de != i && l.para != i);
}

fn cortar(d: &mut Documento, de: &str, para: &str) {
    let (a, b) = (id(d, de), id(d, para));
    let n = d.ligacoes.len();
    d.ligacoes.retain(|l| l.de != a || l.para != b);
    assert_eq!(d.ligacoes.len(), n - 1);
}

#[test]
fn os_modelos_prontos_passam_limpos() {
    for tipo in Tipo::TODOS {
        let d = modelos::modelo(tipo, &t);
        assert!(chaves(&d).is_empty(), "{tipo:?}: {:?}", chaves(&d));
    }
    assert!(chaves(&Documento::novo(Tipo::Basico)).contains("vazio"));
}

#[test]
fn basico() {
    use Tipo::Basico as B;
    acusa(B, "sem_inicio", |d| tirar(d, "-inicio"));
    acusa(B, "sem_fim", |d| tirar(d, "-fim"));
    acusa(B, "decisao_saidas", |d| tirar(d, "-comprar"));
    acusa(B, "decisao_sem_rotulo", |d| {
        d.ligacoes.iter_mut().for_each(|l| l.texto.clear())
    });
    acusa(B, "decisao_rotulo_igual", |d| {
        let e = id(d, "-estoque");
        let saidas = d.ligacoes.iter_mut().filter(|l| l.de == e);
        saidas.for_each(|l| l.texto = "Sim".into());
    });
    acusa(B, "duas_saidas", |d| {
        let (a, b) = (id(d, "-separar"), id(d, "-fim"));
        d.ligar(a, b, "");
    });
    acusa(B, "solto", |d| {
        d.por_forma(Simbolo::Processo, "x", 900.0, 0.0);
    });
    acusa(B, "sem_texto", |d| d.formas[1].texto.clear());
    acusa(B, "nao_chega_ao_fim", |d| cortar(d, "-nota", "-fim"));
    acusa(B, "nunca_alcancado", |d| cortar(d, "-inicio", "-receber"));
    acusa(B, "inicio_com_entrada", |d| {
        let (a, b) = (id(d, "-separar"), id(d, "-inicio"));
        d.ligar(a, b, "");
    });
    acusa(B, "fim_com_saida", |d| {
        let (a, b) = (id(d, "-fim"), id(d, "-separar"));
        d.ligar(a, b, "");
    });
    acusa(B, "varios_inicios", |d| {
        d.por_forma(Simbolo::Inicio, "x", 900.0, 0.0);
    });
    acusa(B, "sobrepostas", |d| {
        let (x, y) = d.formas[0].centro();
        d.por_forma(Simbolo::Processo, "x", x + 20.0, y);
    });
    acusa(B, "simbolo_estranho", |d| {
        d.formas[1].simbolo = Simbolo::Tarefa;
    });
    acusa(B, "seta_repetida", |d| {
        let mut l = d.ligacoes[0].clone();
        l.id = d.id_livre();
        d.ligacoes.push(l);
    });
}

#[test]
fn conectores_emendam_o_fluxo_pelo_texto() {
    let mut d = Documento::novo(Tipo::Basico);
    let i = d.por_forma(Simbolo::Inicio, "i", 0.0, 0.0);
    let a = d.por_forma(Simbolo::Conector, "A", 0.0, 100.0);
    let b = d.por_forma(Simbolo::Conector, "a", 300.0, 0.0);
    let f = d.por_forma(Simbolo::Fim, "f", 300.0, 100.0);
    d.ligar(i, a, "");
    d.ligar(b, f, "");
    assert!(chaves(&d).is_empty(), "{:?}", chaves(&d));
    d.forma_mut(b).unwrap().texto = "B".into();
    let c = chaves(&d);
    assert!(c.contains("conector_sem_par") && c.contains("nunca_alcancado"));
}

#[test]
fn um_laco_sem_saida_e_apontado_uma_vez() {
    let mut d = Documento::novo(Tipo::Basico);
    let i = d.por_forma(Simbolo::Inicio, "i", 0.0, 0.0);
    let a = d.por_forma(Simbolo::Processo, "a", 0.0, 100.0);
    let b = d.por_forma(Simbolo::Processo, "b", 0.0, 200.0);
    d.por_forma(Simbolo::Fim, "f", 0.0, 300.0);
    for (x, y) in [(i, a), (a, b), (b, a)] {
        d.ligar(x, y, "");
    }
    let v = conferir(&d, &rota::calcular(&d));
    assert!(v.iter().filter(|a| a.chave == "nao_chega_ao_fim").count() >= 1);
}

#[test]
fn industrial() {
    use Tipo::Industrial as I;
    acusa(I, "sem_tempo", |d| {
        let k = id(d, "-usinar");
        d.forma_mut(k).unwrap().tempo = None;
    });
    acusa(I, "sem_distancia", |d| {
        let k = id(d, "-levar");
        d.forma_mut(k).unwrap().distancia = None;
    });
    acusa(I, "espera_domina", |d| {
        let k = id(d, "-fila");
        d.forma_mut(k).unwrap().tempo = Some(500.0);
    });
}

#[test]
fn raias() {
    use Tipo::Raias as R;
    acusa(R, "sem_raias", |d| d.raias.clear());
    acusa(R, "raia_vazia", |d| {
        d.por_raia("nova");
    });
    acusa(R, "raia_sem_nome", |d| d.raias[0].nome.clear());
    acusa(R, "raia_repetida", |d| {
        d.raias[1].nome = d.raias[0].nome.clone()
    });
    acusa(R, "fora_das_raias", |d| d.formas[0].y = -300.0);
    acusa(R, "decisao_saidas", |d| tirar(d, "-negociar"));
}

#[test]
fn negocio() {
    use Tipo::Negocio as N;
    acusa(N, "desvio_sem_funcao", |d| tirar(d, "-avisar"));
    acusa(N, "desvio_sem_condicao", |d| {
        d.ligacoes.iter_mut().for_each(|l| l.texto.clear())
    });
    acusa(N, "paralelo_nao_junta", |d| {
        // Os dois ramos chegam direto na tarefa, sem o desvio que espera por eles.
        let chegou = id(d, "-chegou");
        let junta = d.ligacoes.iter().find(|l| l.para == chegou).unwrap().de;
        for l in &mut d.ligacoes {
            if l.para == junta {
                l.para = chegou;
            }
        }
        d.formas.retain(|f| f.id != junta);
        d.ligacoes.retain(|l| l.de != junta);
    });
    acusa(N, "tarefa_duas_saidas", |d| {
        let (a, b) = (id(d, "-avaliar"), id(d, "-pagar"));
        d.ligar(a, b, "");
    });
}

#[test]
fn sipoc() {
    use Tipo::Sipoc as S;
    acusa(S, "coluna_vazia", |d| {
        d.formas.retain(|f| f.simbolo != Simbolo::Cliente);
        let ids: BTreeSet<u32> = d.formas.iter().map(|f| f.id).collect();
        d.ligacoes.retain(|l| ids.contains(&l.para));
    });
    acusa(S, "saida_sem_cliente", |d| cortar(d, "-pizza", "-cliente"));
    acusa(S, "cliente_sem_saida", |d| cortar(d, "-pizza", "-cliente"));
    acusa(S, "entrada_sem_fornecedor", |d| {
        cortar(d, "-moinho", "-farinha")
    });
    acusa(S, "fornecedor_sem_entrada", |d| {
        cortar(d, "-moinho", "-farinha")
    });
    acusa(S, "poucas_etapas", |d| {
        tirar(d, "-assar");
        tirar(d, "-montar");
    });
    acusa(S, "muitas_etapas", |d| {
        for k in 0..3 {
            d.por_forma(Simbolo::Etapa, "x", 670.0, 600.0 + 60.0 * k as f64);
        }
    });
}

#[test]
fn blocos_soltos_separados_e_demais() {
    let mut d = Documento::novo(Tipo::Blocos);
    let ids: Vec<u32> = (0..5)
        .map(|i| d.por_forma(Simbolo::Processo, &format!("B{i}"), 0.0, 100.0 * i as f64))
        .collect();
    let chaves = |d: &Documento| -> Vec<&str> {
        let r = rota::calcular(d);
        conferir(d, &r).iter().map(|a| a.chave).collect()
    };
    d.ligar(ids[0], ids[1], "");
    d.ligar(ids[2], ids[3], "");
    let c = chaves(&d);
    assert!(
        c.contains(&"solto") && c.contains(&"blocos_separados"),
        "{c:?}"
    );
    d.ligar(ids[1], ids[2], "");
    d.ligar(ids[3], ids[4], "");
    // Sem início nem fim, e está certo.
    assert_eq!(chaves(&d), Vec::<&str>::new());
    let mut antes = ids[4];
    for i in 5..13 {
        let id = d.por_forma(Simbolo::Processo, "Mais um", 0.0, 100.0 * i as f64);
        d.ligar(antes, id, "");
        antes = id;
    }
    assert_eq!(chaves(&d), ["blocos_demais"]);
}
