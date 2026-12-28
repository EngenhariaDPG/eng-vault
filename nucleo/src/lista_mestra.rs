//! Lista mestra de documentos (etapa 2 do `docs/roteiro-vault.md`): uma linha por documento com
//! código, título, tipo, revisão formal, estado, data da liberação e versão — em PDF (para mandar
//! ao cliente ou anexar à documentação) ou em planilha `.xlsx` (para filtrar e conferir).

use crate::{
    ciclo::{self, Estado},
    config, pastas,
    pdf::{self, Cor, Fonte, Pdf},
    projeto::LoadedProject,
    propriedades, reserva,
};
use anyhow::{anyhow, Result};
use chrono::{DateTime, Local, Utc};
use rust_xlsxwriter::{Format, FormatBorder, Workbook};
use serde::Serialize;
use uuid::Uuid;

/// Uma linha da lista mestra.
#[derive(Debug, Clone, Serialize)]
pub struct Linha {
    /// Código do documento (vazio se ainda não tem).
    pub codigo: String,
    /// Título (ou o nome do arquivo, se não tem título).
    pub titulo: String,
    /// Nome do arquivo na versão atual.
    pub arquivo: String,
    /// Tipo por extenso.
    pub tipo: String,
    /// Disciplina.
    pub disciplina: String,
    /// Cliente.
    pub cliente: String,
    /// Obra.
    pub obra: String,
    /// ART.
    pub art: String,
    /// Revisão formal ("Rev. 0") ou "—".
    pub revisao: String,
    /// Estado por extenso.
    pub estado: String,
    /// Data da última liberação (UTC), se houver.
    pub liberado_em: Option<DateTime<Utc>>,
    /// Versão atual ("v3").
    pub versao: String,
    /// Quem está com o arquivo reservado (vazio = ninguém).
    pub reservado_por: String,
    /// Pasta do documento (vazio = raiz).
    pub pasta: String,
}

/// O que entra na lista.
#[derive(Debug, Clone, Default)]
pub struct Filtro {
    /// Só estes artefatos (a busca da tela); `None` = todos.
    pub ids: Option<Vec<Uuid>>,
    /// Incluir os obsoletos (e os arquivados, que são sempre obsoletos).
    pub incluir_obsoletos: bool,
}

/// Monta as linhas, em ordem de código (os sem código no fim, por nome).
pub fn linhas(p: &LoadedProject, filtro: &Filtro) -> Vec<Linha> {
    let cfg = config::atual(&p.configuration);
    let org = pastas::organizacao(&p.folders);
    let mut v: Vec<Linha> = p
        .artifacts
        .iter()
        .filter(|a| filtro.ids.as_ref().is_none_or(|ids| ids.contains(&a.id)))
        .filter_map(|a| {
            let c = ciclo::ciclo_de(&p.lifecycle, a.id);
            let arquivado = org.arquivados.contains(&a.id);
            if (c.estado == Estado::Obsoleto || arquivado) && !filtro.incluir_obsoletos {
                return None;
            }
            let props = propriedades::atuais(&p.properties, a.id).0;
            let liberacao = c
                .historico
                .iter()
                .rev()
                .find(|e| e.para == Estado::Liberado);
            Some(Linha {
                codigo: props.codigo.unwrap_or_default(),
                titulo: if props.titulo.is_empty() {
                    a.file_name.clone()
                } else {
                    props.titulo
                },
                arquivo: a.file_name.clone(),
                tipo: if props.tipo.is_empty() {
                    String::new()
                } else {
                    cfg.nome_do_tipo(&props.tipo)
                },
                disciplina: props.disciplina,
                cliente: props.cliente,
                obra: props.obra,
                art: props.art,
                revisao: c
                    .revisao_formal
                    .map(|r| format!("Rev. {r}"))
                    .unwrap_or_else(|| "—".into()),
                estado: c.estado.rotulo().into(),
                liberado_em: liberacao.map(|e| e.created_at),
                versao: a
                    .latest()
                    .map(|v| format!("v{}", v.revision_number))
                    .unwrap_or_default(),
                reservado_por: reserva::ativas(&p.reservations, a.id)
                    .iter()
                    .map(|r| r.autor.clone())
                    .collect::<Vec<_>>()
                    .join(", "),
                pasta: org.pasta_de(a.id).to_owned(),
            })
        })
        .collect();
    v.sort_by(|a, b| {
        (a.codigo.is_empty(), &a.codigo, a.titulo.to_lowercase()).cmp(&(
            b.codigo.is_empty(),
            &b.codigo,
            b.titulo.to_lowercase(),
        ))
    });
    v
}

/// Data local curta ("04/12/2026").
fn data_local(d: &DateTime<Utc>) -> String {
    d.with_timezone(&Local).format("%d/%m/%Y").to_string()
}

/// A lista em PDF (A4 deitado), com cabeçalho repetido em cada página.
pub fn pdf(p: &LoadedProject, filtro: &Filtro, autor: &str) -> Result<Vec<u8>> {
    let linhas = linhas(p, filtro);
    let tinta = Cor::hex(0x1f2328);
    let cinza = Cor::hex(0x6b7280);
    let cobre = Cor::hex(0xa5571a);
    let fundo_cab = Cor::hex(0xf1ede6);
    let regua = Cor::hex(0xddd7cd);
    // colunas: título, largura (soma = área útil de 769 pt)
    const COLS: [(&str, f32); 8] = [
        ("Código", 96.0),
        ("Título", 222.0),
        ("Tipo", 92.0),
        ("Revisão", 44.0),
        ("Estado", 64.0),
        ("Liberado em", 62.0),
        ("Versão", 38.0),
        ("Cliente / obra", 151.0),
    ];
    let agora = Local::now();
    let mut d = Pdf::novo();
    d.rodape = Some(format!(
        "EngVault — {} — gerada em {} por {}",
        p.info.name,
        agora.format("%d/%m/%Y %H:%M"),
        autor.trim()
    ));
    // título do documento (só na primeira página)
    d.y -= 16.0;
    d.texto(
        pdf::MARGEM,
        d.y,
        "Lista mestra de documentos",
        Fonte::Negrito,
        16.0,
        tinta,
    );
    d.y -= 15.0;
    let sub = format!(
        "{} · {} documento(s){}",
        p.info.name,
        linhas.len(),
        if filtro.incluir_obsoletos {
            " · inclui obsoletos"
        } else {
            ""
        }
    );
    d.texto(pdf::MARGEM, d.y, &sub, Fonte::Normal, 9.5, cinza);
    d.y -= 8.0;
    d.linha(
        (pdf::MARGEM, d.y),
        (pdf::LARGURA - pdf::MARGEM, d.y),
        cobre,
        1.2,
    );
    d.y -= 6.0;

    // cabeçalho da tabela (repetido a cada página nova)
    let cabecalho = |d: &mut Pdf| {
        let altura = 16.0;
        d.y -= altura;
        d.retangulo(
            pdf::MARGEM,
            d.y,
            pdf::LARGURA - 2.0 * pdf::MARGEM,
            altura,
            fundo_cab,
        );
        let mut x = pdf::MARGEM + 4.0;
        for (nome, l) in COLS {
            d.texto(x, d.y + 5.0, nome, Fonte::Negrito, 8.0, tinta);
            x += l;
        }
    };
    cabecalho(&mut d);
    if linhas.is_empty() {
        d.y -= 18.0;
        d.texto(
            pdf::MARGEM + 4.0,
            d.y,
            "Nenhum documento.",
            Fonte::Normal,
            9.0,
            cinza,
        );
    }
    for l in &linhas {
        let altura = 15.0;
        if d.garantir(altura + 2.0) {
            cabecalho(&mut d);
        }
        d.y -= altura;
        let cliente_obra = [l.cliente.as_str(), l.obra.as_str()]
            .iter()
            .filter(|s| !s.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(" / ");
        let valores = [
            (l.codigo.as_str(), Fonte::Negrito),
            (l.titulo.as_str(), Fonte::Normal),
            (l.tipo.as_str(), Fonte::Normal),
            (l.revisao.as_str(), Fonte::Normal),
            (l.estado.as_str(), Fonte::Normal),
            (
                &*l.liberado_em.as_ref().map(data_local).unwrap_or_default(),
                Fonte::Normal,
            ),
            (l.versao.as_str(), Fonte::Normal),
            (cliente_obra.as_str(), Fonte::Normal),
        ];
        let mut x = pdf::MARGEM + 4.0;
        for ((v, f), (_, larg)) in valores.iter().zip(COLS) {
            let t = pdf::cortar(v, *f, 8.5, larg - 8.0);
            d.texto(x, d.y + 4.5, &t, *f, 8.5, tinta);
            x += larg;
        }
        d.linha(
            (pdf::MARGEM, d.y),
            (pdf::LARGURA - pdf::MARGEM, d.y),
            regua,
            0.4,
        );
    }
    d.gravar()
}

/// A lista em planilha `.xlsx`, com filtro automático e a primeira linha da tabela congelada.
pub fn xlsx(p: &LoadedProject, filtro: &Filtro) -> Result<Vec<u8>> {
    let linhas = linhas(p, filtro);
    let erro = |e: rust_xlsxwriter::XlsxError| anyhow!("Não foi possível montar a planilha: {e}");
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Lista mestra").map_err(erro)?;
    let titulo = Format::new().set_bold().set_font_size(14);
    let cab = Format::new()
        .set_bold()
        .set_background_color(0xF1EDE6)
        .set_border_bottom(FormatBorder::Thin);
    let negrito = Format::new().set_bold();
    let data = Format::new().set_num_format("dd/mm/yyyy");

    ws.write_with_format(0, 0, "Lista mestra de documentos", &titulo)
        .map_err(erro)?;
    ws.write(
        1,
        0,
        format!(
            "{} — gerada em {}",
            p.info.name,
            Local::now().format("%d/%m/%Y %H:%M")
        ),
    )
    .map_err(erro)?;
    let colunas: [(&str, f64); 14] = [
        ("Código", 16.0),
        ("Título", 42.0),
        ("Arquivo", 32.0),
        ("Tipo", 20.0),
        ("Disciplina", 14.0),
        ("Cliente", 22.0),
        ("Obra", 22.0),
        ("ART", 16.0),
        ("Revisão", 9.0),
        ("Estado", 13.0),
        ("Liberado em", 12.0),
        ("Versão", 8.0),
        ("Reservado por", 16.0),
        ("Pasta", 24.0),
    ];
    let lin0 = 3u32;
    for (c, (nome, larg)) in colunas.iter().enumerate() {
        ws.write_with_format(lin0, c as u16, *nome, &cab)
            .map_err(erro)?;
        ws.set_column_width(c as u16, *larg).map_err(erro)?;
    }
    for (i, l) in linhas.iter().enumerate() {
        let r = lin0 + 1 + i as u32;
        ws.write_with_format(r, 0, &l.codigo, &negrito)
            .map_err(erro)?;
        let textos = [
            &l.titulo,
            &l.arquivo,
            &l.tipo,
            &l.disciplina,
            &l.cliente,
            &l.obra,
            &l.art,
            &l.revisao,
            &l.estado,
        ];
        for (k, t) in textos.iter().enumerate() {
            ws.write(r, 1 + k as u16, t.as_str()).map_err(erro)?;
        }
        if let Some(dt) = &l.liberado_em {
            let local = dt.with_timezone(&Local).naive_local();
            ws.write_datetime_with_format(r, 10, local, &data)
                .map_err(erro)?;
        }
        ws.write(r, 11, l.versao.as_str()).map_err(erro)?;
        ws.write(r, 12, l.reservado_por.as_str()).map_err(erro)?;
        ws.write(r, 13, l.pasta.as_str()).map_err(erro)?;
    }
    let ultima = lin0 + linhas.len() as u32;
    ws.autofilter(lin0, 0, ultima.max(lin0), (colunas.len() - 1) as u16)
        .map_err(erro)?;
    ws.set_freeze_panes(lin0 + 1, 1).map_err(erro)?;
    wb.save_to_buffer().map_err(erro)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        ciclo::mudar_estado,
        projeto::{add_artifact, initialize_project, open_project},
        propriedades::{salvar, Propriedades},
    };
    use std::fs;

    #[test]
    fn lista_em_pdf_e_xlsx() -> Result<()> {
        let t = tempfile::tempdir()?;
        let root = t.path().join("p");
        initialize_project(&root, "Unique Sabiá")?;
        let mut ids = Vec::new();
        for (i, (nome, tipo)) in [
            ("plano.pdf", "RIG"),
            ("memorial.xlsx", "MEM"),
            ("velho.dwg", "DES"),
        ]
        .iter()
        .enumerate()
        {
            let a = t.path().join(nome);
            fs::write(&a, [i as u8])?;
            let id = add_artifact(&root, &a, "DPG", "v1")?.artifact_id;
            let props = Propriedades {
                titulo: format!("Documento {i} — revisão"),
                tipo: (*tipo).into(),
                cliente: "INC".into(),
                ..Default::default()
            };
            salvar(&root, id, props, true, "DPG", "")?;
            ids.push(id);
        }
        mudar_estado(&root, ids[0], Estado::Liberado, "DPG", "Emitido")?;
        mudar_estado(&root, ids[2], Estado::Obsoleto, "DPG", "Substituído")?;
        let p = open_project(&root)?;
        let l = linhas(&p, &Filtro::default());
        assert_eq!(l.len(), 2, "obsoleto fica de fora por padrão");
        assert_eq!(
            (l[0].codigo.as_str(), l[0].revisao.as_str()),
            ("DPG-MEM-0001", "—")
        );
        assert_eq!(
            (l[1].codigo.as_str(), l[1].revisao.as_str()),
            ("DPG-RIG-0001", "Rev. 0")
        );
        let todos = Filtro {
            incluir_obsoletos: true,
            ..Default::default()
        };
        assert_eq!(linhas(&p, &todos).len(), 3);
        let so_um = Filtro {
            ids: Some(vec![ids[1]]),
            ..Default::default()
        };
        assert_eq!(linhas(&p, &so_um).len(), 1);

        let b = pdf(&p, &todos, "DPG")?;
        assert!(b.starts_with(b"%PDF"));
        assert_eq!(lopdf::Document::load_mem(&b)?.get_pages().len(), 1);
        let x = xlsx(&p, &todos)?;
        assert!(x.starts_with(b"PK"), "xlsx é um zip");
        Ok(())
    }
}
