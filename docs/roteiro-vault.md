# Roteiro: funções do Autodesk Vault no EngVault

Objetivo (Denys, 04/12/2026): ter no EngVault as funções do Autodesk Vault, **aos poucos**.

Tudo continua no mesmo modelo: uma pasta (local ou no Google Drive for desktop), eventos JSON
imutáveis e conteúdo endereçado por SHA-256 — sem servidor nem banco compartilhado. Onde o Vault
depende de servidor (trava rígida, replicação), o EngVault faz o equivalente possível com eventos e
deixa a diferença escrita abaixo.

Vocabulário igual ao do Vault:

| Vault | EngVault | O que é |
|---|---|---|
| Version | **versão** (`v1`, `v2`…) | cada arquivo registrado; histórico interno |
| Revision | **revisão** (`Rev. 0`, `Rev. 1`…) | emissão formal; só muda ao liberar |
| Check out / Check in | **reservar** / **registrar alteração** | quem está editando |
| Lifecycle state | **estado** | Em trabalho → Em revisão → Liberado → Obsoleto |

## Etapa 1 — Reserva, ciclo de vida e revisão formal ✅ (0.3)

- Reservar um arquivo para editar (exporta a versão e marca "em edição por DPG, no computador X").
  Registrar a alteração devolve a reserva. Cancelar a reserva; liberar a de outra pessoa só
  forçando, e isso fica registrado.
- Diferença do Vault: sem servidor não existe trava rígida. Dois computadores offline podem
  reservar ao mesmo tempo; quando o Drive sincroniza, o arquivo aparece com **reserva em conflito**.
- Estados: Em trabalho, Em revisão, Liberado, Obsoleto, com transições controladas.
- Só "Em trabalho" aceita versão nova. Liberado/Obsoleto ficam travados até "Abrir nova revisão".
- Liberar dá a revisão formal (Rev. 0, Rev. 1…) à versão atual.
- Arquivo reservado não muda de estado (devolva a reserva antes), como no Vault.

## Etapa 2 — Propriedades, codificação e lista mestra ✅ (0.4)

- Código do documento automático (ex.: `DPG-RIG-0012`), gerado uma vez e fixo. Modelo configurável
  por projeto com `{PREFIXO}`, `{TIPO}`, `{ANO}`, `{SEQ}`/`{SEQ:n}`; sequência por tipo (e ano).
- Propriedades: título, tipo, disciplina, cliente, obra, ART e propriedades livres. Travadas fora
  de Em trabalho, exceto no primeiro preenchimento (para cadastrar documentos antigos).
- Tipos de documento editáveis; tipo em uso não pode ser removido.
- Padrão da revisão formal por projeto: 0, 1, 2… ou A, B, C… (o histórico não é reescrito).
- Busca avançada (texto sem acento, tipo, estado, cliente, obra, reservados por mim, obsoletos) e
  buscas salvas neste computador.
- Lista mestra em PDF (A4 deitado, gerador do Eng ERP) e planilha `.xlsx` com filtros.
- Diferença do Vault: códigos gerados ao mesmo tempo em computadores offline podem repetir; o
  documento aparece com **código repetido** para correção.
- Fica para depois: "letras antes da emissão" (A, B na fase de comentários e 0 na emissão).

## Etapa 3 — Pastas, categorias e regras ✅ (0.5)

- Pastas lógicas na árvore à esquerda: criar, renomear (leva subpastas e documentos), remover
  (só vazia); mover documentos pelo botão ou arrastando para a pasta. O conteúdo não sai de
  `objects/`: só a organização muda.
- Categorias (os tipos de documento) com regras próprias: ciclo de vida **Simples** (libera
  direto), **Com revisão** (passa por Em revisão antes de liberar) ou **Sem ciclo** (só versões);
  modelo de código e padrão de revisão próprios (vazio = os do projeto).
- Arquivo: documentos Obsoletos podem ser arquivados — saem da lista do dia a dia e da lista
  mestra, mas ficam com todo o histórico no nó "Arquivo".
- Diferença do Vault: sem trava de pasta; mudanças offline concorrentes seguem a ordem de data.
- "Onde é usado" passou para a etapa 4 (depende das referências entre arquivos).

## Etapa 4 — Referências entre arquivos (e "onde é usado")

- Ler referências de DWG (xrefs, imagens), DXF e montagens (STEP/Inventor quando possível).
- Registrar a montagem junto com as peças ("Pack and Go" ao exportar).
- Copiar projeto ("Copy Design") renomeando e mantendo vínculos.

## Etapa 5 — Ordens de alteração (ECO)

- Pedido de alteração → análise → aprovação → implementação, com arquivos afetados.
- Liberar só com ordem aprovada (opcional por categoria). Ligação com o Kaizen.
- Revisor obrigatório para Em revisão → Liberado (quando houver mais de uma pessoa).

## Etapa 6 — Publicação na liberação ("job processor")

- Ao liberar: guardar PDF (e DXF/STEP quando houver) junto da revisão, com carimbo de revisão.
- Conversão por programas instalados (ODA File Converter, LibreOffice, Inkscape), sem nuvem.

## Etapa 7 — Itens e lista de materiais (BOM)

- Itens com número, descrição, material, ligados aos desenhos; BOM por montagem; exportar.

## Etapa 8 — Integração com CAD

- Suplemento do AutoCAD (e depois de outros) para reservar/registrar sem sair do programa.

## Etapa 9 — Administração

- Cópia de segurança e conferência de integridade do projeto inteiro.
- Relatórios (quem alterou o quê, por período).
