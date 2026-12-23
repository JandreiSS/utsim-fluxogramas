//! Pinta a lista de traços do núcleo com o egui, na mesa e no PNG.

use eframe::egui::epaint::{Mesh, PathShape, PathStroke};
use eframe::egui::{
    Align2, Color32, ColorImage, Context, FontFamily, FontId, Id, Painter, Pos2, Rect, Shape,
    Stroke, TextureHandle, TextureOptions, Vec2, pos2,
};
use utsim_fluxogramas_core::P;
use utsim_fluxogramas_core::desenho::{self, Ancora, Cor, Paleta, Traco};
use utsim_fluxogramas_core::figura::Figura;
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
            Traco::Imagem { ret, figura } => {
                let r = Rect::from_min_max(onde((ret.x0, ret.y0)), onde((ret.x1, ret.y1)));
                if let Some(t) = textura(p.ctx(), figura) {
                    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
                    p.image(t.id(), r, uv, Color32::WHITE);
                }
            }
        }
    }
}

/// A textura da imagem, guardada enquanto a imagem for a mesma.
fn textura(ctx: &Context, f: &Figura) -> Option<TextureHandle> {
    let id = Id::new("figura");
    let pronta: Option<(Figura, TextureHandle)> = ctx.data(|d| d.get_temp(id));
    if let Some((g, t)) = pronta
        && g.mesma(f)
    {
        return Some(t);
    }
    let lado = ctx.input(|i| i.max_texture_side).min(4096) as u32;
    let (w, h, pontos) = f.rgb(lado)?;
    let i = ColorImage::from_rgb([w as usize, h as usize], &pontos);
    let t = ctx.load_texture("figura", i, TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, (f.clone(), t.clone())));
    Some(t)
}

fn largura(esp: f64, zoom: f32) -> f32 {
    (esp as f32 * zoom).max(0.6)
}

/// O maior lado e a maior área do PNG, em pontos da imagem.
const LADO: f32 = 12_000.0;
const AREA: f32 = 36_000_000.0;

/// Os traços em papel claro como imagem, a duas vezes o tamanho (menos se for
/// enorme).
pub fn imagem(tracos: &[Traco]) -> Option<Imagem> {
    let r = desenho::limites(tracos)?;
    let tam = Vec2::new(r.largura() as f32, r.altura() as f32);
    let zoom = 2.0_f32
        .min(LADO / tam.x.max(tam.y))
        .min((AREA / (tam.x * tam.y)).sqrt());
    let ctx = eframe::egui::Context::default();
    utsim_ui_tema::install(&ctx);
    let mut cap = Captura::new(ctx, tam * zoom);
    Some(cap.imagem(2, |ui| {
        let p = ui.ctx().layer_painter(eframe::egui::LayerId::background());
        p.rect_filled(p.clip_rect(), 0.0, cor(Paleta::CLARA.fundo));
        pintar(&p, tracos, zoom, |q| {
            pos2((q.0 - r.x0) as f32 * zoom, (q.1 - r.y0) as f32 * zoom)
        });
    }))
}
