//! Gera uma lista mestra de exemplo (PDF e planilha) para conferir o visual sem abrir o programa:
//!
//! ```text
//! cargo run -p engvault-nucleo --example lista_mestra -- <pasta de saída>
//! ```
//!
//! Monta um projeto temporário com alguns documentos (códigos, estados e revisões variados).

use engvault_nucleo::{
    ciclo::{mudar_estado, Estado},
    lista_mestra::{self, Filtro},
    projeto::{add_artifact, add_revision, initialize_project, open_project},
    propriedades::{salvar, Propriedades},
};
use std::{fs, path::PathBuf};

fn main() -> anyhow::Result<()> {
    let saida = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".into()));
    let t = tempfile::tempdir()?;
    let root = t.path().join("Unique Sabiá");
    initialize_project(&root, "Unique Sabiá — Plano de rigging")?;
    // (arquivo, tipo, título, liberações)
    let docs = [
        (
            "Plano_de_Rigging.pdf",
            "RIG",
            "Plano de rigging — içamento da torre de 42 m com guindaste 70 t",
            2,
        ),
        (
            "Memorial_Patolamento.xlsx",
            "MEM",
            "Memorial de patolamento do guindaste",
            1,
        ),
        (
            "Layout_Canteiro.dwg",
            "DES",
            "Layout do canteiro e posição do guindaste",
            0,
        ),
        (
            "Detalhe_Sapata.dwg",
            "DES",
            "Detalhe das sapatas e dormentes",
            1,
        ),
        ("ART_Rigging.pdf", "ART", "ART do plano de rigging", 1),
        (
            "Laudo_Cabos.pdf",
            "LAU",
            "Laudo de inspeção de cabos e acessórios",
            0,
        ),
    ];
    for (i, (nome, tipo, titulo, liberacoes)) in docs.iter().enumerate() {
        let arq = t.path().join(nome);
        fs::write(&arq, format!("{nome} v1"))?;
        let id = add_artifact(&root, &arq, "DPG", "Primeira versão")?.artifact_id;
        let props = Propriedades {
            titulo: (*titulo).into(),
            tipo: (*tipo).into(),
            cliente: "INC Empreendimentos".into(),
            obra: "Unique Sabiá".into(),
            disciplina: "Mecânica".into(),
            art: "MG20260123456".into(),
            ..Default::default()
        };
        salvar(&root, id, props, true, "DPG", "")?;
        for k in 0..*liberacoes {
            if k > 0 {
                mudar_estado(
                    &root,
                    id,
                    Estado::EmTrabalho,
                    "DPG",
                    "Comentários do cliente",
                )?;
                fs::write(&arq, format!("{nome} v{}", k + 2))?;
                add_revision(&root, id, None, &arq, "DPG", "Ajustes")?;
            }
            mudar_estado(&root, id, Estado::Liberado, "DPG", "Emitido")?;
        }
        if i == 5 {
            mudar_estado(&root, id, Estado::EmRevisao, "DPG", "Conferência")?;
        }
    }
    let p = open_project(&root)?;
    let filtro = Filtro::default();
    fs::write(
        saida.join("lista-mestra-exemplo.pdf"),
        lista_mestra::pdf(&p, &filtro, "DPG")?,
    )?;
    fs::write(
        saida.join("lista-mestra-exemplo.xlsx"),
        lista_mestra::xlsx(&p, &filtro)?,
    )?;
    println!("Gravado em {}", saida.display());
    Ok(())
}
