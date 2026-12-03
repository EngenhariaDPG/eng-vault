// As cinco cores de situação da suíte Eng (mesmo sentido do `situacao.ts` do ENG-CLAUDE):
// cinza = parado, azul = em andamento, amarelo = atenção, vermelho = deu errado, verde = concluído.
import type { Etapa } from './tipos';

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
