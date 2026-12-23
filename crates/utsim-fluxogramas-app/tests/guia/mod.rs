//! Uma pessoa simulada para o guia de uso: acha os botões pelo que está escrito na tela,
//! clica, arrasta e digita, e fotografa com os números dos passos. Nada aqui mexe no desenho
//! por fora: se um passo do guia não dá, o teste falha.

use std::path::PathBuf;

use eframe::egui::{
    self, Align2, Color32, Context, Event, FontId, Key, Modifiers, PointerButton, Pos2, RawInput,
    Rect, Stroke, StrokeKind, Vec2, pos2, vec2,
};
use utsim_fluxogramas_app::App;
use utsim_fluxogramas_core::figura::Figura;
use utsim_fluxogramas_core::{Lado, forma};
use utsim_ui_tema::captura::{Captura, Imagem};

pub const TELA: Vec2 = vec2(1366.0, 768.0);
/// Pontos da captura por ponto da tela, para sair nítido no papel.
const NITIDEZ: f32 = 1.5;
const MARCA: Color32 = Color32::from_rgb(0xFF, 0x8A, 0x1F);

pub struct Pessoa {
    pub app: App,
    ctx: Context,
    tempo: f64,
    /// O texto pintado na tela e onde está.
    pintado: Vec<(String, Rect)>,
    /// Onde ficam as capturas (`None`: o teste só segue os passos).
    fotos: Option<PathBuf>,
}

fn contexto() -> Context {
    let ctx = Context::default();
    utsim_ui_tema::install(&ctx);
    utsim_ui_tema::usar_cor_do_app(&ctx, utsim_fluxogramas_app::app::COR_APP);
    ctx
}

impl Pessoa {
    pub fn nova(app: App, fotos: Option<PathBuf>) -> Self {
        let mut p = Self {
            app,
            ctx: contexto(),
            tempo: 0.0,
            pintado: Vec::new(),
            fotos,
        };
        p.olhar();
        p
    }

    fn quadro(&mut self, events: Vec<Event>) {
        let entrada = RawInput {
            events,
            time: Some(self.tempo),
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, TELA)),
            ..RawInput::default()
        };
        self.tempo += 1.0 / 30.0;
        let app = &mut self.app;
        let mut saida = self.ctx.run_ui(entrada, |ui| app.draw(ui));
        saida.textures_delta.clear();
        self.pintado = saida
            .shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::epaint::Shape::Text(t) => Some((
                    t.galley.text().to_string(),
                    t.galley.rect.translate(t.pos.to_vec2()),
                )),
                _ => None,
            })
            .collect();
    }

    /// Alguns quadros parados: as animações se assentam e o duplo clique caduca.
    pub fn olhar(&mut self) {
        for _ in 0..20 {
            self.quadro(Vec::new());
        }
    }

    /// Se o texto está escrito em algum lugar da tela.
    pub fn le(&self, texto: &str) -> bool {
        self.pintado.iter().any(|(t, _)| t.contains(texto))
    }

    /// Tudo o que se lê na tela, para a mensagem de erro.
    pub fn tudo(&self) -> Vec<&str> {
        self.pintado.iter().map(|x| x.0.as_str()).collect()
    }

    /// Onde está o enésimo texto igual a este, de cima para baixo.
    pub fn texto(&self, texto: &str, n: usize) -> Rect {
        let mut v: Vec<Rect> = self
            .pintado
            .iter()
            .filter(|(t, _)| t == texto)
            .map(|x| x.1)
            .collect();
        v.sort_by(|a, b| (a.min.y, a.min.x).partial_cmp(&(b.min.y, b.min.x)).unwrap());
        *v.get(n)
            .unwrap_or_else(|| panic!("não li \"{texto}\" ({n}) em {:?}", self.tudo()))
    }

    fn botao(&mut self, pos: Pos2, pressed: bool) {
        self.quadro(vec![Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }]);
    }

    pub fn clicar_em(&mut self, q: Pos2) {
        self.quadro(vec![Event::PointerMoved(q)]);
        self.botao(q, true);
        self.botao(q, false);
        self.olhar();
    }

    pub fn dois_cliques(&mut self, q: Pos2) {
        self.quadro(vec![Event::PointerMoved(q)]);
        for _ in 0..2 {
            self.botao(q, true);
            self.botao(q, false);
        }
        self.olhar();
    }

    pub fn clicar(&mut self, texto: &str) {
        self.clicar_n(texto, 0);
    }

    pub fn clicar_n(&mut self, texto: &str, n: usize) {
        let r = self.texto(texto, n);
        self.clicar_em(r.center());
    }

    pub fn arrastar(&mut self, a: Pos2, b: Pos2) {
        self.quadro(vec![Event::PointerMoved(a)]);
        self.botao(a, true);
        for i in 1..=8 {
            self.quadro(vec![Event::PointerMoved(a + (b - a) * (i as f32 / 8.0))]);
        }
        self.botao(b, false);
        self.olhar();
    }

    pub fn tecla(&mut self, key: Key, modifiers: Modifiers) {
        for pressed in [true, false] {
            self.quadro(vec![Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            }]);
        }
        self.olhar();
    }

    /// Digita onde o cursor está e termina com Enter.
    pub fn digitar(&mut self, texto: &str) {
        self.quadro(vec![Event::Text(texto.into())]);
        self.tecla(Key::Enter, Modifiers::NONE);
    }

    /// A área da folha.
    pub fn folha(&self) -> Rect {
        self.app.aberto.as_ref().unwrap().mesa.area
    }

    /// Onde está, na tela, a forma com este texto.
    pub fn forma(&self, texto: &str) -> Rect {
        let a = self.app.aberto.as_ref().unwrap();
        let f = a.ed.doc.formas.iter().find(|f| f.texto == texto);
        let f = f.unwrap_or_else(|| panic!("não há a forma \"{texto}\""));
        Rect::from_min_max(
            a.mesa.na_tela((f.x, f.y)),
            a.mesa.na_tela((f.x + f.w, f.y + f.h)),
        )
    }

    /// A bolinha da borda de uma forma.
    pub fn bolinha(&self, texto: &str, lado: Lado) -> Pos2 {
        let a = self.app.aberto.as_ref().unwrap();
        let f = a.ed.doc.formas.iter().find(|f| f.texto == texto).unwrap();
        a.mesa.na_tela(forma::porta(f, lado))
    }

    /// O meio do maior trecho da seta entre duas formas.
    pub fn seta(&self, de: &str, para: &str) -> Pos2 {
        let a = self.app.aberto.as_ref().unwrap();
        let id = |t: &str| a.ed.doc.formas.iter().find(|f| f.texto == t).unwrap().id;
        let (de, para) = (id(de), id(para));
        let l = a.ed.doc.ligacoes.iter();
        let l = l.clone().find(|l| l.de == de && l.para == para).unwrap();
        let r = a.rotas.iter().find(|r| r.id == l.id).unwrap();
        let tam = |w: &[(f64, f64)]| (w[0].0 - w[1].0).abs() + (w[0].1 - w[1].1).abs();
        let w = r
            .pontos
            .windows(2)
            .max_by(|a, b| tam(a).total_cmp(&tam(b)))
            .unwrap();
        a.mesa
            .na_tela(((w[0].0 + w[1].0) / 2.0, (w[0].1 + w[1].1) / 2.0))
    }

    /// Fotografa a faixa da tela (`None`: toda), com um número em cada marca. `mouse` deixa o
    /// ponteiro num lugar, para mostrar o que só aparece com ele em cima.
    pub fn foto(
        &mut self,
        nome: &str,
        faixa: Option<Rect>,
        mouse: Option<Pos2>,
        marcas: &[(&str, Rect)],
    ) {
        let Some(pasta) = self.fotos.clone() else {
            return;
        };
        self.quadro(vec![match mouse {
            Some(q) => Event::PointerMoved(q),
            None => Event::PointerGone,
        }]);
        self.olhar();
        // Outro contexto com a mesma memória: a captura precisa das próprias fontes e ícones.
        let ctx = contexto();
        let mut memoria = self.ctx.memory(|m| m.clone());
        memoria.data.remove_by_type::<egui::TextureHandle>();
        memoria
            .data
            .remove_by_type::<(Figura, egui::TextureHandle)>();
        let mut cap = Captura::new(ctx.clone(), TELA);
        cap.pixels_per_point = NITIDEZ;
        cap.time = self.tempo;
        // As fontes pedidas ficam na memória até o primeiro quadro: só depois ela é trocada.
        cap.quadro(Vec::new(), |_| {});
        ctx.memory_mut(|m| *m = memoria.clone());
        let app = &mut self.app;
        let evento = mouse.map(Event::PointerMoved).into_iter().collect();
        cap.quadro(evento, |ui| app.draw(ui));
        ctx.memory_mut(|m| *m = memoria);
        let img = cap.imagem(3, |ui| {
            app.draw(ui);
            let p = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Debug,
                egui::Id::new("marcas_do_guia"),
            ));
            for (n, r) in marcas {
                let r = r.expand(4.0);
                p.rect_stroke(r, 4.0, Stroke::new(2.5, MARCA), StrokeKind::Outside);
                let c = pos2(r.max.x + 3.0, (r.min.y - 3.0).max(11.0));
                p.circle_filled(c, 10.0, MARCA);
                let fonte = FontId::proportional(14.0);
                p.text(c, Align2::CENTER_CENTER, n, fonte, Color32::BLACK);
            }
        });
        let f = faixa.unwrap_or(Rect::from_min_size(Pos2::ZERO, TELA));
        let px = |v: f32, max: usize| ((v * NITIDEZ).round().max(0.0) as usize).min(max);
        let (x0, x1) = (px(f.min.x, img.width), px(f.max.x, img.width));
        let (y0, y1) = (px(f.min.y, img.height), px(f.max.y, img.height));
        let recorte = Imagem {
            width: x1 - x0,
            height: y1 - y0,
            rgba: (y0..y1)
                .flat_map(|y| img.rgba[y * img.width + x0..y * img.width + x1].to_vec())
                .collect(),
        };
        std::fs::create_dir_all(&pasta).unwrap();
        recorte
            .salvar_png(&pasta.join(format!("{nome}.png")))
            .unwrap();
    }
}
