//! As rotas, o "arrumar", a importação e as saídas sobre os modelos prontos e os exemplos.

use std::path::{Path, PathBuf};

use utsim_fluxogramas_core::conferencia::{Peso, conferir};
use utsim_fluxogramas_core::{Documento, ErroArquivo, Simbolo, Tipo};
use utsim_fluxogramas_core::{arrumar, importar, modelos, rota, saida};

fn t(k: &str) -> String {
    if k.starts_with("imp-") && !k.contains("unidade") {
        format!("{k} %")
    } else {
        k.to_string()
    }
}

fn exemplo(nome: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../exemplos")
        .join(nome)
}

/// Nenhuma forma em cima de outra, nenhuma seta por dentro de uma forma.
fn limpo(d: &Documento, nome: &str) {
    let r = rota::calcular(d);
    assert_eq!(r.len(), d.ligacoes.len(), "{nome}");
    assert!(r.iter().all(|r| r.livre), "{nome}: seta sem caminho");
    assert_eq!(rota::atravessadas(d, &r), [], "{nome}");
    for (i, a) in d.formas.iter().enumerate() {
        for b in &d.formas[i + 1..] {
            assert!(
                !a.ret().cruza(&b.ret()),
                "{nome}: {} x {}",
                a.texto,
                b.texto
            );
        }
    }
    // O texto da seta não cai em cima de uma forma.
    for x in r.iter().filter_map(|r| r.rotulo) {
        assert!(d.formas.iter().all(|f| !f.ret().cruza(&x)), "{nome}: {x:?}");
    }
}

#[test]
fn modelos_prontos_sem_seta_por_dentro_de_forma() {
    for tipo in Tipo::TODOS {
        limpo(&modelos::modelo(tipo, &t), tipo.chave());
    }
}

#[test]
fn arrumar_duas_vezes_da_o_mesmo_desenho() {
    for tipo in Tipo::TODOS {
        let d = modelos::modelo(tipo, &t);
        let mut e = d.clone();
        arrumar::arrumar(&mut e);
        assert_eq!(e, d, "{tipo:?}");
        let mut vazio = Documento::novo(tipo);
        arrumar::arrumar(&mut vazio);
    }
}

#[test]
fn importa_os_modelos_do_utsim_em_todos_os_tipos() {
    for nome in ["aprovacao_de_compras.ron", "celula_com_operadores.ron"] {
        for tipo in Tipo::TODOS {
            let d = importar::importar(&exemplo(nome), tipo, &t).unwrap();
            let qual = format!("{nome} {tipo:?}");
            assert!(d.formas.len() >= 4, "{qual}");
            assert!(!d.nome.is_empty());
            limpo(&d, &qual);
            // Só os símbolos do tipo, e nenhum erro de desenho criado pela importação.
            let achados = conferir(&d, &rota::calcular(&d));
            assert!(
                achados.iter().all(|a| a.chave != "simbolo_estranho"
                    && a.chave != "solto"
                    && a.chave != "fora_das_raias"),
                "{qual}: {achados:?}"
            );
            assert_eq!(Documento::de_texto(&d.em_texto()).unwrap(), (d, 0));
        }
    }
    let ind = importar::importar(&exemplo("aprovacao_de_compras.ron"), Tipo::Industrial, &t);
    let ind = ind.unwrap();
    assert!(ind.formas.iter().any(|f| f.tempo.is_some()));
    let r = importar::importar(&exemplo("aprovacao_de_compras.ron"), Tipo::Raias, &t).unwrap();
    assert!(r.raias.iter().any(|r| r.nome == "Compras"), "{:?}", r.raias);
}

#[test]
fn modelo_ruim_da_erro() {
    let c = std::env::temp_dir().join(format!("utsim-ruim-{}.ron", std::process::id()));
    for texto in ["", "(", "(name: 3)", "{\"formato\":1}"] {
        std::fs::write(&c, texto).unwrap();
        assert!(matches!(
            importar::importar(&c, Tipo::Basico, &t),
            Err(ErroArquivo::Conteudo(_))
        ));
    }
    std::fs::remove_file(&c).unwrap();
}

/// Duas setas sem nenhuma forma em comum não andam na mesma linha nem se emendam: pareceriam
/// uma seta só.
#[test]
fn setas_diferentes_nao_se_emendam() {
    for tipo in Tipo::TODOS {
        let d = modelos::modelo(tipo, &t);
        let rotas = rota::calcular(&d);
        let trechos = |r: &rota::Rota| -> Vec<[f64; 5]> {
            let caixa = |s: &[(f64, f64)]| {
                let (a, b) = (s[0], s[1]);
                let deitado = f64::from(u8::from((a.1 - b.1).abs() < 0.01));
                [
                    deitado,
                    a.0.min(b.0),
                    a.1.min(b.1),
                    a.0.max(b.0),
                    a.1.max(b.1),
                ]
            };
            r.pontos.windows(2).map(caixa).collect()
        };
        for (i, a) in rotas.iter().enumerate() {
            for b in &rotas[i + 1..] {
                let (la, lb) = (d.ligacao(a.id).unwrap(), d.ligacao(b.id).unwrap());
                if la.de == lb.de || la.para == lb.para || la.de == lb.para || la.para == lb.de {
                    continue;
                }
                for s in trechos(a) {
                    for u in trechos(b).into_iter().filter(|u| u[0] == s[0]) {
                        let dx = (s[1].max(u[1]) - s[3].min(u[3])).max(0.0);
                        let dy = (s[2].max(u[2]) - s[4].min(u[4])).max(0.0);
                        assert!(dx + dy >= 5.0, "{tipo:?}: {a:?} e {b:?}");
                    }
                }
            }
        }
    }
}

#[test]
fn saidas_em_texto() {
    for tipo in Tipo::TODOS {
        let mut d = modelos::modelo(tipo, &t);
        d.formas[0].texto = "A < B & \"C\" #1".into();
        let r = rota::calcular(&d);
        let svg = saida::svg(&d, &r, ',', &t);
        assert!(svg.starts_with("<svg") && svg.trim_end().ends_with("</svg>"));
        assert!(svg.contains("A &lt; B &amp;") && !svg.contains("NaN"));
        let html = saida::html(&d, &r, ',', "pt-BR", &t);
        assert!(html.contains("<svg") && html.trim_end().ends_with("</html>"));
        let tabela = matches!(tipo, Tipo::Industrial | Tipo::Sipoc);
        assert_eq!(html.contains("<table>"), tabela, "{tipo:?}");
        match saida::mermaid(&d, ',', &t) {
            None => assert_eq!(tipo, Tipo::Sipoc),
            Some(m) => {
                assert!(m.starts_with("flowchart "));
                assert!(m.contains("A #lt; B & #quot;C#quot; #35;1"), "{m}");
                let nos = m.lines().filter(|l| l.trim().starts_with('n')).count();
                assert_eq!(nos, d.formas.len() + d.ligacoes.len());
                assert!(m.lines().all(|l| l.matches('"').count() % 2 == 0));
                assert_eq!(m.matches("subgraph").count(), d.raias.len());
            }
        }
    }
    let vazio = Documento::novo(Tipo::Basico);
    assert!(saida::svg(&vazio, &[], ',', &t).contains("</svg>"));
}

/// Um desenho grande com voltas e ramos: rota em tempo de tela, e sem atravessar nada.
#[test]
fn desenho_grande() {
    let mut d = Documento::novo(Tipo::Basico);
    let ids: Vec<u32> = (0..120)
        .map(|i| {
            let s = if i % 4 == 1 {
                Simbolo::Decisao
            } else {
                Simbolo::Processo
            };
            d.por_forma(s, "Passo do processo", 0.0, i as f64)
        })
        .collect();
    for i in 0..119 {
        d.ligar(ids[i], ids[i + 1], "");
        if i % 4 == 1 && i > 6 {
            d.ligar(ids[i], ids[i - 5], "Não");
        }
    }
    arrumar::arrumar(&mut d);
    let ini = std::time::Instant::now();
    let r = rota::calcular(&d);
    let tempo = ini.elapsed();
    println!("{} setas em {tempo:?}", r.len());
    assert_eq!(rota::atravessadas(&d, &r), []);
    assert!(tempo.as_secs() < 5, "{tempo:?}");
    let graves = conferir(&d, &r);
    assert!(graves.iter().any(|a| a.peso == Peso::Erro));
}
