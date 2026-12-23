//! A folha de análise do fluxograma vertical: o que ela mostra, a quebra de folha, a
//! comparação de dois métodos e os três arquivos.

use utsim_fluxogramas_core::desenho::Traco;
use utsim_fluxogramas_core::folhas::{MARGEM, Pagina};
use utsim_fluxogramas_core::vertical::{self, Pedido, comparar};
use utsim_fluxogramas_core::{
    Documento, Simbolo, Tipo, carta, desenho, modelos, pdf, planilha, saida,
};

fn t(k: &str) -> String {
    k.to_string()
}

fn pedido<'a>(doc: &'a Documento, outro: Option<&'a Documento>) -> Pedido<'a> {
    Pedido {
        doc,
        outro,
        decimal: ',',
        t: &t,
    }
}

fn textos(p: &Pagina) -> Vec<&str> {
    p.tracos
        .iter()
        .filter_map(|x| match x {
            Traco::Texto { texto, .. } => Some(texto.as_str()),
            _ => None,
        })
        .collect()
}

/// Nada passa da borda da folha.
fn dentro(paginas: &[Pagina]) {
    for (i, p) in paginas.iter().enumerate() {
        let r = desenho::limites(&p.tracos).unwrap();
        // `limites` dá uma folga de 20 em volta.
        assert!(r.x0 + 20.0 >= MARGEM - 2.0, "folha {i}: {r:?}");
        assert!(r.x1 - 20.0 <= p.largura - MARGEM + 12.0, "folha {i}: {r:?}");
        assert!(r.y1 - 20.0 <= p.altura - MARGEM + 6.0, "folha {i}: {r:?}");
    }
}

fn longo(n: usize) -> Documento {
    let mut d = Documento::novo(Tipo::Industrial);
    d.nome = "Longo".into();
    let mut antes = d.por_forma(Simbolo::Inicio, "Começo", 0.0, 0.0);
    for i in 0..n {
        let s = carta::SIMBOLOS[i % 5];
        let texto = format!("Passo {i} {}", "com uma descrição comprida ".repeat(i % 4));
        let id = d.por_forma(s, &texto, 0.0, 80.0 * i as f64);
        let f = d.forma_mut(id).unwrap();
        (f.tempo, f.distancia) = (Some(0.5), Some(2.0));
        f.obs = "observação ".repeat(i % 5);
        d.ligar(antes, id, "");
        antes = id;
    }
    d
}

#[test]
fn a_folha_do_modelo_cabe_em_uma_pagina_e_traz_tudo() {
    let d = modelos::modelo(Tipo::Industrial, &t);
    let f = vertical::folhas(&pedido(&d, None));
    assert_eq!(f.len(), 1);
    dentro(&f);
    // Um texto comprido quebra em linhas seguidas.
    let tudo = textos(&f[0]).join("");
    for x in d.formas.iter().filter(|f| f.simbolo.industrial()) {
        assert!(tudo.contains(&x.texto), "{}: {tudo}", x.texto);
        assert!(tudo.contains(&x.obs), "{}", x.obs);
    }
    for x in [
        "folha-folha 1/1",
        "49,5",
        "83",
        "metodo-atual",
        "folha-valor",
    ] {
        assert!(tudo.contains(x), "{x}: {tudo}");
    }
}

#[test]
fn a_folha_longa_quebra_sem_perder_passo() {
    let d = longo(150);
    let f = vertical::folhas(&pedido(&d, None));
    assert!(f.len() > 3, "{}", f.len());
    dentro(&f);
    let tudo: Vec<&str> = f.iter().flat_map(textos).collect();
    for i in 1..=150 {
        assert!(tudo.contains(&i.to_string().as_str()), "faltou o passo {i}");
    }
    // O cabeçalho da tabela está em toda folha.
    assert!(f.iter().all(|p| textos(p).contains(&"folha-obs")));
    // Um texto maior que a folha não prende o programa.
    let mut d = longo(3);
    d.formas[2].texto = "palavra ".repeat(3000);
    assert!(!vertical::folhas(&pedido(&d, None)).is_empty());
    // Nem o desenho vazio.
    let vazio = Documento::novo(Tipo::Industrial);
    assert_eq!(vertical::folhas(&pedido(&vazio, None)).len(), 1);
    planilha::planilha(&pedido(&vazio, None)).unwrap();
}

#[test]
fn compara_o_atual_com_o_proposto_em_qualquer_ordem() {
    let atual = modelos::modelo(Tipo::Industrial, &t);
    let proposto = modelos::industrial_proposto(&t);
    for (a, b) in [(&atual, &proposto), (&proposto, &atual)] {
        let c = comparar(a, b);
        assert_eq!((c.atual.tempo, c.proposto.tempo), (49.5, 33.0));
        assert_eq!((c.atual.distancia, c.proposto.distancia), (83.0, 56.0));
        let f = vertical::folhas(&pedido(a, Some(b)));
        dentro(&f);
        let tudo = textos(&f[0]).join("|");
        assert!(tudo.contains("16,5") && tudo.contains("33,3 %"), "{tudo}");
    }
    // Unidade diferente não se compara.
    let mut outra = proposto.clone();
    outra.unidade_tempo = "s".into();
    let c = comparar(&atual, &outra);
    assert!(!c.mesmo_tempo && c.mesma_distancia);
    let f = vertical::folhas(&pedido(&atual, Some(&outra)));
    let tudo = textos(&f[0]).join("|");
    assert!(tudo.contains("folha-unidades_diferentes") && !tudo.contains("16,5"));
}

#[test]
fn pdf_html_e_planilha() {
    let d = longo(60);
    let f = vertical::folhas(&pedido(&d, None));
    let b = pdf::pdf(&f, "Peça (um) \\ dois");
    assert_eq!(
        b,
        pdf::pdf(&f, "Peça (um) \\ dois"),
        "sempre os mesmos bytes"
    );
    let s = String::from_utf8(b).unwrap();
    assert!(s.starts_with("%PDF-1.4"));
    assert_eq!(s.matches("/Type /Page ").count(), f.len());
    // Cada objeto está onde a tabela do fim diz.
    let ini: usize = s.lines().rev().nth(1).unwrap().parse().unwrap();
    let linhas: Vec<&str> = s[ini..].lines().skip(3).collect();
    for (i, l) in linhas.iter().take_while(|l| l.ends_with("n ")).enumerate() {
        let onde: usize = l[..10].parse().unwrap();
        assert!(s[onde..].starts_with(&format!("{} 0 obj", i + 1)), "{i}");
    }
    let h = saida::html_folhas(&f, "a<b", "pt-BR");
    assert_eq!(h.matches("<section>").count(), f.len());
    assert!(h.contains("a&lt;b"));
    let x = planilha::planilha(&pedido(&d, None)).unwrap();
    assert_eq!(&x[..2], b"PK");
}

#[test]
fn o_cabecalho_vai_e_volta_no_arquivo_e_o_antigo_abre() {
    let d = modelos::industrial_proposto(&t);
    assert_eq!(Documento::de_texto(&d.em_texto()).unwrap(), (d, 0));
    let velho = r#"{"formato":1,"tipo":"industrial","formas":[
        {"id":1,"simbolo":"operacao","x":0,"y":0,"tempo":2}]}"#;
    let (d, n) = Documento::de_texto(velho).unwrap();
    assert_eq!(n, 0);
    assert!(!d.em_texto().contains("estudo"));
}
