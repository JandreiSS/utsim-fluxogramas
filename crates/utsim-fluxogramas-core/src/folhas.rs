//! Folhas A4: o cursor que desce a página, quebra a folha e repete o cabeçalho da tabela. As
//! folhas são listas de traços, como o desenho, então a prévia, o HTML e o PDF saem iguais.
//! As medidas são em pontos (1/72 de polegada) e o texto usa as larguras da Helvetica.

use utsim_ferramentas::relatorios::pdf::{width, wrap};

use crate::P;
use crate::desenho::{Ancora, Cor, Paleta, Traco};
use crate::forma::Ret;

/// O lado menor e o maior da folha A4.
pub const A4: (f64, f64) = (595.0, 842.0);
/// A margem da folha.
pub const MARGEM: f64 = 36.0;
/// O espaço do rodapé, dentro da margem de baixo.
const RODAPE: f64 = 20.0;

pub const TINTA: Cor = Paleta::CLARA.texto;
pub const FRACO: Cor = Paleta::CLARA.fraco;
pub const FIO: Cor = Paleta::CLARA.faixa;
pub const FUNDO: Cor = Paleta::CLARA.faixa_nome;

/// Uma folha pronta.
#[derive(Clone, Debug, PartialEq)]
pub struct Pagina {
    pub largura: f64,
    pub altura: f64,
    pub tracos: Vec<Traco>,
}

/// Uma coluna de tabela: o título, a parte da largura e se o conteúdo é número.
#[derive(Clone, Debug)]
pub struct Coluna {
    pub titulo: String,
    pub parte: f64,
    pub numero: bool,
}

impl Coluna {
    pub fn texto(titulo: String, parte: f64) -> Coluna {
        Coluna {
            titulo,
            parte,
            numero: false,
        }
    }

    pub fn numero(titulo: String, parte: f64) -> Coluna {
        Coluna {
            titulo,
            parte,
            numero: true,
        }
    }
}

/// Escreve folha a folha.
pub struct Folhas {
    prontas: Vec<Pagina>,
    tamanho: (f64, f64),
    /// Onde a próxima coisa começa.
    pub y: f64,
    /// O texto pequeno no alto da segunda folha em diante.
    continua: String,
}

impl Folhas {
    pub fn novas(deitada: bool, continua: &str) -> Folhas {
        let tamanho = if deitada { (A4.1, A4.0) } else { A4 };
        let mut f = Folhas {
            prontas: Vec::new(),
            tamanho,
            y: MARGEM,
            continua: continua.to_string(),
        };
        f.nova_folha();
        f
    }

    pub fn largura(&self) -> f64 {
        self.tamanho.0 - 2.0 * MARGEM
    }

    /// Até onde o conteúdo pode ir.
    pub fn fundo(&self) -> f64 {
        self.tamanho.1 - MARGEM - RODAPE
    }

    pub fn nova_folha(&mut self) {
        self.prontas.push(Pagina {
            largura: self.tamanho.0,
            altura: self.tamanho.1,
            tracos: Vec::new(),
        });
        self.y = MARGEM;
        if self.prontas.len() > 1 && !self.continua.is_empty() {
            let nome = self.continua.clone();
            let l = wrap(&nome, self.largura(), 8.0, false);
            self.texto(MARGEM, MARGEM + 4.0, 8.0, FRACO, false, &l[0]);
            self.y += 16.0;
        }
    }

    /// Passa para a folha seguinte se `h` não cabe nesta. Diz se passou.
    pub fn precisa(&mut self, h: f64) -> bool {
        // O que é maior que uma folha inteira não ganha nada em esperar a próxima.
        let nada_ainda = self.y <= MARGEM + 17.0;
        if self.y + h <= self.fundo() || nada_ainda {
            return false;
        }
        self.nova_folha();
        true
    }

    pub fn por(&mut self, t: Traco) {
        if let Some(p) = self.prontas.last_mut() {
            p.tracos.push(t);
        }
    }

    pub fn texto(&mut self, x: f64, y: f64, tam: f64, cor: Cor, negrito: bool, t: &str) {
        self.por(escrito(x, y, Ancora::Esquerda, tam, cor, negrito, t));
    }

    pub fn ret(&mut self, r: Ret, fundo: Option<Cor>, borda: Option<(Cor, f64)>) {
        self.por(Traco::Poligono {
            pts: vec![(r.x0, r.y0), (r.x1, r.y0), (r.x1, r.y1), (r.x0, r.y1)],
            fundo,
            borda,
        });
    }

    pub fn linha(&mut self, pts: Vec<P>, cor: Cor, esp: f64) {
        self.por(Traco::Linha {
            pts,
            cor,
            esp,
            tracejada: false,
        });
    }

    /// Um parágrafo da largura da folha.
    pub fn paragrafo(&mut self, t: &str, tam: f64, cor: Cor, negrito: bool) {
        for l in linhas(t, self.largura(), tam, negrito) {
            self.precisa(tam * 1.4);
            self.texto(MARGEM, self.y + tam * 0.7, tam, cor, negrito, &l);
            self.y += tam * 1.4;
        }
    }

    /// O título do documento e a linha debaixo dele.
    pub fn titulo(&mut self, titulo: &str, sub: &str) {
        self.paragrafo(titulo, 16.0, TINTA, true);
        self.paragrafo(sub, 9.5, FRACO, false);
        self.y += 6.0;
    }

    /// O título de uma parte; fica junto do que vem depois.
    pub fn parte(&mut self, titulo: &str) {
        self.y += 10.0;
        self.precisa(70.0);
        self.paragrafo(titulo, 11.5, TINTA, true);
        self.y += 3.0;
    }

    /// Uma linha de quadros com rótulo e valor. A altura é a do valor mais longo.
    pub fn quadros(&mut self, campos: &[(String, String, f64)]) {
        let soma: f64 = campos.iter().map(|c| c.2).sum();
        let total = self.largura();
        let larg = |p: f64| total * p / soma;
        let textos: Vec<Vec<String>> = campos
            .iter()
            .map(|c| linhas(&c.1, larg(c.2) - 10.0, 9.0, false))
            .collect();
        let n = textos.iter().map(Vec::len).max().unwrap_or(1).max(1);
        let h = 15.0 + 11.5 * n as f64;
        self.precisa(h);
        let mut x = MARGEM;
        for ((rotulo, _, p), v) in campos.iter().zip(&textos) {
            let w = larg(*p);
            self.ret(Ret::novo(x, self.y, w, h), None, Some((FIO, 0.8)));
            self.texto(x + 5.0, self.y + 7.0, 6.5, FRACO, false, rotulo);
            for (i, l) in v.iter().enumerate() {
                let y = self.y + 17.5 + 11.5 * i as f64;
                self.texto(x + 5.0, y, 9.0, TINTA, false, l);
            }
            x += w;
        }
        self.y += h;
    }

    /// Uma tabela com o cabeçalho repetido em cada folha. A linha cujo número está em
    /// `fortes` sai em negrito.
    pub fn tabela(&mut self, colunas: &[Coluna], corpo: &[Vec<String>], fortes: &[usize]) {
        const TAM: f64 = 8.5;
        const PASSO: f64 = 10.5;
        let soma: f64 = colunas.iter().map(|c| c.parte).sum();
        let larg: Vec<f64> = colunas
            .iter()
            .map(|c| self.largura() * c.parte / soma)
            .collect();
        let quebrada = |l: &[String], negrito: bool| -> (Vec<Vec<String>>, f64) {
            let q: Vec<Vec<String>> = l
                .iter()
                .zip(&larg)
                .map(|(t, w)| linhas(t, w - 8.0, TAM, negrito))
                .collect();
            let n = q.iter().map(Vec::len).max().unwrap_or(1).max(1);
            (q, n as f64 * PASSO + 6.0)
        };
        let titulos: Vec<String> = colunas.iter().map(|c| c.titulo.clone()).collect();
        let cabeca = quebrada(&titulos, true);
        // O cabeçalho não fica sozinho no pé da folha.
        self.precisa(cabeca.1 + 22.0);
        let pintar = |f: &mut Folhas, q: &(Vec<Vec<String>>, f64), negrito: bool, topo: bool| {
            let mut x = MARGEM;
            for ((ls, w), c) in q.0.iter().zip(&larg).zip(colunas) {
                let fundo = topo.then_some(FUNDO);
                f.ret(Ret::novo(x, f.y, *w, q.1), fundo, Some((FIO, 0.7)));
                for (i, l) in ls.iter().enumerate() {
                    let y = f.y + 3.0 + PASSO * (i as f64 + 0.5);
                    let (px, a) = if c.numero {
                        (x + w - 4.0, Ancora::Direita)
                    } else {
                        (x + 4.0, Ancora::Esquerda)
                    };
                    f.por(escrito(px, y, a, TAM, TINTA, negrito, l));
                }
                x += w;
            }
            f.y += q.1;
        };
        pintar(self, &cabeca, true, true);
        for (i, l) in corpo.iter().enumerate() {
            let forte = fortes.contains(&i);
            let q = quebrada(l, forte);
            if self.precisa(q.1) {
                pintar(self, &cabeca, true, true);
            }
            pintar(self, &q, forte, false);
        }
        self.y += 6.0;
    }

    /// O desenho inteiro dentro da largura e de `alto` pontos, no meio da folha. `limites` é
    /// o quadro do desenho.
    pub fn desenho(&mut self, tracos: &[Traco], limites: Ret, alto: f64) {
        let escala = (self.largura() / limites.largura())
            .min(alto / limites.altura())
            .min(0.75);
        let h = limites.altura() * escala;
        self.precisa(h);
        let x = MARGEM + (self.largura() - limites.largura() * escala) / 2.0;
        let y = self.y;
        for t in tracos {
            self.por(levar(
                t,
                escala,
                x - limites.x0 * escala,
                y - limites.y0 * escala,
            ));
        }
        self.y += h + 6.0;
    }

    /// As folhas com o rodapé: o texto da esquerda e o que `numero` diz de cada folha (a
    /// folha e o total).
    pub fn terminar(
        mut self,
        rodape: &str,
        numero: impl Fn(usize, usize) -> String,
    ) -> Vec<Pagina> {
        let n = self.prontas.len();
        let (w, h) = self.tamanho;
        let y = h - MARGEM - 4.0;
        for (i, p) in self.prontas.iter_mut().enumerate() {
            let e = escrito(MARGEM, y, Ancora::Esquerda, 7.5, FRACO, false, rodape);
            let d = numero(i + 1, n);
            p.tracos.push(e);
            p.tracos.push(escrito(
                w - MARGEM,
                y,
                Ancora::Direita,
                7.5,
                FRACO,
                false,
                &d,
            ));
        }
        self.prontas
    }
}

/// As linhas de um texto na largura dada, com as larguras do PDF.
pub fn linhas(t: &str, max: f64, tam: f64, negrito: bool) -> Vec<String> {
    if t.trim().is_empty() {
        return Vec::new();
    }
    wrap(t.trim(), max.max(tam * 2.0), tam, negrito)
}

/// A largura de um texto no PDF.
pub fn largura(t: &str, tam: f64, negrito: bool) -> f64 {
    width(t, tam, negrito)
}

pub fn escrito(
    x: f64,
    y: f64,
    ancora: Ancora,
    tam: f64,
    cor: Cor,
    negrito: bool,
    t: &str,
) -> Traco {
    Traco::Texto {
        x,
        y,
        ancora,
        tam,
        negrito,
        cor,
        texto: t.to_string(),
    }
}

/// O traço em outra escala e em outro lugar.
fn levar(t: &Traco, k: f64, dx: f64, dy: f64) -> Traco {
    let p = |v: &[P]| v.iter().map(|q| (q.0 * k + dx, q.1 * k + dy)).collect();
    match t {
        Traco::Poligono { pts, fundo, borda } => Traco::Poligono {
            pts: p(pts),
            fundo: *fundo,
            borda: borda.map(|(c, e)| (c, e * k)),
        },
        Traco::Linha {
            pts,
            cor,
            esp,
            tracejada,
        } => Traco::Linha {
            pts: p(pts),
            cor: *cor,
            esp: esp * k,
            tracejada: *tracejada,
        },
        Traco::Texto {
            x,
            y,
            ancora,
            tam,
            negrito,
            cor,
            texto,
        } => escrito(
            x * k + dx,
            y * k + dy,
            *ancora,
            tam * k,
            *cor,
            *negrito,
            texto,
        ),
        Traco::Imagem { ret, figura } => Traco::Imagem {
            ret: Ret::novo(
                ret.x0 * k + dx,
                ret.y0 * k + dy,
                ret.largura() * k,
                ret.altura() * k,
            ),
            figura: figura.clone(),
        },
    }
}
