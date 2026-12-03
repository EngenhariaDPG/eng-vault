// Preferências deste computador (tema e responsável), guardadas no navegador da janela.
// O acesso ao storage pode falhar (modo restrito): nesse caso vale o padrão e nada quebra.

function ler(chave: string): string | null {
  try {
    return localStorage.getItem(chave);
  } catch {
    return null;
  }
}

function gravar(chave: string, valor: string) {
  try {
    localStorage.setItem(chave, valor);
  } catch {
    /* sem storage: a preferência vale só nesta sessão */
  }
}

/** `true` = grafite (padrão); `false` = claro "papel". */
export function temaEscuroSalvo(): boolean {
  return ler('engvault-tema') !== 'claro';
}

/** Guarda o tema escolhido. */
export function salvarTema(escuro: boolean) {
  gravar('engvault-tema', escuro ? 'escuro' : 'claro');
}

/** Nome/iniciais de quem registra alterações neste computador. */
export function autorSalvo(): string {
  return ler('engvault-autor') ?? '';
}

/** Guarda o responsável. */
export function salvarAutor(autor: string) {
  gravar('engvault-autor', autor);
}
