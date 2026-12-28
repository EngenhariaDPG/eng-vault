//! # EngVault — janela
//!
//! Mostra as telas de `app/` (Svelte, no estilo da suíte Eng) e repassa cada ação ao núcleo
//! (`engvault-nucleo`). Nenhuma regra de negócio fica aqui: este arquivo só abre a janela e
//! registra os comandos de [`comandos`].

// No Windows, a versão de distribuição não abre a janela preta do console junto.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod comandos;
mod tela;

use std::sync::Mutex;

fn main() {
    // O índice local (lista de recentes) é opcional: sem ele o programa abre mesmo assim, e a
    // tela avisa na abertura.
    let (db, falha_db) = match engvault_nucleo::projeto::local_db() {
        Ok(db) => (Some(db), None),
        Err(e) => (None, Some(format!("{e:#}"))),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(comandos::Janela {
            db: Mutex::new(db),
            falha_db,
        })
        .invoke_handler(tauri::generate_handler![
            comandos::estado_inicial,
            comandos::esquecer_recente,
            comandos::escolher_pasta,
            comandos::escolher_arquivo,
            comandos::escolher_destino,
            comandos::criar_projeto,
            comandos::abrir_projeto,
            comandos::adicionar_artefato,
            comandos::adicionar_revisao,
            comandos::exportar_revisao,
            comandos::reservar,
            comandos::cancelar_reserva,
            comandos::mudar_estado,
            comandos::salvar_propriedades,
            comandos::salvar_configuracao,
            comandos::exportar_lista_mestra,
            comandos::criar_pasta,
            comandos::renomear_pasta,
            comandos::remover_pasta,
            comandos::mover_artefatos,
            comandos::arquivar,
            comandos::salvar_melhoria,
        ])
        .run(tauri::generate_context!())
        .expect("falha ao iniciar a janela do EngVault");
}
