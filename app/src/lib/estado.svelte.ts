// Estado compartilhado pelas telas: o projeto aberto e quem está registrando.
// Um objeto `$state` só; as telas leem e as ações abaixo trocam o projeto inteiro (que sempre vem
// recarregado do disco pelo Rust).
import { api } from './api';
import { autorSalvo, salvarAutor } from './preferencias';
import { toast } from './toast.svelte';
import type { Projeto } from './tipos';

export const app = $state({
  /** projeto aberto (`null` = tela de início) */
  projeto: null as Projeto | null,
  /** nome/iniciais de quem registra (guardado neste computador) */
  autor: autorSalvo(),
  /** versão do programa (rodapé) */
  versao: '',
});

/** Troca o responsável e guarda a escolha. */
export function definirAutor(autor: string) {
  app.autor = autor;
  salvarAutor(autor.trim());
}

/** Abre um projeto pela pasta. Devolve `true` se abriu. */
export async function abrir(pasta: string): Promise<boolean> {
  try {
    app.projeto = await api.abrirProjeto(pasta);
    return true;
  } catch (e) {
    toast.erro((e as Error).message);
    return false;
  }
}

/** Relê o projeto do disco (pega o que o Drive sincronizou). */
export async function recarregar(avisar = true) {
  if (!app.projeto) return;
  try {
    app.projeto = await api.abrirProjeto(app.projeto.raiz);
    if (avisar) toast.info('Dados atualizados a partir da pasta do projeto.');
  } catch (e) {
    toast.erro((e as Error).message);
  }
}

/** Fecha o projeto e volta à tela de início. */
export function fechar() {
  app.projeto = null;
}
