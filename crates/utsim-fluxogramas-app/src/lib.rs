//! UTSim Fluxogramas, a janela: a abertura, a escolha do tipo e a mesa de desenho com a
//! paleta, as propriedades e a conferência. O que é do desenho (formas, rotas, conferência,
//! saídas) mora em `utsim-fluxogramas-core`; aqui ficam o mouse, o teclado e os painéis.

pub mod app;
pub mod config;
pub mod mapa;
pub mod mesa;
pub mod paineis;
pub mod pintar;
pub mod relatorio;
pub mod texto;

pub use app::{Aberto, App, Tela};

pub const TITULO: &str = "UTSim Fluxogramas";

/// O ícone do app (o mesmo do lançador), na janela e na abertura.
pub const ICONE: &[u8] = include_bytes!("../../../assets/icone/familia/fluxogramas_256.png");
