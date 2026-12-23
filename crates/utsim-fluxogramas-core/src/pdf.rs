//! As folhas em PDF 1.4: Helvetica do próprio leitor, letras do português e das outras línguas
//! do app (WinAnsi), linhas e polígonos. Sem data dentro: as mesmas folhas dão os mesmos bytes.

use std::fmt::Write as _;

use utsim_ferramentas::relatorios::pdf::{encode, width};

use crate::P;
use crate::desenho::{Ancora, Cor, Traco};
use crate::folhas::Pagina;

/// Um texto entre parênteses, com os bytes fora do ASCII em octal.
fn literal(s: &str) -> String {
    let mut o = String::from("(");
    for b in encode(s) {
        match b {
            b'(' | b')' | b'\\' => {
                o.push('\\');
                o.push(b as char);
            }
            0x20..=0x7E => o.push(b as char),
            _ => {
                let _ = write!(o, "\\{b:03o}");
            }
        }
    }
    o.push(')');
    o
}

fn rgb(c: Cor) -> String {
    let v = c.map(|x| format!("{:.3}", f64::from(x) / 255.0));
    v.join(" ")
}

/// O caminho de uma lista de pontos; o PDF conta a altura de baixo para cima.
fn caminho(pts: &[P], h: f64, s: &mut String) {
    for (i, p) in pts.iter().enumerate() {
        let _ = write!(
            s,
            "{:.2} {:.2} {} ",
            p.0,
            h - p.1,
            if i == 0 { "m" } else { "l" }
        );
    }
}

fn conteudo(p: &Pagina) -> String {
    let mut s = String::from("1 j\n");
    let h = p.altura;
    for t in &p.tracos {
        match t {
            Traco::Poligono { pts, fundo, borda } => {
                let fim = match (fundo, borda) {
                    (Some(f), Some((c, e))) => {
                        let _ = write!(s, "{} rg {} RG {e:.2} w ", rgb(*f), rgb(*c));
                        "b"
                    }
                    (Some(f), None) => {
                        let _ = write!(s, "{} rg ", rgb(*f));
                        "h f"
                    }
                    (None, Some((c, e))) => {
                        let _ = write!(s, "{} RG {e:.2} w ", rgb(*c));
                        "s"
                    }
                    (None, None) => continue,
                };
                caminho(pts, h, &mut s);
                let _ = writeln!(s, "{fim}");
            }
            Traco::Linha {
                pts,
                cor,
                esp,
                tracejada,
            } => {
                let d = if *tracejada { "[3 2.5] 0 d " } else { "" };
                let _ = write!(s, "{d}{} RG {esp:.2} w ", rgb(*cor));
                caminho(pts, h, &mut s);
                let _ = writeln!(s, "S{}", if *tracejada { " [] 0 d" } else { "" });
            }
            Traco::Texto {
                x,
                y,
                ancora,
                tam,
                negrito,
                cor,
                texto,
            } => {
                let w = width(texto, *tam, *negrito);
                let x = match ancora {
                    Ancora::Esquerda => *x,
                    Ancora::Meio => x - w / 2.0,
                    Ancora::Direita => x - w,
                };
                let _ = writeln!(
                    s,
                    "BT {} rg /F{} {tam:.2} Tf {x:.2} {:.2} Td {} Tj ET",
                    rgb(*cor),
                    if *negrito { 2 } else { 1 },
                    h - y - tam * 0.35,
                    literal(texto)
                );
            }
        }
    }
    s
}

/// O arquivo PDF das folhas.
pub fn pdf(folhas: &[Pagina], titulo: &str) -> Vec<u8> {
    // 1: catálogo, 2: páginas, 3 e 4: letras, 5: informações; depois, dois por folha.
    let mut objetos = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        String::new(),
    ];
    for nome in ["Helvetica", "Helvetica-Bold"] {
        objetos.push(format!(
            "<< /Type /Font /Subtype /Type1 /BaseFont /{nome} /Encoding /WinAnsiEncoding >>"
        ));
    }
    objetos.push(format!(
        "<< /Title {} /Producer (UTSim Fluxogramas) >>",
        literal(titulo)
    ));
    let mut filhas = String::new();
    for p in folhas {
        let c = conteudo(p);
        let n = objetos.len() + 1;
        let _ = write!(filhas, "{n} 0 R ");
        objetos.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Contents {} 0 R \
             /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> >>",
            p.largura,
            p.altura,
            n + 1
        ));
        objetos.push(format!("<< /Length {} >>\nstream\n{c}endstream", c.len()));
    }
    objetos[1] = format!(
        "<< /Type /Pages /Kids [{}] /Count {} >>",
        filhas.trim_end(),
        folhas.len()
    );
    let mut s = String::from("%PDF-1.4\n");
    let mut lugares = Vec::new();
    for (i, o) in objetos.iter().enumerate() {
        lugares.push(s.len());
        let _ = write!(s, "{} 0 obj\n{o}\nendobj\n", i + 1);
    }
    let tabela = s.len();
    let _ = write!(s, "xref\n0 {}\n0000000000 65535 f \n", objetos.len() + 1);
    for l in lugares {
        let _ = writeln!(s, "{l:010} 00000 n ");
    }
    let _ = write!(
        s,
        "trailer\n<< /Size {} /Root 1 0 R /Info 5 0 R >>\nstartxref\n{tabela}\n%%EOF\n",
        objetos.len() + 1
    );
    s.into_bytes()
}
