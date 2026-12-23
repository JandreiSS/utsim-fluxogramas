//! A janela Créditos: a lista gerada das bibliotecas se lê inteira, toda biblioteca tem
//! licença, endereço e texto, e a janela abre na tela inicial e na mesa. Com
//! `UTSIM_CAPTURAS=<pasta>` ela vai para `creditos.png` e `creditos_mesa.png`.

use eframe::egui::epaint::Shape;
use eframe::egui::{Context, Event, Key, Modifiers, Pos2, RawInput, Rect, vec2};
use utsim_fluxogramas_app::App;
use utsim_fluxogramas_app::app::CREDITOS;
use utsim_idiomas::{Idioma, definir_nesta_thread};
use utsim_ui_tema::captura::Captura;
use utsim_ui_tema::creditos;

#[test]
fn a_lista_das_bibliotecas() {
    let v = creditos::ler(CREDITOS).unwrap();
    assert!(v.len() > 100, "{}", v.len());
    for c in &v {
        assert!(!c.licenca.is_empty(), "{}: sem licença", c.nome);
        assert!(c.endereco.starts_with("http"), "{}: {}", c.nome, c.endereco);
        assert!(!c.textos.is_empty(), "{}: sem o texto", c.nome);
        assert!(!c.nome.starts_with("utsim-"), "{}", c.nome);
    }
    for nome in ["egui", "eframe", "image", "flate2", "rust_xlsxwriter"] {
        assert!(v.iter().any(|c| c.nome == nome), "{nome}");
    }
}

#[test]
fn a_janela_no_app() {
    definir_nesta_thread(Some(Idioma::PtBr));
    let exemplo =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../exemplos/industrial.fluxo");
    for (nome, mesa) in [("creditos", false), ("creditos_mesa", true)] {
        let mut app = App::new(None);
        if mesa {
            app.abrir(&exemplo);
        }
        let ctx = Context::default();
        utsim_ui_tema::install(&ctx);
        utsim_ui_tema::usar_cor_do_app(&ctx, utsim_fluxogramas_app::app::COR_APP);
        let mut cap = Captura::new(ctx, vec2(1300.0, 760.0));
        cap.imagem(2, |ui| app.draw(ui));
        assert!(!app.creditos.aberta());
        app.creditos.abrir();
        let img = cap.imagem(20, |ui| app.draw(ui));
        assert!(app.creditos.aberta());
        if let Some(c) = std::env::var_os("UTSIM_CAPTURAS") {
            let c = std::path::PathBuf::from(c).join(format!("{nome}.png"));
            img.salvar_png(&c).unwrap();
        }
        let esc = Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        cap.quadro(vec![esc], |ui| app.draw(ui));
        assert!(!app.creditos.aberta());
    }
}

/// O botão no rodapé sai inteiro com a fonte do sistema, no menor tamanho da janela, nas cinco
/// línguas e nas escalas de tela comuns.
#[test]
fn o_botao_inteiro_no_rodape() {
    let exemplo =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../exemplos/industrial.fluxo");
    for i in Idioma::TODOS {
        definir_nesta_thread(Some(i));
        let nome = utsim_ui_tema::texto::tx("creditos-titulo");
        for escala in [1.0, 1.25, 1.5] {
            let ctx = Context::default();
            utsim_ui_tema::install(&ctx);
            ctx.set_pixels_per_point(escala);
            let mut app = App::new(None);
            app.abrir(&exemplo);
            let tela = Rect::from_min_size(Pos2::ZERO, vec2(960.0, 560.0));
            let mut textos = Vec::new();
            for _ in 0..4 {
                let entrada = RawInput {
                    screen_rect: Some(tela),
                    ..RawInput::default()
                };
                let mut s = ctx.run_ui(entrada, |ui| app.draw(ui));
                s.textures_delta.clear();
                textos = s
                    .shapes
                    .iter()
                    .filter_map(|c| match &c.shape {
                        Shape::Text(t) => Some((
                            t.galley.text().to_string(),
                            t.galley.rect.translate(t.pos.to_vec2()),
                            c.clip_rect,
                        )),
                        _ => None,
                    })
                    .collect();
            }
            let achados: Vec<_> = textos.iter().filter(|t| t.0 == nome).collect();
            assert_eq!(achados.len(), 1, "{nome}");
            let (_, r, corte) = achados[0];
            // A folga do botão em volta do texto também precisa caber.
            let caixa = r.expand2(vec2(4.0, 1.0));
            assert!(
                corte.contains_rect(caixa) && tela.contains_rect(caixa),
                "{nome} {r:?} {corte:?}"
            );
            // Só o que aparece: o que a rolagem de um painel esconde não conta.
            for t in &textos {
                assert!(
                    t.0 == nome || !t.1.intersect(t.2).intersects(caixa),
                    "{nome} em cima de {}",
                    t.0
                );
            }
        }
    }
}
