//! O arquivo `.fluxo`: texto JSON com o tipo, as raias, as formas e as ligações. As rotas
//! das setas não são gravadas: saem do desenho.

use std::collections::BTreeSet;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::forma::{self, Lado, Ret};
use crate::mapa::Mapa;

/// A versão do formato que este programa grava.
pub const FORMATO: u32 = 2;
/// A extensão do arquivo.
pub const EXTENSAO: &str = "fluxo";
/// Arquivo maior que isto não é um desenho.
const MAX_BYTES: u64 = 32 * 1024 * 1024;
/// Limite das coordenadas e dos tamanhos.
const LONGE: f64 = 200_000.0;

/// O tipo do fluxograma: diz os símbolos, a conferência e a direção do "arrumar".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tipo {
    #[default]
    Basico,
    Blocos,
    Industrial,
    Raias,
    Negocio,
    Sipoc,
}

impl Tipo {
    pub const TODOS: [Tipo; 6] = [
        Tipo::Basico,
        Tipo::Blocos,
        Tipo::Industrial,
        Tipo::Raias,
        Tipo::Negocio,
        Tipo::Sipoc,
    ];

    /// O nome curto, sem acento: chave dos textos e da linha de comando.
    pub fn chave(self) -> &'static str {
        match self {
            Tipo::Basico => "basico",
            Tipo::Blocos => "blocos",
            Tipo::Industrial => "industrial",
            Tipo::Raias => "raias",
            Tipo::Negocio => "negocio",
            Tipo::Sipoc => "sipoc",
        }
    }

    pub fn de_chave(c: &str) -> Option<Tipo> {
        let c = c.trim().to_lowercase();
        Tipo::TODOS.into_iter().find(|t| t.chave() == c)
    }

    /// Os símbolos da paleta, na ordem em que aparecem.
    pub fn simbolos(self) -> &'static [Simbolo] {
        use Simbolo::*;
        match self {
            Tipo::Basico | Tipo::Raias => &[
                Inicio, Processo, Decisao, Documento, Dados, Conector, Fim, Nota,
            ],
            Tipo::Blocos => &[Processo, Nota],
            Tipo::Industrial => &[
                Inicio,
                Operacao,
                Transporte,
                Inspecao,
                Espera,
                Armazenagem,
                Fim,
                Nota,
            ],
            Tipo::Negocio => &[
                EventoInicio,
                Tarefa,
                Subprocesso,
                DesvioExclusivo,
                DesvioParalelo,
                DesvioInclusivo,
                EventoMeio,
                EventoFim,
                Documento,
                Nota,
            ],
            Tipo::Sipoc => &[Fornecedor, Entrada, Etapa, Saida, Cliente, Nota],
        }
    }

    /// O símbolo de um passo comum: o que nasce ao puxar uma seta para o vazio.
    pub fn passo(self) -> Simbolo {
        match self {
            Tipo::Basico | Tipo::Raias | Tipo::Blocos => Simbolo::Processo,
            Tipo::Industrial => Simbolo::Operacao,
            Tipo::Negocio => Simbolo::Tarefa,
            Tipo::Sipoc => Simbolo::Etapa,
        }
    }

    /// O fluxo cresce para a direita (senão, para baixo).
    pub fn deitado(self) -> bool {
        matches!(self, Tipo::Raias | Tipo::Negocio)
    }

    /// A pessoa escolhe se o fluxo desce ou vai para a direita.
    pub fn muda_direcao(self) -> bool {
        matches!(self, Tipo::Basico | Tipo::Blocos)
    }

    /// O tipo pode ter raias.
    pub fn aceita_raias(self) -> bool {
        matches!(self, Tipo::Raias | Tipo::Negocio)
    }
}

/// O símbolo de uma forma.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Simbolo {
    Inicio,
    Fim,
    Processo,
    Decisao,
    Documento,
    Dados,
    Conector,
    Operacao,
    Transporte,
    Inspecao,
    Espera,
    Armazenagem,
    EventoInicio,
    EventoMeio,
    EventoFim,
    Tarefa,
    Subprocesso,
    DesvioExclusivo,
    DesvioParalelo,
    DesvioInclusivo,
    Fornecedor,
    Entrada,
    Etapa,
    Saida,
    Cliente,
    Nota,
}

impl Simbolo {
    pub const TODOS: [Simbolo; 26] = [
        Simbolo::Inicio,
        Simbolo::Fim,
        Simbolo::Processo,
        Simbolo::Decisao,
        Simbolo::Documento,
        Simbolo::Dados,
        Simbolo::Conector,
        Simbolo::Operacao,
        Simbolo::Transporte,
        Simbolo::Inspecao,
        Simbolo::Espera,
        Simbolo::Armazenagem,
        Simbolo::EventoInicio,
        Simbolo::EventoMeio,
        Simbolo::EventoFim,
        Simbolo::Tarefa,
        Simbolo::Subprocesso,
        Simbolo::DesvioExclusivo,
        Simbolo::DesvioParalelo,
        Simbolo::DesvioInclusivo,
        Simbolo::Fornecedor,
        Simbolo::Entrada,
        Simbolo::Etapa,
        Simbolo::Saida,
        Simbolo::Cliente,
        Simbolo::Nota,
    ];

    /// O nome sem acento, chave dos textos.
    pub fn chave(self) -> &'static str {
        use Simbolo::*;
        match self {
            Inicio => "inicio",
            Fim => "fim",
            Processo => "processo",
            Decisao => "decisao",
            Documento => "documento",
            Dados => "dados",
            Conector => "conector",
            Operacao => "operacao",
            Transporte => "transporte",
            Inspecao => "inspecao",
            Espera => "espera",
            Armazenagem => "armazenagem",
            EventoInicio => "evento_inicio",
            EventoMeio => "evento_meio",
            EventoFim => "evento_fim",
            Tarefa => "tarefa",
            Subprocesso => "subprocesso",
            DesvioExclusivo => "desvio_exclusivo",
            DesvioParalelo => "desvio_paralelo",
            DesvioInclusivo => "desvio_inclusivo",
            Fornecedor => "fornecedor",
            Entrada => "entrada",
            Etapa => "etapa",
            Saida => "saida",
            Cliente => "cliente",
            Nota => "nota",
        }
    }

    pub fn e_inicio(self) -> bool {
        matches!(self, Simbolo::Inicio | Simbolo::EventoInicio)
    }

    pub fn e_fim(self) -> bool {
        matches!(self, Simbolo::Fim | Simbolo::EventoFim)
    }

    pub fn e_desvio(self) -> bool {
        matches!(
            self,
            Simbolo::DesvioExclusivo | Simbolo::DesvioParalelo | Simbolo::DesvioInclusivo
        )
    }

    pub fn e_evento(self) -> bool {
        matches!(
            self,
            Simbolo::EventoInicio | Simbolo::EventoMeio | Simbolo::EventoFim
        )
    }

    /// Os cinco símbolos da carta de processo.
    pub fn industrial(self) -> bool {
        matches!(
            self,
            Simbolo::Operacao
                | Simbolo::Transporte
                | Simbolo::Inspecao
                | Simbolo::Espera
                | Simbolo::Armazenagem
        )
    }

    /// A coluna do SIPOC, de 0 a 4.
    pub fn coluna(self) -> Option<usize> {
        Simbolo::COLUNAS.iter().position(|s| *s == self)
    }

    /// Os cartões do SIPOC na ordem das colunas.
    pub const COLUNAS: [Simbolo; 5] = [
        Simbolo::Fornecedor,
        Simbolo::Entrada,
        Simbolo::Etapa,
        Simbolo::Saida,
        Simbolo::Cliente,
    ];
}

fn e_zero(x: &f64) -> bool {
    *x == 0.0
}

/// Uma forma do desenho. `x` e `y` são o canto de cima à esquerda.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Forma {
    pub id: u32,
    pub simbolo: Simbolo,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub texto: String,
    pub x: f64,
    pub y: f64,
    /// Zero: o tamanho padrão do símbolo.
    #[serde(default, skip_serializing_if = "e_zero")]
    pub w: f64,
    #[serde(default, skip_serializing_if = "e_zero")]
    pub h: f64,
    /// Tempo do passo, na unidade do documento.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tempo: Option<f64>,
    /// Distância do passo, na unidade do documento.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distancia: Option<f64>,
    /// Quanto o passo leva de cada vez, como a pessoa escreve: "20 peças".
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub quantidade: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub obs: String,
}

impl Forma {
    pub fn nova(id: u32, simbolo: Simbolo, texto: &str, x: f64, y: f64) -> Forma {
        let (w, h) = forma::tamanho_padrao(simbolo);
        let mut f = Forma {
            id,
            simbolo,
            texto: texto.to_string(),
            x,
            y,
            w,
            h,
            tempo: None,
            distancia: None,
            quantidade: String::new(),
            obs: String::new(),
        };
        forma::ajustar(&mut f);
        f
    }

    pub fn ret(&self) -> Ret {
        Ret::novo(self.x, self.y, self.w, self.h)
    }

    pub fn centro(&self) -> (f64, f64) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    /// Põe o centro da forma em `(cx, cy)`.
    pub fn centrar(&mut self, cx: f64, cy: f64) {
        self.x = cx - self.w / 2.0;
        self.y = cy - self.h / 2.0;
    }
}

/// Uma seta entre duas formas.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ligacao {
    pub id: u32,
    pub de: u32,
    pub para: u32,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub texto: String,
    /// O lado de saída, quando a pessoa escolheu; senão o app escolhe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sai: Option<Lado>,
    /// O lado de chegada, quando a pessoa escolheu.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chega: Option<Lado>,
}

/// Uma faixa horizontal, de um responsável. As faixas ficam uma embaixo da outra a partir
/// de `y = 0`; a forma é da faixa onde está o seu centro.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Raia {
    pub id: u32,
    #[serde(default)]
    pub nome: String,
    pub altura: f64,
}

/// A altura de uma raia nova.
pub const ALTURA_RAIA: f64 = 140.0;

fn minutos() -> String {
    "min".into()
}

fn metros() -> String {
    "m".into()
}

/// Se o desenho mostra como se faz hoje ou como se propõe fazer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Metodo {
    #[default]
    Atual,
    Proposto,
}

impl Metodo {
    pub fn chave(self) -> &'static str {
        match self {
            Metodo::Atual => "atual",
            Metodo::Proposto => "proposto",
        }
    }
}

/// O cabeçalho da folha de análise.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Estudo {
    pub produto: String,
    pub setor: String,
    pub metodo: Metodo,
    pub autor: String,
    pub data: String,
    /// O arquivo do desenho do outro método; só o nome, se está na mesma pasta.
    pub comparar: String,
}

impl Estudo {
    fn vazio(&self) -> bool {
        *self == Estudo::default()
    }
}

/// O desenho inteiro.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Documento {
    /// A versão do formato.
    pub formato: u32,
    #[serde(default)]
    pub nome: String,
    pub tipo: Tipo,
    /// Desenhado da esquerda para a direita, nos tipos em que se escolhe.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub horizontal: bool,
    #[serde(default = "minutos")]
    pub unidade_tempo: String,
    #[serde(default = "metros")]
    pub unidade_distancia: String,
    #[serde(default, skip_serializing_if = "Estudo::vazio")]
    pub estudo: Estudo,
    /// A planta do mapofluxograma e o lugar de cada passo nela.
    #[serde(default, skip_serializing_if = "Mapa::vazio")]
    pub mapa: Mapa,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub raias: Vec<Raia>,
    #[serde(default)]
    pub formas: Vec<Forma>,
    #[serde(default)]
    pub ligacoes: Vec<Ligacao>,
}

/// Por que o arquivo não abriu.
#[derive(Debug, thiserror::Error)]
pub enum ErroArquivo {
    #[error("{0}")]
    Disco(String),
    /// Não é um desenho do app: a posição e o motivo.
    #[error("{0}")]
    Conteudo(String),
    /// Gravado por uma versão mais nova do app.
    #[error("formato {0}")]
    MaisNovo(u32),
    #[error("{0} bytes")]
    Grande(u64),
}

impl ErroArquivo {
    /// A chave do texto na tela.
    pub fn chave(&self) -> &'static str {
        match self {
            ErroArquivo::Disco(_) => "erro-disco",
            ErroArquivo::Conteudo(_) => "erro-conteudo",
            ErroArquivo::MaisNovo(_) => "erro-mais_novo",
            ErroArquivo::Grande(_) => "erro-grande",
        }
    }
}

impl Documento {
    pub fn novo(tipo: Tipo) -> Documento {
        Documento {
            formato: FORMATO,
            nome: String::new(),
            tipo,
            horizontal: false,
            unidade_tempo: minutos(),
            unidade_distancia: metros(),
            estudo: Estudo::default(),
            mapa: Mapa::default(),
            raias: Vec::new(),
            formas: Vec::new(),
            ligacoes: Vec::new(),
        }
    }

    /// O fluxo cresce para a direita: por causa do tipo ou por escolha.
    pub fn deitado(&self) -> bool {
        self.tipo.deitado() || (self.tipo.muda_direcao() && self.horizontal)
    }

    /// Um id que ninguém usa.
    pub fn id_livre(&self) -> u32 {
        let f = self.formas.iter().map(|f| f.id);
        let l = self.ligacoes.iter().map(|l| l.id);
        let r = self.raias.iter().map(|r| r.id);
        f.chain(l).chain(r).max().unwrap_or(0).saturating_add(1)
    }

    pub fn forma(&self, id: u32) -> Option<&Forma> {
        self.formas.iter().find(|f| f.id == id)
    }

    pub fn forma_mut(&mut self, id: u32) -> Option<&mut Forma> {
        self.formas.iter_mut().find(|f| f.id == id)
    }

    pub fn ligacao(&self, id: u32) -> Option<&Ligacao> {
        self.ligacoes.iter().find(|l| l.id == id)
    }

    pub fn ligacao_mut(&mut self, id: u32) -> Option<&mut Ligacao> {
        self.ligacoes.iter_mut().find(|l| l.id == id)
    }

    /// Acrescenta uma forma com o centro em `(cx, cy)`; devolve o id.
    pub fn por_forma(&mut self, simbolo: Simbolo, texto: &str, cx: f64, cy: f64) -> u32 {
        let id = self.id_livre();
        let mut f = Forma::nova(id, simbolo, texto, 0.0, 0.0);
        f.centrar(cx, cy);
        self.formas.push(f);
        id
    }

    /// Liga duas formas; `None` se forem a mesma, se uma não existir ou se a seta já existe.
    pub fn ligar(&mut self, de: u32, para: u32, texto: &str) -> Option<u32> {
        if de == para
            || self.forma(de).is_none()
            || self.forma(para).is_none()
            || self.ligacoes.iter().any(|l| l.de == de && l.para == para)
        {
            return None;
        }
        let id = self.id_livre();
        self.ligacoes.push(Ligacao {
            id,
            de,
            para,
            texto: texto.to_string(),
            sai: None,
            chega: None,
        });
        Some(id)
    }

    pub fn por_raia(&mut self, nome: &str) -> u32 {
        let id = self.id_livre();
        self.raias.push(Raia {
            id,
            nome: nome.to_string(),
            altura: ALTURA_RAIA,
        });
        id
    }

    /// O começo e o fim (em `y`) da raia de posição `i`.
    pub fn faixa(&self, i: usize) -> (f64, f64) {
        let y0: f64 = self.raias.iter().take(i).map(|r| r.altura).sum();
        (y0, y0 + self.raias.get(i).map_or(0.0, |r| r.altura))
    }

    /// A posição da raia que contém a altura `y`.
    pub fn raia_em(&self, y: f64) -> Option<usize> {
        (0..self.raias.len()).find(|&i| {
            let (a, b) = self.faixa(i);
            y >= a && y < b
        })
    }

    /// A raia de uma forma: a do seu centro.
    pub fn raia_da(&self, f: &Forma) -> Option<usize> {
        self.raia_em(f.centro().1)
    }

    /// O texto do arquivo.
    pub fn em_texto(&self) -> String {
        let mut s = serde_json::to_string_pretty(self).unwrap_or_default();
        s.push('\n');
        s
    }

    /// Lê o texto do arquivo e conserta o que dá para consertar; devolve quantos consertos.
    pub fn de_texto(texto: &str) -> Result<(Documento, usize), ErroArquivo> {
        let texto = texto.trim_start_matches('\u{feff}');
        /// Só a versão: um arquivo mais novo pode ter símbolos que este app não conhece.
        #[derive(Deserialize)]
        struct Versao {
            formato: u32,
        }
        let v: Versao =
            serde_json::from_str(texto).map_err(|e| ErroArquivo::Conteudo(e.to_string()))?;
        if v.formato > FORMATO {
            return Err(ErroArquivo::MaisNovo(v.formato));
        }
        let mut d: Documento =
            serde_json::from_str(texto).map_err(|e| ErroArquivo::Conteudo(e.to_string()))?;
        d.formato = FORMATO;
        let n = d.sanear();
        Ok((d, n))
    }

    pub fn abrir(caminho: &Path) -> Result<(Documento, usize), ErroArquivo> {
        let disco = |e: std::io::Error| ErroArquivo::Disco(e.to_string());
        let tamanho = std::fs::metadata(caminho).map_err(disco)?.len();
        if tamanho > MAX_BYTES {
            return Err(ErroArquivo::Grande(tamanho));
        }
        let bytes = std::fs::read(caminho).map_err(disco)?;
        let texto = String::from_utf8(bytes).map_err(|e| ErroArquivo::Conteudo(e.to_string()))?;
        let (mut d, n) = Documento::de_texto(&texto)?;
        // Um desenho de quando a letra era menor: a forma cresce para o texto caber.
        d.formas.iter_mut().for_each(forma::ajustar);
        if d.nome.trim().is_empty()
            && let Some(s) = caminho.file_stem()
        {
            d.nome = s.to_string_lossy().into_owned();
        }
        Ok((d, n))
    }

    pub fn gravar(&self, caminho: &Path) -> Result<(), ErroArquivo> {
        utsim_pasta::write_replace(caminho, self.em_texto().as_bytes())
            .map_err(|e| ErroArquivo::Disco(e.to_string()))
    }

    /// Conserta números absurdos, ids repetidos e ligações soltas. Devolve quantos.
    fn sanear(&mut self) -> usize {
        let mut n = 0;
        let mut bom = |v: &mut f64, min: f64, max: f64, padrao: f64| {
            let novo = if v.is_finite() {
                v.clamp(min, max)
            } else {
                padrao
            };
            if novo != *v {
                *v = novo;
                n += 1;
            }
        };
        for f in &mut self.formas {
            let (w, h) = forma::tamanho_padrao(f.simbolo);
            if f.w == 0.0 {
                f.w = w;
            }
            if f.h == 0.0 {
                f.h = h;
            }
            bom(&mut f.x, -LONGE, LONGE, 0.0);
            bom(&mut f.y, -LONGE, LONGE, 0.0);
            bom(&mut f.w, forma::MENOR, 4000.0, w);
            bom(&mut f.h, forma::MENOR, 4000.0, h);
            for v in [&mut f.tempo, &mut f.distancia] {
                if v.is_some_and(|x| !x.is_finite() || x < 0.0) {
                    *v = None;
                }
            }
        }
        for r in &mut self.raias {
            bom(&mut r.altura, forma::MENOR_RAIA, 4000.0, ALTURA_RAIA);
        }
        // As ligações apontam para o primeiro dono de um id repetido.
        let mut vistos = BTreeSet::new();
        let mut proximo = self.id_livre();
        let ids = (self.formas.iter_mut().map(|f| &mut f.id))
            .chain(self.raias.iter_mut().map(|r| &mut r.id))
            .chain(self.ligacoes.iter_mut().map(|l| &mut l.id));
        for id in ids {
            if !vistos.insert(*id) {
                while vistos.contains(&proximo) {
                    proximo = proximo.checked_add(1).unwrap_or(1);
                }
                *id = proximo;
                vistos.insert(proximo);
                n += 1;
            }
        }
        let formas: BTreeSet<u32> = self.formas.iter().map(|f| f.id).collect();
        let antes = self.ligacoes.len();
        self.ligacoes
            .retain(|l| l.de != l.para && formas.contains(&l.de) && formas.contains(&l.para));
        n + antes - self.ligacoes.len() + self.mapa.sanear(|id| formas.contains(&id))
    }
}
