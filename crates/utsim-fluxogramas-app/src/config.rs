//! A configuração do usuário (`.../UTSim/fluxogramas.json`): a língua e os desenhos recentes e o jeito da mesa.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub idioma: Option<String>,
    pub recentes: Vec<String>,
    /// Os arquivos com o salvamento automático desligado (o padrão é ligado).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sem_automatico: Vec<String>,
    /// A mesa em papel claro.
    pub papel_claro: bool,
    /// Arrastar sem prender na grade.
    pub sem_grade: bool,
}

/// O arquivo de configuração do app.
pub fn arquivo() -> Option<PathBuf> {
    utsim_pasta::config::arquivo("fluxogramas.json")
}

impl Config {
    pub fn ler(arquivo: Option<&PathBuf>) -> Config {
        arquivo
            .map(|a| utsim_pasta::config::ler(a))
            .unwrap_or_default()
    }

    pub fn gravar(&self, arquivo: Option<&PathBuf>) -> Result<(), String> {
        match arquivo {
            Some(a) => utsim_pasta::config::gravar(a, self),
            None => Ok(()),
        }
    }
}
