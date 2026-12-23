//! As saídas em texto: SVG, página HTML para imprimir e Mermaid. O PNG sai da tela, que
//! pinta a mesma lista de traços.

use std::fmt::Write as _;

use crate::Traduz;
use crate::carta::carta;
use crate::desenho::{self, Ancora, Cor, Estilo, Paleta, Traco};
use crate::folhas::Pagina;
use crate::forma::Ret;
use crate::formato::{Documento, Simbolo, Tipo};
use crate::rota::Rota;
use crate::texto::{escapar, numero};

fn hex(c: Cor) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

fn pontos(pts: &[(f64, f64)]) -> String {
    let p: Vec<String> = pts.iter().map(|(x, y)| format!("{x:.1},{y:.1}")).collect();
    p.join(" ")
}

/// O desenho em papel claro como um elemento `<svg>`.
pub fn svg(doc: &Documento, rotas: &[Rota], decimal: char, t: Traduz<'_>) -> String {
    let e = Estilo {
        paleta: Paleta::CLARA,
        decimal,
        t,
    };
    svg_de(&desenho::desenhar(doc, rotas, &e), &doc.nome, &e.paleta)
}

/// Os traços como um elemento `<svg>` com o fundo da paleta.
pub fn svg_de(tracos: &[Traco], nome: &str, paleta: &Paleta) -> String {
    let r = desenho::limites(tracos).unwrap_or(Ret::novo(0.0, 0.0, 400.0, 200.0));
    let (w, h) = (r.largura(), r.altura());
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{:.1} {:.1} {w:.1} {h:.1}\" \
         width=\"{w:.0}\" height=\"{h:.0}\" role=\"img\" aria-label=\"{n}\" \
         font-family=\"'Segoe UI','Noto Sans',Arial,sans-serif\"><title>{n}</title>\
         <rect x=\"{:.1}\" y=\"{:.1}\" width=\"{w:.1}\" height=\"{h:.1}\" fill=\"{}\"/>\n",
        r.x0,
        r.y0,
        r.x0,
        r.y0,
        hex(paleta.fundo),
        n = escapar(nome),
    );
    em_svg(tracos, &mut s);
    s.push_str("</svg>\n");
    s
}

/// Os traços como elementos de um `<svg>`.
fn em_svg(tracos: &[Traco], s: &mut String) {
    for t in tracos {
        match t {
            Traco::Poligono { pts, fundo, borda } => {
                let f = fundo.map_or("none".into(), hex);
                let _ = write!(s, "<polygon points=\"{}\" fill=\"{f}\"", pontos(pts));
                if let Some((c, esp)) = borda {
                    let _ = write!(s, " stroke=\"{}\" stroke-width=\"{esp}\"", hex(*c));
                }
                s.push_str("/>\n");
            }
            Traco::Linha {
                pts,
                cor,
                esp,
                tracejada,
            } => {
                let d = if *tracejada {
                    " stroke-dasharray=\"5 4\""
                } else {
                    ""
                };
                let _ = writeln!(
                    s,
                    "<polyline points=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{esp}\" \
                     stroke-linejoin=\"round\"{d}/>",
                    pontos(pts),
                    hex(*cor)
                );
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
                let a = match ancora {
                    Ancora::Esquerda => "start",
                    Ancora::Meio => "middle",
                    Ancora::Direita => "end",
                };
                let b = if *negrito { " font-weight=\"700\"" } else { "" };
                let _ = writeln!(
                    s,
                    "<text x=\"{x:.1}\" y=\"{:.1}\" text-anchor=\"{a}\" font-size=\"{tam}\"{b} \
                     fill=\"{}\">{}</text>",
                    y + tam * 0.35,
                    hex(*cor),
                    escapar(texto)
                );
            }
            Traco::Imagem { ret, figura } => {
                let _ = writeln!(
                    s,
                    "<image x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" \
                     preserveAspectRatio=\"none\" href=\"{}\"/>",
                    ret.x0,
                    ret.y0,
                    ret.largura(),
                    ret.altura(),
                    figura.endereco()
                );
            }
        }
    }
}

const CSS_FOLHAS: &str = "@page{size:A4 portrait;margin:0}@page deitada{size:A4 landscape;margin:0}\
body{margin:0;background:#e5e7eb}\
section{width:210mm;margin:8mm auto;background:#fff;box-shadow:0 1px 6px #0003}\
section.d{width:297mm;page:deitada}svg{display:block;width:100%;height:auto}\
@media print{body{background:none}section{margin:0;box-shadow:none;break-after:page}\
section:last-child{break-after:auto}}";

/// As folhas A4 numa página HTML; na impressão, cada uma sai na sua folha.
pub fn html_folhas(folhas: &[Pagina], titulo: &str, lingua: &str) -> String {
    let mut s = format!(
        "<!DOCTYPE html>\n<html lang=\"{}\"><head><meta charset=\"utf-8\">\
         <title>{}</title><style>{CSS_FOLHAS}</style></head><body>\n",
        escapar(lingua),
        escapar(titulo),
    );
    for f in folhas {
        let _ = writeln!(
            s,
            "<section{}><svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" \
             font-family=\"Arial,Helvetica,'Liberation Sans',sans-serif\">",
            if f.largura > f.altura {
                " class=\"d\""
            } else {
                ""
            },
            f.largura,
            f.altura
        );
        em_svg(&f.tracos, &mut s);
        s.push_str("</svg></section>\n");
    }
    s.push_str("</body></html>\n");
    s
}

const CSS: &str = "body{font-family:'Segoe UI','Noto Sans',Arial,sans-serif;color:#1c1f24;margin:24px}\
h1{font-size:20px;margin:0 0 2px}p{color:#5d6672;margin:0 0 16px}\
svg{max-width:100%;height:auto;display:block}\
table{border-collapse:collapse;margin-top:18px;font-size:13px}\
th,td{border:1px solid #c8ced6;padding:4px 9px;text-align:left;vertical-align:top}\
th{background:#f1f4f8}td.n,th.n{text-align:right}tr.t td{font-weight:700}\
@page{size:A4 landscape;margin:12mm}\
@media print{body{margin:0}svg{max-height:175mm;width:100%}table{break-inside:auto}tr{break-inside:avoid}}";

/// Uma página inteira para imprimir, com a tabela do tipo quando há (carta de processo ou
/// SIPOC). `lingua` é o código da língua.
pub fn html(doc: &Documento, rotas: &[Rota], decimal: char, lingua: &str, t: Traduz<'_>) -> String {
    let mut s = format!(
        "<!DOCTYPE html>\n<html lang=\"{}\"><head><meta charset=\"utf-8\">\
         <title>{n}</title><style>{CSS}</style></head><body><h1>{n}</h1><p>{}</p>\n",
        escapar(lingua),
        escapar(&t(&format!("tipo-{}", doc.tipo.chave()))),
        n = escapar(&doc.nome),
    );
    s.push_str(&svg(doc, rotas, decimal, t));
    match doc.tipo {
        Tipo::Industrial => tabela_carta(doc, decimal, t, &mut s),
        Tipo::Sipoc => tabela_sipoc(doc, t, &mut s),
        _ => {}
    }
    s.push_str("</body></html>\n");
    s
}

fn tabela_carta(doc: &Documento, decimal: char, t: Traduz<'_>, s: &mut String) {
    let c = carta(doc);
    let tt = |k: &str| escapar(&t(k));
    let num = |v: Option<f64>| v.map_or("–".to_string(), |v| numero(v, decimal));
    let _ = write!(
        s,
        "<table><thead><tr><th class=\"n\">#</th><th>{}</th><th>{}</th>\
         <th class=\"n\">{} ({})</th><th class=\"n\">{} ({})</th></tr></thead><tbody>",
        tt("carta-simbolo"),
        tt("carta-passo"),
        tt("carta-tempo"),
        escapar(&doc.unidade_tempo),
        tt("carta-distancia"),
        escapar(&doc.unidade_distancia),
    );
    let do_caminho = c.passos.iter().filter_map(|id| doc.forma(*id));
    for (i, f) in do_caminho.filter(|f| f.simbolo.industrial()).enumerate() {
        let _ = write!(
            s,
            "<tr><td class=\"n\">{}</td><td>{}</td><td>{}</td><td class=\"n\">{}</td>\
             <td class=\"n\">{}</td></tr>",
            i + 1,
            tt(&format!("simb-{}", f.simbolo.chave())),
            escapar(&f.texto),
            num(f.tempo),
            num(f.distancia)
        );
    }
    let _ = write!(
        s,
        "<tr class=\"t\"><td></td><td colspan=\"2\">{}</td><td class=\"n\">{}</td>\
         <td class=\"n\">{}</td></tr></tbody></table><table><thead><tr><th>{}</th>\
         <th class=\"n\">{}</th><th class=\"n\">{}</th><th class=\"n\">{}</th></tr></thead><tbody>",
        tt("carta-total"),
        numero(c.tempo, decimal),
        numero(c.distancia, decimal),
        tt("carta-simbolo"),
        tt("carta-passos"),
        tt("carta-tempo"),
        tt("carta-distancia"),
    );
    for l in &c.totais {
        let _ = write!(
            s,
            "<tr><td>{}</td><td class=\"n\">{}</td><td class=\"n\">{}</td><td class=\"n\">{}</td></tr>",
            tt(&format!("simb-{}", l.simbolo.chave())),
            l.passos,
            numero(l.tempo, decimal),
            numero(l.distancia, decimal)
        );
    }
    s.push_str("</tbody></table>\n");
}

/// Os textos de cada coluna do SIPOC, de cima para baixo.
pub fn colunas_sipoc(doc: &Documento) -> [Vec<&str>; 5] {
    Simbolo::COLUNAS.map(|s| {
        let mut v: Vec<_> = doc.formas.iter().filter(|f| f.simbolo == s).collect();
        v.sort_by(|a, b| a.y.total_cmp(&b.y));
        v.into_iter().map(|f| f.texto.trim()).collect()
    })
}

fn tabela_sipoc(doc: &Documento, t: Traduz<'_>, s: &mut String) {
    s.push_str("<table><thead><tr>");
    for c in Simbolo::COLUNAS {
        let _ = write!(
            s,
            "<th>{}</th>",
            escapar(&t(&format!("coluna-{}", c.chave())))
        );
    }
    s.push_str("</tr></thead><tbody><tr>");
    for c in colunas_sipoc(doc) {
        let v: Vec<String> = c.into_iter().map(escapar).collect();
        let _ = write!(s, "<td>{}</td>", v.join("<br>"));
    }
    s.push_str("</tr></tbody></table>\n");
}

/// O texto de um nó Mermaid: entre aspas, com os sinais que quebram a leitura trocados.
fn entre_aspas(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.trim().chars() {
        match c {
            '"' => o.push_str("#quot;"),
            '#' => o.push_str("#35;"),
            '<' => o.push_str("#lt;"),
            '>' => o.push_str("#gt;"),
            '\n' => o.push_str("<br/>"),
            '`' => o.push('\''),
            c if c.is_control() => {}
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// O desenho como texto Mermaid; `None` no SIPOC, que é uma tabela e não um fluxo.
pub fn mermaid(doc: &Documento, decimal: char, t: Traduz<'_>) -> Option<String> {
    if doc.tipo == Tipo::Sipoc {
        return None;
    }
    let mut s = String::from(if doc.deitado() {
        "flowchart LR\n"
    } else {
        "flowchart TD\n"
    });
    let no = |id: u32| {
        let f = doc.forma(id)?;
        let nome = t(&format!("simb-{}", f.simbolo.chave()));
        let mut texto = if f.texto.trim().is_empty() {
            nome.clone()
        } else {
            f.texto.trim().to_string()
        };
        if f.simbolo.industrial() {
            // O Mermaid não tem os símbolos da carta: o nome vai no texto.
            texto = format!("{nome}: {texto}");
            let m = desenho::medida(doc, f, decimal);
            if !m.is_empty() {
                texto = format!("{texto}\n{m}");
            }
        }
        let q = entre_aspas(&texto);
        use Simbolo::*;
        Some(match f.simbolo {
            Inicio | Fim => format!("n{id}([{q}])"),
            EventoInicio | EventoMeio | Conector => format!("n{id}(({q}))"),
            EventoFim => format!("n{id}((({q})))"),
            Decisao | DesvioExclusivo | DesvioParalelo | DesvioInclusivo => {
                format!("n{id}{{{q}}}")
            }
            Dados => format!("n{id}[/{q}/]"),
            Subprocesso => format!("n{id}[[{q}]]"),
            Tarefa => format!("n{id}({q})"),
            _ => format!("n{id}[{q}]"),
        })
    };
    let da_raia = |r: Option<usize>| {
        doc.formas
            .iter()
            .filter(move |f| doc.raia_da(f) == r)
            .map(|f| f.id)
    };
    for id in da_raia(None) {
        if let Some(n) = no(id) {
            let _ = writeln!(s, "    {n}");
        }
    }
    for (i, r) in doc.raias.iter().enumerate() {
        let _ = writeln!(s, "    subgraph r{}[{}]", r.id, entre_aspas(&r.nome));
        for id in da_raia(Some(i)) {
            if let Some(n) = no(id) {
                let _ = writeln!(s, "        {n}");
            }
        }
        s.push_str("    end\n");
    }
    for l in &doc.ligacoes {
        let nota = [l.de, l.para]
            .iter()
            .any(|id| doc.forma(*id).is_some_and(|f| f.simbolo == Simbolo::Nota));
        let seta = if nota { "-.-" } else { "-->" };
        let texto = if l.texto.trim().is_empty() {
            String::new()
        } else {
            format!("|{}|", entre_aspas(&l.texto))
        };
        let _ = writeln!(s, "    n{} {seta}{texto} n{}", l.de, l.para);
    }
    Some(s)
}
