# EngVault

Aplicativo desktop local-first, desenvolvido em Rust, para controle de revisões de arquivos de projetos de engenharia. O MVP permite manter projetos locais ou dentro de uma pasta sincronizada pelo Google Drive for desktop.

> **Estado:** protótipo MVP 0.5 em desenvolvimento. Funções do Autodesk Vault entram aos poucos — ver [`docs/roteiro-vault.md`](docs/roteiro-vault.md). Não usar como sistema de liberação de produto, registro legal ou fonte única de dados críticos sem validação e controles adicionais.

## Download

**Versão 0.5.0** — [instalador para Windows](https://raw.githubusercontent.com/EngenhariaDPG/eng-vault/instaladores/EngVault-setup.exe)
(`EngVault-setup.exe`, ~3,5 MB, instala só para o usuário, sem precisar de administrador). Também na
[página de Releases](https://github.com/EngenhariaDPG/eng-vault/releases/latest) e no **Eng Launcher**, que avisa
das versões novas sozinho.

> O instalador ainda não é assinado digitalmente: o Windows mostra "O Windows protegeu o computador".
> Clique em **Mais informações → Executar assim mesmo**.

Publicar uma versão nova: gerar o instalador (ver "Instalador Windows" abaixo) e rodar
`scripts/publicar-instalador.sh target/x86_64-pc-windows-gnu/release/bundle/nsis/EngVault_<versão>_x64-setup.exe`.
O ramo `instaladores` recebe o instalador e o `versoes.json`; em até 30 minutos o Eng Launcher mostra "Atualizar".

## Interface

Desde a 0.2 o EngVault usa o mesmo visual da suíte Eng (Eng CRM / Eng ERP): Tauri 2 + Svelte 5 +
Tailwind 4, fonte IBM Plex, tema grafite (padrão) e claro "papel", barra superior com menu, faixa de
ferramentas e rodapé com atalhos. A cor de destaque é **âmbar/cobre** (`app/src/tema.css`), para não
confundir com o azul do CRM e o índigo do ERP. Componentes e ícones foram copiados do ENG-CLAUDE
(`app/src/app.css`, `app/src/lib/ui/`); ao mudar um deles lá, copie aqui também.

Atalhos: `Alt+1` artefatos, `Alt+2` Kaizen, `Alt+3` configurações, `N` novo, `F5` atualizar do disco, `Ctrl+Enter` salva no modal.

## Estrutura do código

```text
nucleo/     regras — projeto.rs (versões), ciclo.rs (estados), reserva.rs (check-out), config.rs,
            propriedades.rs (código), pastas.rs (pastas, arquivo), lista_mestra.rs + pdf/ (relatórios),
            kaizen.rs — com os testes
src-tauri/  janela Tauri: comandos que a tela chama (comandos.rs) e o formato da tela (tela.rs)
app/        telas em Svelte (telas/, lib/ui/ copiados do Eng), modo de demonstração em lib/demo.ts
```

## Como no Autodesk Vault (desde a 0.3)

- **Versão** (`v1`, `v2`…) é cada arquivo registrado; **revisão** (`Rev. 0`, `Rev. 1`…) é a emissão formal, dada ao liberar.
- **Reservar** (check-out): exporta a versão atual e mostra aos outros computadores que você está editando. **Registrar alteração** (check-in) devolve a reserva. A reserva de outra pessoa só sai forçando, com justificativa.
- **Estados**: Em trabalho → Em revisão → Liberado → Obsoleto. Só Em trabalho aceita versão nova; Liberado abre "nova revisão" para voltar a editar. Arquivo reservado não muda de estado.
- Sem servidor não há trava rígida: reservas feitas offline ao mesmo tempo aparecem como **conflito** quando o Drive sincroniza.
- **Propriedades e código** (0.4): código automático (`DPG-RIG-0012`), título, tipo, cliente, obra, ART; busca avançada com buscas salvas; **lista mestra** em PDF e planilha. Configurações do projeto em `Alt+3`.

- **Pastas e categorias** (0.5): árvore de pastas lógicas (arraste documentos para mover), categorias com ciclo de vida próprio (simples, com revisão obrigatória ou só versões) e nó **Arquivo** para os obsoletos.

Lista mestra de exemplo sem abrir o programa: `cargo run -p engvault-nucleo --example lista_mestra -- <pasta>`.

## O que já está no MVP

- Criar e abrir pastas de projeto EngVault.
- Registrar arquivos de qualquer formato como artefatos.
- Registrar revisões com responsável e justificativa obrigatórios.
- Preservar cada revisão como conteúdo imutável identificado por SHA-256.
- Exportar uma revisão específica para editar no software de origem.
- Escolher a revisão-base ao registrar uma revisão nova (a versão que foi aberta para editar).
- Ler uma vez só as cópias de conflito que o Google Drive cria (`<id> (1).json`), com aviso.
- Mostrar datas na hora local do computador.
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

Requer Rust estável, Node 22 + pnpm e, no Linux, `libwebkit2gtk-4.1-dev`.

```bash
cargo test -p engvault-nucleo          # testes das regras
pnpm --dir app install
pnpm --dir app dev                     # telas no navegador, modo demonstração (dados de exemplo)
app/node_modules/.bin/tauri dev        # janela de verdade (na raiz do repositório)
app/node_modules/.bin/tauri build      # instalador NSIS
```

Instalador Windows a partir do Linux: `rustup target add x86_64-pc-windows-gnu`, instalar `mingw-w64`
e `nsis`, e rodar `app/node_modules/.bin/tauri build --target x86_64-pc-windows-gnu --bundles nsis`.
O instalador leva o `WebView2Loader.dll` e baixa o WebView2 se o Windows não tiver. Ainda sem
assinatura digital; validar em uma máquina Windows antes de uso operacional.

## Próximas decisões e etapas

- Testar fluxo e modelo de dados com arquivos CAD, planilhas, LaTeX e imagens reais.
- Incluir requisitos, relações entre artefatos, revisão/aprovação e baselines de configuração.
- Definir papéis, permissões, retenção, backup e política de recuperação.
- Avaliar proteção contra renomeação de conflitos feita pelo cliente de sincronização do Drive e arquivos em nuvem sob demanda.
- Adicionar comparação de formatos apenas após escolher CAD e ferramentas prioritárias.
- Criar testes automatizados, instalador Windows, assinatura e rotina de atualização.
