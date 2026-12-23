//! O guia "Da carta de processo ao mapofluxograma" (`docs/guias/mapofluxograma`), seguido do
//! começo ao fim por uma pessoa simulada, como em `guia_fluxo.rs`. As janelas do Windows que
//! pedem um arquivo ficam de fora: o teste abre e grava direto o arquivo que o guia manda
//! escolher. Com `UTSIM_GUIA_MAPA=<pasta>` as capturas do guia vão para lá.

#[allow(dead_code)]
mod guia;

use std::path::Path;

use eframe::egui::{Key, Modifiers, Pos2, Rect, pos2, vec2};
use guia::Pessoa;
use utsim_fluxogramas_app::App;
use utsim_fluxogramas_app::relatorio::{Folha, Vista};
use utsim_fluxogramas_app::texto::t;
use utsim_fluxogramas_core::desenho::{self, Estilo, Paleta};
use utsim_fluxogramas_core::modelos::Comeco;
use utsim_fluxogramas_core::{P, mapa, modelos};
use utsim_idiomas::{Idioma, definir_nesta_thread};

fn faixa(x0: f32, y0: f32, x1: f32, y1: f32) -> Option<Rect> {
    Some(Rect::from_min_max(pos2(x0, y0), pos2(x1, y1)))
}

fn em_volta(q: Pos2, lado: f32) -> Rect {
    Rect::from_center_size(q, vec2(lado, lado))
}

#[test]
fn da_carta_de_processo_ao_mapofluxograma() {
    definir_nesta_thread(Some(Idioma::PtBr));
    let dir = std::env::temp_dir().join(format!("utsim-fluxo-guia-mapa-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exemplos = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../exemplos");
    let fotos = std::env::var_os("UTSIM_GUIA_MAPA").map(std::path::PathBuf::from);
    let mut p = Pessoa::nova(App::new(None), fotos);

    // 1. O vertical pronto.
    p.clicar("Novo desenho");
    let cartao = Comeco::todos()
        .iter()
        .position(|c| c.chave() == "industrial");
    p.clicar_n("Modelo pronto", cartao.unwrap());
    let m = [
        ("1", p.forma("Levar até a serra")),
        ("2", p.texto("Folha de análise", 0)),
        ("3", p.texto("Mapofluxograma", 0)),
    ];
    p.foto("1_vertical", None, None, &m);

    // 2. A folha de análise.
    p.clicar("Folha de análise");
    assert!(p.le("Quadro-resumo") && p.le("Criar o método proposto"));
    // Na folha há outro "Feito por", o do cabeçalho: o do painel é o mais à direita.
    let campo = (0..2)
        .map(|n| p.texto("Feito por", n))
        .max_by(|a, b| a.min.x.total_cmp(&b.min.x))
        .unwrap();
    let onde = campo.left_bottom() + vec2(60.0, 16.0);
    p.clicar_em(onde);
    p.digitar("Turma da tarde");
    assert_eq!(
        p.app.aberto.as_ref().unwrap().ed.doc.estudo.autor,
        "Turma da tarde"
    );
    let m = [
        (
            "1",
            Rect::from_min_size(campo.left_bottom() + vec2(3.0, 9.0), vec2(270.0, 17.0)),
        ),
        ("2", p.texto("PDF", 0)),
    ];
    p.foto("2_folha", None, None, &m);

    // 3. A planta.
    p.clicar("Mapofluxograma");
    assert!(p.le("Os passos já estão prontos. Falta a planta do lugar."));
    let m = [("1", p.texto("Escolher a imagem", 0))];
    p.foto("3_sem_planta", faixa(0.0, 0.0, 1366.0, 520.0), None, &m);
    p.app.por_imagem(&exemplos.join("planta_da_oficina.png"));
    p.olhar();

    // Da medida da planta de exemplo para o ponto da imagem na tela.
    let mut d = modelos::com_mapa(&t);
    let lugares = std::mem::take(&mut d.mapa.lugares);
    let e = Estilo {
        paleta: Paleta::CLARA,
        decimal: ',',
        t: &t,
    };
    let r = desenho::limites(&mapa::desenhar(&d, &e)).unwrap();
    let na_tela = |p: &Pessoa, q: P| {
        let a = p.app.aberto.as_ref().unwrap();
        let k = f64::from(a.ed.doc.mapa.figura.as_ref().unwrap().largura) / r.largura();
        a.mapa.mesa.na_tela(((q.0 - r.x0) * k, (q.1 - r.y0) * k))
    };

    // 4. A escala: as pontas da barra de 10 m.
    p.clicar("Marcar a escala");
    assert!(p.le("Clique no primeiro ponto"));
    let (q, raio) = (d.mapa.quadro(), d.mapa.raio());
    let (x, y) = (q.x0 + raio * 0.5, q.y1 + raio * 1.3);
    let (a, b) = (na_tela(&p, (x, y)), na_tela(&p, (x + 200.0, y)));
    p.clicar_em(a);
    assert!(p.le("Clique no segundo ponto"));
    p.clicar_em(b);
    assert!(p.le("Escreva quanto ela mede de verdade."));
    let mede = p.texto("A linha vermelha mede", 0);
    let campo = pos2(mede.right() + 20.0, mede.center().y);
    p.clicar_em(campo);
    p.tecla(Key::A, Modifiers::COMMAND);
    p.digitar("10");
    let m = [
        ("1", em_volta(a, 14.0)),
        ("2", em_volta(b, 14.0)),
        ("3", Rect::from_center_size(campo, vec2(30.0, 20.0))),
    ];
    p.foto("4_escala", None, None, &m);
    assert!(!p.le("As distâncias do desenho são as da planta."));

    // 5. Os seis passos parados, na ordem em que o app pede.
    let ids: Vec<u32> = lugares.keys().copied().collect();
    for (i, id) in ids.iter().enumerate() {
        let nome = &d.forma(*id).unwrap().texto;
        let pede = format!("Clique onde acontece: {nome}");
        assert!(p.le(&pede), "{pede}: {:?}", p.tudo());
        let q = na_tela(&p, lugares[id]);
        if i == 1 {
            let m = [("1", p.texto(&pede, 0)), ("2", em_volta(q, 26.0))];
            p.foto("5_passos", None, None, &m);
        }
        p.clicar_em(q);
    }
    assert!(!p.le("Clique onde acontece"));

    // 6. As duas dobras, puxadas da linha.
    let mut marcas = Vec::new();
    for (de, para) in [(ids[0], ids[1]), (ids[4], ids[5])] {
        let (a, b) = (na_tela(&p, lugares[&de]), na_tela(&p, lugares[&para]));
        // Fora do meio, onde está o símbolo do transporte.
        let pega = a + (b - a) * 0.3;
        let solta = na_tela(&p, d.mapa.dobras[&para][0]);
        p.arrastar(pega, solta);
        marcas.push(em_volta(solta, 14.0));
    }
    assert_eq!(p.app.aberto.as_ref().unwrap().ed.doc.mapa.dobras.len(), 2);
    let m = [
        ("1", marcas[0]),
        ("2", marcas[1]),
        ("3", p.texto("Distância", 0)),
    ];
    p.foto("6_dobras", None, None, &m);

    // 7. As distâncias: as da planta batem com as escritas (35 e 48 m), com a folga do mouse.
    let c = mapa::percurso(&p.app.aberto.as_ref().unwrap().ed.doc);
    let total = c.total.unwrap();
    assert!((total - 83.0).abs() < 1.0, "{total}");
    if p.le("Usar estas distâncias no desenho") {
        p.clicar("Usar estas distâncias no desenho");
    }
    assert!(p.le("As distâncias do desenho são as da planta."));

    // 8. O relatório, com o mapa dentro.
    p.clicar("Relatório");
    let m = [("1", p.texto("Relatório", 0)), ("2", p.texto("PDF", 0))];
    p.foto("7_relatorio", None, None, &m);
    for v in [Vista::Mapa, Vista::Relatorio, Vista::Analise] {
        let c = dir.join("saida.pdf");
        p.app.exportar_folha_em(v, Folha::Pdf, &c).unwrap();
        assert!(std::fs::read(&c).unwrap().starts_with(b"%PDF"));
    }

    // 9. Os dois métodos lado a lado.
    p.clicar("Início");
    p.clicar("Não salvar");
    p.app.abrir(&exemplos.join("industrial_proposto.fluxo"));
    p.olhar();
    p.clicar("Folha de análise");
    assert!(
        p.le("Economia") && p.le("industrial.fluxo"),
        "{:?}",
        p.tudo()
    );
    p.foto("8_comparar", None, None, &[]);
    let _ = std::fs::remove_dir_all(&dir);
}
