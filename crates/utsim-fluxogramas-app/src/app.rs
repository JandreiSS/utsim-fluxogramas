//! O app: a abertura, a escolha do tipo, os arquivos (abrir, salvar, importar, exportar) e a
//! guarda do que não foi salvo.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use eframe::egui::{self, Color32, RichText};
use utsim_fluxogramas_core::conferencia::{self, Achado};
use utsim_fluxogramas_core::desenho::{self, Estilo, Paleta};
use utsim_fluxogramas_core::figura::Figura;
use utsim_fluxogramas_core::formato::{EXTENSAO, Metodo};
use utsim_fluxogramas_core::mapa as nucleo_mapa;
use utsim_fluxogramas_core::modelos::Comeco;
use utsim_fluxogramas_core::{
    Documento, Editor, ErroArquivo, Rota, Tipo, importar, modelos, rota, saida,
};
use utsim_ui_tema::abertura::{self, Abertura, Acao, Escolha, Onde, Recente, Rotulos, Simbolo};
use utsim_ui_tema::arquivos::{self, Filtro};
use utsim_ui_tema::creditos::Creditos;
use utsim_ui_tema::documento::{self, Clique, Evento, Guarda, Pedido, Situacao};

use crate::config::Config;
use crate::mapa;
use crate::mesa::Mesa;
use crate::relatorio::{self, Folha, Outro, Vista};
use crate::texto::{decimal, fx, t, tx, vx};

/// A cor do app: ouro. A mesma do lançador.
pub const COR_APP: Color32 = Color32::from_rgb(0xD9, 0xA5, 0x14);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tela {
    Inicio,
    /// A escolha do tipo de um desenho novo, ou do tipo em que um modelo vira.
    Novo,
    Mesa,
}

/// O que espera a resposta sobre o desenho não salvo.
#[derive(Clone, Debug, PartialEq)]
pub enum Depois {
    Inicio,
    Escolher(Option<PathBuf>),
    Novo(Comeco, bool),
    Abrir(PathBuf),
    Importar(PathBuf, Comeco),
    /// Copia o desenho deste arquivo como método proposto.
    Proposto(PathBuf),
}

/// Uma saída do desenho.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Formato {
    Svg,
    Png,
    Html,
    Mermaid,
}

impl Formato {
    pub const TODOS: [Formato; 4] = [Formato::Svg, Formato::Png, Formato::Html, Formato::Mermaid];

    pub fn extensao(self) -> &'static str {
        match self {
            Formato::Svg => "svg",
            Formato::Png => "png",
            Formato::Html => "html",
            Formato::Mermaid => "mmd",
        }
    }

    pub fn nome(self) -> &'static str {
        match self {
            Formato::Svg => tx("exp-svg"),
            Formato::Png => tx("exp-png"),
            Formato::Html => tx("exp-html"),
            Formato::Mermaid => tx("exp-mermaid"),
        }
    }
}

/// O desenho aberto e o que se calcula dele.
pub struct Aberto {
    pub ed: Editor,
    pub caminho: Option<PathBuf>,
    /// O que está no disco (ou o começo, num desenho novo).
    pub salvo: Documento,
    pub automatico: bool,
    pub rotas: Vec<Rota>,
    pub achados: Vec<Achado>,
    /// O documento das rotas e dos achados.
    calculado: Option<Documento>,
    /// Algumas rotas foram refeitas só em parte, durante um arrasto.
    parcial: bool,
    pub mesa: Mesa,
    /// A mesa ou as folhas de um relatório.
    pub vista: Vista,
    pub mapa: mapa::Tela,
    pub folhas: RefCell<Option<relatorio::Guardadas>>,
    /// O desenho do outro método, para comparar.
    pub outro: Outro,
    /// Quando o desenho mudou pela última vez, para o salvamento automático.
    mudou_em: f64,
    /// O documento que o salvamento automático não conseguiu gravar.
    falhou: Option<Documento>,
}

impl Aberto {
    pub fn novo(doc: Documento, caminho: Option<PathBuf>) -> Aberto {
        Aberto {
            salvo: doc.clone(),
            ed: Editor::novo(doc),
            caminho,
            automatico: true,
            rotas: Vec::new(),
            achados: Vec::new(),
            calculado: None,
            parcial: false,
            mesa: Mesa::default(),
            vista: Vista::Desenho,
            mapa: mapa::Tela::default(),
            folhas: RefCell::new(None),
            outro: Outro::default(),
            mudou_em: 0.0,
            falhou: None,
        }
    }

    pub fn sujo(&self) -> bool {
        self.ed.doc != self.salvo
    }

    /// Refaz as rotas e a conferência se o desenho mudou. Num arrasto, só as rotas das
    /// formas `mexidas`; o resto fica para quando soltar.
    pub fn atualizar(&mut self, mexidas: Option<&BTreeSet<u32>>, agora: f64) {
        let mudou = self.calculado.as_ref() != Some(&self.ed.doc);
        if !mudou && !(self.parcial && mexidas.is_none()) {
            return;
        }
        if mudou {
            self.mudou_em = agora;
        }
        self.parcial = mexidas.is_some() && self.calculado.is_some();
        self.rotas = if self.parcial {
            rota::recalcular(&self.ed.doc, &self.rotas, mexidas)
        } else {
            rota::calcular(&self.ed.doc)
        };
        if !self.parcial {
            self.achados = conferencia::conferir(&self.ed.doc, &self.rotas);
            self.mesa.limpar_escolha(&self.ed.doc);
        }
        self.calculado = Some(self.ed.doc.clone());
    }
}

pub struct App {
    pub tela: Tela,
    pub config: Config,
    arquivo_config: Option<PathBuf>,
    pub aberto: Option<Aberto>,
    pub guarda: Guarda<Depois>,
    /// O modelo do UTSim que espera a escolha do tipo.
    pub importando: Option<PathBuf>,
    /// A última mensagem do rodapé e se é um erro.
    pub mensagem: Option<(String, bool)>,
    titulo: String,
    /// A janela Créditos: o botão fica no rodapé, ao lado da língua.
    pub creditos: Creditos,
}

/// As bibliotecas do executável, geradas por `scripts/creditos.sh`.
pub const CREDITOS: &str = include_str!("../creditos.json");

impl App {
    pub fn new(arquivo_config: Option<PathBuf>) -> App {
        let config = Config::ler(arquivo_config.as_ref());
        if let Some(i) = config
            .idioma
            .as_deref()
            .and_then(utsim_idiomas::Idioma::de_codigo)
        {
            utsim_idiomas::definir(i);
        }
        App {
            tela: Tela::Inicio,
            config,
            arquivo_config,
            aberto: None,
            guarda: Guarda::default(),
            importando: None,
            mensagem: None,
            titulo: String::new(),
            creditos: Creditos::novo(crate::TITULO, CREDITOS),
        }
    }

    pub fn avisar(&mut self, texto: String, erro: bool) {
        self.mensagem = Some((texto, erro));
    }

    pub fn gravar_config(&mut self) {
        if let Err(e) = self.config.gravar(self.arquivo_config.as_ref()) {
            self.avisar(fx("app-erro_config", &[("e", vx(&e))]), true);
        }
    }

    fn erro(&mut self, chave: &str, caminho: &Path, e: &ErroArquivo) {
        let porque = fx(e.chave(), &[("e", vx(e))]);
        let nome = caminho
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.avisar(
            fx(chave, &[("arquivo", vx(&nome)), ("e", vx(&porque))]),
            true,
        );
    }

    fn por(&mut self, a: Aberto) {
        self.aberto = Some(a);
        self.importando = None;
        self.tela = Tela::Mesa;
    }

    /// Um desenho novo do tipo: em branco ou com o modelo pronto.
    pub fn novo(&mut self, como: impl Into<Comeco>, pronto: bool) {
        let como = como.into();
        let mut doc = if pronto {
            como.modelo(&t)
        } else {
            como.vazio()
        };
        if !pronto && como.tipo == Tipo::Raias {
            for n in 1..=3 {
                doc.por_raia(&fx("app-raia_n", &[("n", vx(&n))]));
            }
        }
        self.mensagem = None;
        let mut a = Aberto::novo(doc, None);
        if como.mapa {
            a.vista = Vista::Mapa;
        }
        self.por(a);
    }

    /// Abre um `.fluxo`; um modelo do UTSim (`.ron`) vira fluxograma industrial.
    pub fn abrir_qualquer(&mut self, caminho: &Path) {
        if caminho
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("ron"))
        {
            self.importar(caminho, Tipo::Industrial);
        } else {
            self.abrir(caminho);
        }
    }

    pub fn abrir(&mut self, caminho: &Path) {
        match Documento::abrir(caminho) {
            Ok((doc, consertos)) => {
                let mut a = Aberto::novo(doc, Some(caminho.to_path_buf()));
                let chave = caminho.display().to_string();
                a.automatico = !self.config.sem_automatico.contains(&chave);
                if consertos > 0 {
                    // O consertado só vai para o disco se a pessoa salvar.
                    a.automatico = false;
                    self.avisar(fx("app-consertos", &[("n", vx(&consertos))]), true);
                } else {
                    self.mensagem = None;
                }
                self.por(a);
                abertura::lembrar(&mut self.config.recentes, caminho);
                self.gravar_config();
            }
            Err(e) => self.erro("app-erro_abrir", caminho, &e),
        }
    }

    pub fn importar(&mut self, modelo: &Path, como: impl Into<Comeco>) {
        let como = como.into();
        match importar::importar(modelo, como.tipo, &t) {
            Ok(mut doc) => {
                if como.horizontal {
                    modelos::virar(&mut doc, true);
                }
                let n = doc.formas.len();
                let mut a = Aberto::novo(doc, None);
                // Ainda não está em arquivo nenhum: sair sem salvar pergunta.
                a.salvo = Documento::novo(como.tipo);
                if como.mapa {
                    a.vista = Vista::Mapa;
                }
                self.por(a);
                self.avisar(fx("app-importado", &[("n", vx(&n))]), false);
            }
            Err(e) => self.erro("app-erro_importar", modelo, &e),
        }
    }

    /// Grava no arquivo do desenho; `false` se falhou.
    fn gravar_em(&mut self, caminho: &Path) -> bool {
        let Some(a) = &mut self.aberto else {
            return false;
        };
        a.ed.terminar();
        match a.ed.doc.gravar(caminho) {
            Ok(()) => {
                a.salvo = a.ed.doc.clone();
                a.falhou = None;
                a.caminho = Some(caminho.to_path_buf());
                abertura::lembrar(&mut self.config.recentes, caminho);
                self.gravar_config();
                true
            }
            Err(e) => {
                a.falhou = Some(a.ed.doc.clone());
                self.erro("app-erro_salvar", caminho, &e);
                false
            }
        }
    }

    pub fn salvar(&mut self) -> bool {
        match self.aberto.as_ref().and_then(|a| a.caminho.clone()) {
            Some(c) => {
                let ok = self.gravar_em(&c);
                if ok {
                    self.avisar(tx("app-salvo").into(), false);
                }
                ok
            }
            None => self.salvar_como(),
        }
    }

    pub fn salvar_como(&mut self) -> bool {
        let filtro = Filtro {
            nome: tx("app-filtro"),
            extensoes: &[EXTENSAO],
        };
        let Some(c) = self.lugar(tx("app-salvar_titulo"), filtro) else {
            return false;
        };
        if let Some(a) = &mut self.aberto {
            if a.ed.doc.nome.trim().is_empty() {
                let nome = c.file_stem().map(|s| s.to_string_lossy().into_owned());
                a.ed.mudar(|d| d.nome = nome.unwrap_or_default());
            }
            let chave = c.display().to_string();
            a.automatico = !self.config.sem_automatico.contains(&chave);
        }
        self.gravar_em(&c)
    }

    /// Pergunta onde gravar, sugerindo o nome do desenho ao lado do arquivo dele.
    fn lugar(&self, titulo: &str, filtro: Filtro) -> Option<PathBuf> {
        let a = self.aberto.as_ref()?;
        let nome: String =
            a.ed.doc
                .nome
                .trim()
                .chars()
                .map(|c| {
                    if c.is_control() || "\\/:*?\"<>|".contains(c) {
                        '-'
                    } else {
                        c
                    }
                })
                .collect();
        let nome = if nome.is_empty() {
            tx("app-sem_nome").to_string()
        } else {
            nome
        };
        let pasta = a
            .caminho
            .as_ref()
            .and_then(|c| c.parent().map(Path::to_path_buf))
            .or_else(arquivos::documentos)
            .unwrap_or_default();
        let atual = pasta.join(format!("{nome}.{}", filtro.extensoes[0]));
        arquivos::procurar(
            arquivos::Tipo::Salvar,
            titulo,
            &[filtro],
            &atual.display().to_string(),
        )
    }

    /// Grava uma saída no caminho dado.
    pub fn exportar_em(&mut self, f: Formato, caminho: &Path) -> Result<(), String> {
        let Some(a) = &mut self.aberto else {
            return Ok(());
        };
        a.ed.terminar();
        a.atualizar(None, a.mudou_em);
        let (doc, rotas) = (&a.ed.doc, &a.rotas);
        let e = Estilo {
            paleta: Paleta::CLARA,
            decimal: decimal(),
            t: &t,
        };
        // Com a planta na tela, a imagem que sai é a dela.
        let tracos = if a.vista == Vista::Mapa && doc.mapa.tem_planta() {
            nucleo_mapa::desenhar(doc, &e)
        } else {
            desenho::desenhar(doc, rotas, &e)
        };
        let texto = match f {
            Formato::Png => {
                let img = crate::pintar::imagem(&tracos).ok_or_else(|| tx("exp-vazio"))?;
                return img.salvar_png(caminho).map_err(|e| e.to_string());
            }
            Formato::Svg => saida::svg_de(&tracos, &doc.nome, &e.paleta),
            Formato::Html => {
                let lingua = utsim_idiomas::atual().codigo();
                saida::html(doc, rotas, decimal(), lingua, &t)
            }
            Formato::Mermaid => {
                saida::mermaid(doc, decimal(), &t).ok_or_else(|| tx("exp-sem_mermaid"))?
            }
        };
        utsim_pasta::write_replace(caminho, texto.as_bytes()).map_err(|e| e.to_string())
    }

    pub fn exportar(&mut self, f: Formato) {
        let filtro = Filtro {
            nome: f.nome(),
            extensoes: match f {
                Formato::Svg => &["svg"],
                Formato::Png => &["png"],
                Formato::Html => &["html"],
                Formato::Mermaid => &["mmd"],
            },
        };
        let Some(c) = self.lugar(tx("exp-titulo"), filtro) else {
            return;
        };
        match self.exportar_em(f, &c) {
            Ok(()) => self.avisar(fx("exp-feito", &[("arquivo", vx(&c.display()))]), false),
            Err(e) => self.avisar(fx("exp-erro", &[("e", vx(&e))]), true),
        }
    }

    /// Grava a folha no caminho dado.
    pub fn exportar_folha_em(&mut self, v: Vista, f: Folha, caminho: &Path) -> Result<(), String> {
        let Some(a) = &mut self.aberto else {
            return Ok(());
        };
        a.ed.terminar();
        a.outro
            .atualizar(&a.ed.doc.estudo.comparar, a.caminho.as_deref());
        a.atualizar(None, a.mudou_em);
        let bytes = relatorio::bytes(a, v, f)?;
        utsim_pasta::write_replace(caminho, &bytes).map_err(|e| e.to_string())
    }

    pub fn exportar_folha(&mut self, v: Vista, f: Folha) {
        let filtro = Filtro {
            nome: f.nome(),
            extensoes: match f {
                Folha::Pdf => &["pdf"],
                Folha::Html => &["html"],
                Folha::Planilha => &["xlsx"],
            },
        };
        let Some(c) = self.lugar(
            match v {
                Vista::Analise => tx("rel-exportar"),
                Vista::Mapa => tx("mapa-exportar"),
                _ => tx("rel-exportar_relatorio"),
            },
            filtro,
        ) else {
            return;
        };
        match self.exportar_folha_em(v, f, &c) {
            Ok(()) => self.avisar(fx("exp-feito", &[("arquivo", vx(&c.display()))]), false),
            Err(e) => self.avisar(fx("exp-erro", &[("e", vx(&e))]), true),
        }
    }

    /// Escolhe o desenho do outro método.
    fn escolher_outro(&mut self) {
        let filtro = Filtro {
            nome: tx("app-filtro"),
            extensoes: &[EXTENSAO],
        };
        let atual = self.pasta_atual();
        let tipo = arquivos::Tipo::Abrir;
        if let Some(c) = arquivos::procurar(tipo, tx("rel-comparar"), &[filtro], &atual)
            && let Some(a) = &mut self.aberto
        {
            let guardado = relatorio::guardar(&c, a.caminho.as_deref());
            a.ed.mudar(|d| d.estudo.comparar = guardado);
        }
    }

    /// O proposto nasce de um atual que já está em arquivo.
    fn pedir_proposto(&mut self) {
        let sem_arquivo = self.aberto.as_ref().is_some_and(|a| a.caminho.is_none());
        if sem_arquivo && !self.salvar_como() {
            return;
        }
        if let Some(c) = self.aberto.as_ref().and_then(|a| a.caminho.clone()) {
            self.pedir(Depois::Proposto(c));
        }
    }

    pub fn criar_proposto(&mut self, atual: &Path) {
        match Documento::abrir(atual) {
            Ok((mut doc, _)) => {
                doc.estudo.metodo = Metodo::Proposto;
                doc.estudo.comparar = atual.display().to_string();
                let mut a = Aberto::novo(doc, None);
                a.salvo = Documento::novo(Tipo::Industrial);
                self.por(a);
                self.avisar(tx("rel-proposto_criado").into(), false);
            }
            Err(e) => self.erro("app-erro_abrir", atual, &e),
        }
    }

    /// Faz `d` já, ou depois da resposta sobre o que não foi salvo.
    pub fn pedir(&mut self, d: Depois) {
        self.gravar_automatico(None);
        let sujo = self.aberto.as_ref().is_some_and(Aberto::sujo);
        if let Some(d) = self.guarda.pedir(sujo, d) {
            self.fazer(d);
        }
    }

    fn fazer(&mut self, d: Depois) {
        match d {
            Depois::Inicio => {
                self.aberto = None;
                self.importando = None;
                self.mensagem = None;
                self.tela = Tela::Inicio;
            }
            Depois::Escolher(modelo) => {
                self.aberto = None;
                self.importando = modelo;
                self.tela = Tela::Novo;
            }
            Depois::Novo(como, pronto) => self.novo(como, pronto),
            Depois::Abrir(c) => self.abrir(&c),
            Depois::Importar(c, como) => self.importar(&c, como),
            Depois::Proposto(c) => self.criar_proposto(&c),
        }
    }

    /// Grava sozinho, quando ligado e o desenho já tem arquivo. Com `agora`, espera um
    /// segundo parado; sem, grava já (vai sair do desenho).
    fn gravar_automatico(&mut self, agora: Option<f64>) {
        let Some(a) = &self.aberto else { return };
        if !a.automatico || !a.sujo() || a.falhou.as_ref() == Some(&a.ed.doc) {
            return;
        }
        if agora.is_some_and(|t| t - a.mudou_em < 1.0 || a.mesa.ocupada() || a.mapa.ocupada()) {
            return;
        }
        if let Some(c) = a.caminho.clone() {
            self.gravar_em(&c);
        }
    }

    pub fn procurar_desenho(&mut self) {
        let filtro = Filtro {
            nome: tx("app-filtro"),
            extensoes: &[EXTENSAO],
        };
        let atual = self.pasta_atual();
        let r = arquivos::procurar(
            arquivos::Tipo::Abrir,
            tx("app-acao_abrir"),
            &[filtro],
            &atual,
        );
        if let Some(c) = r {
            self.pedir(Depois::Abrir(c));
        }
    }

    pub fn procurar_modelo(&mut self) {
        let atual = self.pasta_atual();
        let r = arquivos::procurar(
            arquivos::Tipo::Abrir,
            tx("app-acao_importar"),
            &[arquivos::RON],
            &atual,
        );
        if let Some(c) = r {
            self.pedir(Depois::Escolher(Some(c)));
        }
    }

    fn escolher_imagem(&mut self) {
        let filtro = Filtro {
            nome: tx("mapa-filtro"),
            extensoes: &["png", "jpg", "jpeg"],
        };
        let atual = self.pasta_atual();
        let r = arquivos::procurar(arquivos::Tipo::Abrir, tx("mapa-imagem"), &[filtro], &atual);
        if let Some(c) = r {
            self.por_imagem(&c);
        }
    }

    /// Põe a imagem do arquivo como planta do desenho aberto.
    pub fn por_imagem(&mut self, caminho: &Path) {
        // Uma foto de câmera passa longe disto.
        const MAX: u64 = 200 * 1024 * 1024;
        let lida = std::fs::metadata(caminho)
            .and_then(|m| {
                if m.len() > MAX {
                    return Err(std::io::ErrorKind::FileTooLarge.into());
                }
                std::fs::read(caminho)
            })
            .map_err(|e| e.to_string())
            .and_then(Figura::ler);
        match (lida, &mut self.aberto) {
            (Ok(f), Some(a)) => {
                a.ed.mudar(|d| d.mapa.trocar_figura(f));
                a.mapa = mapa::Tela::default();
                self.mensagem = None;
            }
            (Err(e), _) => self.avisar(fx("mapa-erro_imagem", &[("e", vx(&e))]), true),
            (Ok(_), None) => {}
        }
    }

    fn escolher_planta(&mut self) {
        let atual = self.pasta_atual();
        let r = arquivos::procurar(
            arquivos::Tipo::Abrir,
            tx("mapa-modelo"),
            &[arquivos::RON],
            &atual,
        );
        if let Some(c) = r {
            self.por_planta(&c);
        }
    }

    /// Usa como planta os lugares de um modelo do UTSim.
    pub fn por_planta(&mut self, caminho: &Path) {
        match importar::importar_planta(caminho) {
            Ok(m) if !m.tem_planta() => self.avisar(tx("mapa-modelo_vazio").into(), true),
            Ok(m) => {
                let Some(a) = &mut self.aberto else { return };
                let n = a.ed.mudar(|d| {
                    d.mapa = m;
                    nucleo_mapa::casar_nomes(d)
                });
                a.mapa = mapa::Tela::default();
                self.avisar(fx("mapa-postos", &[("n", vx(&n))]), false);
            }
            Err(e) => self.erro("app-erro_importar", caminho, &e),
        }
    }

    fn pasta_atual(&self) -> String {
        let c = self.aberto.as_ref().and_then(|a| a.caminho.clone());
        c.map(|c| c.display().to_string()).unwrap_or_default()
    }

    pub fn draw(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let agora = ctx.input(|i| i.time);
        if ctx.input(|i| i.viewport().close_requested()) {
            self.gravar_automatico(None);
        }
        let sujo = self.aberto.as_ref().is_some_and(Aberto::sujo);
        match self.guarda.quadro(&ctx, sujo) {
            Some(Evento::Salvar) => {
                if self.salvar() {
                    match self.guarda.salvou() {
                        Some(Pedido::Acao(d)) => self.fazer(d),
                        Some(Pedido::Fechar) => self.guarda.fechar_agora(&ctx),
                        None => {}
                    }
                } else {
                    self.guarda.cancelar();
                }
            }
            Some(Evento::Seguir(Pedido::Acao(d))) => self.fazer(d),
            _ => {}
        }
        egui::Panel::bottom("rodape").show(ui, |ui| self.rodape(ui));
        match self.tela {
            Tela::Inicio => {
                egui::CentralPanel::default().show(ui, |ui| self.abertura(ui));
            }
            Tela::Novo => {
                egui::CentralPanel::default().show(ui, |ui| self.escolher_tipo(ui));
            }
            Tela::Mesa => self.mesa(ui),
        }
        self.creditos.janela(&ctx, &[]);
        self.gravar_automatico(Some(agora));
        if let Some(a) = &self.aberto {
            if a.automatico && a.caminho.is_some() && a.sujo() {
                ctx.request_repaint_after(std::time::Duration::from_millis(400));
            }
            let titulo = documento::titulo_da_janela(crate::TITULO, Some(&a.ed.doc.nome), a.sujo());
            self.por_titulo(&ctx, titulo);
        } else {
            self.por_titulo(&ctx, crate::TITULO.to_string());
        }
    }

    fn por_titulo(&mut self, ctx: &egui::Context, titulo: String) {
        if titulo != self.titulo {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(titulo.clone()));
            self.titulo = titulo;
        }
    }

    /// O rodapé: a mensagem, o zoom, os créditos e a língua.
    fn rodape(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mut i = utsim_idiomas::atual();
                if utsim_idiomas::seletor(ui, "idioma", &mut i) {
                    utsim_idiomas::definir(i);
                    self.config.idioma = Some(i.codigo().to_string());
                    self.gravar_config();
                }
                self.creditos.botao(ui);
                match &mut self.aberto {
                    Some(a) if a.vista == Vista::Desenho => a.mesa.controles_do_zoom(ui),
                    Some(a) if a.vista == Vista::Mapa => a.mapa.mesa.controles_do_zoom(ui),
                    _ => {}
                }
                let vista = self.aberto.as_ref().map(|a| a.vista);
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let (m, c) = match &self.mensagem {
                        Some((m, true)) => (m.as_str(), utsim_ui_tema::colors::ERROR),
                        Some((m, false)) => (m.as_str(), utsim_ui_tema::colors::TEXT_WEAK),
                        None if vista == Some(Vista::Desenho) => {
                            (tx("app-dica_mesa"), utsim_ui_tema::colors::TEXT_WEAK)
                        }
                        None if vista == Some(Vista::Mapa) => {
                            (tx("mapa-dica"), utsim_ui_tema::colors::TEXT_WEAK)
                        }
                        None => ("", utsim_ui_tema::colors::TEXT_WEAK),
                    };
                    ui.add(egui::Label::new(RichText::new(m).color(c)).truncate())
                        .on_hover_text(m);
                });
            });
        });
    }

    /// A mesa: a barra do documento em cima, a paleta à esquerda, as propriedades e a
    /// conferência à direita e o desenho no meio.
    fn mesa(&mut self, ui: &mut egui::Ui) {
        let mut pedido = None;
        egui::Panel::top("barra").show(ui, |ui| {
            ui.add_space(3.0);
            pedido = self.barra(ui);
            ui.add_space(3.0);
        });
        if let Some(a) = &mut self.aberto {
            let agora = ui.input(|i| i.time);
            // Antes dos painéis: o Enter que termina um campo é dele, não da forma escolhida.
            a.mesa.campo_em_uso = ui.ctx().egui_wants_keyboard_input();
            if a.vista == Vista::Mapa {
                egui::Panel::left("passos")
                    .default_size(230.0)
                    .min_size(178.0)
                    .max_size(400.0)
                    .show(ui, |ui| mapa::lista(ui, a));
                let painel = egui::Panel::right("planta")
                    .default_size(300.0)
                    .min_size(240.0)
                    .max_size(460.0)
                    .show(ui, |ui| mapa::painel(ui, a))
                    .inner;
                let meio = egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ui, |ui| mapa::mostrar(ui, a))
                    .inner;
                a.atualizar(None, agora);
                pedido = pedido.or(painel.or(meio).map(Pediu::Mapa));
            } else if a.vista != Vista::Desenho {
                a.outro
                    .atualizar(&a.ed.doc.estudo.comparar, a.caminho.as_deref());
                a.atualizar(None, agora);
                let pediu = egui::Panel::right("folhas")
                    .default_size(300.0)
                    .min_size(240.0)
                    .max_size(460.0)
                    .show(ui, |ui| relatorio::painel(ui, a))
                    .inner;
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ui, |ui| relatorio::previa(ui, a));
                a.atualizar(None, agora);
                match pediu {
                    Some(relatorio::Pediu::Exportar(f)) => pedido = Some(Pediu::Folha(a.vista, f)),
                    Some(relatorio::Pediu::EscolherOutro) => pedido = Some(Pediu::EscolherOutro),
                    Some(relatorio::Pediu::CriarProposto) => pedido = Some(Pediu::CriarProposto),
                    None => {}
                }
            } else {
                egui::Panel::left("paleta")
                    .exact_size(178.0)
                    .resizable(false)
                    .show(ui, |ui| crate::paineis::paleta(ui, a, &self.config));
                egui::Panel::right("propriedades")
                    .default_size(300.0)
                    .min_size(240.0)
                    .max_size(460.0)
                    .show(ui, |ui| crate::paineis::direita(ui, a));
                // Antes de desenhar, para as rotas serem as do desenho deste quadro.
                let mexidas = a.mesa.mexidas();
                a.atualizar(mexidas.as_ref(), agora);
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ui, |ui| crate::mesa::mostrar(ui, a, &self.config));
                let mexidas = a.mesa.mexidas();
                a.atualizar(mexidas.as_ref(), agora);
            }
        }
        if pedido.is_none() && !self.guarda.perguntando() {
            pedido = self.atalhos(ui.ctx());
        }
        match pedido {
            Some(Pediu::Inicio) => self.pedir(Depois::Inicio),
            Some(Pediu::Novo) => self.pedir(Depois::Escolher(None)),
            Some(Pediu::Abrir) => self.procurar_desenho(),
            Some(Pediu::Importar) => self.procurar_modelo(),
            Some(Pediu::Salvar) => {
                self.salvar();
            }
            Some(Pediu::SalvarComo) => {
                self.salvar_como();
            }
            Some(Pediu::Automatico(l)) => self.definir_automatico(l),
            Some(Pediu::Exportar(f)) => self.exportar(f),
            Some(Pediu::Folha(v, f)) => self.exportar_folha(v, f),
            Some(Pediu::Mapa(p)) => match p {
                mapa::Pediu::Imagem => self.escolher_imagem(),
                mapa::Pediu::Modelo => self.escolher_planta(),
                mapa::Pediu::Exportar(f) => self.exportar_folha(Vista::Mapa, f),
                mapa::Pediu::Desenho => {
                    if let Some(a) = &mut self.aberto {
                        a.vista = Vista::Desenho;
                    }
                }
            },
            Some(Pediu::EscolherOutro) => self.escolher_outro(),
            Some(Pediu::CriarProposto) => self.pedir_proposto(),
            Some(Pediu::CopiarMermaid) => {
                if let Some(a) = &self.aberto
                    && let Some(m) = saida::mermaid(&a.ed.doc, decimal(), &t)
                {
                    ui.ctx().copy_text(m);
                    self.avisar(tx("exp-copiado").into(), false);
                }
            }
            Some(Pediu::Config) => self.gravar_config(),
            None => {}
        }
    }

    fn definir_automatico(&mut self, ligado: bool) {
        // Ligar num desenho que ainda não tem arquivo pede o lugar.
        if ligado
            && self.aberto.as_ref().is_some_and(|a| a.caminho.is_none())
            && !self.salvar_como()
        {
            return;
        }
        let Some(a) = &mut self.aberto else { return };
        a.automatico = ligado;
        if let Some(c) = &a.caminho {
            let chave = c.display().to_string();
            self.config.sem_automatico.retain(|p| *p != chave);
            if !ligado {
                self.config.sem_automatico.push(chave);
            }
            self.gravar_config();
        }
    }

    fn atalhos(&mut self, ctx: &egui::Context) -> Option<Pediu> {
        use egui::{Key, KeyboardShortcut as K, Modifiers as M};
        let foi = |m, k| ctx.input_mut(|i| i.consume_shortcut(&K::new(m, k)));
        if foi(M::COMMAND | M::SHIFT, Key::S) {
            Some(Pediu::SalvarComo)
        } else if foi(M::COMMAND, Key::S) {
            Some(Pediu::Salvar)
        } else if foi(M::COMMAND, Key::O) {
            Some(Pediu::Abrir)
        } else if foi(M::COMMAND, Key::N) {
            Some(Pediu::Novo)
        } else {
            None
        }
    }

    fn barra(&mut self, ui: &mut egui::Ui) -> Option<Pediu> {
        let a = self.aberto.as_mut()?;
        let mut pedido = None;
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(tx("app-inicio"))
                .on_hover_text(tx("app-inicio_ajuda"))
                .clicked()
            {
                pedido = Some(Pediu::Inicio);
            }
            ui.menu_button(tx("app-arquivo"), |ui| {
                for (nome, tecla, p) in [
                    (tx("app-novo"), "Ctrl+N", Pediu::Novo),
                    (tx("app-abrir"), "Ctrl+O", Pediu::Abrir),
                    (tx("app-importar"), "", Pediu::Importar),
                    (tx("app-salvar_como"), "Ctrl+Shift+S", Pediu::SalvarComo),
                ] {
                    if ui
                        .add(egui::Button::new(nome).shortcut_text(tecla))
                        .clicked()
                    {
                        pedido = Some(p);
                        ui.close();
                    }
                }
            });
            ui.menu_button(tx("exp-menu"), |ui| {
                let mermaid = a.ed.doc.tipo != Tipo::Sipoc;
                for f in Formato::TODOS {
                    let pode = f != Formato::Mermaid || mermaid;
                    if ui
                        .add_enabled(pode, egui::Button::new(f.nome()))
                        .on_disabled_hover_text(tx("exp-sem_mermaid"))
                        .clicked()
                    {
                        pedido = Some(Pediu::Exportar(f));
                        ui.close();
                    }
                }
                for &v in &Vista::do_tipo(a.ed.doc.tipo)[1..] {
                    ui.separator();
                    ui.label(RichText::new(v.nome()).small().weak());
                    for f in Folha::TODAS {
                        if ui.button(f.nome()).clicked() {
                            pedido = Some(Pediu::Folha(v, f));
                            ui.close();
                        }
                    }
                }
                ui.separator();
                if ui
                    .add_enabled(mermaid, egui::Button::new(tx("exp-copiar_mermaid")))
                    .on_disabled_hover_text(tx("exp-sem_mermaid"))
                    .clicked()
                {
                    pedido = Some(Pediu::CopiarMermaid);
                    ui.close();
                }
            });
            ui.separator();
            let situacao = if a.sujo() || a.caminho.is_none() {
                Situacao::NaoSalvo
            } else {
                Situacao::Salvo
            };
            let ligado = a.automatico && a.caminho.is_some();
            match documento::barra(ui, ligado, situacao) {
                Some(Clique::Salvar) => pedido = Some(Pediu::Salvar),
                Some(Clique::SalvarComo) => pedido = Some(Pediu::SalvarComo),
                Some(Clique::Automatico(l)) => pedido = Some(Pediu::Automatico(l)),
                None => {}
            }
        });
        ui.horizontal_wrapped(|ui| {
            for &v in Vista::do_tipo(a.ed.doc.tipo) {
                let r = ui.selectable_label(a.vista == v, v.nome());
                if r.on_hover_text(v.ajuda()).clicked() {
                    crate::mesa::fechar_escrita(a);
                    a.vista = v;
                }
            }
            ui.separator();
            if a.vista == Vista::Desenho && crate::paineis::ferramentas(ui, a, &mut self.config) {
                pedido = Some(Pediu::Config);
            }
        });
        pedido
    }

    fn abertura(&mut self, ui: &mut egui::Ui) {
        let acoes = [
            Acao::nova(
                "novo",
                Simbolo::Novo,
                tx("app-acao_novo"),
                tx("app-acao_novo_desc"),
            )
            .principal(),
            Acao::nova(
                "abrir",
                Simbolo::Abrir,
                tx("app-acao_abrir"),
                tx("app-acao_abrir_desc"),
            ),
            Acao::nova(
                "importar",
                Simbolo::Modelo,
                tx("app-acao_importar"),
                tx("app-acao_importar_desc"),
            ),
        ];
        let recentes: Vec<Recente> = self.config.recentes.iter().map(Recente::de).collect();
        let escolha = Abertura {
            nome: crate::TITULO,
            subtitulo: tx("app-subtitulo"),
            cor: COR_APP,
            icone: Some(crate::ICONE),
            acoes: &acoes,
            titulo_recentes: tx("app-recentes"),
            recentes: &recentes,
            onde: Onde {
                caminho: None,
                explicacao: tx("app-onde_explicacao"),
            },
            rotulos: Rotulos::atual(),
        }
        .mostrar(ui, |_| {}, |_| {});
        match escolha {
            Some(Escolha::Acao("novo")) => self.pedir(Depois::Escolher(None)),
            Some(Escolha::Acao("abrir")) => self.procurar_desenho(),
            Some(Escolha::Acao("importar")) => self.procurar_modelo(),
            Some(Escolha::Recente(i)) => {
                if let Some(c) = self.config.recentes.get(i).cloned() {
                    self.pedir(Depois::Abrir(c.into()));
                }
            }
            Some(Escolha::Esquecer(i)) => {
                if i < self.config.recentes.len() {
                    self.config.recentes.remove(i);
                    self.gravar_config();
                }
            }
            Some(Escolha::MostrarPasta(c)) => {
                let _ = arquivos::mostrar_no_explorador(&c);
            }
            Some(Escolha::Acao(_)) | None => {}
        }
    }

    /// Um cartão por tipo, com a miniatura do modelo pronto.
    fn escolher_tipo(&mut self, ui: &mut egui::Ui) {
        let modelo = self.importando.clone();
        let mut escolha = None;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    if ui.button(tx("app-voltar")).clicked() {
                        escolha = Some(Depois::Inicio);
                    }
                    ui.heading(if modelo.is_some() {
                        tx("app-virar_titulo")
                    } else {
                        tx("app-tipo_titulo")
                    });
                });
                ui.add_space(10.0);
                // Quantos cartões cabem lado a lado, com a margem e o vão de cada um.
                let cabem = ((ui.available_width() + 14.0) / (CARTAO + 26.0 + 14.0)) as usize;
                for linha in Comeco::todos().chunks(cabem.max(1)) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(14.0, 14.0);
                        for &como in linha {
                            if let Some(d) = cartao(ui, como, modelo.as_deref()) {
                                escolha = Some(d);
                            }
                        }
                    });
                    ui.add_space(14.0);
                }
            });
        if let Some(d) = escolha {
            self.pedir(d);
        }
    }
}

/// O que a barra ou um atalho pediu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pediu {
    Inicio,
    Novo,
    Abrir,
    Importar,
    Salvar,
    SalvarComo,
    Automatico(bool),
    Exportar(Formato),
    Folha(Vista, Folha),
    EscolherOutro,
    CriarProposto,
    Mapa(mapa::Pediu),
    CopiarMermaid,
    Config,
}

/// A largura do miolo de um cartão de tipo.
const CARTAO: f32 = 288.0;

/// O modelo pronto e as rotas dele, guardados para a miniatura.
type Pronto = std::sync::Arc<(Documento, Vec<Rota>)>;

fn cartao(ui: &mut egui::Ui, como: Comeco, modelo: Option<&Path>) -> Option<Depois> {
    let mut escolha = None;
    egui::Frame::new()
        .fill(utsim_ui_tema::colors::BAR)
        .stroke(egui::Stroke::new(1.0, utsim_ui_tema::colors::BORDER))
        .corner_radius(8)
        .inner_margin(12)
        .show(ui, |ui| {
            ui.set_width(CARTAO);
            ui.vertical(|ui| {
                let (r, _) =
                    ui.allocate_exact_size(egui::vec2(CARTAO, 140.0), egui::Sense::hover());
                miniatura(ui, r, como);
                ui.label(
                    RichText::new(t(&format!("tipo-{}", como.chave())))
                        .strong()
                        .size(16.0),
                );
                ui.allocate_ui(egui::vec2(CARTAO, 80.0), |ui| {
                    ui.set_min_height(80.0);
                    ui.label(
                        RichText::new(t(&format!("tipo-{}-desc", como.chave())))
                            .color(utsim_ui_tema::colors::TEXT_WEAK),
                    );
                });
                ui.horizontal(|ui| {
                    if let Some(m) = modelo {
                        if ui
                            .add(utsim_ui_tema::widgets::primary(tx("app-virar")))
                            .clicked()
                        {
                            escolha = Some(Depois::Importar(m.to_path_buf(), como));
                        }
                        return;
                    }
                    if ui
                        .add(utsim_ui_tema::widgets::primary(tx("app-pronto")))
                        .clicked()
                    {
                        escolha = Some(Depois::Novo(como, true));
                    }
                    if ui.button(tx("app-em_branco")).clicked() {
                        escolha = Some(Depois::Novo(como, false));
                    }
                });
            });
        });
    escolha
}

fn miniatura(ui: &egui::Ui, r: egui::Rect, como: Comeco) {
    let id = egui::Id::new(("miniatura", como.chave(), utsim_idiomas::atual().codigo()));
    let pronto: Pronto = ui.ctx().data_mut(|d| {
        d.get_temp_mut_or_insert_with(id, || {
            let doc = como.modelo(&t);
            let rotas = rota::calcular(&doc);
            std::sync::Arc::new((doc, rotas))
        })
        .clone()
    });
    let e = Estilo {
        paleta: Paleta::ESCURA,
        decimal: decimal(),
        t: &t,
    };
    let tracos = if como.mapa {
        nucleo_mapa::desenhar(&pronto.0, &e)
    } else {
        desenho::desenhar(&pronto.0, &pronto.1, &e)
    };
    let p = ui.painter().with_clip_rect(r);
    p.rect_filled(r, 6.0, crate::pintar::cor(e.paleta.fundo));
    if let Some(l) = desenho::limites(&tracos) {
        let zoom = (r.width() / l.largura() as f32).min(r.height() / l.altura() as f32);
        let c = l.centro();
        crate::pintar::pintar(&p, &tracos, zoom, |q| {
            r.center() + egui::vec2((q.0 - c.0) as f32, (q.1 - c.1) as f32) * zoom
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        utsim_ui_tema::maximizar_no_inicio(ui.ctx());
        self.draw(ui);
    }
}
