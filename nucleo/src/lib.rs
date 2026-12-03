//! # engvault-nucleo
//!
//! As regras do EngVault, sem nada de tela: projeto, artefatos, revisões imutáveis e o registro
//! Kaizen/PDCA. A janela (`src-tauri/`) só chama estas funções; os testes rodam sem interface.
//!
//! - [`projeto`]: pasta `ENGVAULT_DATA/`, revisões endereçadas por SHA-256, lista de recentes.
//! - [`kaizen`]: melhorias com histórico só acrescentado e etapas controladas.

#![warn(missing_docs)]

pub mod kaizen;
pub mod projeto;
