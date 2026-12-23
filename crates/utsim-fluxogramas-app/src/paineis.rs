//! Os painéis em volta da mesa: as ferramentas, a paleta de símbolos, as propriedades do que
//! está escolhido, a conferência e os totais da carta de processo.

use eframe::egui::{self, Color32, RichText, Sense, Stroke, vec2};
use utsim_fluxogramas_core::carta;
use utsim_fluxogramas_core::conferencia::{Achado, Alvo, Peso};
use utsim_fluxogramas_core::desenho::{self, Estilo, Paleta};
use utsim_fluxogramas_core::editor::{self, Alinhar};
use utsim_fluxogramas_core::{Documento, Editor, Forma, Lado, Simbolo, Tipo, forma, modelos};
use utsim_ui_tema::{campos, colors};

use crate::app::{Aberto, COR_APP};
use crate::config::Config;
use crate::texto::{decimal, fx, nome_simbolo, nome_tipo, num, t, tx, vx};

/// Desfazer, arrumar, alinhar e o jeito da folha. Devolve se a configuração mudou.
pub fn ferramentas(ui: &mut egui::Ui, a: &mut Aberto, config: &mut Config) -> bool {
    let botao = |ui: &mut egui::Ui, pode: bool, nome: &str, ajuda: &str| {
        ui.add_enabled(pode, egui::Button::new(nome))
            .on_hover_text(ajuda)
            .clicked()
    };
    if botao(
        ui,
        a.ed.pode_desfazer(),
        tx("fer-desfazer"),
        tx("fer-desfazer_ajuda"),
    ) {
        a.ed.desfazer();
    }
    if botao(
        ui,
        a.ed.pode_refazer(),
        tx("fer-refazer"),
        tx("fer-refazer_ajuda"),
    ) {
        a.ed.refazer();
    }
    ui.separator();
    if botao(
        ui,
        !a.ed.doc.formas.is_empty(),
        tx("fer-arrumar"),
        tx("fer-arrumar_ajuda"),
    ) {
        crate::mesa::fechar_escrita(a);
        a.ed.arrumar();
        a.mesa.enquadrar = true;
    }
    ui.separator();
    let n =
        a.ed.doc
            .formas
            .iter()
            .filter(|f| a.mesa.escolha.contains(&f.id))
            .count();
    for como in Alinhar::TODOS {
        let nome = t(&format!("alinhar-{}", como.chave()));
        if botao_alinhar(ui, como, n >= como.minimo(), &nome) {
            a.ed.alinhar(&a.mesa.escolha, como);
        }
    }
    ui.separator();
    let mut grade = !config.sem_grade;
    let mut mudou = ui
        .checkbox(&mut grade, tx("fer-grade"))
        .on_hover_text(tx("fer-grade_ajuda"))
        .changed();
    config.sem_grade = !grade;
    mudou |= ui
        .checkbox(&mut config.papel_claro, tx("fer-papel_claro"))
        .on_hover_text(tx("fer-papel_claro_ajuda"))
        .changed();
    mudou
}

/// Um botão com o desenho do alinhamento: a linha de referência e duas barras.
fn botao_alinhar(ui: &mut egui::Ui, como: Alinhar, pode: bool, nome: &str) -> bool {
    let sentido = if pode { Sense::click() } else { Sense::hover() };
    let (r, resp) = ui.allocate_exact_size(vec2(28.0, 26.0), sentido);
    let v = ui.style().interact(&resp);
    let tinta = if pode {
        colors::TEXT
    } else {
        colors::TEXT_DISABLED
    };
    let p = ui.painter();
    if pode {
        p.rect(
            r,
            4.0,
            v.weak_bg_fill,
            v.bg_stroke,
            egui::StrokeKind::Inside,
        );
    }
    // Desenha deitado e, para os da vertical, troca x por y.
    let c = r.center();
    let em_pe = matches!(
        como,
        Alinhar::Topo | Alinhar::Meio | Alinhar::Base | Alinhar::EspacarY
    );
    let q = |x: f32, y: f32| {
        if em_pe {
            c + vec2(y, x)
        } else {
            c + vec2(x, y)
        }
    };
    let barra = |x0: f32, x1: f32, y0: f32, y1: f32| {
        let b = egui::Rect::from_two_pos(q(x0, y0), q(x1, y1));
        p.rect_filled(b, 1.0, tinta);
    };
    let linha = |x: f32| {
        p.line_segment([q(x, -8.0), q(x, 8.0)], Stroke::new(1.5, COR_APP));
    };
    match como {
        Alinhar::Esquerda | Alinhar::Topo => {
            linha(-7.0);
            barra(-5.0, 7.0, -6.0, -2.0);
            barra(-5.0, 2.0, 2.0, 6.0);
        }
        Alinhar::Centro | Alinhar::Meio => {
            linha(0.0);
            barra(-7.0, 7.0, -6.0, -2.0);
            barra(-4.0, 4.0, 2.0, 6.0);
        }
        Alinhar::Direita | Alinhar::Base => {
            linha(7.0);
            barra(-7.0, 5.0, -6.0, -2.0);
            barra(-2.0, 5.0, 2.0, 6.0);
        }
        Alinhar::EspacarX | Alinhar::EspacarY => {
            for x in [-8.0, -1.5, 5.0] {
                barra(x, x + 3.0, -6.0, 6.0);
            }
        }
    }
    resp.on_hover_text(nome).clicked()
}

/// Os símbolos do tipo, para arrastar ou clicar.
pub fn paleta(ui: &mut egui::Ui, a: &mut Aberto, config: &Config) {
    ui.add_space(6.0);
    ui.label(
        RichText::new(nome_tipo(&a.ed.doc))
            .strong()
            .color(colors::HEADING),
    );
    ui.label(RichText::new(tx("pal-ajuda")).small().weak());
    ui.add_space(4.0);
    let e = Estilo {
        paleta: Paleta::ESCURA,
        decimal: decimal(),
        t: &t,
    };
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for &s in a.ed.doc.tipo.simbolos() {
                let (r, resp) = ui
                    .allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::click_and_drag());
                let p = ui.painter();
                if resp.hovered() || resp.dragged() {
                    p.rect_filled(r, 5.0, colors::HOVER);
                }
                let f = Forma::nova(0, s, "", 0.0, 0.0);
                let zoom = (46.0 / f.w as f32).min(30.0 / f.h as f32);
                let c = egui::pos2(r.left() + 30.0, r.center().y);
                if s.industrial() {
                    simbolo_da_carta(p, s, c, 13.0);
                } else {
                    let tracos = desenho::forma(&a.ed.doc, &f, &e);
                    crate::pintar::pintar(p, &tracos, zoom, |q| {
                        c + vec2((q.0 - f.w / 2.0) as f32, (q.1 - f.h / 2.0) as f32) * zoom
                    });
                }
                let nome = egui::Rect::from_min_max(
                    egui::pos2(r.left() + 62.0, r.top()),
                    egui::pos2(r.right() - 2.0, r.bottom()),
                );
                let g = p.layout(
                    nome_simbolo(s),
                    egui::FontId::proportional(13.0),
                    colors::TEXT,
                    nome.width(),
                );
                let y = nome.center().y - g.size().y / 2.0;
                p.galley(egui::pos2(nome.left(), y), g, colors::TEXT);
                let resp = resp
                    .on_hover_text(t(&format!("simb-{}-ajuda", s.chave())))
                    .on_hover_cursor(egui::CursorIcon::Grab);
                if resp.drag_started() {
                    crate::mesa::fechar_escrita(a);
                    a.mesa.da_paleta = Some(s);
                }
                if resp.clicked() {
                    crate::mesa::clicar_na_paleta(a, s, config);
                }
            }
        });
}

/// O painel da direita: propriedades em cima, conferência e totais embaixo.
pub fn direita(ui: &mut egui::Ui, a: &mut Aberto) {
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_space(6.0);
            let formas: Vec<u32> = ids(a, true);
            let setas: Vec<u32> = ids(a, false);
            match (formas.as_slice(), setas.as_slice()) {
                ([id], []) => da_forma(ui, &mut a.ed, *id),
                ([], [id]) => da_seta(ui, a, *id),
                ([], []) => {
                    if do_documento(ui, &mut a.ed) {
                        a.mesa.enquadrar = true;
                    }
                }
                (f, s) => {
                    titulo(ui, tx("prop-varias"));
                    let args = [("formas", vx(&f.len())), ("setas", vx(&s.len()))];
                    ui.label(fx("prop-varias_quantas", &args));
                    ui.label(RichText::new(tx("prop-varias_ajuda")).weak());
                }
            }
            ui.add_space(10.0);
            ui.separator();
            conferencia(ui, a);
            if a.ed.doc.tipo == Tipo::Industrial {
                ui.add_space(8.0);
                ui.separator();
                totais(ui, &a.ed.doc);
            }
            ui.add_space(12.0);
        });
}

fn ids(a: &Aberto, formas: bool) -> Vec<u32> {
    let e = a.mesa.escolha.iter().copied();
    e.filter(|id| a.ed.doc.forma(*id).is_some() == formas)
        .collect()
}

pub fn titulo(ui: &mut egui::Ui, texto: &str) {
    ui.label(RichText::new(texto).strong().color(colors::HEADING));
    ui.add_space(2.0);
}

/// Um campo de texto que vira um passo só de desfazer. Devolve se o texto mudou.
pub fn campo(
    ui: &mut egui::Ui,
    ed: &mut Editor,
    rotulo: &str,
    linhas: usize,
    valor: impl Fn(&mut Documento) -> Option<&mut String>,
) -> bool {
    let Some(mut texto) = valor(&mut ed.doc).map(|v| v.clone()) else {
        return false;
    };
    if !rotulo.is_empty() {
        ui.label(rotulo);
    }
    let largura = ui.available_width();
    let r = if linhas > 1 {
        ui.add(
            egui::TextEdit::multiline(&mut texto)
                .desired_rows(linhas)
                .desired_width(largura),
        )
    } else {
        ui.add(egui::TextEdit::singleline(&mut texto).desired_width(largura))
    };
    if r.changed() {
        ed.comecar();
        if let Some(v) = valor(&mut ed.doc) {
            *v = texto;
        }
    }
    if r.lost_focus() {
        ed.terminar();
    }
    r.changed()
}

fn da_forma(ui: &mut egui::Ui, ed: &mut Editor, id: u32) {
    let Some(f) = ed.doc.forma(id) else { return };
    let (simbolo, tipo) = (f.simbolo, ed.doc.tipo);
    titulo(ui, tx("prop-forma"));
    let mut novo = simbolo;
    egui::ComboBox::from_id_salt("simbolo")
        .selected_text(nome_simbolo(simbolo))
        .width(ui.available_width() - 8.0)
        .show_ui(ui, |ui| {
            for &s in tipo.simbolos() {
                ui.selectable_value(&mut novo, s, nome_simbolo(s));
            }
        });
    if novo != simbolo {
        ed.mudar(|d| {
            if let Some(f) = d.forma_mut(id) {
                let c = f.centro();
                f.simbolo = novo;
                (f.w, f.h) = forma::tamanho_padrao(novo);
                forma::ajustar(f);
                f.centrar(c.0, c.1);
                if let Some(k) = novo.coluna() {
                    f.x = utsim_fluxogramas_core::arrumar::centro_coluna(k) - f.w / 2.0;
                }
            }
        });
    }
    ui.label(
        RichText::new(t(&format!("simb-{}-ajuda", simbolo.chave())))
            .small()
            .weak(),
    );
    let mudou = campo(ui, ed, tx("prop-texto"), 3, |d| {
        d.forma_mut(id).map(|f| &mut f.texto)
    });
    if mudou && let Some(f) = ed.doc.forma_mut(id) {
        forma::ajustar(f);
    }
    if simbolo.industrial() {
        let Some(f) = ed.doc.forma(id) else { return };
        let (mut tempo, mut dist) = (f.tempo, f.distancia);
        let rotulos = [
            fx("prop-tempo", &[("u", vx(&ed.doc.unidade_tempo))]),
            fx("prop-distancia", &[("u", vx(&ed.doc.unidade_distancia))]),
        ];
        ui.horizontal(|ui| medida(ui, &rotulos[0], &mut tempo));
        ui.horizontal(|ui| medida(ui, &rotulos[1], &mut dist));
        ui.horizontal(|ui| {
            campo(ui, ed, tx("prop-quantidade"), 1, |d| {
                d.forma_mut(id).map(|f| &mut f.quantidade)
            })
        });
        ui.horizontal(|ui| {
            campo(ui, ed, tx("prop-obs"), 1, |d| {
                d.forma_mut(id).map(|f| &mut f.obs)
            })
        });
        let Some(f) = ed.doc.forma(id) else { return };
        let bom = |v: Option<f64>| v.map(|x| if x.is_finite() { x.max(0.0) } else { 0.0 });
        let (tempo, dist) = (bom(tempo), bom(dist));
        if (tempo, dist) != (f.tempo, f.distancia) {
            ed.comecar();
            if let Some(f) = ed.doc.forma_mut(id) {
                (f.tempo, f.distancia) = (tempo, dist);
                forma::ajustar(f);
            }
        } else if !ui.input(|i| i.pointer.any_down()) && !ui.ctx().egui_wants_keyboard_input() {
            ed.terminar();
        }
    }
}

/// Um tempo ou uma distância que pode faltar, com o decimal da língua.
fn medida(ui: &mut egui::Ui, rotulo: &str, v: &mut Option<f64>) {
    let mut tem = v.is_some();
    if ui.checkbox(&mut tem, rotulo).changed() {
        *v = tem.then_some(0.0);
    }
    if let Some(x) = v {
        ui.add(
            egui::DragValue::new(x)
                .speed(0.1)
                .custom_formatter(|x, _| num(x))
                .custom_parser(campos::ler_numero),
        );
    }
}

fn da_seta(ui: &mut egui::Ui, a: &mut Aberto, id: u32) {
    titulo(ui, tx("prop-seta"));
    campo(ui, &mut a.ed, tx("prop-texto_seta"), 1, |d| {
        d.ligacao_mut(id).map(|l| &mut l.texto)
    });
    let Some(l) = a.ed.doc.ligacao(id) else {
        return;
    };
    let (mut sai, mut chega) = (l.sai, l.chega);
    let nome = |l: Option<Lado>| match l {
        Some(l) => t(&format!("lado-{}", l.chave())),
        None => tx("lado-auto").to_string(),
    };
    for (sal, rotulo, v) in [
        ("sai", tx("prop-sai"), &mut sai),
        ("chega", tx("prop-chega"), &mut chega),
    ] {
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt(sal)
                .selected_text(nome(*v))
                .show_ui(ui, |ui| {
                    ui.selectable_value(v, None, nome(None));
                    for l in Lado::TODOS {
                        ui.selectable_value(v, Some(l), nome(Some(l)));
                    }
                });
            ui.label(rotulo);
        });
    }
    if (sai, chega) != (l.sai, l.chega) {
        a.ed.mudar(|d| {
            if let Some(l) = d.ligacao_mut(id) {
                (l.sai, l.chega) = (sai, chega);
            }
        });
    }
    ui.horizontal(|ui| {
        if ui.button(tx("prop-inverter")).clicked() {
            a.ed.mudar(|d| {
                if let Some(l) = d.ligacao_mut(id) {
                    editor::inverter(l);
                }
            });
        }
        if ui.button(tx("prop-apagar_seta")).clicked() {
            crate::mesa::apagar(a);
        }
    });
}

/// As propriedades do desenho. Devolve se a direção mudou, e com ela o lugar de tudo.
fn do_documento(ui: &mut egui::Ui, ed: &mut Editor) -> bool {
    titulo(ui, tx("prop-desenho"));
    campo(ui, ed, tx("prop-nome"), 1, |d| Some(&mut d.nome));
    if ed.doc.tipo == Tipo::Industrial {
        ui.columns(2, |c| {
            campo(&mut c[0], ed, tx("prop-unidade_tempo"), 1, |d| {
                Some(&mut d.unidade_tempo)
            });
            campo(&mut c[1], ed, tx("prop-unidade_distancia"), 1, |d| {
                Some(&mut d.unidade_distancia)
            });
        });
    }
    if ed.doc.tipo.aceita_raias() {
        raias(ui, ed);
    }
    if !ed.doc.tipo.muda_direcao() {
        return false;
    }
    let mut h = ed.doc.horizontal;
    ui.label(tx("prop-direcao"));
    ui.horizontal(|ui| {
        ui.radio_value(&mut h, false, tx("prop-direcao_baixo"));
        ui.radio_value(&mut h, true, tx("prop-direcao_direita"));
    })
    .response
    .on_hover_text(tx("prop-direcao_ajuda"));
    if h == ed.doc.horizontal {
        return false;
    }
    ed.mudar(|d| modelos::virar(d, h));
    true
}

fn raias(ui: &mut egui::Ui, ed: &mut Editor) {
    ui.add_space(6.0);
    titulo(ui, tx("prop-raias"));
    ui.label(RichText::new(tx("prop-raias_ajuda")).small().weak());
    let n = ed.doc.raias.len();
    let mut faz: Option<(usize, u8)> = None;
    for i in 0..n {
        let id = ed.doc.raias[i].id;
        ui.push_id(id, |ui| {
            ui.horizontal(|ui| {
                for (acao, desenho, pode, ajuda) in [
                    (0, "⏶", i > 0, tx("prop-raia_sobe")),
                    (1, "⏷", i + 1 < n, tx("prop-raia_desce")),
                    (2, "✖", true, tx("prop-raia_tira")),
                ] {
                    if ui
                        .add_enabled(pode, egui::Button::new(desenho).small())
                        .on_hover_text(ajuda)
                        .clicked()
                    {
                        faz = Some((i, acao));
                    }
                }
                campo(ui, ed, "", 1, |d| d.raias.get_mut(i).map(|r| &mut r.nome));
            });
        });
    }
    match faz {
        Some((i, 2)) => ed.mudar(|d| editor::tirar_raia(d, i)),
        Some((i, acao)) => ed.mudar(|d| editor::mover_raia(d, i, acao == 0)),
        None => {}
    }
    if ui.button(tx("prop-raia_nova")).clicked() {
        let nome = fx("app-raia_n", &[("n", vx(&(n + 1)))]);
        ed.mudar(|d| d.por_raia(&nome));
    }
}

fn cor_do(p: Peso) -> Color32 {
    match p {
        Peso::Erro => colors::ERROR,
        Peso::Aviso => colors::WARNING,
        Peso::Dica => colors::ACCENT,
    }
}

pub fn nome_peso(p: Peso) -> &'static str {
    match p {
        Peso::Erro => tx("rel-peso_erro"),
        Peso::Aviso => tx("rel-peso_aviso"),
        Peso::Dica => tx("rel-peso_dica"),
    }
}

/// O problema de um achado e o que fazer.
pub fn frases(doc: &Documento, x: &Achado) -> (String, String) {
    let quem = match x.chave {
        // O nome é o da coluna, não o de uma forma.
        "coluna_vazia" => t(&format!("coluna-{}", x.nome)),
        _ if x.nome.is_empty() => match x.alvo {
            Some(Alvo::Forma(id)) => doc
                .forma(id)
                .map(|f| nome_simbolo(f.simbolo))
                .unwrap_or_default(),
            _ => tx("conf-sem_nome").to_string(),
        },
        _ => curto(&x.nome),
    };
    let args = [("quem", vx(&quem)), ("n", vx(&x.n))];
    (
        fx(&format!("conf-{}", x.chave), &args),
        fx(&format!("conf-{}-fazer", x.chave), &args),
    )
}

fn conferencia(ui: &mut egui::Ui, a: &mut Aberto) {
    titulo(ui, tx("conf-titulo"));
    if a.achados.is_empty() {
        ui.colored_label(colors::SUCCESS, tx("conf-tudo_certo"));
        return;
    }
    let mut ir = None;
    for (i, x) in a.achados.iter().enumerate() {
        let (problema, fazer) = frases(&a.ed.doc, x);
        let clicavel = x.alvo.is_some();
        let r = ui
            .push_id(i, |ui| {
                egui::Frame::new()
                    .fill(colors::BAR)
                    .corner_radius(4)
                    .inner_margin(egui::Margin::symmetric(8, 5))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.style_mut().interaction.selectable_labels = false;
                        ui.label(RichText::new(problema).color(cor_do(x.peso)));
                        ui.label(RichText::new(fazer).small().color(colors::TEXT_WEAK));
                    })
                    .response
                    .interact(if clicavel {
                        Sense::click()
                    } else {
                        Sense::hover()
                    })
            })
            .inner;
        if clicavel && r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            ir = x.alvo;
        }
    }
    if let Some(alvo) = ir {
        crate::mesa::fechar_escrita(a);
        a.mesa.mostrar_alvo(&a.ed.doc, &a.rotas, alvo);
    }
}

/// O texto de uma forma cortado, para caber numa frase.
fn curto(s: &str) -> String {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() > 40 {
        s.chars().take(39).collect::<String>() + "…"
    } else {
        s
    }
}

fn totais(ui: &mut egui::Ui, d: &Documento) {
    let c = carta::carta(d);
    titulo(ui, tx("carta-titulo"));
    if let Some(v) = c.valor() {
        let pct = num((1000.0 * v).round() / 10.0);
        ui.label(fx("carta-valor", &[("pct", vx(&pct))]));
    }
    egui::Grid::new("totais")
        .num_columns(4)
        .spacing([12.0, 4.0])
        .show(ui, |ui| {
            ui.label("");
            ui.weak(tx("carta-passos"));
            ui.weak(d.unidade_tempo.trim());
            ui.weak(d.unidade_distancia.trim());
            ui.end_row();
            for x in &c.totais {
                linha_simbolo(ui, x.simbolo);
                ui.label(x.passos.to_string());
                ui.label(num(x.tempo));
                ui.label(num(x.distancia));
                ui.end_row();
            }
            ui.strong(tx("carta-total"));
            ui.strong(c.totais.iter().map(|t| t.passos).sum::<usize>().to_string());
            ui.strong(num(c.tempo));
            ui.strong(num(c.distancia));
            ui.end_row();
        });
    if c.sem_tempo > 0 {
        let s = fx("carta-minimo", &[("n", vx(&c.sem_tempo))]);
        ui.label(RichText::new(s).small().weak());
    }
    if c.fora > 0 {
        let s = fx("carta-fora", &[("n", vx(&c.fora))]);
        ui.label(RichText::new(s).small().weak());
    }
}

fn linha_simbolo(ui: &mut egui::Ui, s: Simbolo) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
        simbolo_da_carta(ui.painter(), s, r.center(), 7.0);
        ui.label(nome_simbolo(s));
    });
}

/// O símbolo da carta de processo (círculo, seta, quadrado…) na cor dele.
pub fn simbolo_da_carta(p: &egui::Painter, s: Simbolo, c: egui::Pos2, raio: f64) {
    let cores = Paleta::ESCURA;
    let traco = desenho::Traco::Poligono {
        pts: desenho::simbolo_industrial(s, f64::from(c.x), f64::from(c.y), raio),
        fundo: Some(cores.fundo_de(s)),
        borda: Some((cores.borda, 1.4)),
    };
    crate::pintar::pintar(p, &[traco], 1.0, |q| egui::pos2(q.0 as f32, q.1 as f32));
}
