# EngVault

Aplicativo desktop local-first, desenvolvido em Rust, para controle de revisões de arquivos de projetos de engenharia. O MVP permite manter projetos locais ou dentro de uma pasta sincronizada pelo Google Drive for desktop.

> **Estado:** protótipo MVP 0.1 em desenvolvimento. Não usar como sistema de liberação de produto, registro legal ou fonte única de dados críticos sem validação e controles adicionais.

## O que já está no MVP

- Criar e abrir pastas de projeto EngVault.
- Registrar arquivos de qualquer formato como artefatos.
- Registrar revisões com responsável e justificativa obrigatórios.
- Preservar cada revisão como conteúdo imutável identificado por SHA-256.
- Exportar uma revisão específica para editar no software de origem.
- Detectar avisos de ramificação simples quando várias alterações partem da mesma revisão-base.
- Registrar melhorias pelo ciclo PDCA, com problema, evidências, linha de base, critério de sucesso, ação, riscos e resultado de verificação.
- Vincular melhorias a artefatos e registrar responsável, etapa, justificativa de cada atualização e histórico imutável.
- Restringir transições de etapa e exigir resultado de verificação para avançar a melhoria para verificação ou incorporação.
- Manter um índice SQLite **local por computador** apenas para a lista de projetos recentes.

## Armazenamento do projeto

Na raiz escolhida será criada a pasta `ENGVAULT_DATA/`:

```text
MeuProjeto/
└── ENGVAULT_DATA/
    ├── project.json
    ├── objects/       # conteúdos endereçados por SHA-256
    ├── events/        # um registro JSON imutável por revisão de arquivo
    └── improvements/  # eventos JSON imutáveis do histórico Kaizen/PDCA
```

O SQLite não é colocado na pasta compartilhada. O estado do projeto usa objetos com nomes derivados do conteúdo e eventos JSON com identificadores únicos, para reduzir sobrescritas quando a pasta é sincronizada. O aplicativo não implementa um cliente da API do Google: no modo compartilhado, o usuário seleciona uma pasta que o Google Drive for desktop já sincroniza. Sem conexão, os arquivos e eventos novos ficam na pasta local e aguardam a sincronização do Drive.

### Fluxo de uso atual

1. Criar projeto numa pasta local ou dentro da pasta sincronizada pelo Drive.
2. Informar responsável e justificativa.
3. Adicionar um arquivo como artefato, ou criar uma nova revisão de um artefato existente.
4. Abrir/exportar uma revisão para o CAD, planilha, editor LaTeX ou ferramenta de origem.
5. Após a edição, registrar o arquivo resultante como uma nova revisão.

A versão-base de cada evento é registrada. Em caso de trabalho offline concorrente, o histórico conserva eventos separados, mas a resolução de conflitos ainda é manual. Não há mesclagem binária de arquivos CAD, planilhas ou documentos.

## Kaizen e melhoria contínua

Kaizen orienta tanto a evolução do EngVault quanto o módulo de melhorias disponível na aba **Kaizen / PDCA**. Os registros podem ser ligados a artefatos e avançam por etapas controladas; cada salvamento acrescenta um evento, sem apagar estados anteriores. A função apoia rastreabilidade e verificação, mas não substitui aprovação formal ou revisão técnica exigida pelo escritório. Os princípios e limites estão em [`docs/kaizen.md`](docs/kaizen.md).

## Princípios de qualidade e normas

O desenho busca apoiar boas práticas relacionadas a identificação, preservação, revisão e rastreabilidade de informação documentada, em linha com princípios de gestão da qualidade associados à ISO 9001. A ISO 10007 poderá ser avaliada como referência para gestão de configuração. A aplicabilidade, edição vigente e normas técnicas específicas precisam ser determinadas por disciplina, contrato, jurisdição e uso pretendido.

**O EngVault não é certificado pela ISO 9001 e este protótipo não garante conformidade de um sistema de gestão, projeto ou produto.** O conteúdo integral de normas técnicas não deve ser copiado para este repositório; devem ser mantidas referências e evidências/licenças apropriadas.

## Compilar

Requer Rust estável e dependências de compilação da biblioteca gráfica da plataforma.

```bash
cargo run
cargo test
cargo build --release
```

O executável Windows x64 do MVP foi compilado por alvo cruzado com `x86_64-pc-windows-gnu`; para reproduzir esse build em Linux, instale o alvo Rust e o MinGW correspondente e execute `cargo build --release --target x86_64-pc-windows-gnu`. O instalador e a assinatura digital ainda não foram configurados. O executável deve ser validado em uma máquina Windows antes de uso operacional.

## Próximas decisões e etapas

- Testar fluxo e modelo de dados com arquivos CAD, planilhas, LaTeX e imagens reais.
- Incluir requisitos, relações entre artefatos, revisão/aprovação e baselines de configuração.
- Definir papéis, permissões, retenção, backup e política de recuperação.
- Avaliar proteção contra renomeação de conflitos feita pelo cliente de sincronização do Drive e arquivos em nuvem sob demanda.
- Adicionar comparação de formatos apenas após escolher CAD e ferramentas prioritárias.
- Criar testes automatizados, instalador Windows, assinatura e rotina de atualização.
