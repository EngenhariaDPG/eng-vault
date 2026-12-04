// A porta das telas para o Rust: cada função chama um comando de `src-tauri/src/comandos.rs`.
//
// Fora da janela do EngVault (navegador, `pnpm dev`) não há Rust: em desenvolvimento, as chamadas
// vão para o modo de demonstração (`demo.ts`, dados de exemplo em memória) para dar para ver e
// ajustar as telas. Na versão compilada o modo de demonstração nem entra no pacote.
import type { DadosConfiguracao, EstadoCiclo, EstadoInicial, Propriedades, MelhoriaSalva, Projeto, Rascunho, Recente } from './tipos';

/** `true` dentro da janela do EngVault (Tauri). */
export const noDesktop = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

/** Chama um comando do Rust. O erro do Rust (texto em português) vira `Error`. */
async function chamar<T>(cmd: string, args: Record<string, unknown> = {}): Promise<T> {
  if (noDesktop) {
    const { invoke } = await import('@tauri-apps/api/core');
    try {
      return await invoke<T>(cmd, args);
    } catch (e) {
      throw new Error(typeof e === 'string' ? e : String(e));
    }
  }
  if (import.meta.env.DEV) {
    const { demo } = await import('./demo');
    return demo<T>(cmd, args);
  }
  throw new Error('O EngVault precisa ser aberto pelo programa (EngVault.exe).');
}

export const api = {
  estadoInicial: () => chamar<EstadoInicial>('estado_inicial'),
  esquecerRecente: (pasta: string) => chamar<Recente[]>('esquecer_recente', { pasta }),
  escolherPasta: (titulo: string) => chamar<string | null>('escolher_pasta', { titulo }),
  escolherArquivo: (titulo: string) => chamar<string | null>('escolher_arquivo', { titulo }),
  escolherDestino: (nome: string) => chamar<string | null>('escolher_destino', { nome }),
  criarProjeto: (pasta: string, nome: string) => chamar<Projeto>('criar_projeto', { pasta, nome }),
  abrirProjeto: (pasta: string) => chamar<Projeto>('abrir_projeto', { pasta }),
  /** `local` = pasta lógica onde o documento entra ("" ou `null` = raiz) */
  adicionarArtefato: (pasta: string, arquivo: string, autor: string, nota: string, local: string | null = null) =>
    chamar<Projeto>('adicionar_artefato', { pasta, arquivo, autor, nota, local }),
  adicionarRevisao: (pasta: string, artefato: string, base: string | null, arquivo: string, autor: string, nota: string) =>
    chamar<Projeto>('adicionar_revisao', { pasta, artefato, base, arquivo, autor, nota }),
  exportarRevisao: (pasta: string, revisao: string, destino: string) =>
    chamar<void>('exportar_revisao', { pasta, revisao, destino }),
  reservar: (pasta: string, artefato: string, autor: string, nota: string) =>
    chamar<Projeto>('reservar', { pasta, artefato, autor, nota }),
  cancelarReserva: (pasta: string, artefato: string, reserva: string, autor: string, forcar: boolean, nota: string) =>
    chamar<Projeto>('cancelar_reserva', { pasta, artefato, reserva, autor, forcar, nota }),
  mudarEstado: (pasta: string, artefato: string, para: EstadoCiclo, autor: string, nota: string) =>
    chamar<Projeto>('mudar_estado', { pasta, artefato, para, autor, nota }),
  salvarPropriedades: (pasta: string, artefato: string, propriedades: Propriedades, gerarCodigo: boolean, autor: string, nota: string) =>
    chamar<Projeto>('salvar_propriedades', { pasta, artefato, propriedades, gerarCodigo, autor, nota }),
  salvarConfiguracao: (pasta: string, configuracao: DadosConfiguracao, autor: string) =>
    chamar<Projeto>('salvar_configuracao', { pasta, configuracao, autor }),
  exportarListaMestra: (pasta: string, formato: 'pdf' | 'xlsx', destino: string, ids: string[] | null, incluirObsoletos: boolean, autor: string) =>
    chamar<void>('exportar_lista_mestra', { pasta, formato, destino, ids, incluirObsoletos, autor }),
  criarPasta: (pasta: string, caminho: string, autor: string) => chamar<Projeto>('criar_pasta', { pasta, caminho, autor }),
  renomearPasta: (pasta: string, de: string, para: string, autor: string) => chamar<Projeto>('renomear_pasta', { pasta, de, para, autor }),
  removerPasta: (pasta: string, caminho: string, autor: string) => chamar<Projeto>('remover_pasta', { pasta, caminho, autor }),
  moverArtefatos: (pasta: string, artefatos: string[], para: string, autor: string) =>
    chamar<Projeto>('mover_artefatos', { pasta, artefatos, para, autor }),
  arquivar: (pasta: string, artefato: string, arquivado: boolean, autor: string) =>
    chamar<Projeto>('arquivar', { pasta, artefato, arquivado, autor }),
  salvarMelhoria: (pasta: string, melhoria: string | null, rascunho: Rascunho, autor: string, nota: string) =>
    chamar<MelhoriaSalva>('salvar_melhoria', { pasta, melhoria, rascunho, autor, nota }),
};
