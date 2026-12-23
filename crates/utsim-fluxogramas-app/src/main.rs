//! `utsim-fluxogramas`: abre a janela do UTSim Fluxogramas.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

use utsim_fluxogramas_app::{App, ICONE, TITULO};
use utsim_fluxogramas_core::modelos::Comeco;

/// O valor de `--<nome>=<valor>`, em qualquer posição.
fn argumento(nome: &str) -> Option<String> {
    let prefixo = format!("--{nome}=");
    std::env::args()
        .find_map(|a| a.strip_prefix(&prefixo).map(str::to_string))
        .filter(|v| !v.is_empty())
}

fn main() -> ExitCode {
    // A primeira vez segue a língua do sistema; a guardada vale por cima (`App::new`).
    utsim_idiomas::definir(utsim_idiomas::Idioma::inicial());
    if let Some(c) = utsim_ui_tema::janela::versao_ou_ajuda(
        std::env::args().nth(1).as_deref(),
        "utsim-fluxogramas",
        env!("CARGO_PKG_VERSION"),
        "utsim-fluxogramas [--utsim-abrir=<arquivo.fluxo ou modelo.ron>] [--exemplo=<tipo>]\n  \
         abre a janela do UTSim Fluxogramas; com --utsim-abrir, já no desenho (ou no modelo do\n  \
         UTSim, como fluxograma industrial); com --exemplo, no modelo pronto do tipo: basico,\n  \
         horizontal, blocos, industrial, mapa, raias, negocio ou sipoc",
    ) {
        return c;
    }
    // Um arquivo solto na linha de comando também abre (duplo clique no explorador).
    let abrir = argumento("utsim-abrir")
        .or_else(|| std::env::args().skip(1).find(|a| !a.starts_with("--")));
    let exemplo = argumento("exemplo").and_then(|t| Comeco::de_chave(&t));
    let options = eframe::NativeOptions {
        viewport: utsim_ui_tema::janela::viewport(
            TITULO,
            [1320.0, 820.0],
            [960.0, 560.0],
            Some(ICONE),
        ),
        ..Default::default()
    };
    let result = eframe::run_native(
        TITULO,
        options,
        Box::new(move |cc| {
            utsim_ui_tema::install(&cc.egui_ctx);
            utsim_ui_tema::usar_cor_do_app(&cc.egui_ctx, utsim_fluxogramas_app::app::COR_APP);
            let mut app = App::new(utsim_fluxogramas_app::config::arquivo());
            if let Some(c) = abrir {
                app.abrir_qualquer(std::path::Path::new(&c));
            } else if let Some(t) = exemplo {
                app.novo(t, true);
            }
            Ok(Box::new(app))
        }),
    );
    utsim_ui_tema::janela::saida(result)
}
