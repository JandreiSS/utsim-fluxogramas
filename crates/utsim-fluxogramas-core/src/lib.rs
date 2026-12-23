//! UTSim Fluxogramas, o núcleo sem janela (`docs/plano.md`): o arquivo
//! `.fluxo`, as formas, as rotas das setas, o "arrumar", a conferência de cada tipo, a
//! importação de um modelo do UTSim e as saídas (SVG, HTML e Mermaid).
//!
//! Nenhum texto para a pessoa mora aqui: o que precisa de texto recebe a função que
//! traduz uma chave ([`Traduz`]).

pub mod arrumar;
pub mod carta;
pub mod conferencia;
pub mod desenho;
pub mod editor;
pub mod figura;
pub mod folhas;
pub mod forma;
pub mod formato;
pub mod importar;
pub mod mapa;
pub mod modelos;
pub mod pdf;
pub mod planilha;
pub mod relatorio;
pub mod rota;
pub mod saida;
pub mod texto;
pub mod vertical;

pub use editor::Editor;
pub use forma::{Lado, Ret};
pub use formato::{Documento, ErroArquivo, Forma, Ligacao, Raia, Simbolo, Tipo};
pub use rota::Rota;

/// Dá o texto de uma chave na língua de agora.
pub type Traduz<'a> = &'a dyn Fn(&str) -> String;

/// Um ponto do desenho.
pub type P = (f64, f64);
