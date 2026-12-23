//! O relatório de cada tipo: as tabelas certas, o que elas dizem e as folhas dentro da margem.

use utsim_fluxogramas_core::desenho::{self, Traco};
use utsim_fluxogramas_core::folhas::{MARGEM, Pagina};
use utsim_fluxogramas_core::modelos::{self, Comeco};
use utsim_fluxogramas_core::relatorio::{self, Achado, Tabela};
use utsim_fluxogramas_core::vertical::Pedido;
use utsim_fluxogramas_core::{Documento, Simbolo, Tipo, planilha, rota};

fn t(k: &str) -> String {
    k.to_string()
}

fn pedido(doc: &Documento) -> Pedido<'_> {
    Pedido {
        doc,
        outro: None,
        decimal: ',',
        t: &t,
    }
}

fn tabela(d: &Documento, titulo: &str) -> Tabela {
    let v = relatorio::tabelas(&pedido(d), &[]);
    let nomes: Vec<String> = v.iter().map(|x| x.titulo.clone()).collect();
    v.into_iter()
        .find(|x| x.titulo == titulo)
        .unwrap_or_else(|| panic!("{titulo} em {nomes:?}"))
}

fn dentro(paginas: &[Pagina], nome: &str) {
    for (i, p) in paginas.iter().enumerate() {
        let r = desenho::limites(&p.tracos).unwrap();
        assert!(r.x0 + 20.0 >= MARGEM - 3.0, "{nome} {i}: {r:?}");
        assert!(
            r.x1 - 20.0 <= p.largura - MARGEM + 12.0,
            "{nome} {i}: {r:?}"
        );
        assert!(r.y1 - 20.0 <= p.altura - MARGEM + 6.0, "{nome} {i}: {r:?}");
    }
}

#[test]
fn cada_modelo_tem_o_seu_relatorio() {
    let achado = [Achado {
        peso: "Aviso".into(),
        problema: "Um problema".into(),
        fazer: "O que fazer".into(),
    }];
    for c in Comeco::todos() {
        let d = c.modelo(&t);
        let p = pedido(&d);
        let f = relatorio::folhas(&p, &rota::calcular(&d), &achado);
        assert!((1..=4).contains(&f.len()), "{c:?}: {}", f.len());
        dentro(&f, c.chave());
        let textos: Vec<&str> = (f.iter().flat_map(|p| &p.tracos))
            .filter_map(|x| match x {
                Traco::Texto { texto, .. } => Some(texto.as_str()),
                _ => None,
            })
            .collect();
        for x in ["prop-desenho", "conf-titulo", "Um problema"] {
            assert!(textos.contains(&x), "{c:?} sem {x}");
        }
        let v = relatorio::tabelas(&p, &achado);
        for x in &v {
            assert!(x.corpo.iter().all(|l| l.len() == x.colunas.len()));
        }
        let x = planilha::relatorio(&d.nome, &v).unwrap();
        assert!(x.starts_with(b"PK"));
    }
}

#[test]
fn o_basico_mostra_decisoes_caminhos_e_voltas() {
    let d = modelos::modelo(Tipo::Basico, &t);
    assert_eq!(tabela(&d, "rel-passos").corpo.len(), 7);
    let x = tabela(&d, "rel-decisoes").corpo;
    assert_eq!((x.len(), x[0][1].as_str()), (1, "2"));
    assert_eq!(x[0][2].lines().count(), 2);
    // Comprar o que falta volta: só um caminho chega ao fim sem repetir passo.
    let c = tabela(&d, "rel-caminhos").corpo;
    assert_eq!(c.len(), 1, "{c:?}");
    assert_eq!(c[0][2], "6");
    assert_eq!(tabela(&d, "rel-voltas").corpo.len(), 1);
}

/// Vinte decisões em sequência têm um milhão de caminhos: a tabela para no limite.
#[test]
fn caminhos_demais_param_no_limite() {
    let mut d = Documento::novo(Tipo::Basico);
    let ini = d.por_forma(Simbolo::Inicio, "i", 0.0, 0.0);
    let mut antes = ini;
    for i in 0..20 {
        let y = 300.0 * i as f64;
        let q = d.por_forma(Simbolo::Decisao, "?", 0.0, y);
        let a = d.por_forma(Simbolo::Processo, "a", 0.0, y + 100.0);
        let b = d.por_forma(Simbolo::Processo, "b", 300.0, y + 100.0);
        let j = d.por_forma(Simbolo::Processo, "j", 0.0, y + 200.0);
        for (x, z) in [(antes, q), (q, a), (q, b), (a, j), (b, j)] {
            d.ligar(x, z, "");
        }
        antes = j;
    }
    let fim = d.por_forma(Simbolo::Fim, "f", 0.0, 9000.0);
    d.ligar(antes, fim, "");
    let x = tabela(&d, "rel-caminhos");
    assert_eq!(x.corpo.len(), 40);
    assert_eq!(x.nota, "rel-caminhos_mais");
    // Um desenho comprido sai em pedaços que se leem, cada um na sua folha.
    let f = relatorio::folhas(&pedido(&d), &rota::calcular(&d), &[]);
    assert!(f.len() > 6, "{}", f.len());
    dentro(&f, "comprido");
}

#[test]
fn as_raias_mostram_quem_faz_e_as_trocas() {
    let d = modelos::modelo(Tipo::Raias, &t);
    let x = tabela(&d, "rel-responsaveis").corpo;
    assert_eq!(x.len(), 4);
    let passos: usize = x.iter().map(|l| l[1].parse::<usize>().unwrap()).sum();
    assert_eq!(passos, 9);
    let trocas = tabela(&d, "rel-trocas").corpo;
    // Cliente a vendas, vendas a produção, produção a expedição e expedição a cliente.
    assert_eq!(trocas.len(), 4, "{trocas:?}");
    let soma = |k: usize| -> usize { x.iter().map(|l| l[k].parse::<usize>().unwrap()).sum() };
    assert_eq!((soma(2), soma(3)), (4, 4));
}

#[test]
fn blocos_e_sipoc() {
    let d = modelos::modelo(Tipo::Blocos, &t);
    let x = tabela(&d, "rel-visao").corpo;
    let conta = |k: &str| x.iter().find(|l| l[0] == k).map(|l| l[1].clone());
    assert_eq!(conta("rel-comecos").as_deref(), Some("2"));
    assert_eq!(conta("rel-juntam").as_deref(), Some("1"));
    assert_eq!(conta("rel-fins").as_deref(), Some("1"));
    assert_eq!(conta("rel-dividem"), None);
    let d = modelos::modelo(Tipo::Sipoc, &t);
    let x = tabela(&d, "tipo-sipoc");
    assert_eq!((x.colunas.len(), x.corpo.len()), (5, 5));
}
