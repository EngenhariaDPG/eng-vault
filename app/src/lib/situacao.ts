// As cinco cores de situação da suíte Eng (mesmo sentido do `situacao.ts` do ENG-CLAUDE):
// cinza = parado, azul = em andamento, amarelo = atenção, vermelho = deu errado, verde = concluído.
import type { EstadoCiclo, Etapa } from './tipos';

/** Uma das cinco cores de situação. */
export type Cor = 'cinza' | 'azul' | 'amarelo' | 'vermelho' | 'verde';

/** As classes da etiqueta (Badge) de cada cor. */
export const CLASSE_ETIQUETA: Record<Cor, string> = {
  cinza: 'bg-superficie-2 text-texto-2 border-borda',
  azul: 'bg-azul-suave text-azul border-azul/20',
  amarelo: 'bg-alerta-suave text-alerta border-alerta/25',
  vermelho: 'bg-perigo-suave text-perigo border-perigo/20',
  verde: 'bg-ok-suave text-ok border-ok/20',
};

/** Nome e cor de cada etapa do Kaizen (a ordem é a do caminho normal). */
export const ETAPAS: Record<Etapa, { rotulo: string; cor: Cor; pdca: string }> = {
  idea: { rotulo: 'Ideia', cor: 'cinza', pdca: '' },
  evaluation: { rotulo: 'Em avaliação', cor: 'azul', pdca: 'Planejar' },
  planned: { rotulo: 'Planejada', cor: 'azul', pdca: 'Planejar' },
  in_progress: { rotulo: 'Em execução', cor: 'azul', pdca: 'Fazer' },
  verification: { rotulo: 'Em verificação', cor: 'amarelo', pdca: 'Verificar' },
  incorporated: { rotulo: 'Incorporada', cor: 'verde', pdca: 'Agir' },
  not_adopted: { rotulo: 'Não adotada', cor: 'cinza', pdca: '' },
};

/** O caminho normal (sem "Não adotada"), para a régua de etapas da ficha. */
export const CAMINHO: Etapa[] = ['idea', 'evaluation', 'planned', 'in_progress', 'verification', 'incorporated'];

/** Estados do ciclo de vida dos artefatos: nome, cor e o que significa (para o modal de estado). */
export const ESTADOS: Record<EstadoCiclo, { rotulo: string; cor: Cor; acao: string; explica: string }> = {
  em_trabalho: { rotulo: 'Em trabalho', cor: 'azul', acao: 'Voltar para Em trabalho', explica: 'Aceita versões novas. Saindo de Liberado, abre uma nova revisão.' },
  em_revisao: { rotulo: 'Em revisão', cor: 'amarelo', acao: 'Enviar para revisão', explica: 'Travado para conferência: aprovar libera; reprovar volta para Em trabalho.' },
  liberado: { rotulo: 'Liberado', cor: 'verde', acao: 'Liberar', explica: 'Recebe a revisão formal seguinte e fica travado.' },
  obsoleto: { rotulo: 'Obsoleto', cor: 'cinza', acao: 'Tornar obsoleto', explica: 'Fora de uso, travado. Pode ser reativado depois.' },
};

/** "Rev. 0" para a tela; `—` antes da primeira liberação. */
export function rotuloRevisao(r: string | null): string {
  return r === null ? '—' : `Rev. ${r}`;
}
