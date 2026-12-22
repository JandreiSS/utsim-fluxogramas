//! O arquivo: ida e volta, conserto na leitura e arquivo ruim sem derrubar o programa.

use utsim_fluxogramas_core::{Documento, ErroArquivo, Tipo, modelos, rota};

fn t(k: &str) -> String {
    k.to_string()
}

#[test]
fn ida_e_volta_de_cada_tipo() {
    let pasta = std::env::temp_dir().join(format!("utsim-fluxo-{}", std::process::id()));
    std::fs::create_dir_all(&pasta).unwrap();
    for tipo in Tipo::TODOS {
        let d = modelos::modelo(tipo, &t);
        let c = pasta.join(format!("{}.fluxo", tipo.chave()));
        d.gravar(&c).unwrap();
        let (volta, consertos) = Documento::abrir(&c).unwrap();
        assert_eq!((&volta, consertos), (&d, 0), "{tipo:?}");
        assert_eq!(volta.em_texto(), d.em_texto());
        assert_eq!(rota::calcular(&volta), rota::calcular(&d));
        // Gravar por cima troca o arquivo.
        volta.gravar(&c).unwrap();
    }
    std::fs::remove_dir_all(&pasta).unwrap();
}

#[test]
fn arquivo_ruim_da_erro_e_nao_derruba() {
    let bom = modelos::modelo(Tipo::Raias, &t).em_texto();
    for ruim in [
        "",
        "{}",
        "[]",
        "null",
        "texto",
        "{\"formato\":1}",
        "(name: \"x\")",
    ] {
        assert!(matches!(
            Documento::de_texto(ruim),
            Err(ErroArquivo::Conteudo(_))
        ));
    }
    // Cortado em qualquer ponto: erro, nunca pânico.
    for fim in (0..bom.len() - 2).step_by(37) {
        if let Some(pedaco) = bom.get(..fim) {
            assert!(Documento::de_texto(pedaco).is_err(), "{fim}");
        }
    }
    let novo = "{\"formato\": 99, \"tipo\": \"tipo_do_futuro\"}";
    assert!(matches!(
        Documento::de_texto(novo),
        Err(ErroArquivo::MaisNovo(99))
    ));
    let nada = std::path::Path::new("nao-existe.fluxo");
    assert!(matches!(Documento::abrir(nada), Err(ErroArquivo::Disco(_))));
    let binario = std::env::temp_dir().join(format!("utsim-bin-{}.fluxo", std::process::id()));
    std::fs::write(&binario, [0xff, 0xfe, 0x00, 0x80]).unwrap();
    assert!(Documento::abrir(&binario).is_err());
    std::fs::remove_file(&binario).unwrap();
}

#[test]
fn conserta_ids_ligacoes_e_numeros() {
    let texto = r#"{"formato":1,"tipo":"basico","formas":[
        {"id":1,"simbolo":"inicio","x":0,"y":0},
        {"id":1,"simbolo":"processo","x":1e300,"y":0,"w":-5,"h":1e9},
        {"id":4294967295,"simbolo":"fim","x":0,"y":200,"tempo":-3}],
        "ligacoes":[{"id":1,"de":1,"para":4294967295},{"id":9,"de":1,"para":77},
        {"id":10,"de":1,"para":1}]}"#;
    let (d, n) = Documento::de_texto(texto).unwrap();
    assert!(n >= 5, "{n}");
    assert_eq!(d.ligacoes.len(), 1);
    let mut ids: Vec<u32> = d.formas.iter().map(|f| f.id).collect();
    ids.extend(d.ligacoes.iter().map(|l| l.id));
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 4);
    assert!(
        d.formas
            .iter()
            .all(|f| f.x.abs() <= 200_000.0 && f.w >= 20.0)
    );
    assert!(d.formas.iter().all(|f| f.tempo.is_none()));
    assert_eq!(rota::calcular(&d).len(), 1);
    // Lido de novo, não há mais o que consertar.
    assert_eq!(Documento::de_texto(&d.em_texto()).unwrap(), (d, 0));
}
