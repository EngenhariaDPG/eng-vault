//! # engvault-nucleo
//!
//! As regras do EngVault, sem nada de tela: projeto, artefatos, revisões imutáveis e o registro
//! Kaizen/PDCA. A janela (`src-tauri/`) só chama estas funções; os testes rodam sem interface.
//!
//! - [`projeto`]: pasta `ENGVAULT_DATA/`, revisões endereçadas por SHA-256, lista de recentes.
//! - [`kaizen`]: melhorias com histórico só acrescentado e etapas controladas.
//! - [`ciclo`]: estados (Em trabalho, Em revisão, Liberado, Obsoleto) e revisão formal.
//! - [`reserva`]: reserva para edição (check-out/check-in do Autodesk Vault).
//! - [`config`]: configuração do projeto (código, tipos, padrão de revisão).
//! - [`propriedades`]: código automático, título, tipo, cliente, obra, ART.
//! - [`lista_mestra`]: lista mestra de documentos em PDF e planilha.
//! - [`pdf`]: gerador de PDF enxuto (o mesmo do Eng ERP).
//! - [`pastas`]: pastas lógicas, mover documentos e arquivamento dos obsoletos.

#![warn(missing_docs)]

pub mod ciclo;
pub mod config;
pub mod kaizen;
pub mod lista_mestra;
pub mod pastas;
pub mod pdf;
pub mod projeto;
pub mod propriedades;
pub mod reserva;
