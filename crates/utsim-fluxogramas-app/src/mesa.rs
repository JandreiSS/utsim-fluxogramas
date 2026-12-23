//! A mesa: a folha sem fim onde se desenha. Aqui ficam o zoom, a escolha, os gestos do mouse
//! (mover, esticar, ligar, marcar uma área, andar), o teclado e o texto editado no lugar.

use std::collections::BTreeSet;

use eframe::egui::{
    self, Align2, Color32, CursorIcon, Event, FontId, Key, Modifiers, PointerButton, Pos2, Rect,
    Sense, Stroke, StrokeKind, Vec2, pos2, vec2,
};
use utsim_fluxogramas_core::arrumar::na_grade;
use utsim_fluxogramas_core::conferencia::Alvo;
use utsim_fluxogramas_core::desenho::{self, Estilo, Paleta};
use utsim_fluxogramas_core::editor::{self, lado_perto};
use utsim_fluxogramas_core::{Documento, Forma, Lado, P, Ret, Rota, Simbolo, forma};

use crate::app::{Aberto, COR_APP};
use crate::config::Config;
use crate::pintar::{cor, pintar};
use crate::texto::{decimal, t, tx};

const MENOR_ZOOM: f32 = 0.1;
const MAIOR_ZOOM: f32 = 4.0;
/// Abaixo disto o texto das formas não se lê.
const LEGIVEL: f32 = 0.9;
/// O alcance do mouse, em pontos da tela.
const ALCANCE: f32 = 8.0;

/// O que o mouse está fazendo.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Gesto {
    #[default]
    Nada,
    /// Move as formas: de onde o mouse saiu e onde cada uma estava.
    Mover { de: P, antes: Vec<(u32, f64, f64)> },
    /// Marca uma área.
    Area { de: P, ate: P },
    /// Puxa uma seta nova.
    Ligar { de: u32, lado: Lado, ate: P },
    /// Estica uma forma pelo canto.
    Esticar { id: u32, de: P, w: f64, h: f64 },
    /// Muda a altura de uma raia.
    Raia(usize),
    /// Anda pela folha.
    Andar,
}

/// O texto que está sendo editado em cima da forma ou da seta.
#[derive(Clone, Debug, PartialEq)]
pub struct Escrita {
    pub id: u32,
    pub texto: String,
    novo: bool,
}

pub struct Mesa {
    /// O ponto do desenho no meio da tela.
    pub centro: P,
    pub zoom: f32,
    /// Enquadrar o desenho no próximo quadro.
    pub enquadrar: bool,
    /// O desenho acabou de abrir: um muito grande começa num tamanho que dá para ler.
    abrindo: bool,
    /// O último enquadramento: o tamanho da área, o centro, o zoom e se o desenho abria.
    enquadrado: Option<(Vec2, P, f32, bool)>,
    /// Um campo dos painéis tinha o teclado no começo do quadro.
    pub campo_em_uso: bool,
    /// As formas e as setas escolhidas (os ids não se repetem entre elas).
    pub escolha: BTreeSet<u32>,
    pub gesto: Gesto,
    pub escrita: Option<Escrita>,
    /// O símbolo que vem sendo arrastado da paleta.
    pub da_paleta: Option<Simbolo>,
    /// Onde a mesa foi desenhada no último quadro.
    pub area: Rect,
}

impl Default for Mesa {
    fn default() -> Mesa {
        Mesa {
            centro: (0.0, 0.0),
            zoom: 1.0,
            enquadrar: true,
            abrindo: true,
            enquadrado: None,
            campo_em_uso: false,
            escolha: BTreeSet::new(),
            gesto: Gesto::Nada,
            escrita: None,
            da_paleta: None,
            area: Rect::ZERO,
        }
    }
}

impl Mesa {
    /// Há um gesto ou um texto pela metade.
    pub fn ocupada(&self) -> bool {
        self.gesto != Gesto::Nada || self.escrita.is_some()
    }

    /// As formas que o gesto de agora está mudando.
    pub fn mexidas(&self) -> Option<BTreeSet<u32>> {
        match &self.gesto {
            Gesto::Mover { antes, .. } => Some(antes.iter().map(|a| a.0).collect()),
            Gesto::Esticar { id, .. } => Some(BTreeSet::from([*id])),
            _ => None,
        }
    }

    /// Tira da escolha o que não existe mais.
    pub fn limpar_escolha(&mut self, d: &Documento) {
        self.escolha
            .retain(|id| d.forma(*id).is_some() || d.ligacao(*id).is_some());
        if self
            .escrita
            .as_ref()
            .is_some_and(|e| !e.novo && d.forma(e.id).is_none() && d.ligacao(e.id).is_none())
        {
            self.escrita = None;
        }
    }

    pub fn na_tela(&self, p: P) -> Pos2 {
        let c = self.area.center();
        pos2(
            c.x + (p.0 - self.centro.0) as f32 * self.zoom,
            c.y + (p.1 - self.centro.1) as f32 * self.zoom,
        )
    }

    pub fn no_desenho(&self, p: Pos2) -> P {
        let c = self.area.center();
        (
            self.centro.0 + ((p.x - c.x) / self.zoom) as f64,
            self.centro.1 + ((p.y - c.y) / self.zoom) as f64,
        )
    }

    fn ret_na_tela(&self, r: &Ret) -> Rect {
        Rect::from_min_max(self.na_tela((r.x0, r.y0)), self.na_tela((r.x1, r.y1)))
    }

    /// Muda o zoom mantendo parado o ponto `em` da tela.
    pub fn ampliar(&mut self, fator: f32, em: Pos2) {
        let antes = self.no_desenho(em);
        self.zoom = (self.zoom * fator).clamp(MENOR_ZOOM, MAIOR_ZOOM);
        let depois = self.no_desenho(em);
        self.centro.0 += antes.0 - depois.0;
        self.centro.1 += antes.1 - depois.1;
    }

    /// Mostra o quadro inteiro.
    pub fn enquadrar_tudo(&mut self, r: Ret) {
        self.abrindo = false;
        self.enquadrar_em(Some(r), 4.0);
    }

    /// Diz onde a mesa está na tela. Se a área muda de tamanho (a janela maximiza logo depois
    /// de abrir) e a pessoa não mexeu no zoom nem na posição, o desenho se enquadra de novo.
    pub fn por_area(&mut self, area: Rect) {
        self.area = area;
        if let Some((tam, centro, zoom, abrindo)) = self.enquadrado
            && tam != area.size()
        {
            self.enquadrado = None;
            if (centro, zoom) == (self.centro, self.zoom) && !self.ocupada() {
                self.enquadrar = true;
                self.abrindo = abrindo;
            }
        }
    }

    /// O arrasto em curso anda pela folha.
    pub fn comecar_a_andar(&mut self) {
        self.gesto = Gesto::Andar;
    }

    fn enquadrar_em(&mut self, r: Option<Ret>, maior: f32) {
        self.enquadrar = false;
        let abrindo = std::mem::take(&mut self.abrindo);
        let Some(r) = r else {
            self.centro = (0.0, 0.0);
            self.zoom = 1.0;
            return;
        };
        let x = self.area.width() / r.largura().max(1.0) as f32;
        let y = self.area.height() / r.altura().max(1.0) as f32;
        self.zoom = (x.min(y) * 0.96).clamp(MENOR_ZOOM, maior);
        self.centro = r.centro();
        if abrindo && self.zoom < LEGIVEL {
            // Do começo do desenho; o que cabe inteiro num sentido fica no meio dele.
            self.zoom = LEGIVEL;
            let z = f64::from(LEGIVEL);
            let (w, h) = (f64::from(self.area.width()), f64::from(self.area.height()));
            self.centro.0 = self.centro.0.min(r.x0 + w / z / 2.0);
            self.centro.1 = self.centro.1.min(r.y0 + h / z / 2.0);
        }
        self.enquadrado = Some((self.area.size(), self.centro, self.zoom, abrindo));
    }

    /// Escolhe o alvo de um achado da conferência e o traz para o meio da tela.
    pub fn mostrar_alvo(&mut self, d: &Documento, rotas: &[Rota], alvo: Alvo) {
        let (id, c) = match alvo {
            Alvo::Forma(id) => (Some(id), d.forma(id).map(Forma::centro)),
            Alvo::Ligacao(id) => {
                let r = rotas.iter().find(|r| r.id == id);
                (Some(id), r.map(|r| r.pontos[r.pontos.len() / 2]))
            }
            Alvo::Raia(id) => {
                let i = d.raias.iter().position(|r| r.id == id);
                let meio = i.map(|i| d.faixa(i)).map(|(a, b)| (a + b) / 2.0);
                (None, meio.map(|y| (self.centro.0, y)))
            }
        };
        self.escolha = id.into_iter().collect();
        if let Some(c) = c {
            self.centro = c;
        }
    }

    /// O zoom no rodapé.
    pub fn controles_do_zoom(&mut self, ui: &mut egui::Ui) {
        if ui
            .button(tx("mesa-enquadrar"))
            .on_hover_text(tx("mesa-enquadrar_ajuda"))
            .clicked()
        {
            self.enquadrar = true;
        }
        let meio = self.area.center();
        if ui.button("+").clicked() {
            self.ampliar(1.25, meio);
        }
        let pct = format!("{:.0} %", self.zoom * 100.0);
        if ui
            .button(pct)
            .on_hover_text(tx("mesa-zoom_ajuda"))
            .clicked()
        {
            self.ampliar(1.0 / self.zoom, meio);
        }
        if ui.button("–").clicked() {
            self.ampliar(0.8, meio);
        }
    }
}

/// A forma de cima no ponto, com uma folga em volta.
fn forma_em(d: &Documento, p: P, folga: f64) -> Option<&Forma> {
    d.formas.iter().rev().find(|f| {
        forma::dentro(&forma::contorno(f), p)
            || (folga > 0.0 && f.ret().crescer(folga).contem(p))
            || forma::rotulo_fora(f).is_some_and(|r| r.contem(p))
    })
}

/// A seta mais perto do ponto.
fn seta_em(rotas: &[Rota], p: P, alcance: f64) -> Option<u32> {
    let mut melhor: Option<(f64, u32)> = None;
    for r in rotas {
        let no_texto = r.rotulo.is_some_and(|x| x.contem(p));
        let d = r
            .pontos
            .windows(2)
            .map(|s| distancia(p, s[0], s[1]))
            .fold(if no_texto { 0.0 } else { f64::INFINITY }, f64::min);
        if d <= alcance && melhor.is_none_or(|(m, _)| d < m) {
            melhor = Some((d, r.id));
        }
    }
    melhor.map(|(_, id)| id)
}

fn distancia(p: P, a: P, b: P) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = ((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy).max(1e-9);
    let t = t.clamp(0.0, 1.0);
    (a.0 + t * dx - p.0).hypot(a.1 + t * dy - p.1)
}

/// Põe o centro na grade, para formas de tamanhos diferentes se alinharem pelo meio.
fn centro_na_grade(f: &mut Forma) {
    let (x, y) = f.centro();
    f.centrar(na_grade(x), na_grade(y));
}

/// Desenha a mesa e trata o mouse e o teclado.
pub fn mostrar(ui: &mut egui::Ui, a: &mut Aberto, config: &Config) {
    let (area, resp) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
    a.mesa.por_area(area);
    let paleta = if config.papel_claro {
        Paleta::CLARA
    } else {
        Paleta::ESCURA
    };
    let estilo = Estilo {
        paleta,
        decimal: decimal(),
        t: &t,
    };
    if a.mesa.enquadrar {
        let tracos = desenho::desenhar(&a.ed.doc, &a.rotas, &estilo);
        a.mesa.enquadrar_em(desenho::limites(&tracos), 1.25);
    }
    andar_e_ampliar(ui, &mut a.mesa, &resp);
    mouse(ui, a, &resp, config);
    receber_da_paleta(ui, a, config);
    if a.mesa.escrita.is_none() && !a.mesa.campo_em_uso && !ui.ctx().egui_wants_keyboard_input() {
        teclado(ui, a, &resp);
    }

    let p = ui.painter().with_clip_rect(area);
    p.rect_filled(area, 0.0, cor(paleta.fundo));
    if !config.sem_grade {
        grade(&p, &a.mesa, paleta);
    }
    let m = &a.mesa;
    let tracos = desenho::desenhar(&a.ed.doc, &a.rotas, &estilo);
    pintar(&p, &tracos, m.zoom, |q| m.na_tela(q));
    enfeites(ui, &p, a, &resp, paleta);
    if a.ed.doc.formas.is_empty() && a.mesa.da_paleta.is_none() {
        p.text(
            area.center(),
            Align2::CENTER_CENTER,
            tx("mesa-vazia"),
            FontId::proportional(16.0),
            cor(paleta.fraco),
        );
    }
    escrever(ui, a);
    menu(&resp, a);
}

fn grade(p: &egui::Painter, m: &Mesa, paleta: Paleta) {
    let mut passo = 20.0;
    while passo as f32 * m.zoom < 14.0 {
        passo *= 2.0;
    }
    let (a, b) = (m.no_desenho(m.area.min), m.no_desenho(m.area.max));
    let c = cor(paleta.grade);
    let mut x = (a.0 / passo).floor() * passo;
    while x <= b.0 {
        let mut y = (a.1 / passo).floor() * passo;
        while y <= b.1 {
            p.rect_filled(
                Rect::from_center_size(m.na_tela((x, y)), Vec2::splat(1.6)),
                0.0,
                c,
            );
            y += passo;
        }
        x += passo;
    }
}

/// A roda anda, Ctrl com a roda amplia, e o botão do meio, o direito ou Espaço arrastam.
pub fn andar_e_ampliar(ui: &egui::Ui, m: &mut Mesa, resp: &egui::Response) {
    if resp.contains_pointer() {
        let (fator, rolou, onde) =
            ui.input(|i| (i.zoom_delta(), i.smooth_scroll_delta, i.pointer.hover_pos()));
        if fator != 1.0 {
            m.ampliar(fator, onde.unwrap_or(m.area.center()));
        } else if rolou != Vec2::ZERO {
            m.centro.0 -= (rolou.x / m.zoom) as f64;
            m.centro.1 -= (rolou.y / m.zoom) as f64;
        }
    }
    let espaco = ui.input(|i| i.key_down(Key::Space)) && m.escrita.is_none();
    let botao = [PointerButton::Middle, PointerButton::Secondary]
        .into_iter()
        .any(|b| resp.drag_started_by(b));
    if botao || (espaco && resp.drag_started_by(PointerButton::Primary)) {
        m.gesto = Gesto::Andar;
    }
    if m.gesto == Gesto::Andar {
        let d = resp.drag_delta();
        m.centro.0 -= (d.x / m.zoom) as f64;
        m.centro.1 -= (d.y / m.zoom) as f64;
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        if !resp.dragged() {
            m.gesto = Gesto::Nada;
        }
    }
}

/// As portas só respondem numa forma que aparece grande o bastante para sobrar meio.
fn portas_valem(m: &Mesa, f: &Forma) -> bool {
    f.w.min(f.h) as f32 * m.zoom >= 26.0
}

fn alca(m: &Mesa, d: &Documento) -> Option<(u32, Pos2)> {
    let id = *m.escolha.iter().next().filter(|_| m.escolha.len() == 1)?;
    let f = d.forma(id)?;
    let pode = !forma::texto_fora(f.simbolo) && f.simbolo != Simbolo::Conector;
    pode.then(|| (id, m.na_tela((f.x + f.w, f.y + f.h))))
}

/// A divisa de raias embaixo do ponto.
fn divisa(m: &Mesa, d: &Documento, p: P) -> Option<usize> {
    (0..d.raias.len()).find(|&i| ((d.faixa(i).1 - p.1).abs() as f32) * m.zoom < 5.0)
}

fn mouse(ui: &egui::Ui, a: &mut Aberto, resp: &egui::Response, config: &Config) {
    if a.mesa.gesto == Gesto::Andar {
        return;
    }
    let alcance = (ALCANCE / a.mesa.zoom) as f64;
    let juntar = ui.input(|i| i.modifiers.shift || i.modifiers.command);
    if resp.drag_started_by(PointerButton::Primary) {
        fechar_escrita(a);
        let onde = ui
            .input(|i| i.pointer.press_origin())
            .unwrap_or(a.mesa.area.center());
        comecar(a, onde, alcance, juntar);
    }
    let agora = resp
        .interact_pointer_pos()
        .or_else(|| ui.input(|i| i.pointer.latest_pos()));
    if a.mesa.gesto != Gesto::Nada
        && let Some(q) = agora
    {
        // Perto da borda a folha anda junto.
        if resp.dragged() {
            let perto = a.mesa.area.shrink(24.0);
            let fora = q - q.clamp(perto.min, perto.max);
            if fora != Vec2::ZERO && !matches!(a.mesa.gesto, Gesto::Raia(_)) {
                let v = fora * 0.25 / a.mesa.zoom;
                a.mesa.centro.0 += f64::from(v.x.clamp(-12.0, 12.0));
                a.mesa.centro.1 += f64::from(v.y.clamp(-12.0, 12.0));
                ui.ctx().request_repaint();
            }
        }
        let p = a.mesa.no_desenho(q);
        seguir(a, p, config);
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            a.ed.cancelar();
            a.mesa.gesto = Gesto::Nada;
        } else if !resp.dragged_by(PointerButton::Primary) {
            soltar(a, p, alcance, juntar, config);
        }
    }
    let Some(q) = resp.interact_pointer_pos() else {
        cursor(ui, a, resp, alcance);
        return;
    };
    let p = a.mesa.no_desenho(q);
    if resp.double_clicked() {
        let alvo = forma_em(&a.ed.doc, p, 0.0)
            .map(|f| f.id)
            .or_else(|| seta_em(&a.rotas, p, alcance));
        if let Some(id) = alvo {
            editar(a, id);
        }
    } else if resp.clicked() || resp.secondary_clicked() {
        fechar_escrita(a);
        let alvo = forma_em(&a.ed.doc, p, 0.0)
            .map(|f| f.id)
            .or_else(|| seta_em(&a.rotas, p, alcance));
        let m = &mut a.mesa;
        match alvo {
            Some(id) if juntar && resp.clicked() => {
                if !m.escolha.remove(&id) {
                    m.escolha.insert(id);
                }
            }
            Some(id) if resp.clicked() || !m.escolha.contains(&id) => {
                m.escolha = BTreeSet::from([id]);
            }
            Some(_) => {}
            None if !juntar => m.escolha.clear(),
            None => {}
        }
    }
}

fn comecar(a: &mut Aberto, onde: Pos2, alcance: f64, juntar: bool) {
    let p = a.mesa.no_desenho(onde);
    let d = &a.ed.doc;
    if let Some((id, q)) = alca(&a.mesa, d)
        && q.distance(onde) <= ALCANCE + 1.0
        && let Some(f) = d.forma(id)
    {
        let (w, h) = (f.w, f.h);
        a.ed.comecar();
        a.mesa.gesto = Gesto::Esticar { id, de: p, w, h };
        return;
    }
    let da_porta = forma_em(d, p, alcance)
        .filter(|f| portas_valem(&a.mesa, f))
        .and_then(|f| lado_perto(f, p, alcance).map(|l| (f.id, l)));
    if let Some((de, lado)) = da_porta {
        a.mesa.gesto = Gesto::Ligar { de, lado, ate: p };
        return;
    }
    if let Some(id) = forma_em(d, p, 0.0).map(|f| f.id) {
        if !a.mesa.escolha.contains(&id) {
            if !juntar {
                a.mesa.escolha.clear();
            }
            a.mesa.escolha.insert(id);
        }
        let antes = d
            .formas
            .iter()
            .filter(|f| a.mesa.escolha.contains(&f.id))
            .map(|f| (f.id, f.x, f.y))
            .collect();
        a.ed.comecar();
        a.mesa.gesto = Gesto::Mover { de: p, antes };
        return;
    }
    if let Some(i) = divisa(&a.mesa, d, p) {
        a.ed.comecar();
        a.mesa.gesto = Gesto::Raia(i);
        return;
    }
    a.mesa.gesto = Gesto::Area { de: p, ate: p };
}

fn seguir(a: &mut Aberto, p: P, config: &Config) {
    match &mut a.mesa.gesto {
        Gesto::Mover { de, antes } => {
            let (dx, dy) = (p.0 - de.0, p.1 - de.1);
            for (id, x, y) in antes.iter() {
                if let Some(f) = a.ed.doc.forma_mut(*id) {
                    (f.x, f.y) = (x + dx, y + dy);
                    if !config.sem_grade {
                        centro_na_grade(f);
                    }
                }
            }
        }
        Gesto::Esticar { id, de, w, h } => {
            if let Some(f) = a.ed.doc.forma_mut(*id) {
                let passo = |v: f64| {
                    let v = if config.sem_grade {
                        v
                    } else {
                        (v / 20.0).round() * 20.0
                    };
                    v.clamp(40.0, 2000.0)
                };
                f.w = passo(*w + p.0 - de.0);
                f.h = passo(*h + p.1 - de.1);
                forma::ajustar(f);
            }
        }
        Gesto::Raia(i) => {
            let i = *i;
            let h = na_grade(p.1 - a.ed.doc.faixa(i).0);
            editor::altura_da_raia(&mut a.ed.doc, i, h);
        }
        Gesto::Area { ate, .. } | Gesto::Ligar { ate, .. } => *ate = p,
        Gesto::Nada | Gesto::Andar => {}
    }
}

fn soltar(a: &mut Aberto, p: P, alcance: f64, juntar: bool, config: &Config) {
    match std::mem::take(&mut a.mesa.gesto) {
        Gesto::Mover { antes, .. } => {
            let ids = antes.iter().map(|x| x.0).collect();
            editor::encaixar(&mut a.ed.doc, &ids);
            a.ed.terminar();
        }
        Gesto::Esticar { .. } | Gesto::Raia(_) => a.ed.terminar(),
        Gesto::Area { de, ate } => {
            let r = Ret {
                x0: de.0.min(ate.0),
                y0: de.1.min(ate.1),
                x1: de.0.max(ate.0),
                y1: de.1.max(ate.1),
            };
            if !juntar {
                a.mesa.escolha.clear();
            }
            let dentro = a.ed.doc.formas.iter().filter(|f| r.cruza(&f.ret()));
            a.mesa.escolha.extend(dentro.map(|f| f.id));
        }
        Gesto::Ligar { de, lado, .. } => {
            let alvo = forma_em(&a.ed.doc, p, alcance).map(|f| {
                let chega = portas_valem(&a.mesa, f)
                    .then(|| lado_perto(f, p, alcance))
                    .flatten();
                (f.id, chega)
            });
            match alvo {
                Some((para, _)) if para == de => {}
                Some((para, chega)) => {
                    let id = a.ed.mudar(|d| {
                        let id = d.ligar(de, para, "")?;
                        // Quem puxou de uma porta até outra escolheu os lados.
                        if let (Some(l), Some(_)) = (d.ligacao_mut(id), chega) {
                            (l.sai, l.chega) = (Some(lado), chega);
                        }
                        Some(id)
                    });
                    a.mesa.escolha = id.into_iter().collect();
                }
                None => {
                    let passo = a.ed.doc.tipo.passo();
                    let id = a.ed.mudar(|d| {
                        let id = d.por_forma(passo, "", p.0, p.1);
                        if let (Some(f), false) = (d.forma_mut(id), config.sem_grade) {
                            centro_na_grade(f);
                        }
                        editor::encaixar(d, &BTreeSet::from([id]));
                        d.ligar(de, id, "");
                        id
                    });
                    editar(a, id);
                }
            }
        }
        Gesto::Nada | Gesto::Andar => {}
    }
}

fn cursor(ui: &egui::Ui, a: &Aberto, resp: &egui::Response, alcance: f64) {
    let Some(q) = resp.hover_pos() else { return };
    let (m, d) = (&a.mesa, &a.ed.doc);
    let p = m.no_desenho(q);
    let na_alca = alca(m, d).is_some_and(|(_, c)| c.distance(q) <= ALCANCE + 1.0);
    let f = forma_em(d, p, alcance);
    let na_porta = f.is_some_and(|f| portas_valem(m, f) && lado_perto(f, p, alcance).is_some());
    let icone = if na_alca {
        CursorIcon::ResizeNwSe
    } else if na_porta {
        CursorIcon::Crosshair
    } else if forma_em(d, p, 0.0).is_some() {
        CursorIcon::Move
    } else if seta_em(&a.rotas, p, alcance).is_some() {
        CursorIcon::PointingHand
    } else if divisa(m, d, p).is_some() {
        CursorIcon::ResizeVertical
    } else {
        return;
    };
    ui.ctx().set_cursor_icon(icone);
}

/// O símbolo arrastado da paleta: desenha embaixo do mouse e cria ao soltar na mesa.
fn receber_da_paleta(ui: &egui::Ui, a: &mut Aberto, config: &Config) {
    let Some(s) = a.mesa.da_paleta else { return };
    let (onde, solto) = ui.input(|i| (i.pointer.latest_pos(), !i.pointer.any_down()));
    let Some(q) = onde else { return };
    if solto {
        a.mesa.da_paleta = None;
        if a.mesa.area.contains(q) {
            let p = a.mesa.no_desenho(q);
            criar(a, s, p, config);
        }
        return;
    }
    let e = Estilo {
        paleta: Paleta::ESCURA,
        decimal: decimal(),
        t: &t,
    };
    let f = Forma::nova(0, s, "", 0.0, 0.0);
    let zoom = a.mesa.zoom;
    let tracos = desenho::forma(&a.ed.doc, &f, &e);
    let p = ui.ctx().layer_painter(egui::LayerId::new(
        egui::Order::Tooltip,
        egui::Id::new("da-paleta"),
    ));
    pintar(&p, &tracos, zoom, |r| {
        q + vec2((r.0 - f.w / 2.0) as f32, (r.1 - f.h / 2.0) as f32) * zoom
    });
    ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
}

/// Cria uma forma com o centro em `p` e já abre o texto dela.
pub fn criar(a: &mut Aberto, s: Simbolo, p: P, config: &Config) {
    let id = a.ed.mudar(|d| {
        let id = d.por_forma(s, "", p.0, p.1);
        if let (Some(f), false) = (d.forma_mut(id), config.sem_grade) {
            centro_na_grade(f);
        }
        editor::encaixar(d, &BTreeSet::from([id]));
        id
    });
    editar(a, id);
}

/// O clique num símbolo da paleta: com um passo escolhido, continua a partir dele; senão,
/// cria no meio da tela.
pub fn clicar_na_paleta(a: &mut Aberto, s: Simbolo, config: &Config) {
    fechar_escrita(a);
    let unico = a
        .mesa
        .escolha
        .iter()
        .next()
        .copied()
        .filter(|id| a.mesa.escolha.len() == 1 && a.ed.doc.forma(*id).is_some());
    match unico.and_then(|de| a.ed.continuar(de, s)) {
        Some(id) => {
            // Se nasceu fora da tela, a folha vai até lá.
            if let Some(f) = a.ed.doc.forma(id)
                && !a
                    .mesa
                    .area
                    .shrink(30.0)
                    .contains(a.mesa.na_tela(f.centro()))
            {
                a.mesa.centro = f.centro();
            }
            editar(a, id);
        }
        None => {
            let mut p = a.mesa.centro;
            while a.ed.doc.formas.iter().any(|f| {
                let c = f.centro();
                (c.0 - p.0).abs() < 5.0 && (c.1 - p.1).abs() < 5.0
            }) {
                p = (p.0 + 20.0, p.1 + 20.0);
            }
            criar(a, s, p, config);
        }
    }
}

/// Abre o texto da forma ou da seta.
pub fn editar(a: &mut Aberto, id: u32) {
    fechar_escrita(a);
    let d = &a.ed.doc;
    let texto = d
        .forma(id)
        .map(|f| f.texto.clone())
        .or_else(|| d.ligacao(id).map(|l| l.texto.clone()));
    if let Some(texto) = texto {
        a.mesa.escolha = BTreeSet::from([id]);
        a.mesa.escrita = Some(Escrita {
            id,
            texto,
            novo: true,
        });
    }
}

/// Guarda o texto que estava sendo editado.
pub fn fechar_escrita(a: &mut Aberto) {
    let Some(e) = a.mesa.escrita.take() else {
        return;
    };
    a.ed.mudar(|d| {
        if let Some(f) = d.forma_mut(e.id) {
            f.texto = e.texto;
            forma::ajustar(f);
        } else if let Some(l) = d.ligacao_mut(e.id) {
            l.texto = e.texto.trim().to_string();
        }
    });
}

fn escrever(ui: &mut egui::Ui, a: &mut Aberto) {
    let Some(mut e) = a.mesa.escrita.take() else {
        return;
    };
    let d = &a.ed.doc;
    let onde = match d.forma(e.id) {
        Some(f) => {
            let r = if forma::texto_fora(f.simbolo) {
                let (cx, cy) = f.centro();
                let dy = if f.simbolo.e_desvio() { -1.0 } else { 1.0 } * (f.h / 2.0 + 20.0);
                Ret::novo(cx - 70.0, cy + dy - 16.0, 140.0, 32.0)
            } else {
                f.ret()
            };
            a.mesa.ret_na_tela(&r)
        }
        None => {
            let r = a.rotas.iter().find(|r| r.id == e.id);
            let p = r.map_or(a.mesa.centro, |r| match r.rotulo {
                Some(x) => x.centro(),
                None => {
                    let (p, q) = (r.pontos[0], r.pontos[1]);
                    ((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0)
                }
            });
            Rect::from_center_size(a.mesa.na_tela(p), vec2(120.0, 26.0))
        }
    };
    let tam = (forma::LETRA as f32 * a.mesa.zoom).clamp(11.0, 26.0);
    let largura = onde.width().max(120.0);
    let id = egui::Id::new("escrita");
    let r = egui::Area::new(egui::Id::new("area-da-escrita"))
        .order(egui::Order::Foreground)
        .fixed_pos(pos2(onde.center().x - largura / 2.0, onde.min.y))
        .constrain_to(a.mesa.area)
        .show(ui.ctx(), |ui| {
            ui.set_width(largura);
            ui.add(
                egui::TextEdit::multiline(&mut e.texto)
                    .id(id)
                    .font(FontId::proportional(tam))
                    .desired_width(largura)
                    .desired_rows(1)
                    .horizontal_align(egui::Align::Center)
                    .return_key(egui::KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter)),
            )
        })
        .inner;
    if e.novo {
        r.request_focus();
        e.novo = false;
        a.mesa.escrita = Some(e);
        return;
    }
    let (sai, enter) = ui.input(|i| {
        (
            i.key_pressed(Key::Escape),
            i.key_pressed(Key::Enter) && !i.modifiers.shift,
        )
    });
    if sai {
        r.surrender_focus();
    } else if enter || r.lost_focus() {
        r.surrender_focus();
        a.mesa.escrita = Some(e);
        fechar_escrita(a);
    } else {
        a.mesa.escrita = Some(e);
    }
}

fn enfeites(ui: &egui::Ui, p: &egui::Painter, a: &Aberto, resp: &egui::Response, paleta: Paleta) {
    let (m, d) = (&a.mesa, &a.ed.doc);
    let ouro = Stroke::new(2.0, COR_APP);
    for f in d.formas.iter().filter(|f| m.escolha.contains(&f.id)) {
        let r = m.ret_na_tela(&f.ret()).expand(4.0);
        p.rect_stroke(r, 4.0, ouro, StrokeKind::Middle);
    }
    for r in a.rotas.iter().filter(|r| m.escolha.contains(&r.id)) {
        let tracos = desenho::seta(d, r, [COR_APP.r(), COR_APP.g(), COR_APP.b()]);
        pintar(p, &tracos, m.zoom, |q| m.na_tela(q));
        let pts: Vec<Pos2> = r.pontos.iter().map(|q| m.na_tela(*q)).collect();
        p.add(egui::Shape::line(
            pts,
            Stroke::new(5.0, COR_APP.gamma_multiply(0.35)),
        ));
    }
    if let Some((_, q)) = alca(m, d) {
        let r = Rect::from_center_size(q, Vec2::splat(9.0));
        p.rect(r, 2.0, Color32::WHITE, ouro, StrokeKind::Middle);
    }
    let porta = |f: &Forma, acesa: Option<Lado>| {
        for l in Lado::TODOS {
            let q = m.na_tela(forma::porta(f, l));
            let (raio, fundo) = if acesa == Some(l) {
                (6.5, COR_APP)
            } else {
                (4.5, cor(paleta.fundo))
            };
            p.circle(q, raio, fundo, Stroke::new(1.5, COR_APP));
        }
    };
    let alcance = (ALCANCE / m.zoom) as f64;
    match &m.gesto {
        Gesto::Ligar { de, lado, ate } => {
            if let Some(f) = d.forma(*de) {
                let q = [m.na_tela(forma::porta(f, *lado)), m.na_tela(*ate)];
                p.line_segment(q, ouro);
                p.circle_filled(q[1], 4.0, COR_APP);
            }
            if let Some(f) = forma_em(d, *ate, alcance).filter(|f| f.id != *de) {
                let r = m.ret_na_tela(&f.ret()).expand(4.0);
                p.rect_stroke(r, 4.0, ouro, StrokeKind::Middle);
                porta(f, lado_perto(f, *ate, alcance));
            }
        }
        Gesto::Area { de, ate } => {
            let r = Rect::from_two_pos(m.na_tela(*de), m.na_tela(*ate));
            let fundo = COR_APP.gamma_multiply(0.12);
            p.rect(r, 0.0, fundo, Stroke::new(1.0, COR_APP), StrokeKind::Middle);
        }
        Gesto::Nada if m.escrita.is_none() => {
            let q = resp
                .hover_pos()
                .filter(|_| !ui.input(|i| i.pointer.any_down()));
            if let Some(q) = q {
                let q = m.no_desenho(q);
                let f = forma_em(d, q, alcance).filter(|f| portas_valem(m, f));
                if let Some(f) = f {
                    porta(f, lado_perto(f, q, alcance));
                }
            }
        }
        _ => {}
    }
}

fn menu(resp: &egui::Response, a: &mut Aberto) {
    if a.mesa.escolha.is_empty() && !resp.context_menu_opened() {
        return;
    }
    resp.context_menu(|ui| {
        let unico = a
            .mesa
            .escolha
            .iter()
            .next()
            .copied()
            .filter(|_| a.mesa.escolha.len() == 1);
        if let Some(id) = unico
            && ui.button(tx("mesa-escrever")).clicked()
        {
            editar(a, id);
            ui.close();
        }
        if ui.button(tx("mesa-duplicar")).clicked() {
            duplicar(a);
            ui.close();
        }
        if ui.button(tx("mesa-apagar")).clicked() {
            apagar(a);
            ui.close();
        }
    });
}

pub fn duplicar(a: &mut Aberto) {
    if let Some(texto) = a.ed.copiar(&a.mesa.escolha) {
        a.mesa.escolha = a.ed.colar(&texto, None);
    }
}

pub fn apagar(a: &mut Aberto) {
    a.ed.apagar(&a.mesa.escolha);
    a.mesa.escolha.clear();
}

fn teclado(ui: &egui::Ui, a: &mut Aberto, resp: &egui::Response) {
    let ctx = ui.ctx();
    let eventos = ctx.input(|i| i.events.clone());
    for e in &eventos {
        match e {
            Event::Copy | Event::Cut => {
                if let Some(texto) = a.ed.copiar(&a.mesa.escolha) {
                    ctx.copy_text(texto);
                    if matches!(e, Event::Cut) {
                        apagar(a);
                    }
                }
            }
            Event::Paste(texto) => {
                let onde = resp.hover_pos().map(|q| a.mesa.no_desenho(q));
                let ids = a.ed.colar(texto, onde);
                if !ids.is_empty() {
                    a.mesa.escolha = ids;
                }
            }
            Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } => tecla(a, *key, *modifiers),
            _ => {}
        }
    }
}

fn tecla(a: &mut Aberto, k: Key, m: Modifiers) {
    let meio = a.mesa.area.center();
    match k {
        Key::Delete | Key::Backspace => apagar(a),
        Key::Z if m.command && m.shift => {
            a.ed.refazer();
        }
        Key::Z if m.command => {
            a.ed.desfazer();
        }
        Key::Y if m.command => {
            a.ed.refazer();
        }
        Key::A if m.command => a.mesa.escolha = a.ed.doc.formas.iter().map(|f| f.id).collect(),
        Key::D if m.command => duplicar(a),
        Key::Num0 if m.command => a.mesa.enquadrar = true,
        Key::Plus | Key::Equals => a.mesa.ampliar(1.25, meio),
        Key::Minus => a.mesa.ampliar(0.8, meio),
        Key::Escape => a.mesa.escolha.clear(),
        Key::Enter | Key::F2 => {
            if a.mesa.escolha.len() == 1
                && let Some(id) = a.mesa.escolha.iter().next().copied()
            {
                editar(a, id);
            }
        }
        Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown => {
            let passo = if m.shift { 1.0 } else { forma::GRADE };
            let (dx, dy) = match k {
                Key::ArrowLeft => (-passo, 0.0),
                Key::ArrowRight => (passo, 0.0),
                Key::ArrowUp => (0.0, -passo),
                _ => (0.0, passo),
            };
            let ids = a.mesa.escolha.clone();
            a.ed.mudar(|d| {
                for f in d.formas.iter_mut().filter(|f| ids.contains(&f.id)) {
                    f.x += dx;
                    f.y += dy;
                }
            });
        }
        _ => {}
    }
}
