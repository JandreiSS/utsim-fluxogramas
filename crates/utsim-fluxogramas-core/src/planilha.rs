//! A folha de análise em planilha: os passos numa aba e o quadro-resumo em outra, com
//! fórmulas, para continuar a conta depois de mudar um tempo.

use rust_xlsxwriter::{Format, FormatAlign, FormatBorder, Formula, Workbook, Worksheet, XlsxError};

use crate::Traduz;
use crate::carta::{SIMBOLOS, carta};
use crate::formato::{Documento, Metodo};
use crate::vertical::{Pedido, comparar, passos};

struct Estilos {
    titulo: Format,
    rotulo: Format,
    cabeca: Format,
    celula: Format,
    marca: Format,
    forte: Format,
}

impl Estilos {
    fn novos() -> Estilos {
        let borda = || {
            Format::new()
                .set_border(FormatBorder::Thin)
                .set_align(FormatAlign::Top)
        };
        Estilos {
            titulo: Format::new().set_bold().set_font_size(14),
            rotulo: Format::new().set_bold(),
            cabeca: borda()
                .set_bold()
                .set_text_wrap()
                .set_background_color(0x00F1_F4F8_u32),
            celula: borda().set_text_wrap(),
            marca: borda().set_align(FormatAlign::Center),
            forte: borda().set_bold(),
        }
    }
}

/// O nome de uma aba, sem o que o formato proíbe e com até 31 letras.
fn aba(nome: &str) -> String {
    let n: String = nome
        .chars()
        .map(|c| if "[]:*?/\\'".contains(c) { ' ' } else { c })
        .take(31)
        .collect();
    n.trim().to_string()
}

/// Os passos de um desenho; devolve a primeira linha e a última (contadas de um) dos passos.
fn aba_passos(
    ws: &mut Worksheet,
    e: &Estilos,
    doc: &Documento,
    t: Traduz<'_>,
) -> Result<(u32, u32), XlsxError> {
    ws.write_with_format(0, 0, t("folha-titulo"), &e.titulo)?;
    let metodo = t(&format!("metodo-{}", doc.estudo.metodo.chave()));
    let campos = [
        ("folha-processo", doc.nome.as_str()),
        ("folha-produto", &doc.estudo.produto),
        ("folha-setor", &doc.estudo.setor),
        ("folha-metodo", &metodo),
        ("folha-autor", &doc.estudo.autor),
        ("folha-data", &doc.estudo.data),
    ];
    for (i, (k, v)) in campos.into_iter().enumerate() {
        let r = i as u32 + 1;
        ws.write_with_format(r, 0, t(k), &e.rotulo)?;
        ws.write_string(r, 1, v)?;
    }
    let topo = campos.len() as u32 + 2;
    let com = |k: &str, u: &str| format!("{} ({})", t(k), u.trim());
    let mut titulos = vec!["#".to_string(), t("folha-descricao"), t("carta-simbolo")];
    titulos.extend(SIMBOLOS.map(|s| t(&format!("simb-{}", s.chave()))));
    titulos.extend([
        com("carta-distancia", &doc.unidade_distancia),
        com("carta-tempo", &doc.unidade_tempo),
        t("folha-quant"),
        t("folha-obs"),
    ]);
    for (i, s) in titulos.iter().enumerate() {
        ws.write_with_format(topo, i as u16, s, &e.cabeca)?;
    }
    let c = carta(doc);
    let lista = passos(doc, &c);
    for (i, f) in lista.iter().enumerate() {
        let r = topo + 1 + i as u32;
        ws.write_with_format(r, 0, i as u32 + 1, &e.celula)?;
        ws.write_with_format(r, 1, f.texto.trim(), &e.celula)?;
        let nome = t(&format!("simb-{}", f.simbolo.chave()));
        ws.write_with_format(r, 2, nome, &e.celula)?;
        for (k, s) in SIMBOLOS.into_iter().enumerate() {
            let m = if s == f.simbolo { "X" } else { "" };
            ws.write_with_format(r, 3 + k as u16, m, &e.marca)?;
        }
        for (k, v) in [(8, f.distancia), (9, f.tempo)] {
            match v {
                Some(v) => ws.write_with_format(r, k, v, &e.celula)?,
                None => ws.write_blank(r, k, &e.celula)?,
            };
        }
        ws.write_with_format(r, 10, f.quantidade.trim(), &e.celula)?;
        ws.write_with_format(r, 11, f.obs.trim(), &e.celula)?;
    }
    for (k, w) in [
        4.0, 42.0, 14.0, 10.0, 11.0, 10.0, 9.0, 13.0, 12.0, 12.0, 12.0, 34.0,
    ]
    .into_iter()
    .enumerate()
    {
        ws.set_column_width(k as u16, w)?;
    }
    // Os rótulos do cabeçalho são mais largos que a coluna do número, que é estreita: a
    // primeira coluna serve aos dois.
    ws.set_column_width(0, 12)?;
    ws.set_landscape()
        .set_paper_size(9)
        .set_print_fit_to_pages(1, 0);
    ws.set_repeat_rows(topo, topo)?;
    let n = lista.len().max(1) as u32;
    Ok((topo + 2, topo + 1 + n))
}

/// O relatório em planilha: uma aba por tabela.
pub fn relatorio(titulo: &str, tabelas: &[crate::relatorio::Tabela]) -> Result<Vec<u8>, String> {
    abas(titulo, tabelas).map_err(|e| e.to_string())
}

fn abas(titulo: &str, tabelas: &[crate::relatorio::Tabela]) -> Result<Vec<u8>, XlsxError> {
    let e = Estilos::novos();
    let mut wb = Workbook::new();
    for x in tabelas {
        let ws = wb.add_worksheet();
        ws.set_name(aba(&x.titulo))?;
        ws.write_with_format(0, 0, titulo, &e.titulo)?;
        ws.write_with_format(1, 0, x.titulo.as_str(), &e.rotulo)?;
        ws.write_string(2, 0, x.nota.as_str())?;
        for (c, col) in x.colunas.iter().enumerate() {
            let c = c as u16;
            ws.write_with_format(3, c, col.titulo.as_str(), &e.cabeca)?;
            ws.set_column_width(c, 6.0 + 7.0 * col.parte)?;
        }
        for (r, linha) in x.corpo.iter().enumerate() {
            for (c, v) in linha.iter().enumerate() {
                let (r, c16) = (r as u32 + 4, c as u16);
                match v.parse::<f64>() {
                    Ok(n) if x.colunas[c].numero => {
                        ws.write_with_format(r, c16, n, &e.celula)?;
                    }
                    _ => {
                        ws.write_with_format(r, c16, v.as_str(), &e.celula)?;
                    }
                }
            }
        }
    }
    wb.save_to_buffer()
}

/// A planilha da folha de análise, com o outro método quando houver.
pub fn planilha(p: &Pedido<'_>) -> Result<Vec<u8>, String> {
    montar(p).map_err(|e| e.to_string())
}

fn montar(p: &Pedido<'_>) -> Result<Vec<u8>, XlsxError> {
    let t = p.t;
    let e = Estilos::novos();
    let mut wb = Workbook::new();
    let mut docs = vec![p.doc];
    if let Some(o) = p.outro {
        let troca = p.doc.estudo.metodo == Metodo::Proposto && o.estudo.metodo == Metodo::Atual;
        docs.insert(usize::from(!troca), o);
    }
    let nomes: Vec<String> = if docs.len() == 2 {
        ["metodo-atual", "metodo-proposto"]
            .map(|k| aba(&t(k)))
            .into()
    } else {
        vec![aba(&t("carta-passos"))]
    };
    let mut lugares = Vec::new();
    for (d, nome) in docs.iter().zip(&nomes) {
        let ws = wb.add_worksheet();
        ws.set_name(nome)?;
        lugares.push(aba_passos(ws, &e, d, t)?);
    }
    let ws = wb.add_worksheet();
    ws.set_name(aba(&t("folha-resumo")))?;
    ws.write_with_format(0, 0, t("carta-simbolo"), &e.cabeca)?;
    let medidas = ["carta-passos", "carta-tempo", "carta-distancia"];
    let cartas: Vec<_> = docs.iter().map(|d| carta(d)).collect();
    let soma = SIMBOLOS.len() as u32 + 1;
    // Só se desconta o que está na mesma unidade.
    let pode = p.outro.map_or([true; 3], |o| {
        let c = comparar(p.doc, o);
        [true, c.mesmo_tempo, c.mesma_distancia]
    });
    for (i, s) in SIMBOLOS.into_iter().enumerate() {
        ws.write_with_format(
            i as u32 + 1,
            0,
            t(&format!("simb-{}", s.chave())),
            &e.celula,
        )?;
    }
    ws.write_with_format(soma, 0, t("carta-total"), &e.forte)?;
    for (k, m) in medidas.into_iter().enumerate() {
        for (j, (nome, (a, b))) in nomes.iter().zip(&lugares).enumerate() {
            let col = (1 + j * 3 + k) as u16;
            let titulo = if docs.len() == 2 {
                format!("{nome}: {}", t(m))
            } else {
                t(m)
            };
            ws.write_with_format(0, col, titulo, &e.cabeca)?;
            let faixa = |c: char| format!("'{nome}'!${c}${a}:${c}${b}");
            let mut total = 0.0;
            for (i, x) in cartas[j].totais.iter().enumerate() {
                let r = i as u32 + 1;
                let (f, v) = match k {
                    0 => (
                        format!("=COUNTIF({},$A{})", faixa('C'), r + 1),
                        x.passos as f64,
                    ),
                    _ => (
                        format!(
                            "=SUMIF({},$A{},{})",
                            faixa('C'),
                            r + 1,
                            faixa(if k == 1 { 'J' } else { 'I' })
                        ),
                        if k == 1 { x.tempo } else { x.distancia },
                    ),
                };
                total += v;
                let f = Formula::new(f).set_result((v + 0.0).to_string());
                ws.write_formula_with_format(r, col, f, &e.celula)?;
            }
            let letra = (b'A' + col as u8) as char;
            let f = Formula::new(format!("=SUM({letra}2:{letra}{soma})"));
            ws.write_formula_with_format(
                soma,
                col,
                f.set_result((total + 0.0).to_string()),
                &e.forte,
            )?;
        }
        if docs.len() == 2 {
            let col = 7 + k as u16;
            let titulo = format!("{}: {}", t("metodo-economia"), t(m));
            ws.write_with_format(0, col, titulo, &e.cabeca)?;
            let (a, b) = ((b'B' + k as u8) as char, (b'E' + k as u8) as char);
            let valor = |c: usize, i: usize| -> f64 {
                let pega = |x: &crate::carta::Total| match k {
                    0 => x.passos as f64,
                    1 => x.tempo,
                    _ => x.distancia,
                };
                match cartas[c].totais.get(i) {
                    Some(x) => pega(x),
                    None => cartas[c].totais.iter().map(pega).sum(),
                }
            };
            for i in 0..=SIMBOLOS.len() {
                let r = i as u32 + 1;
                let estilo = if r == soma { &e.forte } else { &e.celula };
                if !pode[k] {
                    ws.write_with_format(r, col, "–", estilo)?;
                    continue;
                }
                let f = Formula::new(format!("={a}{0}-{b}{0}", r + 1))
                    .set_result((valor(0, i) - valor(1, i) + 0.0).to_string());
                ws.write_formula_with_format(r, col, f, estilo)?;
            }
        }
    }
    ws.set_column_width(0, 18)?;
    ws.set_column_range_width(1, 9, 14)?;
    ws.set_landscape()
        .set_paper_size(9)
        .set_print_fit_to_pages(1, 0);
    wb.save_to_buffer()
}
