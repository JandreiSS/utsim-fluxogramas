//! O modelo pronto de cada tipo. Os textos vêm das chaves `mod-…` na língua de agora; o
//! lugar de cada forma vem do "arrumar".

use crate::Traduz;
use crate::arrumar;
use crate::forma;
use crate::formato::{Documento, Metodo, Simbolo, Tipo};

/// Uma forma do modelo: o apelido (e fim da chave do texto) e o símbolo.
type Passo = (&'static str, Simbolo);
/// Uma seta: de, para e a chave do texto dela.
type Seta = (&'static str, &'static str, &'static str);

/// As chaves de texto que os modelos usam (os testes conferem as línguas).
pub fn chaves() -> Vec<String> {
    let anota = std::cell::RefCell::new(Vec::new());
    let t = |k: &str| {
        anota.borrow_mut().push(k.to_string());
        k.to_string()
    };
    for tipo in Tipo::TODOS {
        modelo(tipo, &t);
    }
    industrial_proposto(&t);
    anota.into_inner()
}

/// Um cartão da tela inicial: o tipo e, onde se escolhe, a direção.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Comeco {
    pub tipo: Tipo,
    pub horizontal: bool,
}

impl From<Tipo> for Comeco {
    fn from(tipo: Tipo) -> Comeco {
        Comeco {
            tipo,
            horizontal: false,
        }
    }
}

impl Comeco {
    /// Os cartões, na ordem em que aparecem.
    pub fn todos() -> Vec<Comeco> {
        let mut v = Vec::new();
        for tipo in Tipo::TODOS {
            v.push(Comeco::from(tipo));
            if tipo == Tipo::Basico {
                v.push(Comeco {
                    tipo,
                    horizontal: true,
                });
            }
        }
        v
    }

    /// A chave dos textos e da linha de comando.
    pub fn chave(self) -> &'static str {
        if self.horizontal {
            "horizontal"
        } else {
            self.tipo.chave()
        }
    }

    pub fn de_chave(c: &str) -> Option<Comeco> {
        let c = c.trim().to_lowercase();
        Comeco::todos().into_iter().find(|x| x.chave() == c)
    }

    /// O desenho em branco.
    pub fn vazio(self) -> Documento {
        let mut d = Documento::novo(self.tipo);
        d.horizontal = self.horizontal;
        d
    }

    /// O modelo pronto.
    pub fn modelo(self, t: Traduz<'_>) -> Documento {
        let mut d = modelo(self.tipo, t);
        if self.horizontal {
            virar(&mut d, true);
        }
        d
    }
}

/// Muda a direção do fluxo e arruma o desenho nela.
pub fn virar(d: &mut Documento, horizontal: bool) {
    d.horizontal = horizontal;
    arrumar::arrumar(d);
}

/// O desenho pronto do tipo.
pub fn modelo(tipo: Tipo, t: Traduz<'_>) -> Documento {
    let mut d = match tipo {
        Tipo::Basico => basico(t),
        Tipo::Blocos => blocos(t),
        Tipo::Industrial => industrial(t),
        Tipo::Raias => raias(t),
        Tipo::Negocio => negocio(t),
        Tipo::Sipoc => sipoc(t),
    };
    d.nome = t(&format!("mod-{}", tipo.chave()));
    arrumar::arrumar(&mut d);
    d
}

/// Monta as formas (com a raia, se houver) e as setas.
fn montar(
    tipo: Tipo,
    t: Traduz<'_>,
    nomes_raias: &[&str],
    passos: &[(Passo, usize)],
    setas: &[Seta],
) -> Documento {
    let pre = format!("mod-{}", tipo.chave());
    let mut d = Documento::novo(tipo);
    for r in nomes_raias {
        d.por_raia(&t(&format!("{pre}-{r}")));
    }
    let mut ids = std::collections::BTreeMap::new();
    for (i, ((apelido, s), raia)) in passos.iter().enumerate() {
        // Desvio sem texto próprio fica só com o desenho dele.
        let texto = if apelido.starts_with('_') {
            String::new()
        } else {
            t(&format!("{pre}-{apelido}"))
        };
        let (a, b) = d.faixa(*raia);
        let y = if d.raias.is_empty() {
            i as f64 * 10.0
        } else {
            (a + b) / 2.0
        };
        ids.insert(*apelido, d.por_forma(*s, &texto, 0.0, y));
    }
    for (a, b, texto) in setas {
        let texto = if texto.is_empty() {
            String::new()
        } else {
            t(&format!("mod-{texto}"))
        };
        d.ligar(ids[a], ids[b], &texto);
    }
    d
}

fn sem_raia(p: &[Passo]) -> Vec<(Passo, usize)> {
    p.iter().map(|p| (*p, 0)).collect()
}

fn basico(t: Traduz<'_>) -> Documento {
    use Simbolo::*;
    montar(
        Tipo::Basico,
        t,
        &[],
        &sem_raia(&[
            ("inicio", Inicio),
            ("receber", Dados),
            ("estoque", Decisao),
            ("separar", Processo),
            ("comprar", Processo),
            ("nota", Documento),
            ("fim", Fim),
        ]),
        &[
            ("inicio", "receber", ""),
            ("receber", "estoque", ""),
            ("estoque", "separar", "sim"),
            ("estoque", "comprar", "nao"),
            ("comprar", "estoque", ""),
            ("separar", "nota", ""),
            ("nota", "fim", ""),
        ],
    )
}

fn blocos(t: Traduz<'_>) -> Documento {
    let nomes = [
        "madeira",
        "cortar",
        "lixar",
        "ferragens",
        "montar",
        "embalar",
        "expedir",
    ];
    montar(
        Tipo::Blocos,
        t,
        &[],
        &nomes.map(|n| ((n, Simbolo::Processo), 0)),
        &[
            ("madeira", "cortar", ""),
            ("cortar", "lixar", ""),
            ("lixar", "montar", ""),
            ("ferragens", "montar", ""),
            ("montar", "embalar", ""),
            ("embalar", "expedir", ""),
        ],
    )
}

fn industrial(t: Traduz<'_>) -> Documento {
    use Simbolo::*;
    let passos: [(Passo, Option<f64>, Option<f64>); 10] = [
        (("inicio", Inicio), None, None),
        (("almox", Armazenagem), None, None),
        (("levar", Transporte), Some(4.0), Some(35.0)),
        (("cortar", Operacao), Some(6.0), None),
        (("fila", Espera), Some(12.0), None),
        (("usinar", Operacao), Some(15.0), None),
        (("medir", Inspecao), Some(3.0), None),
        (("expedir", Transporte), Some(5.0), Some(48.0)),
        (("embalar", Operacao), Some(4.5), None),
        (("fim", Fim), None, None),
    ];
    let formas: Vec<Passo> = passos.iter().map(|p| p.0).collect();
    let setas: Vec<Seta> = passos
        .windows(2)
        .map(|p| (p[0].0.0, p[1].0.0, ""))
        .collect();
    let mut d = montar(Tipo::Industrial, t, &[], &sem_raia(&formas), &setas);
    for (f, (_, tempo, dist)) in d.formas.iter_mut().zip(passos) {
        (f.tempo, f.distancia) = (tempo, dist);
        forma::ajustar(f);
    }
    d.estudo.produto = t("mod-industrial-produto");
    d.estudo.setor = t("mod-industrial-setor");
    for (i, k) in [(2, "obs_levar"), (4, "obs_fila")] {
        d.formas[i].obs = t(&format!("mod-industrial-{k}"));
    }
    for i in [1, 2] {
        d.formas[i].quantidade = t("mod-industrial-lote");
    }
    d
}

/// O modelo industrial com o método proposto: a serra mais perto, sem a fila do torno e com a
/// medida feita ali mesmo.
pub fn industrial_proposto(t: Traduz<'_>) -> Documento {
    let mut d = modelo(Tipo::Industrial, t);
    d.estudo.metodo = Metodo::Proposto;
    let fila = d.formas[4].id;
    let (antes, depois) = (d.formas[3].id, d.formas[5].id);
    d.formas.retain(|f| f.id != fila);
    d.ligacoes.retain(|l| l.de != fila && l.para != fila);
    d.ligar(antes, depois, "");
    // As setas na ordem dos passos, como no modelo de onde ele veio.
    d.ligacoes.sort_by_key(|l| l.de);
    (d.formas[2].tempo, d.formas[2].distancia) = (Some(1.0), Some(8.0));
    d.formas[2].obs = t("mod-industrial-obs_perto");
    d.formas[5].tempo = Some(1.5);
    d.formas[5].obs = t("mod-industrial-obs_medir");
    d.formas.iter_mut().for_each(forma::ajustar);
    arrumar::arrumar(&mut d);
    d
}

fn raias(t: Traduz<'_>) -> Documento {
    use Simbolo::*;
    montar(
        Tipo::Raias,
        t,
        &["cliente", "vendas", "producao", "expedicao"],
        &[
            (("inicio", Inicio), 0),
            (("pedido", Documento), 0),
            (("analisar", Processo), 1),
            (("prazo", Decisao), 1),
            (("negociar", Processo), 1),
            (("programar", Processo), 2),
            (("produzir", Processo), 2),
            (("entregar", Processo), 3),
            (("fim", Fim), 0),
        ],
        &[
            ("inicio", "pedido", ""),
            ("pedido", "analisar", ""),
            ("analisar", "prazo", ""),
            ("prazo", "programar", "sim"),
            ("prazo", "negociar", "nao"),
            ("negociar", "analisar", ""),
            ("programar", "produzir", ""),
            ("produzir", "entregar", ""),
            ("entregar", "fim", ""),
        ],
    )
}

fn negocio(t: Traduz<'_>) -> Documento {
    use Simbolo::*;
    montar(
        Tipo::Negocio,
        t,
        &[],
        &sem_raia(&[
            ("inicio", EventoInicio),
            ("avaliar", Tarefa),
            ("aprovado", DesvioExclusivo),
            ("_abre", DesvioParalelo),
            ("comprar", Subprocesso),
            ("reservar", Tarefa),
            ("_junta", DesvioParalelo),
            ("chegou", EventoMeio),
            ("pagar", Tarefa),
            ("fim", EventoFim),
            ("avisar", Tarefa),
            ("recusado", EventoFim),
        ]),
        &[
            ("inicio", "avaliar", ""),
            ("avaliar", "aprovado", ""),
            ("aprovado", "_abre", "sim"),
            ("aprovado", "avisar", "nao"),
            ("avisar", "recusado", ""),
            ("_abre", "comprar", ""),
            ("_abre", "reservar", ""),
            ("comprar", "_junta", ""),
            ("reservar", "_junta", ""),
            ("_junta", "chegou", ""),
            ("chegou", "pagar", ""),
            ("pagar", "fim", ""),
        ],
    )
}

fn sipoc(t: Traduz<'_>) -> Documento {
    use Simbolo::*;
    montar(
        Tipo::Sipoc,
        t,
        &[],
        &sem_raia(&[
            ("moinho", Fornecedor),
            ("laticinio", Fornecedor),
            ("farinha", Entrada),
            ("queijo", Entrada),
            ("pedido", Etapa),
            ("montar", Etapa),
            ("assar", Etapa),
            ("embalar", Etapa),
            ("entregar", Etapa),
            ("pizza", Saida),
            ("nota", Saida),
            ("cliente", Cliente),
            ("caixa", Cliente),
        ]),
        &[
            ("moinho", "farinha", ""),
            ("laticinio", "queijo", ""),
            ("farinha", "pedido", ""),
            ("queijo", "montar", ""),
            ("pedido", "montar", ""),
            ("montar", "assar", ""),
            ("assar", "embalar", ""),
            ("embalar", "entregar", ""),
            ("embalar", "nota", ""),
            ("entregar", "pizza", ""),
            ("pizza", "cliente", ""),
            ("nota", "caixa", ""),
        ],
    )
}
