//! Gerador de PDF pequeno, em Rust puro e sem internet — versão enxuta do gerador do Eng ERP
//! (`erp/crates/inspecao-base/src/pdf/mod.rs`), só com o que a lista mestra precisa: texto, linhas,
//! retângulos e rodapé com "Página N de M". Usa o `lopdf` só para montar e gravar o arquivo.
//!
//! - Letras: Helvetica e Helvetica-Bold (todo leitor de PDF tem; o arquivo não embute fonte), na
//!   codificação WinAnsi (cp1252): os acentos do português saem certos.
//! - Página A4 **deitada** (tabelas largas), em pontos (1/72 de polegada), origem embaixo à esquerda.
//!   Quem desenha trabalha com um cursor `y` que desce e pede página nova com [`Pdf::garantir`].

pub mod metricas;

use anyhow::{anyhow, Result};
use lopdf::content::{Content, Operation};
use lopdf::{dictionary, Dictionary, Document, Object, Stream, StringFormat};

/// Largura da página (A4 deitada) em pontos.
pub const LARGURA: f32 = 841.89;
/// Altura da página (A4 deitada) em pontos.
pub const ALTURA: f32 = 595.28;
/// Margem dos quatro lados.
pub const MARGEM: f32 = 36.0;
/// Onde o conteúdo para embaixo (acima do rodapé).
pub const FUNDO: f32 = MARGEM + 30.0;

/// Normal ou negrito.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fonte {
    /// Helvetica.
    Normal,
    /// Helvetica-Bold.
    Negrito,
}

/// Cor RGB de 0 a 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cor(pub f32, pub f32, pub f32);

impl Cor {
    /// A cor de `#rrggbb`.
    pub const fn hex(c: u32) -> Cor {
        Cor(
            ((c >> 16) & 0xff) as f32 / 255.0,
            ((c >> 8) & 0xff) as f32 / 255.0,
            (c & 0xff) as f32 / 255.0,
        )
    }
}

/// Texto em WinAnsi (cp1252); a letra que não existe lá vira "?".
pub fn winansi(texto: &str) -> Vec<u8> {
    // as letras de 0x80 a 0x9F do cp1252 (posição 0 = 0x80; 0 = não usada)
    const ESPECIAIS: [u32; 32] = [
        0x20AC, 0, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039,
        0x0152, 0, 0x017D, 0, 0, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0x02DC,
        0x2122, 0x0161, 0x203A, 0x0153, 0, 0x017E, 0x0178,
    ];
    texto
        .chars()
        .map(|c| {
            let u = c as u32;
            match u {
                0x20..=0x7E | 0xA0..=0xFF => u as u8,
                _ => ESPECIAIS
                    .iter()
                    .position(|&e| e != 0 && e == u)
                    .map(|p| 0x80 + p as u8)
                    .unwrap_or(b'?'),
            }
        })
        .collect()
}

/// Largura do texto em pontos.
pub fn largura(texto: &str, fonte: Fonte, tamanho: f32) -> f32 {
    let tabela = match fonte {
        Fonte::Normal => &metricas::HELVETICA,
        Fonte::Negrito => &metricas::HELVETICA_NEGRITO,
    };
    let milesimos: u32 = winansi(texto)
        .iter()
        .map(|b| u32::from(tabela[usize::from(b.saturating_sub(32))]))
        .sum();
    milesimos as f32 * tamanho / 1000.0
}

/// Corta o texto com "…" para caber em `largura_max` (células de tabela de uma linha).
pub fn cortar(texto: &str, fonte: Fonte, tamanho: f32, largura_max: f32) -> String {
    if largura(texto, fonte, tamanho) <= largura_max {
        return texto.to_owned();
    }
    let mut s: String = texto.to_owned();
    while !s.is_empty() && largura(&format!("{s}…"), fonte, tamanho) > largura_max {
        s.pop();
    }
    format!("{}…", s.trim_end())
}

/// O documento sendo montado: as páginas (lista de operações de cada uma) e o cursor.
pub struct Pdf {
    paginas: Vec<Vec<Operation>>,
    /// Cursor: a altura (de baixo para cima) onde o próximo bloco começa.
    pub y: f32,
    /// Texto do rodapé de todas as páginas (à esquerda).
    pub rodape: Option<String>,
}

impl Default for Pdf {
    fn default() -> Self {
        Self::novo()
    }
}

impl Pdf {
    /// Documento com a primeira página vazia e o cursor no alto.
    pub fn novo() -> Pdf {
        Pdf {
            paginas: vec![Vec::new()],
            y: ALTURA - MARGEM,
            rodape: None,
        }
    }

    /// Quantas páginas já tem.
    pub fn paginas(&self) -> usize {
        self.paginas.len()
    }

    /// Começa uma página nova e põe o cursor no alto.
    pub fn nova_pagina(&mut self) {
        self.paginas.push(Vec::new());
        self.y = ALTURA - MARGEM;
    }

    /// Garante `altura` livre abaixo do cursor; senão, página nova. Devolve `true` se mudou de página.
    pub fn garantir(&mut self, altura: f32) -> bool {
        if self.y - altura < FUNDO {
            self.nova_pagina();
            return true;
        }
        false
    }

    /// Operações da página atual.
    fn ops(&mut self) -> &mut Vec<Operation> {
        self.paginas.last_mut().expect("sempre há uma página")
    }

    /// Escreve uma linha de texto com a base em (`x`, `y`).
    pub fn texto(&mut self, x: f32, y: f32, texto: &str, fonte: Fonte, tamanho: f32, cor: Cor) {
        let nome = if fonte == Fonte::Negrito { "F2" } else { "F1" };
        let ops = vec![
            Operation::new("rg", vec![cor.0.into(), cor.1.into(), cor.2.into()]),
            Operation::new("BT", vec![]),
            Operation::new(
                "Tf",
                vec![Object::Name(nome.as_bytes().to_vec()), tamanho.into()],
            ),
            Operation::new("Td", vec![x.into(), y.into()]),
            Operation::new(
                "Tj",
                vec![Object::String(winansi(texto), StringFormat::Literal)],
            ),
            Operation::new("ET", vec![]),
        ];
        self.ops().extend(ops);
    }

    /// Retângulo cheio com o canto de baixo em (`x`, `y`).
    pub fn retangulo(&mut self, x: f32, y: f32, l: f32, a: f32, cor: Cor) {
        let ops = vec![
            Operation::new("rg", vec![cor.0.into(), cor.1.into(), cor.2.into()]),
            Operation::new("re", vec![x.into(), y.into(), l.into(), a.into()]),
            Operation::new("f", vec![]),
        ];
        self.ops().extend(ops);
    }

    /// Linha reta.
    pub fn linha(&mut self, de: (f32, f32), ate: (f32, f32), cor: Cor, espessura: f32) {
        let ops = vec![
            Operation::new("RG", vec![cor.0.into(), cor.1.into(), cor.2.into()]),
            Operation::new("w", vec![espessura.into()]),
            Operation::new("m", vec![de.0.into(), de.1.into()]),
            Operation::new("l", vec![ate.0.into(), ate.1.into()]),
            Operation::new("S", vec![]),
        ];
        self.ops().extend(ops);
    }

    /// Rodapé de uma página: o texto à esquerda e "Página N de M" à direita.
    fn rodape_da_pagina(&mut self, n: usize, total: usize) {
        let cinza = Cor::hex(0x6b7280);
        self.linha(
            (MARGEM, MARGEM + 18.0),
            (LARGURA - MARGEM, MARGEM + 18.0),
            Cor::hex(0xd1d5db),
            0.5,
        );
        let pagina = format!("Página {n} de {total}");
        let lp = largura(&pagina, Fonte::Normal, 8.0);
        self.texto(
            LARGURA - MARGEM - lp,
            MARGEM + 6.0,
            &pagina,
            Fonte::Normal,
            8.0,
            cinza,
        );
        if let Some(r) = self.rodape.clone() {
            let r = cortar(&r, Fonte::Normal, 7.5, LARGURA - 2.0 * MARGEM - lp - 16.0);
            self.texto(MARGEM, MARGEM + 6.0, &r, Fonte::Normal, 7.5, cinza);
        }
    }

    /// Fecha o documento (rodapé em cada página) e devolve os bytes do PDF.
    pub fn gravar(mut self) -> Result<Vec<u8>> {
        let total = self.paginas.len();
        let corpo = std::mem::take(&mut self.paginas);
        let mut paginas = Vec::with_capacity(total);
        for (k, ops) in corpo.into_iter().enumerate() {
            self.paginas = vec![ops];
            self.rodape_da_pagina(k + 1, total);
            paginas.push(self.paginas.pop().unwrap_or_default());
        }
        montar(paginas)
    }
}

/// Monta o arquivo: as duas fontes num `Resources` comum, uma página por lista de operações.
fn montar(paginas: Vec<Vec<Operation>>) -> Result<Vec<u8>> {
    let erro = |e: lopdf::Error| anyhow!("Não foi possível montar o PDF: {e}");
    let mut doc = Document::with_version("1.5");
    let pai = doc.new_object_id();
    let fonte = |base: &str| dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => base, "Encoding" => "WinAnsiEncoding" };
    let mut fontes = Dictionary::new();
    fontes.set("F1", doc.add_object(fonte("Helvetica")));
    fontes.set("F2", doc.add_object(fonte("Helvetica-Bold")));
    let recursos = doc.add_object(dictionary! { "Font" => fontes });
    let mut filhas: Vec<Object> = Vec::new();
    for ops in paginas {
        let conteudo = Content { operations: ops }.encode().map_err(erro)?;
        let c = doc.add_object(Stream::new(dictionary! {}, conteudo));
        let p = doc.add_object(dictionary! { "Type" => "Page", "Parent" => pai, "Contents" => c });
        filhas.push(p.into());
    }
    let quantas = filhas.len() as i64;
    let caixa: Vec<Object> = vec![0.into(), 0.into(), LARGURA.into(), ALTURA.into()];
    doc.objects.insert(
        pai,
        Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => filhas, "Count" => quantas, "Resources" => recursos, "MediaBox" => caixa }),
    );
    let catalogo = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pai });
    doc.trailer.set("Root", catalogo);
    doc.compress();
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes)
        .map_err(|e| anyhow!("Não foi possível gravar o PDF: {e}"))?;
    Ok(bytes)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn acentos_e_corte() {
        assert_eq!(
            winansi("Revisão – ç"),
            vec![b'R', b'e', b'v', b'i', b's', 0xE3, b'o', b' ', 0x96, b' ', 0xE7]
        );
        let c = cortar(
            "Plano de rigging da obra Unique Sabiá",
            Fonte::Normal,
            9.0,
            60.0,
        );
        assert!(c.ends_with('…') && largura(&c, Fonte::Normal, 9.0) <= 60.0);
    }

    #[test]
    fn gera_pdf_valido() -> Result<()> {
        let mut p = Pdf::novo();
        p.rodape = Some("EngVault".into());
        p.texto(
            MARGEM,
            p.y,
            "Lista mestra",
            Fonte::Negrito,
            14.0,
            Cor::hex(0x111111),
        );
        p.nova_pagina();
        let b = p.gravar()?;
        assert!(b.starts_with(b"%PDF-1.5"));
        assert_eq!(lopdf::Document::load_mem(&b)?.get_pages().len(), 2);
        Ok(())
    }
}
