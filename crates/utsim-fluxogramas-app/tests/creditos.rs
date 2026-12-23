//! A janela Créditos: a lista gerada das bibliotecas se lê inteira, toda biblioteca tem
//! licença, endereço e texto, e a janela abre na tela inicial e na mesa. Com
//! `UTSIM_CAPTURAS=<pasta>` ela vai para `creditos.png` e `creditos_mesa.png`.

use eframe::egui::{Context, Event, Key, Modifiers, vec2};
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
