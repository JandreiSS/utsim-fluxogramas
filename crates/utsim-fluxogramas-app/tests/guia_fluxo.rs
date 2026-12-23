//! O guia "Do primeiro símbolo à página impressa" (`docs/guias/fluxo-principal`), seguido do
//! começo ao fim por uma pessoa simulada, com mouse e teclado: cada passo do guia está aqui,
//! na mesma ordem e com os mesmos textos, e cada "você deve ver" é conferido. Só a janela do
//! Windows que pergunta onde gravar fica de fora: o teste grava direto no lugar escolhido.
//! Com `UTSIM_GUIA=<pasta>` as capturas do guia vão para lá.

mod guia;

use eframe::egui::{Key, Modifiers, Rect, pos2, vec2};
use guia::Pessoa;
use utsim_fluxogramas_app::App;
use utsim_fluxogramas_app::app::Formato;
use utsim_fluxogramas_core::modelos::Comeco;
use utsim_fluxogramas_core::{Documento, Lado, Tipo, rota};
use utsim_idiomas::{Idioma, definir_nesta_thread};

fn faixa(x0: f32, y0: f32, x1: f32, y1: f32) -> Option<Rect> {
    Some(Rect::from_min_max(pos2(x0, y0), pos2(x1, y1)))
}

#[test]
fn do_primeiro_simbolo_a_pagina_impressa() {
    definir_nesta_thread(Some(Idioma::PtBr));
    let dir = std::env::temp_dir().join(format!("utsim-fluxo-guia-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let fotos = std::env::var_os("UTSIM_GUIA").map(std::path::PathBuf::from);
    let mut p = Pessoa::nova(App::new(None), fotos);

    // 1. Escolher o tipo.
    let novo = p.texto("Novo desenho", 0);
    p.foto(
        "1_abertura",
        faixa(90.0, 20.0, 850.0, 330.0),
        None,
        &[("1", novo)],
    );
    p.clicar("Novo desenho");
    assert!(p.le("Que tipo de desenho?"));
    let branco = p.texto("Em branco", 0);
    p.foto("2_tipos", None, None, &[("2", branco)]);
    p.clicar("Em branco");
    assert!(p.le("Arraste um símbolo da esquerda para cá."));

    // 2. Pôr os passos.
    let alto = pos2(p.folha().center().x - 60.0, p.folha().top() + 50.0);
    let inicio = p.texto("Início", 1).center();
    p.arrastar(inicio, alto);
    p.digitar("Máquina parou");
    p.clicar("Processo");
    p.digitar("Achar a peça com defeito");
    let m = [
        ("1", p.texto("Início", 1)),
        ("2", p.forma("Máquina parou")),
        ("3", p.texto("Processo", 1)),
        ("4", p.forma("Achar a peça com defeito")),
    ];
    p.foto("3_passos", faixa(0.0, 0.0, 900.0, 420.0), None, &m);
    p.clicar("Decisão");
    p.digitar("Tem no estoque?");
    p.clicar("Processo");
    p.digitar("Trocar a peça");
    p.clicar("Fim");
    p.digitar("Máquina liberada");
    {
        let d = &p.app.aberto.as_ref().unwrap().ed.doc;
        assert_eq!((d.formas.len(), d.ligacoes.len()), (5, 4));
    }
    p.foto("4_coluna", faixa(178.0, 80.0, 1366.0, 610.0), None, &[]);

    // 3. Ligar: uma saída nova da decisão e a volta dela.
    let de = p.bolinha("Tem no estoque?", Lado::Direita);
    let vazio = de + vec2(190.0, 60.0);
    p.foto(
        "5_bolinhas",
        faixa(300.0, 80.0, 1000.0, 610.0),
        Some(p.forma("Tem no estoque?").center()),
        &[
            ("1", Rect::from_center_size(de, vec2(12.0, 12.0))),
            ("2", Rect::from_center_size(vazio, vec2(40.0, 30.0))),
        ],
    );
    p.arrastar(de, vazio);
    p.digitar("Comprar a peça");
    let de = p.bolinha("Comprar a peça", Lado::Baixo);
    let para = p.forma("Trocar a peça").center();
    p.arrastar(de, para);
    {
        let d = &p.app.aberto.as_ref().unwrap().ed.doc;
        assert_eq!((d.formas.len(), d.ligacoes.len()), (6, 6));
    }

    // 4. Arrumar.
    p.clicar("Arrumar");
    p.clicar_em(p.folha().left_bottom() + vec2(30.0, -30.0));
    let arrumar = p.texto("Arrumar", 0);
    p.foto("6_arrumado", None, None, &[("1", arrumar)]);

    // 5. Ler a conferência e corrigir.
    let aviso = "Saídas da decisão “Tem no estoque?” sem resposta escrita: 2.";
    assert!(p.le(aviso));
    let q = p.seta("Tem no estoque?", "Trocar a peça");
    p.dois_cliques(q);
    p.digitar("Sim");
    let q = p.seta("Tem no estoque?", "Comprar a peça");
    p.dois_cliques(q);
    p.digitar("Não");
    p.clicar_em(p.folha().left_bottom() + vec2(30.0, -30.0));
    assert!(p.le("Nada a corrigir."));
    let m = [
        ("1", p.texto("Sim", 0)),
        ("2", p.texto("Não", 0)),
        ("3", p.texto("Nada a corrigir.", 0)),
    ];
    p.foto("7_conferido", None, None, &m);
    {
        let a = p.app.aberto.as_ref().unwrap();
        assert_eq!(rota::atravessadas(&a.ed.doc, &a.rotas), vec![]);
    }

    // 6. Dar o nome, salvar e exportar.
    let campo = p.texto("Nome", 0);
    p.clicar_em(campo.left_bottom() + vec2(60.0, 16.0));
    p.tecla(Key::A, Modifiers::COMMAND);
    p.digitar("Conserto de máquina");
    p.clicar("Exportar");
    let nome = Rect::from_min_size(campo.left_bottom() + vec2(3.0, 9.0), vec2(270.0, 17.0));
    let m = [
        ("1", nome),
        ("2", p.texto("Salvar", 0)),
        ("3", p.texto("Página para imprimir (HTML)", 0)),
    ];
    p.foto("8_exportar", faixa(0.0, 0.0, 1366.0, 420.0), None, &m);
    p.tecla(Key::Escape, Modifiers::NONE);
    let a = p.app.aberto.as_mut().unwrap();
    assert_eq!(a.ed.doc.nome, "Conserto de máquina");
    let arquivo = dir.join("Conserto de máquina.fluxo");
    a.ed.doc.gravar(&arquivo).unwrap();
    let html = dir.join("Conserto de máquina.html");
    p.app.exportar_em(Formato::Html, &html).unwrap();
    let html = std::fs::read_to_string(html).unwrap();
    for t in ["Conserto de máquina", "Comprar a peça", "Sim"] {
        assert!(html.contains(t), "{t}");
    }
    let (volta, consertos) = Documento::abrir(&arquivo).unwrap();
    assert_eq!((volta.formas.len(), consertos), (6, 0));

    // 7. A carta de processo.
    p.app.abrir(&arquivo);
    p.olhar();
    p.clicar("Início");
    p.clicar("Novo desenho");
    let cartao = Comeco::todos()
        .iter()
        .position(|c| c.tipo == Tipo::Industrial);
    p.clicar_n("Modelo pronto", cartao.unwrap());
    assert!(p.le("Carta de processo"));
    assert!(
        p.le("Do tempo total, 51,5 % é de operação."),
        "{:?}",
        p.tudo()
    );
    let m = [("1", p.texto("Carta de processo", 0))];
    p.foto("9_carta", None, None, &m);
    p.clicar_em(p.forma("Esperar o torno").center());
    let r = p.texto("Tempo (min)", 0);
    let campo = pos2(r.right() + 28.0, r.center().y);
    p.clicar_em(campo);
    p.tecla(Key::A, Modifiers::COMMAND);
    p.digitar("2");
    // O Enter termina o número e não abre o texto da forma.
    assert!(p.app.aberto.as_ref().unwrap().mesa.escrita.is_none());
    assert!(
        p.le("Do tempo total, 64,6 % é de operação."),
        "{:?}",
        p.tudo()
    );
    let m = [
        ("1", p.forma("Esperar o torno")),
        ("2", Rect::from_center_size(campo, vec2(40.0, 20.0))),
        ("3", p.texto("Do tempo total, 64,6 % é de operação.", 0)),
    ];
    p.foto("10_espera", None, None, &m);

    // 8. Os exemplos: sair sem salvar pergunta, e cada arquivo abre.
    p.clicar("Início");
    p.clicar("Não salvar");
    assert!(p.le("Abrir um desenho") && p.le("Importar um modelo do UTSim"));
    let exemplos = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../exemplos");
    for nome in [
        "basico",
        "horizontal",
        "blocos",
        "industrial",
        "mapa",
        "raias",
        "negocio",
        "sipoc",
    ] {
        p.app.abrir(&exemplos.join(format!("{nome}.fluxo")));
        p.olhar();
        assert!(p.le("Nada a corrigir."), "{nome}: {:?}", p.tudo());
    }
    let _ = std::fs::remove_dir_all(&dir);
}
