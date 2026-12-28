// Os dados que vêm do Rust (`src-tauri/src/tela.rs`). Os nomes dos campos são os mesmos do JSON.

/** Etapa do Kaizen, como o núcleo grava (`ImprovementStatus`, snake_case). */
export type Etapa = 'idea' | 'evaluation' | 'planned' | 'in_progress' | 'verification' | 'incorporated' | 'not_adopted';

/** Um projeto da lista de recentes deste computador. */
export interface Recente {
  path: string;
  name: string;
  last_opened: string;
}

/** O que a tela recebe ao abrir. */
export interface EstadoInicial {
  versao: string;
  recentes: Recente[];
  aviso: string | null;
}

/** Uma revisão de um artefato. */
export interface Revisao {
  revision_id: string;
  artifact_id: string;
  file_name: string;
  sha256: string;
  revision_number: number;
  parent_sha256: string | null;
  parent_revision_id: string | null;
  author: string;
  change_note: string;
  created_at: string;
  /** o conteúdo já está na pasta (o Drive pode ainda não ter baixado) */
  disponivel: boolean;
}

/** Estado no ciclo de vida (`ciclo::Estado`, snake_case). */
export type EstadoCiclo = 'em_trabalho' | 'em_revisao' | 'liberado' | 'obsoleto';

/** Uma mudança de estado. */
export interface EventoCiclo {
  event_id: string;
  artifact_id: string;
  sequence: number;
  parent_event_id: string | null;
  de: EstadoCiclo;
  para: EstadoCiclo;
  /** versão no momento da mudança */
  revision_id: string;
  /** revisão formal dada na liberação ("0", "1"…) */
  revisao_formal: string | null;
  autor: string;
  nota: string;
  created_at: string;
}

/** Um evento de reserva (check-out). */
export interface EventoReserva {
  event_id: string;
  artifact_id: string;
  acao: 'reservar' | 'concluir' | 'cancelar' | 'forcar';
  reserva_id: string | null;
  revision_id: string | null;
  autor: string;
  computador: string;
  nota: string;
  created_at: string;
}

/** Propriedades de um documento (`propriedades::Propriedades`). */
export interface Propriedades {
  /** gerado uma vez e fixo; `null` até ser gerado */
  codigo: string | null;
  titulo: string;
  /** sigla do tipo; vazio = sem tipo */
  tipo: string;
  disciplina: string;
  cliente: string;
  obra: string;
  art: string;
  /** propriedades livres (nome → valor) */
  extras: Record<string, string>;
}

/** Um evento de propriedades (o conjunto inteiro no momento). */
export interface EventoPropriedades extends Propriedades {
  event_id: string;
  artifact_id: string;
  sequence: number;
  autor: string;
  nota: string;
  created_at: string;
}

/** Ciclo de vida de uma categoria (`config::CicloCategoria`). */
export type CicloCategoria = 'simples' | 'com_revisao' | 'sem_ciclo';

/** Uma categoria = tipo de documento (a sigla entra no código). Regras próprias são opcionais. */
export interface TipoDocumento {
  sigla: string;
  nome: string;
  ciclo: CicloCategoria;
  /** `null` = o modelo do projeto */
  modelo_codigo: string | null;
  /** `null` = o padrão do projeto */
  padrao_revisao: 'numeros' | 'letras' | null;
}

/** O que se edita na tela de configurações (`config::DadosConfiguracao`). */
export interface DadosConfiguracao {
  prefixo: string;
  /** marcadores: {PREFIXO} {TIPO} {ANO} {SEQ} ou {SEQ:n} */
  modelo_codigo: string;
  tipos: TipoDocumento[];
  padrao_revisao: 'numeros' | 'letras';
  cliente_padrao: string;
  obra_padrao: string;
}

/** A configuração em vigor (evento; `event_id` nulo = a de fábrica). */
export interface Configuracao extends DadosConfiguracao {
  event_id: string;
  autor: string;
  created_at: string;
}

/** Um arquivo controlado. */
export interface Artefato {
  id: string;
  nome: string;
  divergente: boolean;
  /** versões (v1, v2…); o nome ficou da 0.2 */
  revisoes: Revisao[];
  estado: EstadoCiclo;
  estados_permitidos: EstadoCiclo[];
  /** última revisão formal ("0", "1"…), se já foi liberado */
  revisao_formal: string | null;
  versao_liberada: string | null;
  ciclo_divergente: boolean;
  ciclo: EventoCiclo[];
  /** reservas ativas: mais de uma = conflito */
  reservas: EventoReserva[];
  historico_reservas: EventoReserva[];
  propriedades: Propriedades;
  /** vazio = propriedades nunca preenchidas (o primeiro preenchimento vale em qualquer estado) */
  historico_propriedades: EventoPropriedades[];
  /** o mesmo código está em outro documento (gerado offline ao mesmo tempo) */
  codigo_repetido: boolean;
  /** pasta lógica ("" = raiz do projeto) */
  pasta: string;
  /** obsoleto guardado no Arquivo */
  arquivado: boolean;
  /** a categoria não tem ciclo de vida (só versões) */
  sem_ciclo: boolean;
}

/** Os campos que se preenchem numa melhoria (`ImprovementDraft`). */
export interface Rascunho {
  title: string;
  owner: string;
  scope: string;
  problem: string;
  cause_hypothesis: string;
  observation_evidence: string;
  baseline: string;
  success_criteria: string;
  proposed_action: string;
  risk_assessment: string;
  metric: string;
  verification_result: string;
  verification_evidence: string;
  lessons_learned: string;
  related_artifact_ids: string[];
  status: Etapa | null;
}

/** Um evento do histórico de uma melhoria. */
export interface EventoMelhoria extends Rascunho {
  event_id: string;
  improvement_id: string;
  sequence: number;
  parent_event_id: string | null;
  status: Etapa;
  recorded_by: string;
  change_note: string;
  created_at: string;
}

/** Uma melhoria do Kaizen. */
export interface Melhoria {
  id: string;
  divergente: boolean;
  permitidas: Etapa[];
  historico: EventoMelhoria[];
}

/** O projeto aberto. */
export interface Projeto {
  raiz: string;
  id: string;
  nome: string;
  criado_em: string;
  artefatos: Artefato[];
  melhorias: Melhoria[];
  avisos: string[];
  configuracao: Configuracao;
  /** todas as pastas, em ordem (cada uma com as de cima também presentes) */
  pastas: string[];
}

/** Resposta de `salvar_melhoria`. */
export interface MelhoriaSalva {
  projeto: Projeto;
  melhoria: string;
  sequencia: number;
}

/** Rascunho vazio de uma melhoria nova (sempre começa em Ideia). */
export function rascunhoVazio(): Rascunho {
  return {
    title: '', owner: '', scope: '', problem: '', cause_hypothesis: '', observation_evidence: '',
    baseline: '', success_criteria: '', proposed_action: '', risk_assessment: '', metric: '',
    verification_result: '', verification_evidence: '', lessons_learned: '',
    related_artifact_ids: [], status: 'idea',
  };
}

/** O estado atual (último evento) de uma melhoria. */
export function atual(m: Melhoria): EventoMelhoria {
  return m.historico[m.historico.length - 1];
}

/** A revisão mais recente de um artefato (`undefined` se não tiver). */
export function ultimaRevisao(a: Artefato): Revisao | undefined {
  return a.revisoes[a.revisoes.length - 1];
}

/** Propriedades vazias (documento novo). */
export function propriedadesVazias(): Propriedades {
  return { codigo: null, titulo: '', tipo: '', disciplina: '', cliente: '', obra: '', art: '', extras: {} };
}

/** Nome do tipo pela sigla (ou a própria sigla). */
export function nomeDoTipo(cfg: Configuracao, sigla: string): string {
  return cfg.tipos.find((t) => t.sigla === sigla)?.nome ?? sigla;
}

/** `true` se `caminho` é a `pasta` ou está dentro dela. A raiz (`""`) contém tudo. */
export function dentroDe(caminho: string, pasta: string): boolean {
  return pasta === '' || caminho === pasta || caminho.startsWith(pasta + '/');
}
