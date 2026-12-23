//! As folhas em PDF 1.4: Helvetica do próprio leitor, letras do português e das outras línguas
//! do app (WinAnsi), linhas e polígonos. Sem data dentro: as mesmas folhas dão os mesmos bytes.

use std::fmt::Write as _;
use std::io::Write as _;

use utsim_ferramentas::relatorios::pdf::{encode, width};

use crate::P;
use crate::desenho::{Ancora, Cor, Traco};
use crate::figura::Figura;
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

/// Os bytes de um objeto com um fluxo dentro.
fn fluxo(campos: &str, dados: &[u8]) -> Vec<u8> {
    let mut v = format!("<< {campos} /Length {} >>\nstream\n", dados.len()).into_bytes();
    v.extend_from_slice(dados);
    v.extend_from_slice(b"\nendstream");
    v
}

/// A imagem como objeto: o JPG vai como está; o PNG, os pontos comprimidos.
fn imagem(f: &Figura) -> Vec<u8> {
    let campos = |w: u32, h: u32, cores: &str, filtro: &str| {
        format!(
            "/Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace /{cores} \
             /BitsPerComponent 8 /Filter /{filtro}"
        )
    };
    if f.jpeg {
        let cores = if f.cinza() { "DeviceGray" } else { "DeviceRGB" };
        return fluxo(&campos(f.largura, f.altura, cores, "DCTDecode"), f.bytes());
    }
    let (w, h, pontos) = f.rgb(u32::MAX).unwrap_or((1, 1, vec![255; 3]));
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    // Escrever na memória não falha.
    let dados = z
        .write_all(&pontos)
        .and_then(|()| z.finish())
        .unwrap_or_default();
    fluxo(&campos(w, h, "DeviceRGB", "FlateDecode"), &dados)
}

/// O conteúdo de uma folha; as imagens novas entram em `figuras`.
fn conteudo(p: &Pagina, figuras: &mut Vec<Figura>) -> String {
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
            Traco::Imagem { ret, figura } => {
                let i = figuras.iter().position(|f| f.mesma(figura));
                let i = i.unwrap_or_else(|| {
                    figuras.push(figura.clone());
                    figuras.len() - 1
                });
                let _ = writeln!(
                    s,
                    "q {:.2} 0 0 {:.2} {:.2} {:.2} cm /I{i} Do Q",
                    ret.largura(),
                    ret.altura(),
                    ret.x0,
                    h - ret.y1
                );
            }
        }
    }
    s
}

/// O arquivo PDF das folhas.
pub fn pdf(folhas: &[Pagina], titulo: &str) -> Vec<u8> {
    let mut figuras = Vec::new();
    let conteudos: Vec<String> = folhas.iter().map(|p| conteudo(p, &mut figuras)).collect();
    // 1: catálogo, 2: páginas, 3 e 4: letras, 5: informações; depois as imagens e dois por
    // folha.
    let mut objetos: Vec<Vec<u8>> = vec![b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(), Vec::new()];
    for nome in ["Helvetica", "Helvetica-Bold"] {
        objetos.push(
            format!(
                "<< /Type /Font /Subtype /Type1 /BaseFont /{nome} /Encoding /WinAnsiEncoding >>"
            )
            .into_bytes(),
        );
    }
    objetos.push(
        format!(
            "<< /Title {} /Producer (UTSim Fluxogramas) >>",
            literal(titulo)
        )
        .into_bytes(),
    );
    let mut usa = String::new();
    for (i, f) in figuras.iter().enumerate() {
        objetos.push(imagem(f));
        let _ = write!(usa, " /I{i} {} 0 R", objetos.len());
    }
    if !usa.is_empty() {
        usa = format!(" /XObject <<{usa} >>");
    }
    let mut filhas = String::new();
    for (p, c) in folhas.iter().zip(&conteudos) {
        let n = objetos.len() + 1;
        let _ = write!(filhas, "{n} 0 R ");
        objetos.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Contents {} 0 R \
             /Resources << /Font << /F1 3 0 R /F2 4 0 R >>{usa} >> >>",
                p.largura,
                p.altura,
                n + 1
            )
            .into_bytes(),
        );
        objetos.push(format!("<< /Length {} >>\nstream\n{c}endstream", c.len()).into_bytes());
    }
    objetos[1] = format!(
        "<< /Type /Pages /Kids [{}] /Count {} >>",
        filhas.trim_end(),
        folhas.len()
    )
    .into_bytes();
    let mut s = b"%PDF-1.4\n".to_vec();
    let mut lugares = Vec::new();
    for (i, o) in objetos.iter().enumerate() {
        lugares.push(s.len());
        s.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
        s.extend_from_slice(o);
        s.extend_from_slice(b"\nendobj\n");
    }
    let tabela = s.len();
    let mut fim = String::new();
    let _ = write!(fim, "xref\n0 {}\n0000000000 65535 f \n", objetos.len() + 1);
    for l in lugares {
        let _ = writeln!(fim, "{l:010} 00000 n ");
    }
    let _ = write!(
        fim,
        "trailer\n<< /Size {} /Root 1 0 R /Info 5 0 R >>\nstartxref\n{tabela}\n%%EOF\n",
        objetos.len() + 1
    );
    s.extend_from_slice(fim.as_bytes());
    s
}
