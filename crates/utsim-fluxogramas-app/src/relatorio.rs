//! A vista das folhas: a prévia do que vai para o papel no meio da janela e, à direita, os
//! dados do cabeçalho, a comparação com o outro método e os botões de exportar.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use eframe::egui::{self, RichText, Sense, vec2};
use utsim_fluxogramas_core::folhas::Pagina;
use utsim_fluxogramas_core::formato::Metodo;
use utsim_fluxogramas_core::relatorio::{self, Achado};
use utsim_fluxogramas_core::vertical::{self, Pedido};
use utsim_fluxogramas_core::{Documento, Tipo, mapa, planilha};
use utsim_ui_tema::colors;

use crate::app::Aberto;
use crate::paineis::{campo, titulo};
use crate::texto::{decimal, fx, t, tx, vx};

/// O que ocupa o meio da janela.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Vista {
    #[default]
    Desenho,
    /// A folha de análise do fluxograma vertical.
    Analise,
    /// Os passos em cima da planta.
    Mapa,
    Relatorio,
}

impl Vista {
    pub fn do_tipo(tipo: Tipo) -> &'static [Vista] {
        match tipo {
            Tipo::Industrial => &[
                Vista::Desenho,
                Vista::Analise,
                Vista::Mapa,
                Vista::Relatorio,
            ],
            _ => &[Vista::Desenho, Vista::Relatorio],
        }
    }

    pub fn nome(self) -> &'static str {
        match self {
            Vista::Desenho => tx("rel-desenho"),
            Vista::Analise => tx("rel-folha"),
            Vista::Mapa => tx("rel-mapa"),
            Vista::Relatorio => tx("rel-relatorio"),
        }
    }

    pub fn ajuda(self) -> &'static str {
        match self {
            Vista::Desenho => tx("rel-desenho_ajuda"),
            Vista::Analise => tx("rel-folha_ajuda"),
            Vista::Mapa => tx("rel-mapa_ajuda"),
            Vista::Relatorio => tx("rel-relatorio_ajuda"),
        }
    }
}

/// Um arquivo com as folhas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Folha {
    Pdf,
    Html,
    Planilha,
}

impl Folha {
    pub const TODAS: [Folha; 3] = [Folha::Pdf, Folha::Html, Folha::Planilha];

    pub fn extensao(self) -> &'static str {
        match self {
            Folha::Pdf => "pdf",
            Folha::Html => "html",
            Folha::Planilha => "xlsx",
        }
    }

    pub fn nome(self) -> &'static str {
        match self {
            Folha::Pdf => tx("rel-pdf"),
            Folha::Html => tx("rel-html"),
            Folha::Planilha => tx("rel-planilha"),
        }
    }
}

/// O desenho do outro método, lido de novo quando o arquivo muda.
#[derive(Default)]
pub struct Outro {
    lido: Option<(PathBuf, Option<SystemTime>)>,
    pub doc: Option<Documento>,
    /// Por que não abriu.
    pub erro: Option<String>,
}

/// O caminho do outro desenho: um nome solto fica na pasta deste.
fn onde(comparar: &str, este: Option<&Path>) -> PathBuf {
    let c = PathBuf::from(comparar);
    match este.and_then(Path::parent) {
        Some(p) if c.is_relative() => p.join(c),
        _ => c,
    }
}

/// Como guardar o caminho: só o nome, se os dois estão na mesma pasta.
pub fn guardar(outro: &Path, este: Option<&Path>) -> String {
    match (este.and_then(Path::parent), outro.parent()) {
        (Some(a), Some(b)) if a == b => outro
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        _ => outro.display().to_string(),
    }
}

impl Outro {
    pub fn atualizar(&mut self, comparar: &str, este: Option<&Path>) {
        if comparar.trim().is_empty() {
            *self = Outro::default();
            return;
        }
        let c = onde(comparar, este);
        let quando = std::fs::metadata(&c).and_then(|m| m.modified()).ok();
        if self.lido.as_ref() == Some(&(c.clone(), quando)) {
            return;
        }
        (self.doc, self.erro) = match Documento::abrir(&c) {
            Ok((d, _)) if d.tipo == Tipo::Industrial => (Some(d), None),
            Ok(_) => (None, Some(tx("rel-outro_tipo").to_string())),
            Err(e) => (None, Some(fx(e.chave(), &[("e", vx(&e))]))),
        };
        self.lido = Some((c, quando));
    }
}

fn pedido<'a>(doc: &'a Documento, outro: Option<&'a Documento>) -> Pedido<'a> {
    Pedido {
        doc,
        outro,
        decimal: decimal(),
        t: &t,
    }
}

/// A conferência em palavras.
fn conferencia(a: &Aberto) -> Vec<Achado> {
    a.achados
        .iter()
        .map(|x| {
            let (problema, fazer) = crate::paineis::frases(&a.ed.doc, x);
            Achado {
                peso: crate::paineis::nome_peso(x.peso).to_string(),
                problema,
                fazer,
            }
        })
        .collect()
}

/// As folhas do que se pediu.
pub fn folhas(a: &Aberto, v: Vista) -> Vec<Pagina> {
    let p = pedido(&a.ed.doc, a.outro.doc.as_ref());
    match v {
        Vista::Analise => vertical::folhas(&p),
        Vista::Mapa => mapa::folhas(&p),
        _ => relatorio::folhas(&p, &a.rotas, &conferencia(a)),
    }
}

/// Os bytes do arquivo pedido.
pub fn bytes(a: &Aberto, v: Vista, f: Folha) -> Result<Vec<u8>, String> {
    let nome = a.ed.doc.nome.trim();
    Ok(match f {
        Folha::Pdf => utsim_fluxogramas_core::pdf::pdf(&folhas(a, v), nome),
        Folha::Html => {
            let lingua = utsim_idiomas::atual().codigo();
            utsim_fluxogramas_core::saida::html_folhas(&folhas(a, v), nome, lingua).into_bytes()
        }
        Folha::Planilha => {
            let p = pedido(&a.ed.doc, a.outro.doc.as_ref());
            // No vertical, a planilha é a da folha: a que tem as contas.
            if v == Vista::Mapa {
                planilha::relatorio(nome, &[mapa::tabela(p.doc, p.decimal, p.t)])?
            } else if a.ed.doc.tipo == Tipo::Industrial {
                planilha::planilha(&p)?
            } else {
                planilha::relatorio(nome, &relatorio::tabelas(&p, &conferencia(a)))?
            }
        }
    })
}

/// As folhas prontas e do que elas foram feitas.
pub struct Guardadas {
    chave: (Vista, &'static str),
    doc: Documento,
    outro: Option<Documento>,
    achados: Vec<utsim_fluxogramas_core::conferencia::Achado>,
    folhas: Vec<Pagina>,
}

/// O que o painel pediu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pediu {
    Exportar(Folha),
    EscolherOutro,
    CriarProposto,
}

/// O painel da direita.
pub fn painel(ui: &mut egui::Ui, a: &mut Aberto) -> Option<Pediu> {
    let vertical = a.ed.doc.tipo == Tipo::Industrial;
    let mut pedido = None;
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_space(6.0);
            titulo(
                ui,
                if a.vista == Vista::Analise {
                    tx("rel-exportar")
                } else {
                    tx("rel-exportar_relatorio")
                },
            );
            ui.horizontal_wrapped(|ui| {
                for f in Folha::TODAS {
                    let b = if f == Folha::Pdf {
                        utsim_ui_tema::widgets::primary(f.nome())
                    } else {
                        egui::Button::new(f.nome())
                    };
                    if ui.add(b).clicked() {
                        pedido = Some(Pediu::Exportar(f));
                    }
                }
            });
            ui.add_space(8.0);
            ui.separator();
            titulo(ui, tx("rel-cabecalho"));
            campo(ui, &mut a.ed, tx("folha-processo"), 1, |d| {
                Some(&mut d.nome)
            });
            campo(ui, &mut a.ed, tx("folha-produto"), 1, |d| {
                Some(&mut d.estudo.produto)
            });
            campo(ui, &mut a.ed, tx("folha-setor"), 1, |d| {
                Some(&mut d.estudo.setor)
            });
            campo(ui, &mut a.ed, tx("folha-autor"), 1, |d| {
                Some(&mut d.estudo.autor)
            });
            campo(ui, &mut a.ed, tx("folha-data"), 1, |d| {
                Some(&mut d.estudo.data)
            });
            if !vertical {
                return;
            }
            ui.label(tx("folha-metodo"));
            let mut m = a.ed.doc.estudo.metodo;
            ui.horizontal(|ui| {
                for x in [Metodo::Atual, Metodo::Proposto] {
                    ui.radio_value(&mut m, x, t(&format!("metodo-{}", x.chave())));
                }
            });
            if m != a.ed.doc.estudo.metodo {
                a.ed.mudar(|d| d.estudo.metodo = m);
            }
            ui.add_space(8.0);
            ui.separator();
            titulo(ui, tx("rel-comparar"));
            comparar(ui, a, &mut pedido);
            ui.add_space(12.0);
        });
    pedido
}

fn comparar(ui: &mut egui::Ui, a: &mut Aberto, pedido: &mut Option<Pediu>) {
    let com = a.ed.doc.estudo.comparar.clone();
    if com.is_empty() {
        ui.label(RichText::new(tx("rel-comparar_ajuda")).small().weak());
        if ui.button(tx("rel-escolher_outro")).clicked() {
            *pedido = Some(Pediu::EscolherOutro);
        }
        if a.ed.doc.estudo.metodo == Metodo::Atual
            && ui
                .button(tx("rel-criar_proposto"))
                .on_hover_text(tx("rel-criar_proposto_ajuda"))
                .clicked()
        {
            *pedido = Some(Pediu::CriarProposto);
        }
        return;
    }
    let nome = Path::new(&com)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    ui.label(nome).on_hover_text(&com);
    if let Some(e) = &a.outro.erro {
        ui.colored_label(colors::ERROR, e);
    } else if let Some(o) = &a.outro.doc
        && o.estudo.metodo == a.ed.doc.estudo.metodo
    {
        ui.colored_label(colors::WARNING, tx("rel-mesmo_metodo"));
    }
    ui.horizontal(|ui| {
        if ui.button(tx("rel-trocar_outro")).clicked() {
            *pedido = Some(Pediu::EscolherOutro);
        }
        if ui.button(tx("rel-tirar_outro")).clicked() {
            a.ed.mudar(|d| d.estudo.comparar.clear());
        }
    });
}

/// As folhas, uma embaixo da outra, na largura que couber.
pub fn previa(ui: &mut egui::Ui, a: &Aberto) {
    // Montar as folhas custa: só de novo quando algo delas mudou.
    let chave = (a.vista, utsim_idiomas::atual().codigo());
    let mut guardadas = a.folhas.borrow_mut();
    let velha = guardadas.as_ref().is_none_or(|g| {
        g.chave != chave || g.doc != a.ed.doc || g.outro != a.outro.doc || g.achados != a.achados
    });
    if velha {
        *guardadas = Some(Guardadas {
            chave,
            doc: a.ed.doc.clone(),
            outro: a.outro.doc.clone(),
            achados: a.achados.clone(),
            folhas: folhas(a, a.vista),
        });
    }
    let folhas = guardadas.as_ref().map_or(&[][..], |g| &g.folhas);
    egui::Frame::new().fill(colors::BAR).show(ui, |ui| {
        egui::ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(14.0);
                let cabe = ui.available_width() - 40.0;
                ui.vertical_centered(|ui| {
                    for f in folhas {
                        let zoom = (cabe / f.largura as f32).clamp(0.9, 1.6);
                        let tam = vec2(f.largura as f32, f.altura as f32) * zoom;
                        let (r, _) = ui.allocate_exact_size(tam, Sense::hover());
                        if ui.is_rect_visible(r) {
                            let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
                            p.rect_filled(r, 0.0, egui::Color32::WHITE);
                            crate::pintar::pintar(&p, &f.tracos, zoom, |q| {
                                r.min + vec2(q.0 as f32, q.1 as f32) * zoom
                            });
                        }
                        ui.add_space(14.0);
                    }
                });
            });
    });
}
