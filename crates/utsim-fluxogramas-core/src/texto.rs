//! Medida aproximada e quebra de texto. A tela e as saídas usam as mesmas linhas, então o
//! desenho exportado quebra o texto onde a tela quebrou.

/// Largura aproximada de um caractere, em frações do tamanho da letra.
fn largura_letra(c: char) -> f64 {
    match c {
        'i' | 'l' | 'j' | 'I' | '.' | ',' | ':' | ';' | '\'' | '|' | '!' | 'í' | 'ì' => 0.28,
        ' ' | 'f' | 't' | 'r' | '(' | ')' | '[' | ']' | '-' | '/' | '"' => 0.37,
        'm' | 'w' | 'M' | 'W' | '@' | '%' | '…' | '—' => 0.90,
        c if c.is_uppercase() => 0.68,
        c if (c as u32) > 0x2E80 => 1.0,
        _ => 0.56,
    }
}

/// Largura aproximada de `s` com letra de tamanho `tam`.
pub fn largura(s: &str, tam: f64) -> f64 {
    s.chars().map(largura_letra).sum::<f64>() * tam
}

/// Quebra `s` em linhas de até `max` de largura, nos espaços; palavra maior que a linha é
/// cortada. As quebras digitadas valem. Texto vazio dá nenhuma linha.
pub fn quebrar(s: &str, max: f64, tam: f64) -> Vec<String> {
    let max = max.max(tam);
    let mut linhas = Vec::new();
    if s.trim().is_empty() {
        return linhas;
    }
    for paragrafo in s.trim_end().split('\n') {
        let mut linha = String::new();
        for palavra in paragrafo.split_whitespace() {
            let junta = if linha.is_empty() {
                palavra.to_string()
            } else {
                format!("{linha} {palavra}")
            };
            if largura(&junta, tam) <= max {
                linha = junta;
                continue;
            }
            if !linha.is_empty() {
                linhas.push(std::mem::take(&mut linha));
            }
            for c in palavra.chars() {
                if !linha.is_empty() && largura(&linha, tam) + largura_letra(c) * tam > max {
                    linhas.push(std::mem::take(&mut linha));
                }
                linha.push(c);
            }
        }
        linhas.push(linha);
    }
    linhas
}

/// Número com até duas casas, sem zeros à direita, com a marca decimal dada.
pub fn numero(x: f64, decimal: char) -> String {
    if !x.is_finite() {
        return "–".into();
    }
    let s = format!("{x:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    let s = if s == "-0" { "0" } else { s };
    s.replace('.', &decimal.to_string())
}

/// Escapa texto para SVG e HTML e tira os caracteres de controle, que o XML não aceita.
pub fn escapar(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\n' | '\t' => o.push(' '),
            c if c.is_control() => {}
            c => o.push(c),
        }
    }
    o
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn quebra_nos_espacos_e_corta_palavra_grande() {
        let l = quebrar("Conferir o pedido do cliente", 80.0, 13.0);
        assert!(l.len() > 1);
        assert!(l.iter().all(|x| largura(x, 13.0) <= 80.0), "{l:?}");
        assert_eq!(l.join(" "), "Conferir o pedido do cliente");
        let l = quebrar(&"a".repeat(60), 80.0, 13.0);
        assert!(l.len() > 1);
        assert_eq!(l.concat().len(), 60);
        assert!(quebrar("  ", 80.0, 13.0).is_empty());
        assert_eq!(quebrar("a\nb", 80.0, 13.0), ["a", "b"]);
    }

    #[test]
    fn numeros_e_escape() {
        assert_eq!(numero(2.5, ','), "2,5");
        assert_eq!(numero(3.0, '.'), "3");
        assert_eq!(numero(f64::NAN, ','), "–");
        assert_eq!(escapar("a<b>&\"\u{1}"), "a&lt;b&gt;&amp;&quot;");
    }
}
