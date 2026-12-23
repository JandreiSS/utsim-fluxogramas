//! As telas desenhadas sem janela, os modelos prontos nas cinco línguas, as saídas e os
//! exemplos. Com `UTSIM_CAPTURAS=<pasta>` as imagens são gravadas para olhar; com
//! `UTSIM_GRAVAR_EXEMPLOS=1` a pasta `exemplos/` é refeita.

use std::path::{Path, PathBuf};

use eframe::egui::{Context, vec2};
use utsim_fluxogramas_app::app::Formato;
use utsim_fluxogramas_app::relatorio::{Folha, Vista};
use utsim_fluxogramas_app::texto::t;
use utsim_fluxogramas_app::{App, Tela};
use utsim_fluxogramas_core::conferencia::{self, Peso};
use utsim_fluxogramas_core::desenho::{Estilo, Paleta};
use utsim_fluxogramas_core::figura::Figura;
use utsim_fluxogramas_core::modelos::Comeco;
use utsim_fluxogramas_core::{Documento, Tipo, mapa, modelos, rota};
use utsim_idiomas::Idioma;
use utsim_ui_tema::captura::{Captura, Imagem};

fn contexto() -> Context {
    let ctx = Context::default();
    utsim_ui_tema::install(&ctx);
    utsim_ui_tema::usar_cor_do_app(&ctx, utsim_fluxogramas_app::app::COR_APP);
    ctx
}

fn conferir(img: &Imagem, nome: &str) {
    let mut cores = std::collections::BTreeSet::new();
    for y in (0..img.height).step_by(7) {
        for x in (0..img.width).step_by(7) {
            cores.insert(img.pixel(x, y));
        }
    }
    assert!(cores.len() > 12, "{nome}: a tela quase não pintou nada");
    if let Some(d) = std::env::var_os("UTSIM_CAPTURAS") {
        let d = PathBuf::from(d);
        std::fs::create_dir_all(&d).unwrap();
        img.salvar_png(&d.join(format!("{nome}.png"))).unwrap();
    }
}

fn pasta(nome: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("utsim-fluxo-app-{nome}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn exemplos() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../exemplos")
}

fn tela(app: &mut App, nome: &str) {
    let mut cap = Captura::new(contexto(), vec2(1440.0, 860.0));
    let img = cap.imagem(4, |ui| app.draw(ui));
    conferir(&img, nome);
}

#[test]
fn abertura_e_escolha_do_tipo() {
    let mut app = App::new(None);
    tela(&mut app, "abertura");
    app.tela = Tela::Novo;
    let mut cap = Captura::new(contexto(), vec2(1440.0, 1100.0));
    let img = cap.imagem(4, |ui| app.draw(ui));
    conferir(&img, "tipos");
}

#[test]
fn cada_tipo_na_mesa() {
    for tipo in Comeco::todos() {
        let mut app = App::new(None);
        app.novo(tipo, true);
        tela(&mut app, &format!("mesa_{}", tipo.chave()));
    }
}

#[test]
fn mesa_com_problemas_em_papel_claro() {
    let mut app = App::new(None);
    app.novo(Tipo::Basico, true);
    app.config.papel_claro = true;
    let a = app.aberto.as_mut().unwrap();
    let id = a.ed.doc.formas[2].id;
    a.ed.mudar(|d| {
        d.ligacoes.retain(|l| l.de != id);
        d.por_forma(
            utsim_fluxogramas_core::Simbolo::Nota,
            "Rever com a equipe",
            420.0,
            60.0,
        );
    });
    a.mesa.escolha.insert(id);
    tela(&mut app, "problemas");
    assert!(!app.aberto.unwrap().achados.is_empty());
}

#[test]
fn em_branco_e_janela_pequena() {
    for tipo in Tipo::TODOS {
        let mut app = App::new(None);
        app.novo(tipo, false);
        let mut cap = Captura::new(contexto(), vec2(960.0, 560.0));
        let img = cap.imagem(4, |ui| app.draw(ui));
        conferir(&img, &format!("branco_{}", tipo.chave()));
    }
}

#[test]
fn modelo_do_utsim_importado() {
    for (nome, tipo) in [
        ("celula_com_operadores", Tipo::Industrial),
        ("aprovacao_de_compras", Tipo::Raias),
        ("celula_com_operadores", Tipo::Sipoc),
    ] {
        let mut app = App::new(None);
        app.importar(&exemplos().join(format!("{nome}.ron")), tipo);
        assert_eq!(app.tela, Tela::Mesa, "{:?}", app.mensagem);
        tela(&mut app, &format!("importado_{}", tipo.chave()));
    }
}

/// O modelo pronto de cada tipo, em cada língua: nada a corrigir e nenhuma seta por cima de
/// uma forma.
#[test]
fn modelos_prontos_nas_cinco_linguas() {
    for idioma in Idioma::TODOS {
        utsim_idiomas::definir_nesta_thread(Some(idioma));
        for tipo in Comeco::todos() {
            let d = tipo.modelo(&t);
            let rotas = rota::calcular(&d);
            let onde = format!("{} {}", idioma.codigo(), tipo.chave());
            assert_eq!(rota::atravessadas(&d, &rotas), vec![], "{onde}");
            let achados = conferencia::conferir(&d, &rotas);
            assert!(
                achados.iter().all(|a| a.peso == Peso::Dica),
                "{onde}: {achados:?}"
            );
        }
    }
}

#[test]
fn arquivo_ruim_nao_derruba_o_app() {
    let d = pasta("ruim");
    for (nome, conteudo) in [
        ("vazio.fluxo", &b""[..]),
        ("lixo.fluxo", &b"\x00\xff\xfe{{{"[..]),
        ("outro.fluxo", &b"{\"formato\": 99}"[..]),
        ("lista.fluxo", &b"[1, 2]"[..]),
        ("lixo.ron", &b"(nada: "[..]),
    ] {
        let c = d.join(nome);
        std::fs::write(&c, conteudo).unwrap();
        let mut app = App::new(None);
        app.abrir_qualquer(&c);
        assert!(app.aberto.is_none(), "{nome}");
        assert!(app.mensagem.as_ref().is_some_and(|m| m.1), "{nome}");
        tela(&mut app, "arquivo_ruim");
    }
    let mut app = App::new(None);
    app.abrir_qualquer(&d.join("nao_existe.fluxo"));
    assert!(app.mensagem.is_some_and(|m| m.1));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn exporta_em_todos_os_formatos() {
    let d = pasta("saidas");
    for tipo in Tipo::TODOS {
        let mut app = App::new(None);
        app.novo(tipo, true);
        for f in Formato::TODOS {
            let c = d.join(format!("{}.{}", tipo.chave(), f.extensao()));
            let r = app.exportar_em(f, &c);
            if tipo == Tipo::Sipoc && f == Formato::Mermaid {
                assert!(r.is_err());
                continue;
            }
            r.unwrap();
            let bytes = std::fs::read(&c).unwrap();
            assert!(bytes.len() > 200, "{}", c.display());
            if f == Formato::Png {
                assert_eq!(&bytes[1..4], b"PNG");
            }
            if let Some(p) = std::env::var_os("UTSIM_CAPTURAS") {
                let p = PathBuf::from(p);
                std::fs::create_dir_all(&p).unwrap();
                std::fs::write(p.join(c.file_name().unwrap()), &bytes).unwrap();
            }
        }
        // O vazio não tem o que virar imagem, e diz isso.
        app.novo(tipo, false);
        let vazio = app.exportar_em(Formato::Png, &d.join("vazio.png"));
        assert_eq!(vazio.is_err(), tipo != Tipo::Raias && tipo != Tipo::Sipoc);
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// Salvar, mudar e abrir de novo pela janela; o salvamento automático grava sozinho.
#[test]
fn salva_sozinho_e_abre_de_novo() {
    let d = pasta("salvar");
    let c = d.join("a.fluxo");
    modelos::modelo(Tipo::Raias, &t).gravar(&c).unwrap();
    let mut app = App::new(Some(d.join("cfg.json")));
    app.abrir(&c);
    let mut cap = Captura::new(contexto(), vec2(1200.0, 800.0));
    let _ = cap.quadro(vec![], |ui| app.draw(ui));
    app.aberto
        .as_mut()
        .unwrap()
        .ed
        .mudar(|x| x.nome = "Outro nome".into());
    for _ in 0..90 {
        let _ = cap.quadro(vec![], |ui| app.draw(ui));
    }
    assert!(!app.aberto.as_ref().unwrap().sujo());
    assert_eq!(Documento::abrir(&c).unwrap().0.nome, "Outro nome");
    let outro = App::new(Some(d.join("cfg.json")));
    assert_eq!(outro.config.recentes.len(), 1);
    let _ = std::fs::remove_dir_all(&d);
}

/// A folha de análise na tela, com e sem comparação, e os três arquivos dela.
#[test]
fn folha_de_analise() {
    let d = pasta("folha");
    modelos::modelo(Tipo::Industrial, &t)
        .gravar(&d.join("atual.fluxo"))
        .unwrap();
    let mut app = App::new(None);
    app.abrir(&d.join("atual.fluxo"));
    app.aberto.as_mut().unwrap().vista = Vista::Analise;
    tela(&mut app, "folha");
    let mut proposto = modelos::industrial_proposto(&t);
    proposto.estudo.comparar = "atual.fluxo".into();
    proposto.estudo.autor = "Equipe de métodos".into();
    proposto.gravar(&d.join("proposto.fluxo")).unwrap();
    app.abrir(&d.join("proposto.fluxo"));
    app.aberto.as_mut().unwrap().vista = Vista::Analise;
    tela(&mut app, "folha_comparada");
    let a = app.aberto.as_ref().unwrap();
    assert_eq!(a.outro.erro, None);
    assert!(a.outro.doc.is_some() && !a.sujo());
    for f in Folha::TODAS {
        let c = d.join(format!("folha.{}", f.extensao()));
        app.exportar_folha_em(Vista::Analise, f, &c).unwrap();
        let bytes = std::fs::read(&c).unwrap();
        assert!(bytes.len() > 2000);
        if let Some(p) = std::env::var_os("UTSIM_CAPTURAS") {
            std::fs::write(PathBuf::from(p).join(c.file_name().unwrap()), bytes).unwrap();
        }
    }
    // Sem o outro arquivo, a folha sai sozinha e o painel diz por quê.
    std::fs::remove_file(d.join("atual.fluxo")).unwrap();
    tela(&mut app, "folha_sem_o_outro");
    let a = app.aberto.as_ref().unwrap();
    assert!(a.outro.erro.is_some() && a.outro.doc.is_none());
    let _ = std::fs::remove_dir_all(&d);
}

/// O método proposto nasce como cópia do atual, já ligado a ele e por salvar.
#[test]
fn cria_o_proposto_a_partir_do_atual() {
    let d = pasta("proposto");
    let c = d.join("atual.fluxo");
    modelos::modelo(Tipo::Industrial, &t).gravar(&c).unwrap();
    let mut app = App::new(None);
    app.criar_proposto(&c);
    let a = app.aberto.as_ref().unwrap();
    assert!(a.sujo() && a.caminho.is_none());
    assert_eq!(a.ed.doc.estudo.comparar, c.display().to_string());
    assert_eq!(a.ed.doc.formas.len(), 10);
    let _ = std::fs::remove_dir_all(&d);
}

/// Os exemplos do repositório são os modelos prontos em português e abrem sem conserto.
#[test]
fn exemplos_do_repositorio() {
    utsim_idiomas::definir_nesta_thread(Some(Idioma::PtBr));
    for tipo in Comeco::todos() {
        let c = exemplos().join(format!("{}.fluxo", tipo.chave()));
        let d = tipo.modelo(&t);
        if std::env::var_os("UTSIM_GRAVAR_EXEMPLOS").is_some() {
            d.gravar(&c).unwrap();
        }
        let (lido, consertos) = Documento::abrir(&c).unwrap();
        assert_eq!((lido, consertos), (d, 0), "{}", c.display());
    }
    // A planta do modelo do mapofluxograma sem os passos, para usar como imagem.
    let c = exemplos().join("planta_da_oficina.png");
    let mut d = modelos::com_mapa(&t);
    d.mapa.lugares.clear();
    let e = Estilo {
        paleta: Paleta::CLARA,
        decimal: ',',
        t: &t,
    };
    if std::env::var_os("UTSIM_GRAVAR_EXEMPLOS").is_some() {
        let img = utsim_fluxogramas_app::pintar::imagem(&mapa::desenhar(&d, &e)).unwrap();
        img.salvar_png(&c).unwrap();
    }
    assert!(Figura::ler(std::fs::read(&c).unwrap()).is_ok());
    let c = exemplos().join("industrial_proposto.fluxo");
    let mut d = modelos::industrial_proposto(&t);
    d.estudo.comparar = "industrial.fluxo".into();
    if std::env::var_os("UTSIM_GRAVAR_EXEMPLOS").is_some() {
        d.gravar(&c).unwrap();
    }
    assert_eq!(Documento::abrir(&c).unwrap(), (d, 0));
}

/// O relatório de cada tipo na tela e nos três arquivos.
#[test]
fn relatorio_de_cada_tipo() {
    let d = pasta("relatorio");
    for como in Comeco::todos() {
        let mut app = App::new(None);
        app.novo(como, true);
        app.aberto.as_mut().unwrap().vista = Vista::Relatorio;
        let nome = format!("relatorio_{}", como.chave());
        tela(&mut app, &nome);
        for f in Folha::TODAS {
            let c = d.join(format!("{nome}.{}", f.extensao()));
            app.exportar_folha_em(Vista::Relatorio, f, &c).unwrap();
            let bytes = std::fs::read(&c).unwrap();
            assert!(bytes.len() > 2000, "{nome}");
            if let Some(p) = std::env::var_os("UTSIM_CAPTURAS") {
                std::fs::write(PathBuf::from(p).join(c.file_name().unwrap()), bytes).unwrap();
            }
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// O mapofluxograma nos três arquivos e nas imagens, e a planta de um modelo do UTSim.
#[test]
fn mapa_nos_arquivos() {
    let d = pasta("mapa");
    let guarda = |c: &Path| {
        if let Some(p) = std::env::var_os("UTSIM_CAPTURAS") {
            std::fs::copy(c, PathBuf::from(p).join(c.file_name().unwrap())).unwrap();
        }
    };
    let mut app = App::new(None);
    app.novo(Comeco::de_chave("mapa").unwrap(), true);
    assert_eq!(app.aberto.as_ref().unwrap().vista, Vista::Mapa);
    for f in Folha::TODAS {
        let c = d.join(format!("mapa.{}", f.extensao()));
        app.exportar_folha_em(Vista::Mapa, f, &c).unwrap();
        guarda(&c);
    }
    for (f, nome) in [
        (Formato::Png, "mapa_saida.png"),
        (Formato::Svg, "mapa_saida.svg"),
    ] {
        app.exportar_em(f, &d.join(nome)).unwrap();
        guarda(&d.join(nome));
    }
    // A imagem do mapa serve de planta para outro desenho.
    app.novo(Tipo::Industrial, true);
    app.aberto.as_mut().unwrap().vista = Vista::Mapa;
    app.por_imagem(&d.join("mapa_saida.png"));
    let a = app.aberto.as_mut().unwrap();
    assert!(a.ed.doc.mapa.figura.is_some());
    let id = a.ed.doc.formas[1].id;
    a.ed.doc.mapa.lugares.insert(id, (300.0, 200.0));
    tela(&mut app, "mapa_da_imagem");
    let c = d.join("mapa_imagem.pdf");
    app.exportar_folha_em(Vista::Mapa, Folha::Pdf, &c).unwrap();
    guarda(&c);
    app.importar(
        &exemplos().join("celula_com_operadores.ron"),
        Comeco::de_chave("mapa").unwrap(),
    );
    tela(&mut app, "mapa_do_modelo");
    app.por_imagem(&exemplos().join("celula_com_operadores.ron"));
    assert!(app.aberto.as_ref().unwrap().ed.doc.mapa.figura.is_none());
    let _ = std::fs::remove_dir_all(&d);
}
