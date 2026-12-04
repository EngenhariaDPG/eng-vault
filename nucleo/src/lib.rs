//! # engvault-nucleo
//!
//! As regras do EngVault, sem nada de tela: projeto, artefatos, revisões imutáveis e o registro
//! Kaizen/PDCA. A janela (`src-tauri/`) só chama estas funções; os testes rodam sem interface.
//!
//! - [`projeto`]: pasta `ENGVAULT_DATA/`, revisões endereçadas por SHA-256, lista de recentes.
//! - [`kaizen`]: melhorias com histórico só acrescentado e etapas controladas.
//! - [`ciclo`]: estados (Em trabalho, Em revisão, Liberado, Obsoleto) e revisão formal.
//! - [`reserva`]: reserva para edição (check-out/check-in do Autodesk Vault).

#![warn(missing_docs)]

pub mod ciclo;
pub mod kaizen;
pub mod projeto;
pub mod reserva;
