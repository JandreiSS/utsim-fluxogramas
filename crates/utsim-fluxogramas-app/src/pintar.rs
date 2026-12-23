//! Pinta a lista de traços do núcleo com o egui, na mesa e no PNG.

use eframe::egui::epaint::{Mesh, PathShape, PathStroke};
use eframe::egui::{Align2, Color32, FontFamily, FontId, Painter, Pos2, Shape, Stroke, Vec2, pos2};
use utsim_fluxogramas_core::desenho::{self, Ancora, Cor, Estilo, Paleta, Traco};
use utsim_fluxogramas_core::{Documento, P, Rota};
use utsim_ui_tema::captura::{Captura, Imagem};

pub fn cor(c: Cor) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// Todas as curvas do contorno viram para o mesmo lado.
fn convexo(p: &[Pos2]) -> bool {
    let n = p.len();
    let (mut mais, mut menos) = (false, false);
    for i in 0..n {
        let (a, b, c) = (p[i], p[(i + 1) % n], p[(i + 2) % n]);
        let z = (b.x - a.x) * (c.y - b.y) - (b.y - a.y) * (c.x - b.x);
        mais |= z > 1e-3;
        menos |= z < -1e-3;
    }
    !(mais && menos)
}

/// Pinta os traços; `onde` leva o ponto do desenho para a tela.
pub fn pintar(p: &Painter, tracos: &[Traco], zoom: f32, onde: impl Fn(P) -> Pos2) {
    for t in tracos {
        match t {
            Traco::Poligono { pts, fundo, borda } => {
                let tela: Vec<Pos2> = pts.iter().map(|q| onde(*q)).collect();
                if let Some(f) = fundo {
                    if convexo(&tela) {
                        p.add(Shape::convex_polygon(tela.clone(), cor(*f), Stroke::NONE));
                    } else {
                        let mut m = Mesh::default();
                        for q in &tela {
                            m.colored_vertex(*q, cor(*f));
                        }
                        for [a, b, c] in desenho::triangulos(pts) {
                            m.add_triangle(a as u32, b as u32, c as u32);
                        }
                        p.add(Shape::mesh(m));
                    }
                }
                if let Some((c, esp)) = borda {
                    p.add(PathShape::closed_line(
                        tela,
                        PathStroke::new(largura(*esp, zoom), cor(*c)),
                    ));
                }
            }
            Traco::Linha {
                pts,
                cor: c,
                esp,
                tracejada,
            } => {
                let tela: Vec<Pos2> = pts.iter().map(|q| onde(*q)).collect();
                let s = Stroke::new(largura(*esp, zoom), cor(*c));
                if *tracejada {
                    p.extend(Shape::dashed_line(&tela, s, 5.0 * zoom, 4.0 * zoom));
                } else {
                    p.add(Shape::line(tela, s));
                }
            }
            Traco::Texto {
                x,
                y,
                ancora,
                tam,
                negrito,
                cor: c,
                texto,
            } => {
                // De meio em meio ponto, para o zoom não encher a textura das letras.
                let tam = (*tam as f32 * zoom * 2.0).round() / 2.0;
                if tam < 3.0 {
                    continue;
                }
                let familia = if *negrito {
                    FontFamily::Name(utsim_ui_tema::FAMILIA_NEGRITO.into())
                } else {
                    FontFamily::Proportional
                };
                let a = match ancora {
                    Ancora::Esquerda => Align2::LEFT_CENTER,
                    Ancora::Meio => Align2::CENTER_CENTER,
                    Ancora::Direita => Align2::RIGHT_CENTER,
                };
                p.text(onde((*x, *y)), a, texto, FontId::new(tam, familia), cor(*c));
            }
        }
    }
}

fn largura(esp: f64, zoom: f32) -> f32 {
    (esp as f32 * zoom).max(0.6)
}

/// O maior lado e a maior área do PNG, em pontos da imagem.
const LADO: f32 = 12_000.0;
const AREA: f32 = 36_000_000.0;

/// O desenho inteiro em papel claro como imagem, a duas vezes o tamanho (menos se for
/// enorme).
pub fn imagem(doc: &Documento, rotas: &[Rota]) -> Option<Imagem> {
    let e = Estilo {
        paleta: Paleta::CLARA,
        decimal: crate::texto::decimal(),
        t: &crate::texto::t,
    };
    let tracos = desenho::desenhar(doc, rotas, &e);
    let r = desenho::limites(&tracos)?;
    let tam = Vec2::new(r.largura() as f32, r.altura() as f32);
    let zoom = 2.0_f32
        .min(LADO / tam.x.max(tam.y))
        .min((AREA / (tam.x * tam.y)).sqrt());
    let ctx = eframe::egui::Context::default();
    utsim_ui_tema::install(&ctx);
    let mut cap = Captura::new(ctx, tam * zoom);
    Some(cap.imagem(2, |ui| {
        let p = ui.ctx().layer_painter(eframe::egui::LayerId::background());
        p.rect_filled(p.clip_rect(), 0.0, cor(e.paleta.fundo));
        pintar(&p, &tracos, zoom, |q| {
            pos2((q.0 - r.x0) as f32 * zoom, (q.1 - r.y0) as f32 * zoom)
        });
    }))
}
