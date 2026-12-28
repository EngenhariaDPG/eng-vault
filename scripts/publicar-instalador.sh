#!/usr/bin/env bash
# Publica o instalador mais novo no ramo `instaladores` do GitHub. O ramo tem sempre UM commit só, com:
# - o instalador, de nome fixo (o link do README não muda de uma versão para outra);
# - o versoes.json, que o Eng Launcher lê (o fluxo "Atualizar o catálogo" do eng_luncher passa a cada 30 min):
#   assim uma versão nova chega ao launcher sem mexer no eng_luncher e sem instalar launcher novo;
# - o VERSOES.md e o fluxo do GitHub Actions que copia o instalador para a área de Releases (a sessão do
#   Claude não pode criar Releases; o fluxo pode, com a permissão do próprio repositório).
# Trocar o instalador não acumula megabytes no histórico do `main`.
#
# Uso: scripts/publicar-instalador.sh "<caminho do ..._x.y.z_x64-setup.exe>"
set -euo pipefail

# --- o que muda de um programa para outro -------------------------------------------------------------------
NOME="EngVault"            # nome do programa, só para as mensagens
IDENT="eng-vault"          # id do programa no catálogo do Eng Launcher (catalogo/programas.json do eng_luncher)
ARQUIVO="EngVault-setup.exe"      # nome fixo do instalador no ramo
REPO="EngenhariaDPG/eng-vault"
# -------------------------------------------------------------------------------------------------------------

SETUP=$1
# a versão sai do nome que o Tauri dá ao instalador: "<Produto>_1.3.0_x64-setup.exe"
VERSAO=$(basename "$SETUP" | sed -E 's/.*_([0-9]+\.[0-9]+\.[0-9]+)_x64-setup\.exe/\1/')
[[ "$VERSAO" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "não achei a versão no nome: $SETUP" >&2; exit 1; }
AQUI=$(cd "$(dirname "$0")" && pwd)
ORIGEM=$(git -C "$AQUI/.." remote get-url origin)
D=$(mktemp -d)
cp "$SETUP" "$D/$ARQUIVO"
SHA=$(sha256sum "$D/$ARQUIVO" | cut -d' ' -f1)
TAMANHO=$(stat -c %s "$D/$ARQUIVO")

cat > "$D/VERSOES.md" <<TXT
# $NOME — instalador mais recente

| Versão | Arquivo | SHA-256 |
| --- | --- | --- |
| $VERSAO | $ARQUIVO | \`$SHA\` |

Publicado em $(date +%d/%m/%Y). O que mudou: \`CHANGELOG.md\` no ramo \`main\`.
TXT

# formato 1 do versoes.json (o mesmo do ENG-CLAUDE; conferido por ferramentas/fontes.py no eng_luncher)
cat > "$D/versoes.json" <<JSON
{
  "formato": 1,
  "publicado_em": "$(date +%F)",
  "programas": {
    "$IDENT": {
      "versao": "$VERSAO",
      "arquivo": "$ARQUIVO",
      "sha256": "$SHA",
      "tamanho": $TAMANHO,
      "url": "https://raw.githubusercontent.com/$REPO/instaladores/$ARQUIVO"
    }
  }
}
JSON

mkdir -p "$D/.github/workflows"
cp "$AQUI/release-instaladores.yml" "$D/.github/workflows/release-instaladores.yml"
cd "$D"
git init -q -b instaladores
git add -A
git -c user.name="Claude" -c user.email="noreply@anthropic.com" commit -qm "Instalador: $NOME $VERSAO"
# refs/heads explícito: a Release cria uma tag (v$VERSAO), e o nome do ramo não pode ser confundido com ela
git -c protocol.version=1 push -q --force "$ORIGEM" instaladores:refs/heads/instaladores || { echo "o push falhou" >&2; exit 1; }
echo "publicado: $NOME $VERSAO ($SHA)"
rm -rf "$D"
