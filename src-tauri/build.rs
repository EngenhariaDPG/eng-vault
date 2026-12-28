//! Gera o contexto do Tauri (ícones, permissões, `tauri.conf.json`) na compilação.
fn main() {
    tauri_build::build()
}
