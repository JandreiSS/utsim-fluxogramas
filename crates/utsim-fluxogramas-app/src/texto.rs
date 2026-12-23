//! Os textos da janela, nas cinco línguas da família: as chaves de
//! `idiomas/<código>/fluxogramas.ftl`. As telas não escrevem texto literal: leem
//! `tx("chave")` ou `fx("chave", &[("nome", vx(&valor))])`.

use std::fmt::Display;

use utsim_fluxogramas_core::modelos::Comeco;
use utsim_fluxogramas_core::{Documento, Simbolo};
use utsim_idiomas::{Catalogo, Valor};

/// Os textos do app nas cinco línguas, embutidos de `idiomas/`.
pub static TEXTOS: Catalogo = utsim_idiomas::catalogo!("fluxogramas");

/// O texto de uma chave na língua de agora.
pub fn tx(chave: &'static str) -> &'static str {
    TEXTOS.t(chave)
}

/// O texto de uma chave com valores com nome.
pub fn fx(chave: &str, args: &[(&str, Valor)]) -> String {
    TEXTOS.f(chave, args)
}

/// Um valor de texto como está.
pub fn vx(x: &impl Display) -> Valor<'static> {
    x.to_string().into()
}

/// O que o núcleo recebe para traduzir uma chave.
pub fn t(chave: &str) -> String {
    TEXTOS.f(chave, &[])
}

pub fn decimal() -> char {
    utsim_idiomas::atual().separador_decimal()
}

pub fn num(x: f64) -> String {
    utsim_fluxogramas_core::texto::numero(x, decimal())
}

/// O nome do tipo do desenho, como na tela inicial.
pub fn nome_tipo(d: &Documento) -> String {
    let como = Comeco {
        horizontal: d.horizontal,
        ..d.tipo.into()
    };
    t(&format!("tipo-{}", como.chave()))
}

pub fn nome_simbolo(s: Simbolo) -> String {
    t(&format!("simb-{}", s.chave()))
}

#[cfg(test)]
mod testes {
    use super::*;
    use utsim_fluxogramas_core::Lado;
    use utsim_fluxogramas_core::conferencia::CHAVES;
    use utsim_fluxogramas_core::editor::Alinhar;

    /// Os arquivos das cinco línguas têm as mesmas chaves, com os mesmos argumentos.
    #[test]
    fn cinco_linguas_completas() {
        let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../idiomas");
        let r = utsim_idiomas::conferencia::conferir(&raiz);
        assert!(!r.is_empty());
        assert!(
            r.iter().all(|x| x.vazio()),
            "{}",
            utsim_idiomas::conferencia::texto(&r)
        );
    }

    /// Tudo o que o núcleo pede por chave tem texto nas cinco línguas.
    #[test]
    fn chaves_do_nucleo_tem_texto() {
        let mut chaves = utsim_fluxogramas_core::modelos::chaves();
        for (c, _) in CHAVES {
            chaves.push(format!("conf-{c}"));
            chaves.push(format!("conf-{c}-fazer"));
        }
        for s in Simbolo::TODOS {
            chaves.push(format!("simb-{}", s.chave()));
            chaves.push(format!("simb-{}-ajuda", s.chave()));
        }
        for s in Simbolo::COLUNAS {
            chaves.push(format!("coluna-{}", s.chave()));
        }
        for x in Comeco::todos() {
            chaves.push(format!("tipo-{}", x.chave()));
            chaves.push(format!("tipo-{}-desc", x.chave()));
        }
        chaves.extend(Lado::TODOS.map(|l| format!("lado-{}", l.chave())));
        chaves.extend(Alinhar::TODOS.map(|a| format!("alinhar-{}", a.chave())));
        for m in ["atual", "proposto", "economia"] {
            chaves.push(format!("metodo-{m}"));
        }
        for e in ["disco", "conteudo", "mais_novo", "grande"] {
            chaves.push(format!("erro-{e}"));
        }
        let faltam: Vec<_> = chaves.iter().filter(|c| !TEXTOS.tem(c)).collect();
        assert!(faltam.is_empty(), "{faltam:?}");
    }

    /// Toda chave escrita no código existe no catálogo.
    #[test]
    fn chaves_das_telas_tem_texto() {
        let fontes = [
            include_str!("app.rs"),
            include_str!("mapa.rs"),
            include_str!("mesa.rs"),
            include_str!("paineis.rs"),
            include_str!("relatorio.rs"),
            include_str!("../../utsim-fluxogramas-core/src/vertical.rs"),
            include_str!("../../utsim-fluxogramas-core/src/relatorio.rs"),
            include_str!("../../utsim-fluxogramas-core/src/mapa.rs"),
            include_str!("../../utsim-fluxogramas-core/src/planilha.rs"),
            include_str!("../../utsim-fluxogramas-core/src/importar.rs"),
            include_str!("../../utsim-fluxogramas-core/src/saida.rs"),
        ];
        let mut n = 0;
        for f in fontes {
            for ini in ["tx(\"", "fx(\"", " t(\"", "tt(\"", "de(\""] {
                for pedaco in f.split(ini).skip(1) {
                    let chave = pedaco.split('"').next().unwrap();
                    assert!(TEXTOS.tem(chave), "{chave}");
                    n += 1;
                }
            }
        }
        assert!(n > 60, "{n}");
    }
}
