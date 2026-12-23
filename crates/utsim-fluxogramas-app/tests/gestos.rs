//! O mouse e o teclado na mesa, com eventos simulados numa tela de memória.

use eframe::egui::{
    Context, Event, Key, Modifiers, MouseWheelUnit, PointerButton, Pos2, TouchPhase, Vec2, pos2,
    vec2,
};
use utsim_fluxogramas_app::relatorio::Vista;
use utsim_fluxogramas_app::{Aberto, App};
use utsim_fluxogramas_core::{Lado, Simbolo, Tipo, forma};
use utsim_ui_tema::captura::Captura;

struct Banco {
    app: App,
    cap: Captura,
}

impl Banco {
    fn novo(tipo: Tipo, pronto: bool) -> Banco {
        let ctx = Context::default();
        utsim_ui_tema::install(&ctx);
        let mut app = App::new(None);
        app.novo(tipo, pronto);
        let cap = Captura::new(ctx, vec2(1440.0, 860.0));
        let mut b = Banco { app, cap };
        for _ in 0..4 {
            b.quadro(vec![]);
        }
        b
    }

    fn quadro(&mut self, e: Vec<Event>) {
        let app = &mut self.app;
        let _ = self.cap.quadro(e, |ui| app.draw(ui));
    }

    fn a(&mut self) -> &mut Aberto {
        self.app.aberto.as_mut().unwrap()
    }

    fn botao(&mut self, q: Pos2, pressed: bool, modifiers: Modifiers) {
        self.quadro(vec![Event::PointerButton {
            pos: q,
            button: PointerButton::Primary,
            pressed,
            modifiers,
        }]);
    }

    fn clicar(&mut self, q: Pos2) {
        self.quadro(vec![Event::PointerMoved(q)]);
        self.botao(q, true, Modifiers::NONE);
        self.botao(q, false, Modifiers::NONE);
        self.quadro(vec![]);
    }

    fn arrastar(&mut self, a: Pos2, b: Pos2) {
        self.quadro(vec![Event::PointerMoved(a)]);
        self.botao(a, true, Modifiers::NONE);
        for i in 1..=6 {
            let q = a + (b - a) * (i as f32 / 6.0);
            self.quadro(vec![Event::PointerMoved(q)]);
        }
        self.botao(b, false, Modifiers::NONE);
        self.quadro(vec![]);
    }

    fn tecla(&mut self, key: Key, modifiers: Modifiers) {
        for pressed in [true, false] {
            self.quadro(vec![Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            }]);
        }
    }

    fn centro(&mut self, id: u32) -> Pos2 {
        let a = self.a();
        a.mesa.na_tela(a.ed.doc.forma(id).unwrap().centro())
    }

    fn porta(&mut self, id: u32, l: Lado) -> Pos2 {
        let a = self.a();
        a.mesa.na_tela(forma::porta(a.ed.doc.forma(id).unwrap(), l))
    }
}

/// Passa o intervalo do duplo clique, para o próximo clique ser um clique só.
fn descansar(b: &mut Banco) {
    b.cap.time += 1.0;
    b.quadro(vec![]);
}

#[test]
fn mover_uma_forma_encaixa_na_grade_e_desfaz() {
    let mut b = Banco::novo(Tipo::Basico, true);
    let f = b.a().ed.doc.formas[3].clone();
    let q = b.centro(f.id);
    b.arrastar(q, q + vec2(93.0, 41.0));
    let n = b.a().ed.doc.forma(f.id).unwrap().clone();
    assert!(n.x > f.x + 50.0 && n.y > f.y + 20.0, "{f:?} {n:?}");
    let (cx, cy) = n.centro();
    assert_eq!((cx % 10.0, cy % 10.0), (0.0, 0.0));
    assert!(b.a().mesa.escolha.contains(&f.id));
    b.tecla(Key::Z, Modifiers::COMMAND);
    assert_eq!(b.a().ed.doc.forma(f.id), Some(&f));
    b.tecla(Key::Y, Modifiers::COMMAND);
    assert_eq!(b.a().ed.doc.forma(f.id), Some(&n));
}

#[test]
fn puxar_seta_liga_duas_formas() {
    let mut b = Banco::novo(Tipo::Basico, false);
    let (x, y) = b.a().ed.mudar(|d| {
        (
            d.por_forma(Simbolo::Processo, "A", -200.0, 0.0),
            d.por_forma(Simbolo::Processo, "B", 200.0, 0.0),
        )
    });
    b.quadro(vec![]);
    let (p, q) = (b.porta(x, Lado::Direita), b.centro(y));
    b.arrastar(p, q);
    let l = b.a().ed.doc.ligacoes.clone();
    assert_eq!(l.len(), 1);
    assert_eq!((l[0].de, l[0].para), (x, y));
    assert_eq!(b.a().rotas.len(), 1);
    // No vazio nasce um passo novo, já ligado, e a pessoa escreve o nome dele.
    let p = b.porta(y, Lado::Baixo);
    b.arrastar(p, p + vec2(0.0, 160.0));
    assert_eq!(b.a().ed.doc.formas.len(), 3);
    assert_eq!(b.a().ed.doc.ligacoes.len(), 2);
    b.quadro(vec![Event::Text("Passo C".into())]);
    b.tecla(Key::Enter, Modifiers::NONE);
    b.quadro(vec![]);
    assert_eq!(b.a().ed.doc.formas[2].texto, "Passo C");
    assert!(b.a().mesa.escrita.is_none());
}

#[test]
fn duplo_clique_escreve_e_esc_desiste() {
    let mut b = Banco::novo(Tipo::Basico, true);
    let id = b.a().ed.doc.formas[3].id;
    let antes = b.a().ed.doc.forma(id).unwrap().texto.clone();
    let q = b.centro(id);
    b.clicar(q);
    b.clicar(q);
    assert!(b.a().mesa.escrita.is_some());
    b.quadro(vec![Event::Text(" e conferir".into())]);
    b.tecla(Key::Escape, Modifiers::NONE);
    b.quadro(vec![]);
    assert!(b.a().mesa.escrita.is_none());
    assert_eq!(b.a().ed.doc.forma(id).unwrap().texto, antes);
    descansar(&mut b);
    b.tecla(Key::F2, Modifiers::NONE);
    b.quadro(vec![Event::Text(" e conferir".into())]);
    // Clicar fora guarda o texto.
    let fora = b.a().mesa.area.left_top() + vec2(12.0, 12.0);
    b.clicar(fora);
    assert_eq!(
        b.a().ed.doc.forma(id).unwrap().texto,
        format!("{antes} e conferir")
    );
}

#[test]
fn area_copiar_colar_e_apagar() {
    let mut b = Banco::novo(Tipo::Basico, true);
    let n = b.a().ed.doc.formas.len();
    let r = b.a().mesa.area.shrink(3.0);
    b.arrastar(r.left_top(), r.right_bottom());
    assert_eq!(b.a().mesa.escolha.len(), n);
    let escolha = b.a().mesa.escolha.clone();
    let texto = b.a().ed.copiar(&escolha).unwrap();
    b.quadro(vec![Event::Paste(texto)]);
    assert_eq!(b.a().ed.doc.formas.len(), 2 * n);
    assert_eq!(b.a().ed.doc.ligacoes.len(), 14);
    b.tecla(Key::Delete, Modifiers::NONE);
    assert_eq!(b.a().ed.doc.formas.len(), n);
    // Texto de outro lugar não cola nada nem derruba.
    b.quadro(vec![Event::Paste("qualquer coisa".into())]);
    assert_eq!(b.a().ed.doc.formas.len(), n);
    b.tecla(Key::A, Modifiers::COMMAND);
    b.tecla(Key::D, Modifiers::COMMAND);
    assert_eq!(b.a().ed.doc.formas.len(), 2 * n);
}

#[test]
fn roda_anda_e_ctrl_com_roda_amplia() {
    let mut b = Banco::novo(Tipo::Industrial, true);
    let q = b.a().mesa.area.center() + vec2(80.0, 40.0);
    b.quadro(vec![Event::PointerMoved(q)]);
    let (c, z) = (b.a().mesa.centro, b.a().mesa.zoom);
    let roda = |modifiers| Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: Vec2::new(0.0, -60.0),
        phase: TouchPhase::Move,
        modifiers,
    };
    b.quadro(vec![roda(Modifiers::NONE)]);
    for _ in 0..20 {
        b.quadro(vec![]);
    }
    assert!(b.a().mesa.centro.1 > c.1);
    assert_eq!(b.a().mesa.zoom, z);
    let parado = b.a().mesa.no_desenho(q);
    b.quadro(vec![roda(Modifiers::COMMAND)]);
    for _ in 0..20 {
        b.quadro(vec![]);
    }
    assert!(b.a().mesa.zoom < z);
    let depois = b.a().mesa.no_desenho(q);
    assert!((depois.0 - parado.0).abs() < 1.0 && (depois.1 - parado.1).abs() < 1.0);
}

#[test]
fn paleta_cria_com_arraste_e_continua_com_clique() {
    let mut b = Banco::novo(Tipo::Basico, false);
    // O segundo símbolo da paleta (processo).
    let paleta = pos2(60.0, 0.0);
    let y = {
        // As linhas têm 44 de altura; acha a do processo pelo que nasce.
        let topo = b.a().mesa.area.top();
        topo + 60.0 + 44.0 + 22.0 + 26.0
    };
    let de = pos2(paleta.x, y);
    let meio = b.a().mesa.area.center();
    b.arrastar(de, meio);
    assert_eq!(b.a().ed.doc.formas.len(), 1, "o arraste cria uma forma");
    b.quadro(vec![Event::Text("Um".into())]);
    b.tecla(Key::Enter, Modifiers::NONE);
    descansar(&mut b);
    b.clicar(de);
    b.quadro(vec![]);
    let d = &b.a().ed.doc;
    assert_eq!(d.formas.len(), 2);
    assert_eq!(d.formas[0].texto, "Um");
    assert_eq!(d.ligacoes.len(), 1, "o clique continua o fluxo");
}

/// Uma sequência longa de cliques, arrastes e teclas em lugares variados não derruba o app
/// nem deixa o desenho com ligação solta.
#[test]
fn uso_ao_acaso_nao_derruba() {
    for (k, tipo) in Tipo::TODOS.into_iter().enumerate() {
        let mut b = Banco::novo(tipo, true);
        let mut s = 7919_u32.wrapping_mul(k as u32 + 1);
        let mut acaso = |n: u32| {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (s >> 8) % n
        };
        for _ in 0..60 {
            let area = b.a().mesa.area;
            let mut ponto = || {
                area.min
                    + vec2(
                        acaso(area.width() as u32) as f32,
                        acaso(area.height() as u32) as f32,
                    )
            };
            let (p, q) = (ponto(), ponto());
            match acaso(9) {
                0 | 1 => b.clicar(p),
                2..=4 => b.arrastar(p, q),
                5 => b.tecla(Key::Z, Modifiers::COMMAND),
                6 => b.tecla(Key::D, Modifiers::COMMAND),
                7 => b.tecla(Key::ArrowDown, Modifiers::NONE),
                _ => b.tecla(Key::Delete, Modifiers::NONE),
            }
            let d = &b.a().ed.doc;
            assert!(
                d.ligacoes
                    .iter()
                    .all(|l| d.forma(l.de).is_some() && d.forma(l.para).is_some())
            );
        }
    }
}

/// A planta como imagem: a do modelo pronto, desenhada num PNG.
fn planta_em_png(b: &mut Banco) -> std::path::PathBuf {
    use utsim_fluxogramas_core::desenho::{Estilo, Paleta};
    use utsim_fluxogramas_core::modelos::Comeco;
    b.app.novo(Comeco::de_chave("mapa").unwrap(), true);
    let e = Estilo {
        paleta: Paleta::CLARA,
        decimal: ',',
        t: &utsim_fluxogramas_app::texto::t,
    };
    let v = utsim_fluxogramas_core::mapa::planta(&b.a().ed.doc.mapa, &e);
    let c = std::env::temp_dir().join(format!("utsim-fluxo-planta-{}.png", std::process::id()));
    let img = utsim_fluxogramas_app::pintar::imagem(&v).unwrap();
    img.salvar_png(&c).unwrap();
    c
}

fn guardar(b: &mut Banco, nome: &str) {
    if let Some(d) = std::env::var_os("UTSIM_CAPTURAS") {
        let app = &mut b.app;
        let img = b.cap.imagem(1, |ui| app.draw(ui));
        let d = std::path::PathBuf::from(d);
        std::fs::create_dir_all(&d).unwrap();
        img.salvar_png(&d.join(format!("{nome}.png"))).unwrap();
    }
}

/// Do vertical pronto ao mapa: a imagem, a escala por dois cliques, os passos por clique, uma
/// dobra puxada da linha e as distâncias de volta no desenho.
#[test]
fn o_mapa_nasce_de_um_vertical_pronto() {
    use utsim_fluxogramas_app::mapa::Modo;
    use utsim_fluxogramas_app::relatorio::Vista;
    use utsim_fluxogramas_core::mapa;
    let mut b = Banco::novo(Tipo::Industrial, true);
    let png = planta_em_png(&mut b);
    b.app.novo(Tipo::Industrial, true);
    b.a().vista = Vista::Mapa;
    b.quadro(vec![]);
    guardar(&mut b, "mapa_sem_planta");
    b.app.por_imagem(&png);
    let _ = std::fs::remove_file(&png);
    for _ in 0..3 {
        b.quadro(vec![]);
    }
    let q = b.a().ed.doc.mapa.quadro();
    let na = |b: &mut Banco, x: f64, y: f64| {
        let p = (q.x0 + x * q.largura(), q.y0 + y * q.altura());
        b.a().mapa.mesa.na_tela(p)
    };
    // A escala: dois cliques e a medida.
    b.a().mapa.modo = Modo::Escala(None);
    for x in [0.1, 0.5] {
        let p = na(&mut b, x, 0.95);
        b.clicar(p);
        descansar(&mut b);
    }
    assert_eq!(b.a().mapa.modo, Modo::Passos);
    let e = b.a().ed.doc.mapa.escala.unwrap();
    assert_eq!((e.mede, e.por_ponto()), (0.0, None));
    b.a()
        .ed
        .mudar(|d| d.mapa.escala.as_mut().unwrap().mede = 30.0);
    // Cada clique põe o próximo passo que falta; os transportes não pedem lugar.
    for (x, y) in [
        (0.1, 0.2),
        (0.3, 0.7),
        (0.4, 0.7),
        (0.45, 0.7),
        (0.5, 0.7),
        (0.9, 0.2),
    ] {
        assert!(!mapa::percurso(&b.a().ed.doc).faltam.is_empty());
        let p = na(&mut b, x, y);
        b.clicar(p);
        descansar(&mut b);
    }
    let p = mapa::percurso(&b.a().ed.doc);
    assert!(p.faltam.is_empty(), "{:?}", p.faltam);
    assert_eq!(b.a().mapa.passo, None);
    assert_eq!(p.postos.len(), 8);
    let antes = p.total.unwrap();
    // Puxar a linha dobra o caminho e aumenta a distância; é um passo só para desfazer.
    let (a, z) = (na(&mut b, 0.15, 0.325), na(&mut b, 0.1, 0.7));
    b.arrastar(a, z);
    assert_eq!(b.a().ed.doc.mapa.dobras.len(), 1);
    let depois = mapa::percurso(&b.a().ed.doc).total.unwrap();
    assert!(depois > antes + 1.0, "{antes} {depois}");
    guardar(&mut b, "mapa_imagem");
    b.tecla(Key::Z, Modifiers::COMMAND);
    assert!(b.a().ed.doc.mapa.dobras.is_empty());
    b.tecla(Key::Y, Modifiers::COMMAND);
    descansar(&mut b);
    // Dois cliques na dobra a tiram.
    b.clicar(z);
    b.clicar(z);
    assert!(b.a().ed.doc.mapa.dobras.is_empty());
    descansar(&mut b);
    // Arrastar o símbolo muda o lugar; um clique solto não muda nada.
    let (de, para) = (na(&mut b, 0.9, 0.2), na(&mut b, 0.8, 0.5));
    b.arrastar(de, para);
    let d = b.a().ed.doc.clone();
    assert!(mapa::percurso(&d).postos[7].2.0 < q.x0 + 0.82 * q.largura());
    descansar(&mut b);
    let vazio = na(&mut b, 0.7, 0.9);
    b.clicar(vazio);
    assert_eq!(b.a().ed.doc, d);
    // O arrasto no vazio anda pela planta.
    let c = b.a().mapa.mesa.centro;
    b.arrastar(vazio, vazio - vec2(80.0, 40.0));
    assert!(b.a().mapa.mesa.centro.0 > c.0 + 20.0);
    assert_eq!(b.a().ed.doc, d);
}

/// A janela nasce pequena e maximiza logo depois: a planta ocupa a área de agora, e não a do
/// primeiro quadro. Depois que a pessoa mexe no zoom, o tamanho da janela não o muda mais.
#[test]
fn a_planta_ocupa_a_area_quando_a_janela_cresce() {
    let mut b = Banco::novo(Tipo::Industrial, true);
    let exemplo =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../exemplos/mapa.fluxo");
    b.app.abrir(&exemplo);
    b.a().vista = Vista::Mapa;
    b.cap.size = vec2(960.0, 560.0);
    b.quadro(vec![]);
    b.quadro(vec![]);
    let pequeno = b.a().mapa.mesa.zoom;
    b.cap.size = vec2(2560.0, 1360.0);
    for _ in 0..4 {
        b.quadro(vec![]);
    }
    let a = b.a();
    let (q, m) = (a.ed.doc.mapa.quadro(), &a.mapa.mesa);
    assert!(m.zoom > pequeno * 2.0, "{} {}", m.zoom, pequeno);
    let x = q.largura() as f32 * m.zoom / m.area.width();
    let y = q.altura() as f32 * m.zoom / m.area.height();
    assert!(x.max(y) > 0.9 && x.max(y) <= 1.0, "{x} {y}");
    let meio = m.area.center();
    b.a().mapa.mesa.ampliar(0.5, meio);
    let z = b.a().mapa.mesa.zoom;
    b.cap.size = vec2(1440.0, 860.0);
    for _ in 0..4 {
        b.quadro(vec![]);
    }
    assert_eq!(b.a().mapa.mesa.zoom, z);
}
