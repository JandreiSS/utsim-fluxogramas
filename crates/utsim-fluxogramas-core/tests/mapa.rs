//! O mapofluxograma: o percurso sobre a planta, a distância pela escala, a planta de um modelo,
//! a imagem no arquivo e nas saídas.

use std::io::Cursor;
use std::path::{Path, PathBuf};

use image::{DynamicImage, ImageFormat, RgbImage};
use utsim_fluxogramas_core::desenho::{self, Traco};
use utsim_fluxogramas_core::figura::Figura;
use utsim_fluxogramas_core::folhas::MARGEM;
use utsim_fluxogramas_core::mapa::{self, Escala};
use utsim_fluxogramas_core::vertical::Pedido;
use utsim_fluxogramas_core::{Documento, Editor, Simbolo, Tipo, importar, modelos, pdf, saida};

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

fn figura(w: u32, h: u32, f: ImageFormat) -> Figura {
    let i = RgbImage::from_fn(w, h, |x, y| {
        image::Rgb([(x % 251) as u8, (y % 241) as u8, 90])
    });
    let mut v = Vec::new();
    DynamicImage::ImageRgb8(i)
        .write_to(&mut Cursor::new(&mut v), f)
        .unwrap();
    Figura::ler(v).unwrap()
}

fn exemplo(nome: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../exemplos")
        .join(nome)
}

/// Um vertical: guardar, levar, cortar.
fn tres() -> (Documento, [u32; 3]) {
    let mut d = Documento::novo(Tipo::Industrial);
    let a = d.por_forma(Simbolo::Armazenagem, "Guardar", 0.0, 0.0);
    let b = d.por_forma(Simbolo::Transporte, "Levar", 0.0, 100.0);
    let c = d.por_forma(Simbolo::Operacao, "Cortar", 0.0, 200.0);
    d.ligar(a, b, "");
    d.ligar(b, c, "");
    d.mapa.trocar_figura(figura(1000, 600, ImageFormat::Png));
    (d, [a, b, c])
}

#[test]
fn a_distancia_sai_da_escala_e_das_dobras() {
    let (mut d, [a, b, c]) = tres();
    assert_eq!(mapa::percurso(&d).faltam, [a, b, c]);
    d.mapa.lugares.insert(a, (100.0, 100.0));
    d.mapa.lugares.insert(c, (400.0, 500.0));
    let p = mapa::percurso(&d);
    // O transporte não precisa de lugar: fica no meio do caminho.
    assert!(p.faltam.is_empty());
    assert_eq!(p.postos[1], (b, 2, (250.0, 300.0), false));
    assert_eq!(p.total, None);
    assert_eq!(mapa::avisos(&d, &p, &t), ["mapa-aviso_escala"]);
    d.mapa.escala = Some(Escala {
        a: (0.0, 0.0),
        b: (100.0, 0.0),
        mede: 5.0,
    });
    let p = mapa::percurso(&d);
    assert_eq!(p.total, Some(25.0));
    assert_eq!(mapa::diferentes(&d, &p), [(b, 25.0)]);
    // Com a dobra em esquadro: 300 mais 400 pontos.
    d.mapa.dobras.insert(c, vec![(400.0, 100.0)]);
    mapa::usar_distancias(&mut d);
    assert_eq!(d.forma(b).unwrap().distancia, Some(35.0));
    let p = mapa::percurso(&d);
    // O transporte vai para o meio do trecho mais comprido, longe da dobra.
    assert_eq!(p.postos[1].2, (400.0, 300.0));
    assert!(mapa::diferentes(&d, &p).is_empty() && mapa::avisos(&d, &p, &t).is_empty());
    // Mover o transporte divide o caminho em dois, e a distância é a soma.
    d.mapa.dobras.clear();
    d.mapa.lugares.insert(b, (400.0, 100.0));
    assert_eq!(mapa::percurso(&d).distancias[&b], 35.0);
}

#[test]
fn andar_sem_transporte_no_desenho_avisa() {
    let mut d = Documento::novo(Tipo::Industrial);
    let a = d.por_forma(Simbolo::Operacao, "Cortar", 0.0, 0.0);
    let b = d.por_forma(Simbolo::Operacao, "Furar", 0.0, 100.0);
    d.ligar(a, b, "");
    d.mapa.trocar_figura(figura(1000, 600, ImageFormat::Png));
    d.mapa.escala = Some(Escala {
        a: (0.0, 0.0),
        b: (100.0, 0.0),
        mede: 10.0,
    });
    d.mapa.lugares.insert(a, (100.0, 100.0));
    d.mapa.lugares.insert(b, (150.0, 100.0));
    // Lado a lado é o mesmo posto.
    let p = mapa::percurso(&d);
    assert!(p.sem_transporte.is_empty());
    assert_eq!(p.total, Some(0.0));
    d.mapa.lugares.insert(b, (600.0, 100.0));
    let p = mapa::percurso(&d);
    assert_eq!((p.sem_transporte, p.total), (vec![(a, b)], Some(50.0)));
}

#[test]
fn o_modelo_pronto_mede_o_que_esta_escrito() {
    let d = modelos::com_mapa(&t);
    let p = mapa::percurso(&d);
    assert!(p.faltam.is_empty());
    assert_eq!(p.postos.len(), 8);
    assert!(mapa::diferentes(&d, &p).is_empty(), "{:?}", p.distancias);
    assert!(mapa::avisos(&d, &p, &t).is_empty());
    assert_eq!(p.total.map(f64::round), Some(83.0));
}

#[test]
fn a_planta_de_um_modelo_ja_vem_com_os_passos() {
    for nome in ["celula_com_operadores.ron", "aprovacao_de_compras.ron"] {
        let d = importar::importar(&exemplo(nome), Tipo::Industrial, &t).unwrap();
        assert!(d.mapa.locais.len() > 3, "{nome}");
        let p = mapa::percurso(&d);
        assert!(p.faltam.is_empty(), "{nome}: {:?}", p.faltam);
        assert!(p.total.unwrap() > 0.0);
        for (i, a) in d.mapa.locais.iter().enumerate() {
            for b in &d.mapa.locais[i + 1..] {
                assert!(!a.ret().cruza(&b.ret()), "{nome}: {} {}", a.nome, b.nome);
            }
        }
        // A mesma planta num desenho que já existe acha os passos pelo nome.
        let mut e = d.clone();
        e.mapa = importar::importar_planta(&exemplo(nome)).unwrap();
        assert!(e.mapa.lugares.is_empty());
        assert_eq!(mapa::casar_nomes(&mut e), d.mapa.lugares.len());
        assert_eq!(e, d);
    }
}

#[test]
fn a_imagem_vai_no_arquivo_e_uma_ruim_nao_impede_de_abrir() {
    for f in [ImageFormat::Png, ImageFormat::Jpeg] {
        let (mut d, [a, ..]) = tres();
        d.mapa.figura = Some(figura(300, 200, f));
        d.mapa.lugares.insert(a, (10.0, 20.0));
        let texto = d.em_texto();
        assert_eq!(Documento::de_texto(&texto).unwrap(), (d.clone(), 0));
        let ruim = texto.replacen("\"figura\": \"", "\"figura\": \"AAAA", 1);
        assert_ne!(ruim, texto);
        let (lido, _) = Documento::de_texto(&ruim).unwrap();
        assert_eq!(lido.mapa.figura, None);
        assert_eq!(lido.mapa.lugares, d.mapa.lugares);
    }
}

#[test]
fn apagar_a_forma_tira_do_mapa_e_desfazer_devolve() {
    let (mut d, [a, _, c]) = tres();
    d.mapa.lugares.insert(a, (10.0, 20.0));
    d.mapa.lugares.insert(c, (90.0, 20.0));
    d.mapa.dobras.insert(c, vec![(50.0, 60.0)]);
    let antes = d.clone();
    let mut e = Editor::novo(d);
    e.apagar(&[c].into());
    assert_eq!(e.doc.mapa.lugares.len(), 1);
    assert!(e.doc.mapa.dobras.is_empty());
    e.desfazer();
    assert_eq!(e.doc, antes);
}

#[test]
fn as_folhas_levam_a_imagem() {
    for (f, filtro, tipo) in [
        (ImageFormat::Png, "/FlateDecode", "image/png"),
        (ImageFormat::Jpeg, "/DCTDecode", "image/jpeg"),
    ] {
        let (mut d, [a, _, c]) = tres();
        d.mapa.figura = Some(figura(900, 500, f));
        d.mapa.lugares.insert(a, (100.0, 100.0));
        d.mapa.lugares.insert(c, (700.0, 400.0));
        let folhas = mapa::folhas(&pedido(&d));
        assert!(folhas.len() <= 2 && folhas[0].largura > folhas[0].altura);
        let imagem = folhas[0].tracos.iter().find_map(|x| match x {
            Traco::Imagem { ret, .. } => Some(*ret),
            _ => None,
        });
        let r = imagem.unwrap();
        assert!(r.x0 >= MARGEM - 1.0 && r.x1 <= folhas[0].largura - MARGEM + 1.0);
        assert!((r.largura() / r.altura() - 1.8).abs() < 0.01);
        for p in &folhas {
            assert!(desenho::limites(&p.tracos).unwrap().y1 - 20.0 <= p.altura - MARGEM + 6.0);
        }
        let b = pdf::pdf(&folhas, "x");
        let s = String::from_utf8_lossy(&b);
        assert!(s.contains(filtro) && s.contains("/XObject << /I0 6 0 R >>"));
        // Cada objeto começa onde a tabela diz.
        let onde = |x: &[u8]| b.windows(x.len()).rposition(|w| w == x).unwrap();
        let tabela = onde(b"xref\n0 ");
        let xref = std::str::from_utf8(&b[tabela..]).unwrap();
        for (i, l) in xref
            .lines()
            .skip(3)
            .take_while(|l| l.ends_with("n "))
            .enumerate()
        {
            let k: usize = l[..10].parse().unwrap();
            assert!(b[k..].starts_with(format!("{} 0 obj", i + 1).as_bytes()));
        }
        let h = saida::html_folhas(&folhas, "x", "pt-BR");
        assert!(h.contains(&format!("href=\"data:{tipo};base64,")));
    }
}
