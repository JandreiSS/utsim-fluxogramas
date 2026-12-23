//! A geometria de cada símbolo: tamanho padrão, contorno, pontos de ligação e onde vai o
//! texto.

use serde::{Deserialize, Serialize};

use crate::P;
use crate::formato::{Forma, Simbolo};
use crate::texto;

/// O tamanho da letra dentro das formas, das observações e da altura de uma linha.
pub const LETRA: f64 = 16.0;
pub const LETRA_MENOR: f64 = 14.0;
pub const LINHA: f64 = 20.0;
/// O menor lado de uma forma.
pub const MENOR: f64 = 20.0;
/// A menor altura de uma raia.
pub const MENOR_RAIA: f64 = 60.0;
/// O passo da grade.
pub const GRADE: f64 = 10.0;
/// Quanto o paralelogramo de dados inclina.
const INCLINA: f64 = 16.0;
/// A altura da onda do documento.
const ONDA: f64 = 8.0;
/// A área do símbolo no cartão do processo industrial.
pub const AREA_SIMBOLO: f64 = 44.0;
/// A largura do rótulo de fora (eventos e desvios).
const ROTULO_FORA: f64 = 140.0;

/// Um lado da forma.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lado {
    Cima,
    Direita,
    Baixo,
    Esquerda,
}

impl Lado {
    pub const TODOS: [Lado; 4] = [Lado::Cima, Lado::Direita, Lado::Baixo, Lado::Esquerda];

    /// Para onde a seta anda ao sair por este lado.
    pub fn rumo(self) -> P {
        match self {
            Lado::Cima => (0.0, -1.0),
            Lado::Direita => (1.0, 0.0),
            Lado::Baixo => (0.0, 1.0),
            Lado::Esquerda => (-1.0, 0.0),
        }
    }

    pub fn chave(self) -> &'static str {
        match self {
            Lado::Cima => "cima",
            Lado::Direita => "direita",
            Lado::Baixo => "baixo",
            Lado::Esquerda => "esquerda",
        }
    }
}

/// Um retângulo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ret {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl Ret {
    pub fn novo(x: f64, y: f64, w: f64, h: f64) -> Ret {
        Ret {
            x0: x,
            y0: y,
            x1: x + w,
            y1: y + h,
        }
    }

    pub fn largura(&self) -> f64 {
        self.x1 - self.x0
    }

    pub fn altura(&self) -> f64 {
        self.y1 - self.y0
    }

    pub fn centro(&self) -> P {
        ((self.x0 + self.x1) / 2.0, (self.y0 + self.y1) / 2.0)
    }

    pub fn crescer(&self, d: f64) -> Ret {
        Ret {
            x0: self.x0 - d,
            y0: self.y0 - d,
            x1: self.x1 + d,
            y1: self.y1 + d,
        }
    }

    pub fn unir(&self, o: &Ret) -> Ret {
        Ret {
            x0: self.x0.min(o.x0),
            y0: self.y0.min(o.y0),
            x1: self.x1.max(o.x1),
            y1: self.y1.max(o.y1),
        }
    }

    /// Os interiores se cruzam (encostar não conta).
    pub fn cruza(&self, o: &Ret) -> bool {
        self.x0 < o.x1 && o.x0 < self.x1 && self.y0 < o.y1 && o.y0 < self.y1
    }

    pub fn contem(&self, p: P) -> bool {
        p.0 >= self.x0 && p.0 <= self.x1 && p.1 >= self.y0 && p.1 <= self.y1
    }

    /// Um trecho reto, horizontal ou vertical, passa por dentro.
    pub fn cortado(&self, a: P, b: P) -> bool {
        a.0.min(b.0) < self.x1
            && a.0.max(b.0) > self.x0
            && a.1.min(b.1) < self.y1
            && a.1.max(b.1) > self.y0
    }
}

pub fn tamanho_padrao(s: Simbolo) -> (f64, f64) {
    use Simbolo::*;
    match s {
        Inicio | Fim => (160.0, 40.0),
        Processo | Nota => (180.0, 60.0),
        Dados => (200.0, 60.0),
        Decisao => (220.0, 120.0),
        Documento => (180.0, 80.0),
        Conector | EventoInicio | EventoMeio | EventoFim => (40.0, 40.0),
        Operacao | Transporte | Inspecao | Espera | Armazenagem => (260.0, 60.0),
        Tarefa => (160.0, 60.0),
        Subprocesso => (160.0, 80.0),
        DesvioExclusivo | DesvioParalelo | DesvioInclusivo => (60.0, 60.0),
        Fornecedor | Entrada | Etapa | Saida | Cliente => (200.0, 40.0),
    }
}

/// O texto fica fora da forma: embaixo do evento, em cima do desvio.
pub fn texto_fora(s: Simbolo) -> bool {
    s.e_evento() || s.e_desvio()
}

/// A largura que o texto pode usar.
pub fn largura_texto(f: &Forma) -> f64 {
    use Simbolo::*;
    let l = match f.simbolo {
        s if texto_fora(s) => ROTULO_FORA,
        Decisao => f.w * 0.62,
        Dados => f.w - 2.0 * INCLINA - 8.0,
        Conector => f.w - 6.0,
        s if s.industrial() => f.w - AREA_SIMBOLO - 10.0,
        Inicio | Fim => f.w - 24.0,
        _ => f.w - 16.0,
    };
    l.max(10.0)
}

fn letra(f: &Forma) -> f64 {
    if texto_fora(f.simbolo) || f.simbolo == Simbolo::Nota {
        LETRA_MENOR
    } else {
        LETRA
    }
}

/// O texto da forma em linhas, como sai na tela e nas saídas.
pub fn linhas(f: &Forma) -> Vec<String> {
    texto::quebrar(&f.texto, largura_texto(f), letra(f))
}

/// O cartão industrial mostra uma linha a mais, com o tempo e a distância.
pub fn tem_medida(f: &Forma) -> bool {
    f.simbolo.industrial() && (f.tempo.is_some() || f.distancia.is_some())
}

/// Cresce a forma (de 20 em 20) até o texto caber. Nunca encolhe.
pub fn ajustar(f: &mut Forma) {
    if texto_fora(f.simbolo) {
        return;
    }
    for _ in 0..200 {
        let n = linhas(f).len() + usize::from(tem_medida(f));
        let alto = n as f64 * LINHA;
        let cabe = match f.simbolo {
            Simbolo::Decisao => f.h * 0.38 + 4.0,
            Simbolo::Documento => f.h - 2.0 * ONDA - 6.0,
            _ => f.h - 6.0,
        };
        if n == 0 || alto <= cabe {
            return;
        }
        if f.simbolo == Simbolo::Decisao && f.w < 300.0 {
            f.w += 20.0;
            f.x -= 10.0;
        }
        f.h += 20.0;
    }
}

/// O retângulo do texto de fora, se houver texto.
pub fn rotulo_fora(f: &Forma) -> Option<Ret> {
    if !texto_fora(f.simbolo) {
        return None;
    }
    let l = linhas(f);
    if l.is_empty() {
        return None;
    }
    let w = l
        .iter()
        .map(|s| texto::largura(s, LETRA_MENOR))
        .fold(0.0, f64::max)
        + 4.0;
    let h = l.len() as f64 * (LINHA - 2.0) + 2.0;
    let y = if f.simbolo.e_desvio() {
        f.y - h - 2.0
    } else {
        f.y + f.h + 2.0
    };
    Some(Ret::novo(f.x + f.w / 2.0 - w / 2.0, y, w, h))
}

/// O contorno da forma, no sentido do relógio.
pub fn contorno(f: &Forma) -> Vec<P> {
    use Simbolo::*;
    let (x, y, w, h) = (f.x, f.y, f.w, f.h);
    match f.simbolo {
        Inicio | Fim => arredondado(x, y, w, h, h.min(w) / 2.0),
        Processo | Subprocesso => vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)],
        Decisao | DesvioExclusivo | DesvioParalelo | DesvioInclusivo => vec![
            (x + w / 2.0, y),
            (x + w, y + h / 2.0),
            (x + w / 2.0, y + h),
            (x, y + h / 2.0),
        ],
        Dados => {
            let i = INCLINA.min(w / 3.0);
            vec![(x + i, y), (x + w, y), (x + w - i, y + h), (x, y + h)]
        }
        Documento => {
            let mut p = vec![(x, y), (x + w, y)];
            let n = 24;
            for k in 0..=n {
                let t = 1.0 - k as f64 / n as f64;
                let onda = (t * std::f64::consts::TAU).sin() * ONDA;
                p.push((x + w * t, y + h - ONDA + onda));
            }
            p
        }
        Conector | EventoInicio | EventoMeio | EventoFim => {
            elipse(x + w / 2.0, y + h / 2.0, w / 2.0, h / 2.0)
        }
        Nota => {
            let d = 12.0_f64.min(w / 3.0).min(h / 3.0);
            vec![
                (x, y),
                (x + w - d, y),
                (x + w, y + d),
                (x + w, y + h),
                (x, y + h),
            ]
        }
        Tarefa => arredondado(x, y, w, h, 10.0),
        _ => arredondado(x, y, w, h, 6.0),
    }
}

pub fn elipse(cx: f64, cy: f64, rx: f64, ry: f64) -> Vec<P> {
    let n = 48;
    (0..n)
        .map(|k| {
            let a = std::f64::consts::TAU * k as f64 / n as f64;
            (cx + rx * a.cos(), cy + ry * a.sin())
        })
        .collect()
}

pub fn arredondado(x: f64, y: f64, w: f64, h: f64, r: f64) -> Vec<P> {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    let mut p = Vec::new();
    let cantos = [
        (x + w - r, y + r, -0.25),
        (x + w - r, y + h - r, 0.0),
        (x + r, y + h - r, 0.25),
        (x + r, y + r, 0.5),
    ];
    let n = if r > 12.0 { 12 } else { 5 };
    for (cx, cy, a0) in cantos {
        for k in 0..=n {
            let a = std::f64::consts::TAU * (a0 + 0.25 * k as f64 / n as f64);
            p.push((cx + r * a.cos(), cy + r * a.sin()));
        }
    }
    p
}

/// O ponto do contorno, no meio do lado, onde a seta encosta.
pub fn porta(f: &Forma, lado: Lado) -> P {
    let (cx, cy) = f.centro();
    let d = match f.simbolo {
        Simbolo::Dados => INCLINA.min(f.w / 3.0) / 2.0,
        _ => 0.0,
    };
    let sobe = if f.simbolo == Simbolo::Documento {
        ONDA
    } else {
        0.0
    };
    match lado {
        Lado::Cima => (cx, f.y),
        Lado::Direita => (f.x + f.w - d, cy),
        Lado::Baixo => (cx, f.y + f.h - sobe),
        Lado::Esquerda => (f.x + d, cy),
    }
}

/// O ponto está dentro do contorno.
pub fn dentro(contorno: &[P], p: P) -> bool {
    let mut d = false;
    let n = contorno.len();
    for i in 0..n {
        let (a, b) = (contorno[i], contorno[(i + 1) % n]);
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
            d = !d;
        }
    }
    d
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn portas_no_contorno_e_texto_que_cabe() {
        for s in Simbolo::TODOS {
            let mut f = Forma::nova(1, s, "", 100.0, 100.0);
            f.texto = "Conferir a nota fiscal com o pedido e avisar o comprador".into();
            ajustar(&mut f);
            let c = contorno(&f);
            for l in Lado::TODOS {
                let (p, r) = (porta(&f, l), l.rumo());
                assert!(
                    dentro(&c, (p.0 - 2.0 * r.0, p.1 - 2.0 * r.1)),
                    "{s:?} {l:?} de dentro"
                );
                assert!(
                    !dentro(&c, (p.0 + 2.0 * r.0, p.1 + 2.0 * r.1)),
                    "{s:?} {l:?} de fora"
                );
            }
            if !texto_fora(s) {
                assert!(linhas(&f).len() as f64 * LINHA <= f.h, "{s:?}");
            }
        }
    }
}
