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

/** Um arquivo controlado. */
export interface Artefato {
  id: string;
  nome: string;
  divergente: boolean;
  revisoes: Revisao[];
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
