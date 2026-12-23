//! A mesa do mapofluxograma: a planta no fundo, a lista de passos à esquerda e os símbolos que
//! se põem e se arrastam por cima. As dobras do caminho nascem ao puxar a linha.

use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontId, Key, PointerButton, RichText, Sense, Stroke, vec2,
};
use utsim_fluxogramas_core::carta::carta;
use utsim_fluxogramas_core::desenho::{self, Estilo, Paleta};
use utsim_fluxogramas_core::mapa::{self, Escala, Percurso};
use utsim_fluxogramas_core::vertical::passos;
use utsim_fluxogramas_core::{Documento, P};
use utsim_ui_tema::colors;

use crate::app::{Aberto, COR_APP};
use crate::mesa::{Mesa, andar_e_ampliar};
use crate::paineis::{simbolo_da_carta, titulo};
use crate::pintar::{cor, pintar};
use crate::texto::{decimal, fx, num, t, tx, vx};

/// O que o próximo clique na planta faz.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Modo {
    /// Põe o passo escolhido, se ele ainda não tem lugar.
    #[default]
    Passos,
    /// Marca o primeiro ponto da escala, ou o segundo.
    Escala(Option<P>),
}

/// O que se arrasta.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Puxa {
    Passo(u32),
    /// A dobra `k` do caminho que chega ao passo.
    Dobra(u32, usize),
}

/// O estado da vista do mapa.
#[derive(Default)]
pub struct Tela {
    pub mesa: Mesa,
    pub modo: Modo,
    /// O passo escolhido.
    pub passo: Option<u32>,
    puxa: Option<Puxa>,
}

impl Tela {
    pub fn ocupada(&self) -> bool {
        self.puxa.is_some() || self.mesa.ocupada()
    }
}

/// O que o painel pediu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pediu {
    Imagem,
    Modelo,
    Exportar(crate::relatorio::Folha),
    /// Voltar ao desenho, para pôr os passos.
    Desenho,
}

fn nome(d: &Documento, id: u32) -> String {
    d.forma(id)
        .map(|f| f.texto.split_whitespace().collect::<Vec<_>>().join(" "))
        .unwrap_or_default()
}

/// A lista de passos: o clique escolhe, e quem não tem lugar espera um clique na planta.
pub fn lista(ui: &mut egui::Ui, a: &mut Aberto) {
    let doc = &a.ed.doc;
    let p = mapa::percurso(doc);
    let faltam = mapa::a_por(doc, &p);
    let c = carta(doc);
    ui.add_space(6.0);
    titulo(ui, tx("mapa-passos"));
    ui.label(RichText::new(tx("mapa-passos_ajuda")).small().weak());
    ui.add_space(4.0);
    let mut escolhe = None;
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for (i, f) in passos(doc, &c).iter().enumerate() {
                let posto = p.postos.iter().find(|x| x.0 == f.id);
                let falta = faltam.contains(&f.id);
                let texto = format!("{}  {}", i + 1, nome(doc, f.id));
                let largura = ui.available_width();
                let r = ui
                    .push_id(f.id, |ui| {
                        ui.horizontal(|ui| {
                            let (q, _) = ui.allocate_exact_size(vec2(20.0, 22.0), Sense::hover());
                            simbolo_da_carta(ui.painter(), f.simbolo, q.center(), 7.0);
                            let cor = if falta { colors::WARNING } else { colors::TEXT };
                            // O texto vazio à direita encosta o nome na esquerda.
                            ui.add(
                                egui::Button::selectable(
                                    a.mapa.passo == Some(f.id),
                                    RichText::new(texto).color(cor),
                                )
                                .right_text("")
                                .min_size(vec2(largura - 28.0, 22.0))
                                .truncate(),
                            )
                        })
                        .inner
                    })
                    .inner;
                let dica = match posto {
                    _ if falta => tx("mapa-falta"),
                    Some((_, _, _, true)) => tx("mapa-tem_lugar"),
                    _ => tx("mapa-no_meio"),
                };
                if r.on_hover_text(dica).clicked() {
                    escolhe = Some((f.id, posto.map(|x| x.2)));
                }
            }
        });
    if let Some((id, onde)) = escolhe {
        a.mapa.passo = Some(id);
        a.mapa.modo = Modo::Passos;
        if let Some(p) = onde
            && !a.mapa.mesa.area.contains(a.mapa.mesa.na_tela(p))
        {
            a.mapa.mesa.centro = p;
        }
    }
}

/// O painel da direita: a planta, a escala, o que falta e a distância.
pub fn painel(ui: &mut egui::Ui, a: &mut Aberto) -> Option<Pediu> {
    let mut pedido = None;
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_space(6.0);
            titulo(ui, tx("mapa-planta"));
            let tem = a.ed.doc.mapa.tem_planta();
            if !tem {
                ui.label(RichText::new(tx("mapa-planta_ajuda")).small().weak());
            }
            ui.horizontal_wrapped(|ui| {
                let nome = if tem {
                    tx("mapa-trocar_imagem")
                } else {
                    tx("mapa-imagem")
                };
                let b = if tem {
                    egui::Button::new(nome)
                } else {
                    utsim_ui_tema::widgets::primary(nome)
                };
                if ui.add(b).on_hover_text(tx("mapa-imagem_ajuda")).clicked() {
                    pedido = Some(Pediu::Imagem);
                }
                if ui
                    .button(tx("mapa-modelo"))
                    .on_hover_text(tx("mapa-modelo_ajuda"))
                    .clicked()
                {
                    pedido = Some(Pediu::Modelo);
                }
            });
            if !tem {
                return;
            }
            ui.add_space(8.0);
            ui.separator();
            escala(ui, a);
            ui.add_space(8.0);
            ui.separator();
            let p = mapa::percurso(&a.ed.doc);
            conferir(ui, a, &p);
            ui.add_space(8.0);
            ui.separator();
            distancias(ui, a, &p);
            ui.add_space(8.0);
            ui.separator();
            titulo(ui, tx("mapa-exportar"));
            ui.horizontal_wrapped(|ui| {
                for f in crate::relatorio::Folha::TODAS {
                    if ui.button(f.nome()).clicked() {
                        pedido = Some(Pediu::Exportar(f));
                    }
                }
            });
            ui.add_space(12.0);
        });
    pedido
}

fn escala(ui: &mut egui::Ui, a: &mut Aberto) {
    titulo(ui, tx("mapa-escala"));
    if let Modo::Escala(um) = a.mapa.modo {
        let k = if um.is_none() {
            "mapa-escala_um"
        } else {
            "mapa-escala_dois"
        };
        ui.colored_label(colors::ACCENT, t(k));
        if ui.button(tx("mapa-cancelar")).clicked() {
            a.mapa.modo = Modo::Passos;
        }
        return;
    }
    if a.ed.doc.mapa.figura.is_none() && a.ed.doc.mapa.escala.is_some() {
        ui.label(RichText::new(tx("mapa-escala_pronta")).small().weak());
        return;
    }
    match a.ed.doc.mapa.escala {
        None => {
            ui.label(RichText::new(tx("mapa-escala_ajuda")).small().weak());
        }
        Some(e) => {
            let mut v = e.mede;
            ui.horizontal(|ui| {
                ui.label(tx("mapa-escala_mede"));
                let r = ui.add(
                    egui::DragValue::new(&mut v)
                        .speed(0.1)
                        .range(0.0..=1e6)
                        .custom_formatter(|x, _| num(x))
                        .custom_parser(utsim_ui_tema::campos::ler_numero),
                );
                ui.label(a.ed.doc.unidade_distancia.trim());
                if v != e.mede {
                    a.ed.comecar();
                    a.ed.doc.mapa.escala = Some(Escala { mede: v, ..e });
                } else if !r.dragged() && !r.has_focus() && !a.mapa.ocupada() {
                    a.ed.terminar();
                }
            });
            if e.mede <= 0.0 {
                ui.colored_label(colors::ACCENT, tx("mapa-escala_escreva"));
            }
        }
    }
    let nome = if a.ed.doc.mapa.escala.is_some() {
        tx("mapa-escala_refazer")
    } else {
        tx("mapa-escala_marcar")
    };
    if ui.button(nome).clicked() {
        a.mapa.modo = Modo::Escala(None);
    }
}

fn conferir(ui: &mut egui::Ui, a: &mut Aberto, p: &Percurso) {
    titulo(ui, tx("conf-titulo"));
    let v = mapa::avisos(&a.ed.doc, p, &t);
    if v.is_empty() {
        ui.colored_label(colors::SUCCESS, tx("conf-tudo_certo"));
    }
    for x in v {
        ui.colored_label(colors::WARNING, x);
    }
}

fn distancias(ui: &mut egui::Ui, a: &mut Aberto, p: &Percurso) {
    titulo(ui, tx("carta-distancia"));
    let u = a.ed.doc.unidade_distancia.trim().to_string();
    let Some(total) = p.total else {
        ui.label(RichText::new(tx("mapa-sem_escala")).weak());
        return;
    };
    ui.strong(fx(
        "mapa-total_e",
        &[
            ("d", vx(&num((total * 10.0).round() / 10.0))),
            ("u", vx(&u)),
        ],
    ));
    // Antes de o material andar na planta não há o que comparar.
    if p.distancias.is_empty() {
        return;
    }
    let v = mapa::diferentes(&a.ed.doc, p);
    for (id, d) in &v {
        let antes = a.ed.doc.forma(*id).and_then(|f| f.distancia);
        let args = [
            ("passo", vx(&nome(&a.ed.doc, *id))),
            ("d", vx(&num(*d))),
            ("u", vx(&u)),
            ("antes", vx(&antes.map_or("–".to_string(), num))),
        ];
        ui.label(RichText::new(fx("mapa-diferente", &args)).small());
    }
    if v.is_empty() {
        ui.label(RichText::new(tx("mapa-iguais")).small().weak());
    } else if ui
        .add(utsim_ui_tema::widgets::primary(tx("mapa-usar")))
        .on_hover_text(tx("mapa-usar_ajuda"))
        .clicked()
    {
        a.ed.mudar(mapa::usar_distancias);
    }
}

/// O que está embaixo do ponto: um símbolo, uma dobra ou a linha (o trecho e o pedaço dele).
enum Embaixo {
    Passo(u32),
    Dobra(u32, usize),
    Linha(u32, usize),
}

fn embaixo(p: &Percurso, onde: P, raio: f64, folga: f64) -> Option<Embaixo> {
    let perto = |q: P, r: f64| (q.0 - onde.0).hypot(q.1 - onde.1) <= r;
    // Uma dobra pode ficar debaixo do transporte que o app pôs no meio do caminho: ela ganha.
    let passo = p.postos.iter().rev().find(|x| perto(x.2, raio * 1.15));
    if let Some(x) = passo.filter(|x| x.3) {
        return Some(Embaixo::Passo(x.0));
    }
    for t in &p.trechos {
        let n = t.pts.len();
        for (k, q) in t.pts[1..n - 1].iter().enumerate() {
            if perto(*q, folga * 1.6) {
                return Some(Embaixo::Dobra(t.para, k));
            }
        }
    }
    if let Some(x) = passo {
        return Some(Embaixo::Passo(x.0));
    }
    for t in &p.trechos {
        for (k, s) in t.pts.windows(2).enumerate() {
            let (dx, dy) = (s[1].0 - s[0].0, s[1].1 - s[0].1);
            let c2 = dx * dx + dy * dy;
            if c2 <= 0.0 {
                continue;
            }
            let x = (((onde.0 - s[0].0) * dx + (onde.1 - s[0].1) * dy) / c2).clamp(0.0, 1.0);
            if perto((s[0].0 + x * dx, s[0].1 + x * dy), folga) {
                return Some(Embaixo::Linha(t.para, k));
            }
        }
    }
    None
}

/// A planta, com os passos.
pub fn mostrar(ui: &mut egui::Ui, a: &mut Aberto) -> Option<Pediu> {
    let (area, resp) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
    a.mapa.mesa.por_area(area);
    let e = Estilo {
        paleta: Paleta::CLARA,
        decimal: decimal(),
        t: &t,
    };
    let sem_passos = passos(&a.ed.doc, &carta(&a.ed.doc)).is_empty();
    if a.mapa.mesa.enquadrar {
        let r = a.ed.doc.mapa.quadro();
        a.mapa
            .mesa
            .enquadrar_tudo(r.crescer(a.ed.doc.mapa.raio() * 0.5));
    }
    let tem = a.ed.doc.mapa.tem_planta();
    if tem {
        andar_e_ampliar(ui, &mut a.mapa.mesa, &resp);
        gestos(ui, a, &resp);
        teclas(ui, a);
    }
    let p = ui.painter().with_clip_rect(area);
    p.rect_filled(area, 0.0, colors::BAR);
    if !tem || sem_passos {
        return vazio(ui, area, sem_passos);
    }
    let m = &a.mapa.mesa;
    let q = a.ed.doc.mapa.quadro();
    let folha = egui::Rect::from_min_max(m.na_tela((q.x0, q.y0)), m.na_tela((q.x1, q.y1)));
    p.rect_filled(folha.expand(1.0), 0.0, Color32::WHITE);
    pintar(&p, &desenho_do_mapa(&a.ed.doc, &e), m.zoom, |q| {
        m.na_tela(q)
    });
    enfeites(ui, &p, a, &resp);
    None
}

fn desenho_do_mapa(d: &Documento, e: &Estilo<'_>) -> Vec<desenho::Traco> {
    let mut v = mapa::planta(&d.mapa, e);
    v.extend(mapa::por_cima(d, &mapa::percurso(d), e));
    v
}

/// O que dizer quando ainda não há planta, ou não há passos.
fn vazio(ui: &mut egui::Ui, area: egui::Rect, sem_passos: bool) -> Option<Pediu> {
    let mut pedido = None;
    let r = egui::Rect::from_center_size(area.center(), vec2(460.0_f32.min(area.width()), 150.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(r), |ui| {
        ui.vertical_centered(|ui| {
            let (texto, botao, p) = if sem_passos {
                (tx("mapa-sem_passos"), tx("mapa-ir_desenho"), Pediu::Desenho)
            } else {
                (tx("mapa-sem_planta"), tx("mapa-imagem"), Pediu::Imagem)
            };
            ui.label(RichText::new(texto).size(16.0));
            ui.add_space(10.0);
            if ui.add(utsim_ui_tema::widgets::primary(botao)).clicked() {
                pedido = Some(p);
            }
        });
    });
    pedido
}

/// O próximo passo sem lugar, depois de `id` e, se não há, do começo.
fn proximo(d: &Documento, id: u32) -> Option<u32> {
    let lista = passos(d, &carta(d));
    let i = lista.iter().position(|f| f.id == id).unwrap_or(0);
    let falta = mapa::a_por(d, &mapa::percurso(d));
    (lista[i..].iter().chain(&lista[..i]))
        .map(|f| f.id)
        .find(|x| falta.contains(x))
}

/// O passo que o próximo clique põe.
fn a_por(a: &Aberto) -> Option<u32> {
    let p = mapa::percurso(&a.ed.doc);
    match a.mapa.passo {
        Some(id) if p.faltam.contains(&id) => Some(id),
        Some(_) => None,
        None => mapa::a_por(&a.ed.doc, &p).first().copied(),
    }
}

fn gestos(ui: &egui::Ui, a: &mut Aberto, resp: &egui::Response) {
    let m = &a.mapa.mesa;
    let onde = resp.interact_pointer_pos().map(|q| m.no_desenho(q));
    let folga = f64::from(8.0 / m.zoom);
    let raio = a.ed.doc.mapa.raio();
    if let Modo::Escala(um) = a.mapa.modo {
        if let (true, Some(p)) = (resp.clicked(), onde) {
            match um {
                None => a.mapa.modo = Modo::Escala(Some(p)),
                Some(q) if (q.0 - p.0).hypot(q.1 - p.1) > folga => {
                    // Quem já escreveu a medida a mantém; senão, ela espera a pessoa.
                    let mede = a.ed.doc.mapa.escala.map_or(0.0, |e| e.mede);
                    a.ed.mudar(|d| d.mapa.escala = Some(Escala { a: q, b: p, mede }));
                    a.mapa.modo = Modo::Passos;
                }
                Some(_) => {}
            }
        }
        return;
    }
    let de = ui
        .input(|i| i.pointer.press_origin())
        .map(|q| a.mapa.mesa.no_desenho(q));
    if resp.drag_started_by(PointerButton::Primary)
        && !a.mapa.mesa.ocupada()
        && let Some(p) = de
    {
        a.mapa.puxa = match embaixo(&mapa::percurso(&a.ed.doc), p, raio, folga) {
            Some(Embaixo::Passo(id)) => {
                a.mapa.passo = Some(id);
                Some(Puxa::Passo(id))
            }
            Some(Embaixo::Dobra(id, k)) => Some(Puxa::Dobra(id, k)),
            Some(Embaixo::Linha(id, k)) => {
                a.ed.comecar();
                a.ed.doc.mapa.dobras.entry(id).or_default().insert(k, p);
                Some(Puxa::Dobra(id, k))
            }
            None => {
                a.mapa.mesa.comecar_a_andar();
                None
            }
        };
        if a.mapa.puxa.is_some() {
            a.ed.comecar();
        }
    }
    if let Some(x) = a.mapa.puxa {
        if let Some(p) = onde {
            let m = &mut a.ed.doc.mapa;
            match x {
                Puxa::Passo(id) => {
                    m.lugares.insert(id, p);
                }
                Puxa::Dobra(id, k) => {
                    if let Some(q) = m.dobras.get_mut(&id).and_then(|v| v.get_mut(k)) {
                        *q = p;
                    }
                }
            }
        }
        if !resp.dragged() {
            a.mapa.puxa = None;
            a.ed.terminar();
        }
        return;
    }
    let Some(p) = onde else { return };
    if resp.double_clicked() {
        if let Some(Embaixo::Dobra(id, k)) = embaixo(&mapa::percurso(&a.ed.doc), p, raio, folga) {
            a.ed.mudar(|d| {
                if let Some(v) = d.mapa.dobras.get_mut(&id) {
                    v.remove(k);
                }
                d.mapa.dobras.retain(|_, v| !v.is_empty());
            });
        }
    } else if resp.clicked() {
        if let Some(id) = a_por(a) {
            a.ed.mudar(|d| d.mapa.lugares.insert(id, p));
            // O último que faltava não deixa nada escolhido, para um clique solto não mover.
            a.mapa.passo = proximo(&a.ed.doc, id);
        } else {
            a.mapa.passo = match embaixo(&mapa::percurso(&a.ed.doc), p, raio, folga) {
                Some(Embaixo::Passo(id)) => Some(id),
                _ => None,
            };
        }
    }
}

/// Tira o passo escolhido da planta.
fn tirar(a: &mut Aberto) {
    if let Some(id) = a.mapa.passo {
        a.ed.mudar(|d| {
            d.mapa.lugares.remove(&id);
            d.mapa.dobras.remove(&id);
        });
    }
}

fn teclas(ui: &egui::Ui, a: &mut Aberto) {
    if ui.ctx().egui_wants_keyboard_input() {
        return;
    }
    let foi = |m, k| ui.input_mut(|i| i.consume_key(m, k));
    use egui::Modifiers as M;
    if foi(M::COMMAND | M::SHIFT, Key::Z) || foi(M::COMMAND, Key::Y) {
        a.ed.refazer();
    } else if foi(M::COMMAND, Key::Z) {
        a.ed.desfazer();
    } else if foi(M::COMMAND, Key::Num0) {
        a.mapa.mesa.enquadrar = true;
    } else if foi(M::NONE, Key::Delete) || foi(M::NONE, Key::Backspace) {
        tirar(a);
    } else if foi(M::NONE, Key::Escape) {
        a.mapa.modo = Modo::Passos;
        a.mapa.passo = None;
    }
}

fn enfeites(ui: &egui::Ui, p: &egui::Painter, a: &Aberto, resp: &egui::Response) {
    let m = &a.mapa.mesa;
    let d = &a.ed.doc;
    let c = mapa::percurso(d);
    let raio = d.mapa.raio();
    // As dobras já feitas.
    for t in &c.trechos {
        for q in &t.pts[1..t.pts.len() - 1] {
            p.circle(
                m.na_tela(*q),
                4.5,
                Color32::WHITE,
                Stroke::new(1.5, COR_APP),
            );
        }
    }
    if let Some(x) = a
        .mapa
        .passo
        .and_then(|id| c.postos.iter().find(|x| x.0 == id))
    {
        let r = raio as f32 * m.zoom * 1.5;
        p.circle_stroke(m.na_tela(x.2), r, Stroke::new(2.5, COR_APP));
    }
    let hover = resp.hover_pos();
    if let Modo::Escala(um) = a.mapa.modo {
        if let Some(q) = hover {
            ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
            if let Some(um) = um {
                regua(p, m.na_tela(um), q);
            }
        }
        faixa(
            p,
            m,
            t(if um.is_none() {
                "mapa-escala_um"
            } else {
                "mapa-escala_dois"
            }),
        );
        return;
    }
    if let Some(e) = d.mapa.escala
        && d.mapa.figura.is_some()
    {
        regua(p, m.na_tela(e.a), m.na_tela(e.b));
    }
    if let Some(id) = a_por(a) {
        faixa(p, m, fx("mapa-clique", &[("passo", vx(&nome(d, id)))]));
        if hover.is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
        }
    } else if let Some(q) = hover {
        let folga = f64::from(8.0 / m.zoom);
        match embaixo(&c, m.no_desenho(q), raio, folga) {
            Some(Embaixo::Linha(..)) => {
                p.circle(q, 4.5, COR_APP, Stroke::new(1.5, Color32::WHITE));
                ui.ctx().set_cursor_icon(CursorIcon::Grab);
            }
            Some(_) => ui.ctx().set_cursor_icon(CursorIcon::Grab),
            None => {}
        }
    }
}

/// A linha da escala, com um risco em cada ponta.
fn regua(p: &egui::Painter, a: egui::Pos2, b: egui::Pos2) {
    let s = Stroke::new(2.0, colors::ERROR);
    p.line_segment([a, b], s);
    let d = (b - a).normalized().rot90() * 6.0;
    p.line_segment([a - d, a + d], s);
    p.line_segment([b - d, b + d], s);
}

/// O que fazer agora, no alto da planta.
fn faixa(p: &egui::Painter, m: &Mesa, texto: String) {
    let g = p.layout(
        texto,
        FontId::proportional(15.0),
        Color32::WHITE,
        m.area.width() - 60.0,
    );
    let r = Align2::CENTER_TOP.anchor_size(m.area.center_top() + vec2(0.0, 12.0), g.size());
    p.rect_filled(r.expand2(vec2(12.0, 6.0)), 6.0, cor([31, 41, 55]));
    p.galley(r.min, g, Color32::WHITE);
}
