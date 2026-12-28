// Modo de demonstração: SÓ em desenvolvimento no navegador (`pnpm dev`), sem o Rust.
// Imita os comandos de `src-tauri/src/comandos.rs` com dados de exemplo em memória, para ver e
// ajustar as telas. Não entra na versão compilada (o `api.ts` só importa este arquivo em DEV).
// As regras de verdade (transições, campos obrigatórios) estão no núcleo em Rust; aqui só o
// mínimo para as telas responderem.
import type { Artefato, Configuracao, EstadoCiclo, Etapa, EventoMelhoria, Melhoria, Projeto, Propriedades, Rascunho, Recente, Revisao } from './tipos';

const RAIZ = 'G:\\Meu Drive\\DPG\\Projetos\\Unique Sabiá — Rigging';
let seq = 1000;
const id = () => `00000000-0000-4000-8000-${String(++seq).padStart(12, '0')}`;
const sha = () => Array.from({ length: 64 }, () => '0123456789abcdef'[Math.floor(Math.random() * 16)]).join('');
const dias = (n: number) => new Date(Date.now() - n * 86400000).toISOString();

/** Monta um artefato de exemplo com as revisões dadas ([autor, nota, dias atrás]). */
function artefato(nome: string, revs: [string, string, number][], divergir = false): Artefato {
  const aid = id();
  const revisoes: Revisao[] = [];
  revs.forEach(([author, change_note, d], i) => {
    const base = divergir && i === revs.length - 1 ? revisoes[i - 2] : revisoes[i - 1];
    revisoes.push({
      revision_id: id(), artifact_id: aid, file_name: nome, sha256: sha(), revision_number: i + 1,
      parent_sha256: base?.sha256 ?? null, parent_revision_id: base?.revision_id ?? null,
      author, change_note, created_at: dias(d), disponivel: !(divergir && i === revs.length - 1),
    });
  });
  return {
    id: aid, nome, divergente: divergir, revisoes, estado: 'em_trabalho', estados_permitidos: PERMITIDOS.em_trabalho,
    revisao_formal: null, versao_liberada: null, ciclo_divergente: false, ciclo: [], reservas: [], historico_reservas: [],
    propriedades: { codigo: null, titulo: '', tipo: '', disciplina: '', cliente: '', obra: '', art: '', extras: {} },
    historico_propriedades: [], codigo_repetido: false, pasta: '', arquivado: false, sem_ciclo: false,
  };
}

/** Configuração de fábrica (a mesma de `nucleo/src/config.rs`). */
const CONFIG: Configuracao = {
  event_id: '00000000-0000-0000-0000-000000000000', autor: '', created_at: '1970-01-01T00:00:00Z',
  prefixo: 'DPG', modelo_codigo: '{PREFIXO}-{TIPO}-{SEQ}', padrao_revisao: 'numeros', cliente_padrao: 'INC Empreendimentos', obra_padrao: 'Unique Sabiá',
  tipos: ([
    ['DES', 'Desenho'], ['MEM', 'Memorial de cálculo'], ['RIG', 'Plano de rigging'], ['LAU', 'Laudo técnico'], ['REL', 'Relatório'],
    ['ESP', 'Especificação técnica'], ['ART', 'ART'], ['PMOC', 'PMOC'], ['OUT', 'Outros'],
  ] as const).map(([sigla, nome]) => ({ sigla, nome, ciclo: 'simples' as const, modelo_codigo: null, padrao_revisao: null })),
};

/** Próximo código (só o modelo de fábrica, {PREFIXO}-{TIPO}-{SEQ}). */
function proximoCodigo(p: Projeto, tipo: string): string {
  const ini = `${p.configuracao.prefixo}-${tipo}-`;
  const maior = Math.max(0, ...p.artefatos.map((a) => a.propriedades.codigo ?? '').filter((c) => c.startsWith(ini)).map((c) => Number(c.slice(ini.length)) || 0));
  return ini + String(maior + 1).padStart(4, '0');
}

/** Grava propriedades no projeto de exemplo, com as travas do núcleo. */
function salvarProps(p: Projeto, a: Artefato, novas: Propriedades, gerar: boolean, autor: string, nota = '', d = 0) {
  if (a.estado !== 'em_trabalho' && a.historico_propriedades.length) throw new Error(`O documento está travado: volte para Em trabalho para alterar as propriedades.`);
  if (a.propriedades.codigo && a.propriedades.tipo && novas.tipo !== a.propriedades.tipo) throw new Error('O tipo não muda depois de gerado o código.');
  const props: Propriedades = { ...structuredClone(novas), codigo: a.propriedades.codigo };
  if (!props.codigo && gerar) {
    if (!props.tipo) throw new Error('Escolha o tipo do documento antes de gerar o código.');
    props.codigo = proximoCodigo(p, props.tipo);
  }
  a.propriedades = props;
  a.historico_propriedades.push({ ...structuredClone(props), event_id: id(), artifact_id: a.id, sequence: a.historico_propriedades.length + 1, autor, nota, created_at: dias(d) });
}

/** Transições do ciclo de vida (as mesmas de `nucleo/src/ciclo.rs`). */
const PERMITIDOS: Record<EstadoCiclo, EstadoCiclo[]> = {
  em_trabalho: ['em_revisao', 'liberado', 'obsoleto'],
  em_revisao: ['em_trabalho', 'liberado'],
  liberado: ['em_trabalho', 'obsoleto'],
  obsoleto: ['em_trabalho'],
};
const mesmo = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();

/** Muda o estado no projeto de exemplo, com as regras do núcleo. */
function mudar(a: Artefato, para: EstadoCiclo, autor: string, nota: string, d = 0) {
  // regras do estado e da categoria (como `ciclo::mudar_estado`)
  aplicarCategoria(a);
  if (!a.estados_permitidos.includes(para)) throw new Error(a.sem_ciclo ? 'Esta categoria não tem ciclo de vida: só versões.' : 'Transição não permitida (veja as regras da categoria).');
  if (a.reservas.length) throw new Error(`O arquivo está reservado por ${a.reservas[0].autor}. Devolva a reserva antes de mudar o estado.`);
  const ant = a.ciclo[a.ciclo.length - 1];
  const n = a.ciclo.filter((e) => e.para === 'liberado').length;
  const rev = para !== 'liberado' ? null : projeto?.configuracao?.padrao_revisao === 'letras' ? String.fromCharCode(65 + n) : String(n);
  const v = a.revisoes[a.revisoes.length - 1];
  a.ciclo.push({ event_id: id(), artifact_id: a.id, sequence: a.ciclo.length + 1, parent_event_id: ant?.event_id ?? null,
    de: a.estado, para, revision_id: v.revision_id, revisao_formal: rev, autor, nota, created_at: dias(d) });
  a.estado = para;
  a.estados_permitidos = PERMITIDOS[para];
  if (rev !== null) { a.revisao_formal = rev; a.versao_liberada = v.revision_id; }
}

/** Abre uma reserva no projeto de exemplo. */
function reservarDemo(a: Artefato, autor: string, computador: string, d = 0) {
  if (a.estado !== 'em_trabalho') throw new Error(`O arquivo está ${a.estado === 'liberado' ? 'Liberado' : 'travado'}. Volte para Em trabalho antes de reservar.`);
  if (a.reservas.length) throw new Error(`O arquivo já está reservado por ${a.reservas[0].autor}.`);
  const e = { event_id: id(), artifact_id: a.id, acao: 'reservar' as const, reserva_id: null,
    revision_id: a.revisoes[a.revisoes.length - 1].revision_id, autor, computador, nota: '', created_at: dias(d) };
  a.reservas.push(e); a.historico_reservas.push(e);
}

/** Fecha uma reserva no projeto de exemplo. */
function fecharDemo(a: Artefato, acao: 'concluir' | 'cancelar' | 'forcar', autor: string, nota = '', revision_id: string | null = null) {
  const r = a.reservas[0];
  a.historico_reservas.push({ event_id: id(), artifact_id: a.id, acao, reserva_id: r.event_id, revision_id, autor,
    computador: 'PC-ESCRITORIO', nota, created_at: dias(0) });
  a.reservas = [];
}

const PERMITIDAS: Record<Etapa, Etapa[]> = {
  idea: ['idea', 'evaluation', 'not_adopted'],
  evaluation: ['idea', 'evaluation', 'planned', 'not_adopted'],
  planned: ['evaluation', 'planned', 'in_progress', 'not_adopted'],
  in_progress: ['planned', 'in_progress', 'verification', 'not_adopted'],
  verification: ['planned', 'in_progress', 'verification', 'incorporated', 'not_adopted'],
  incorporated: ['in_progress', 'incorporated'],
  not_adopted: ['not_adopted'],
};

/** Grava um evento de melhoria no projeto de exemplo. */
function gravarMelhoria(p: Projeto, mid: string | null, r: Rascunho, autor: string, nota: string, d = 0) {
  let m = p.melhorias.find((x) => x.id === mid);
  const anterior = m?.historico[m.historico.length - 1];
  const status = (r.status ?? 'idea') as Etapa;
  if (anterior && !PERMITIDAS[anterior.status].includes(status)) throw `Transição não permitida.`;
  if ((status === 'verification' || status === 'incorporated') && !r.verification_result.trim())
    throw 'Registre o resultado da verificação antes de avançar para esta etapa.';
  if (!m) {
    m = { id: id(), divergente: false, permitidas: [], historico: [] };
    p.melhorias.push(m);
  }
  const ev: EventoMelhoria = {
    ...structuredClone(r), status, event_id: id(), improvement_id: m.id, sequence: m.historico.length + 1,
    parent_event_id: anterior?.event_id ?? null, recorded_by: autor, change_note: nota, created_at: dias(d),
  };
  m.historico.push(ev);
  m.permitidas = PERMITIDAS[status];
  return m;
}

const projeto: Projeto = {
  raiz: RAIZ, id: id(), nome: 'Unique Sabiá — Plano de rigging', criado_em: dias(30), avisos: [],
  artefatos: [
    artefato('Plano_de_Rigging_Unique_Sabia.pdf', [['DPG', 'Emissão inicial para comentários', 21], ['DPG', 'Ajuste do raio de operação conforme sondagem SPT', 9], ['DPG', 'Emitido para execução', 2]]),
    artefato('Memorial_Patolamento.xlsx', [['DPG', 'Cálculo inicial das sapatas', 20], ['DPG', 'Segunda verificação pelo método das áreas', 12]]),
    artefato('Layout_Canteiro.dwg', [['DPG', 'Primeira versão do layout', 18], ['BV', 'Posição do guindaste deslocada 2 m', 7], ['DPG', 'Alternativa com acesso pela rua lateral', 6]], true),
    artefato('ART_Rigging.pdf', [['DPG', 'ART registrada', 15]]),
  ],
  melhorias: [],
  configuracao: CONFIG,
  pastas: ['01 Planos', '02 Desenhos', '02 Desenhos/Canteiro', '03 Memoriais', '04 ART e laudos'],
};
// cenário: plano liberado duas vezes, memorial em revisão, layout reservado por outra pessoa, ART liberada
{
  const [plano, memorial, layout, art] = projeto.artefatos;
  mudar(plano, 'liberado', 'DPG', 'Emitido para comentários do cliente', 8);
  mudar(plano, 'em_trabalho', 'DPG', 'Comentários da INC: ajustar raio', 7);
  mudar(plano, 'liberado', 'DPG', 'Emitido para execução', 2);
  mudar(memorial, 'em_revisao', 'DPG', 'Conferência da segunda verificação', 1);
  reservarDemo(layout, 'BV', 'NOTEBOOK-OBRA', 0.2);
  mudar(art, 'liberado', 'DPG', 'ART registrada no CREA-MG', 15);
  // propriedades (o memorial fica sem, para mostrar o primeiro preenchimento)
  const base = { disciplina: 'Mecânica', cliente: 'INC Empreendimentos', obra: 'Unique Sabiá', art: 'MG20260123456', extras: {} };
  plano.estado = 'em_trabalho'; art.estado = 'em_trabalho';
  salvarProps(projeto, plano, { ...base, codigo: null, titulo: 'Plano de rigging — içamento da torre', tipo: 'RIG' }, true, 'DPG', '', 20);
  salvarProps(projeto, layout, { ...base, codigo: null, titulo: 'Layout do canteiro e posição do guindaste', tipo: 'DES' }, true, 'DPG', '', 18);
  salvarProps(projeto, art, { ...base, codigo: null, titulo: 'ART do plano de rigging', tipo: 'ART' }, true, 'DPG', '', 15);
  plano.estado = 'liberado'; art.estado = 'liberado';
  // pastas e um documento obsoleto arquivado
  plano.pasta = '01 Planos'; layout.pasta = '02 Desenhos/Canteiro'; memorial.pasta = '03 Memoriais'; art.pasta = '04 ART e laudos';
  const antigo = artefato('Layout_Canteiro_antigo.dwg', [['DPG', 'Primeiro estudo de layout', 40]]);
  antigo.pasta = '02 Desenhos/Canteiro';
  projeto.artefatos.push(antigo);
  mudar(antigo, 'obsoleto', 'DPG', 'Substituído pelo layout atual', 19);
  antigo.arquivado = true;
}

/** Regras da categoria no demo (mesmas de `ciclo.rs`): estados permitidos e "sem ciclo". */
function aplicarCategoria(a: Artefato) {
  const ciclo = projeto.configuracao.tipos.find((t) => t.sigla === a.propriedades.tipo)?.ciclo ?? 'simples';
  a.sem_ciclo = ciclo === 'sem_ciclo';
  a.estados_permitidos = ciclo === 'sem_ciclo' ? [] : PERMITIDOS[a.estado].filter((e) => !(ciclo === 'com_revisao' && a.estado === 'em_trabalho' && e === 'liberado'));
}
{
  const base = (t: Partial<Rascunho>): Rascunho => ({
    title: '', owner: 'DPG', scope: '', problem: '', cause_hypothesis: '', observation_evidence: '', baseline: '',
    success_criteria: '', proposed_action: '', risk_assessment: '', metric: '', verification_result: '',
    verification_evidence: '', lessons_learned: '', related_artifact_ids: [], status: 'idea', ...t,
  });
  const r = base({
    title: 'Checklist de sondagem antes do plano de rigging', scope: 'Planos de rigging',
    problem: 'O raio de operação foi refeito depois que a sondagem chegou.', baseline: '1 revisão extra por plano',
    success_criteria: 'Nenhuma revisão por falta de dado de solo em 5 planos', proposed_action: 'Pedir o relatório SPT antes de começar o plano',
    related_artifact_ids: [projeto.artefatos[0].id],
  });
  const m = gravarMelhoria(projeto, null, r, 'DPG', 'Registro inicial', 10);
  gravarMelhoria(projeto, m.id, { ...r, status: 'evaluation' }, 'DPG', 'Avaliada com o último projeto', 8);
  gravarMelhoria(projeto, m.id, { ...r, status: 'planned' }, 'DPG', 'Checklist redigido', 5);
  gravarMelhoria(projeto, m.id, { ...r, status: 'in_progress' }, 'DPG', 'Aplicado no plano da JF Locações', 3);
  gravarMelhoria(projeto, null, base({ title: 'Modelo único de memorial de patolamento', problem: 'Cada memorial sai num formato.', baseline: '3 formatos diferentes', success_criteria: 'Um modelo em uso', proposed_action: 'Criar modelo no Eng LaTeX' }), 'DPG', 'Ideia', 1);
}

let recentes: Recente[] = [
  { path: RAIZ, name: projeto.nome, last_opened: dias(0) },
  { path: 'G:\\Meu Drive\\DPG\\Projetos\\Ponte rolante — laudo', name: 'Ponte rolante — laudo', last_opened: dias(4) },
];

/** Resposta de cada comando, como o Rust daria. Erros são lançados como texto. */
export async function demo<T>(cmd: string, a: Record<string, any>): Promise<T> {
  await new Promise((r) => setTimeout(r, 120));
  const copia = () => {
    projeto.artefatos.forEach(aplicarCategoria);
    // pastas usadas pelos documentos entram na lista (como no núcleo)
    for (const a of projeto.artefatos) {
      const partes = a.pasta ? a.pasta.split('/') : [];
      partes.forEach((_, i) => { const c = partes.slice(0, i + 1).join('/'); if (!projeto.pastas.includes(c)) projeto.pastas.push(c); });
    }
    projeto.pastas.sort((x, y) => x.localeCompare(y));
    return structuredClone(projeto) as T;
  };
  switch (cmd) {
    case 'estado_inicial': return { versao: '0.5.0 (demonstração)', recentes, aviso: null } as T;
    case 'esquecer_recente': recentes = recentes.filter((r) => r.path !== a.pasta); return recentes as T;
    case 'escolher_pasta': return RAIZ as T;
    case 'escolher_arquivo': return 'C:\\Users\\Denys\\Desktop\\Layout_Canteiro.dwg' as T;
    case 'escolher_destino': return `C:\\Users\\Denys\\Desktop\\${a.nome}` as T;
    case 'criar_projeto':
    case 'abrir_projeto': return copia();
    case 'adicionar_artefato':
    case 'adicionar_revisao': {
      if (!a.autor?.trim()) throw new Error('Informe o responsável pela alteração.');
      if (!a.nota?.trim()) throw new Error('Informe a justificativa da alteração.');
      const nome = String(a.arquivo).split('\\').pop()!;
      let art = projeto.artefatos.find((x) => x.id === a.artefato);
      if (art && art.estado !== 'em_trabalho') throw new Error('O arquivo não está Em trabalho: não aceita versão nova.');
      if (art?.reservas.some((r) => !mesmo(r.autor, a.autor))) throw new Error(`O arquivo está reservado por ${art.reservas[0].autor}.`);
      if (!art) { art = artefato(nome, []); art.pasta = a.local ?? ''; projeto.artefatos.push(art); }
      const base = art.revisoes.find((r) => r.revision_id === a.base) ?? art.revisoes[art.revisoes.length - 1];
      art.revisoes.push({
        revision_id: id(), artifact_id: art.id, file_name: nome, sha256: sha(), revision_number: art.revisoes.length + 1,
        parent_sha256: base?.sha256 ?? null, parent_revision_id: base?.revision_id ?? null, author: a.autor,
        change_note: a.nota, created_at: new Date().toISOString(), disponivel: true,
      });
      art.divergente = false; // a versão nova parte da atual: encerra a divergência (como no núcleo)
      if (art.reservas.length) fecharDemo(art, 'concluir', a.autor, 'Versão registrada', art.revisoes[art.revisoes.length - 1].revision_id);
      return copia();
    }
    case 'exportar_revisao': return undefined as T;
    case 'reservar': reservarDemo(projeto.artefatos.find((x) => x.id === a.artefato)!, a.autor, 'PC-ESCRITORIO'); return copia();
    case 'cancelar_reserva': {
      const art = projeto.artefatos.find((x) => x.id === a.artefato)!;
      const propria = mesmo(art.reservas[0].autor, a.autor);
      if (!propria && !a.forcar) throw new Error(`A reserva é de ${art.reservas[0].autor}. Use "Forçar".`);
      if (!propria && !a.nota.trim()) throw new Error('Explique por que a reserva está sendo forçada.');
      fecharDemo(art, propria ? 'cancelar' : 'forcar', a.autor, a.nota);
      return copia();
    }
    case 'salvar_propriedades': {
      const art = projeto.artefatos.find((x) => x.id === a.artefato)!;
      salvarProps(projeto, art, a.propriedades, a.gerarCodigo, a.autor, a.nota);
      return copia();
    }
    case 'salvar_configuracao':
      projeto.configuracao = { ...structuredClone(a.configuracao), event_id: id(), autor: a.autor, created_at: new Date().toISOString() };
      return copia();
    case 'exportar_lista_mestra': return undefined as T;
    case 'criar_pasta':
      if (projeto.pastas.some((p) => p.toLowerCase() === a.caminho.trim().toLowerCase())) throw new Error(`A pasta "${a.caminho}" já existe.`);
      projeto.pastas.push(a.caminho.trim()); return copia();
    case 'renomear_pasta': {
      const troca = (c: string) => (c === a.de || c.startsWith(a.de + '/') ? a.para + c.slice(a.de.length) : c);
      projeto.pastas = projeto.pastas.map(troca);
      projeto.artefatos.forEach((x) => (x.pasta = troca(x.pasta)));
      return copia();
    }
    case 'remover_pasta':
      if (projeto.artefatos.some((x) => x.pasta === a.caminho || x.pasta.startsWith(a.caminho + '/'))) throw new Error(`A pasta "${a.caminho}" tem documentos. Mova-os antes de remover.`);
      if (projeto.pastas.some((p) => p.startsWith(a.caminho + '/'))) throw new Error(`A pasta "${a.caminho}" tem subpastas.`);
      projeto.pastas = projeto.pastas.filter((p) => p !== a.caminho); return copia();
    case 'mover_artefatos':
      projeto.artefatos.filter((x) => a.artefatos.includes(x.id)).forEach((x) => (x.pasta = a.para)); return copia();
    case 'arquivar': {
      const x = projeto.artefatos.find((y) => y.id === a.artefato)!;
      if (a.arquivado && x.estado !== 'obsoleto') throw new Error('Só documentos Obsoletos são arquivados.');
      x.arquivado = a.arquivado; return copia();
    }
    case 'mudar_estado': mudar(projeto.artefatos.find((x) => x.id === a.artefato)!, a.para, a.autor, a.nota); return copia();
    case 'salvar_melhoria': {
      try {
        const m: Melhoria = gravarMelhoria(projeto, a.melhoria, a.rascunho, a.autor, a.nota);
        return { projeto: structuredClone(projeto), melhoria: m.id, sequencia: m.historico.length } as T;
      } catch (e) { throw new Error(String(e)); }
    }
  }
  throw new Error(`comando desconhecido: ${cmd}`);
}
