<script lang="ts">
  // A ficha de uma melhoria: os campos do ciclo PDCA, os artefatos ligados, a etapa e o histórico.
  // Nova melhoria sempre começa em Ideia; numa existente, a lista de etapas só mostra as
  // permitidas a partir da atual (a regra está no núcleo, `ImprovementStatus::allowed_next`).
  import { untrack } from 'svelte';
  import { api } from '$lib/api';
  import { app } from '$lib/estado.svelte';
  import { dataHora } from '$lib/formato';
  import { CAMINHO, ETAPAS } from '$lib/situacao';
  import { toast } from '$lib/toast.svelte';
  import { atual, rascunhoVazio, type Melhoria, type Rascunho } from '$lib/tipos';
  import Icone from '$lib/ui/Icone.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Campo from '$lib/ui/Campo.svelte';

  let { melhoria, onsalva, onnova }: { melhoria: Melhoria | null; onsalva: (id: string) => void; onnova: () => void } = $props();

  // O rascunho começa com os dados do evento atual (ou vazio). A ficha é recriada pela tela-mãe
  // quando chega um evento novo, então copiar uma vez aqui basta.
  const evento = untrack(() => (melhoria ? atual(melhoria) : null));
  let r = $state<Rascunho>(evento ? copiar(evento) : rascunhoVazio());
  let nota = $state('');
  let tentou = $state(false);
  let ocupado = $state(false);

  /** Só os campos do rascunho (o evento tem também id, autor, data…). */
  function copiar(e: Rascunho): Rascunho {
    // snapshot: o evento vem do estado reativo (proxy), que não pode ser clonado direto
    const fonte = $state.snapshot(e) as Rascunho;
    const v = rascunhoVazio();
    for (const k of Object.keys(v) as (keyof Rascunho)[]) (v as any)[k] = fonte[k];
    return v;
  }

  const etapas = $derived(melhoria ? melhoria.permitidas : (['idea'] as const));
  const precisaResultado = $derived(r.status === 'verification' || r.status === 'incorporated');
  const faltando = $derived({
    title: !r.title.trim(),
    owner: !r.owner.trim(),
    problem: !r.problem.trim(),
    baseline: !r.baseline.trim(),
    success_criteria: !r.success_criteria.trim(),
    proposed_action: !r.proposed_action.trim(),
    verification_result: precisaResultado && !r.verification_result.trim(),
    nota: !nota.trim(),
  });
  const erro = (k: keyof typeof faltando, texto = 'Obrigatório.') => (tentou && faltando[k] ? texto : undefined);

  function alternarArtefato(id: string, marcado: boolean) {
    r.related_artifact_ids = marcado ? [...r.related_artifact_ids, id] : r.related_artifact_ids.filter((x) => x !== id);
  }

  async function salvar() {
    tentou = true;
    if (!app.projeto) return;
    if (!app.autor.trim()) {
      toast.erro('Informe o responsável na barra do topo antes de registrar.');
      return;
    }
    if (Object.values(faltando).some(Boolean)) {
      toast.erro('Preencha os campos obrigatórios marcados.');
      return;
    }
    ocupado = true;
    try {
      const antes = evento?.status;
      const s = await api.salvarMelhoria(app.projeto.raiz, melhoria?.id ?? null, $state.snapshot(r), app.autor, nota);
      app.projeto = s.projeto;
      const depois = r.status!;
      toast.ok(
        !antes ? `Melhoria registrada como ${ETAPAS[depois].rotulo}.`
        : antes !== depois ? `Melhoria: ${ETAPAS[antes].rotulo} → ${ETAPAS[depois].rotulo} (atualização ${s.sequencia}).`
        : `Atualização ${s.sequencia} registrada no histórico.`,
      );
      onsalva(s.melhoria);
    } catch (e) {
      toast.erro((e as Error).message);
    } finally {
      ocupado = false;
    }
  }

  // posição na régua de etapas (Não adotada fica fora do caminho)
  const posicao = $derived(evento ? CAMINHO.indexOf(evento.status) : 0);
</script>

<section class="card flex min-h-0 flex-col">
  <div class="card-titulo">
    <span class="flex min-w-0 items-center gap-2">
      <Icone nome="kaizen" tamanho={15} />
      <span class="truncate">{evento ? evento.title : 'Registrar oportunidade'}</span>
    </span>
    {#if evento}
      <span class="flex items-center gap-2 font-normal">
        <Badge texto={ETAPAS[evento.status].rotulo} cor={ETAPAS[evento.status].cor} />
        <button class="btn btn-sm btn-fantasma" onclick={onnova}><Icone nome="mais" tamanho={12} /> Nova</button>
      </span>
    {/if}
  </div>

  <div class="min-h-0 flex-1 overflow-y-auto">
    <!-- régua das etapas do caminho normal -->
    <div class="flex items-center gap-1 border-b border-borda px-4 py-2.5">
      {#each CAMINHO as e, i (e)}
        {@const feito = evento && evento.status !== 'not_adopted' && i <= posicao}
        <span class="flex items-center gap-1 t-legenda whitespace-nowrap {feito ? (i === posicao ? 'font-semibold text-acento' : 'text-texto-2') : 'text-texto-3'}">
          <span class="h-2 w-2 rounded-full {feito ? 'bg-acento' : 'border border-borda-forte'}"></span>{ETAPAS[e].rotulo}
        </span>
        {#if i < CAMINHO.length - 1}<span class="h-px min-w-3 flex-1 {feito && i < posicao ? 'bg-acento' : 'bg-borda'}"></span>{/if}
      {/each}
    </div>

    <div class="flex flex-col gap-4 p-4">
      {#if melhoria?.divergente}
        <div class="flex items-start gap-2 rounded-[3px] border border-alerta/30 bg-alerta-suave px-3 py-2 t-texto text-alerta">
          <Icone nome="ramo" tamanho={16} /> Há atualizações concorrentes partindo da mesma etapa. Compare o histórico antes de avançar.
        </div>
      {/if}
      {#if !evento}<p class="t-legenda text-texto-3">Uma oportunidade nova sempre começa na etapa Ideia.</p>{/if}

      <fieldset class="grade-form">
        <legend class="inteiro mb-1 t-cartao font-semibold">Planejar</legend>
        <Campo rotulo="Título" obrigatorio classe="inteiro" erro={erro('title')}>
          <input class="input" bind:value={r.title} placeholder="Ex.: reduzir retrabalho na revisão de desenhos" />
        </Campo>
        <Campo rotulo="Responsável pela melhoria" obrigatorio erro={erro('owner')}>
          <input class="input" bind:value={r.owner} placeholder="Pessoa ou função" />
        </Campo>
        <Campo rotulo="Processo / conjunto / requisito afetado">
          <input class="input" bind:value={r.scope} placeholder="Escopo técnico ou processo" />
        </Campo>
        <Campo rotulo="Problema ou oportunidade observada" obrigatorio classe="inteiro" erro={erro('problem')}>
          <textarea class="input resize-y" rows="3" bind:value={r.problem} placeholder="O que ocorre hoje? Onde foi observado?"></textarea>
        </Campo>
        <Campo rotulo="Causa ou hipótese">
          <textarea class="input resize-y" rows="2" bind:value={r.cause_hypothesis} placeholder="Causa conhecida ou hipótese a verificar"></textarea>
        </Campo>
        <Campo rotulo="Evidência inicial">
          <textarea class="input resize-y" rows="2" bind:value={r.observation_evidence} placeholder="Ocorrências ou documentos que motivaram"></textarea>
        </Campo>
        <Campo rotulo="Linha de base / condição atual" obrigatorio erro={erro('baseline')}>
          <textarea class="input resize-y" rows="2" bind:value={r.baseline} placeholder="Como é hoje? Inclua período ou unidade"></textarea>
        </Campo>
        <Campo rotulo="Resultado esperado / critério de sucesso" obrigatorio erro={erro('success_criteria')}>
          <textarea class="input resize-y" rows="2" bind:value={r.success_criteria} placeholder="Como será decidido se melhorou?"></textarea>
        </Campo>
        <Campo rotulo="Métrica">
          <input class="input" bind:value={r.metric} placeholder="Ex.: horas de retrabalho por desenho / mês" />
        </Campo>
        <Campo rotulo="Riscos e impactos">
          <input class="input" bind:value={r.risk_assessment} placeholder="Segurança, função, fabricação, custo, conformidade" />
        </Campo>
        <Campo rotulo="Ação proposta" obrigatorio classe="inteiro" erro={erro('proposed_action')}>
          <textarea class="input resize-y" rows="2" bind:value={r.proposed_action} placeholder="Mudança ou experimento planejado"></textarea>
        </Campo>
      </fieldset>

      <fieldset class="grade-form border-t border-borda pt-3">
        <legend class="inteiro mb-1 t-cartao font-semibold">Verificar e agir</legend>
        <Campo rotulo="Resultado da verificação" obrigatorio={precisaResultado} classe="inteiro"
          erro={erro('verification_result', 'Obrigatório para Em verificação e Incorporada.')}
          dica="Obrigatório para avançar a Em verificação ou Incorporada.">
          <textarea class="input resize-y" rows="2" bind:value={r.verification_result}></textarea>
        </Campo>
        <Campo rotulo="Evidências da verificação">
          <textarea class="input resize-y" rows="2" bind:value={r.verification_evidence} placeholder="Arquivo, cálculo, teste, medição"></textarea>
        </Campo>
        <Campo rotulo="Lição aprendida / padronização">
          <textarea class="input resize-y" rows="2" bind:value={r.lessons_learned} placeholder="O que manter, ajustar ou evitar?"></textarea>
        </Campo>
      </fieldset>

      <fieldset class="border-t border-borda pt-3">
        <legend class="mb-1 t-cartao font-semibold">Artefatos relacionados</legend>
        {#if app.projeto!.artefatos.length === 0}
          <p class="t-legenda text-texto-3">Cadastre artefatos na tela Artefatos e revisões para vinculá-los aqui.</p>
        {:else}
          <div class="grid grid-cols-2 gap-x-3 gap-y-1">
            {#each app.projeto!.artefatos as a (a.id)}
              <label class="flex min-w-0 items-center gap-2 t-texto">
                <input type="checkbox" class="accent-[var(--acento)]" checked={r.related_artifact_ids.includes(a.id)}
                  onchange={(e) => alternarArtefato(a.id, e.currentTarget.checked)} />
                <span class="truncate" title={a.nome}>{a.nome}</span>
              </label>
            {/each}
          </div>
        {/if}
      </fieldset>

      <!-- registrar: etapa + justificativa (vira um evento novo no histórico) -->
      <fieldset class="grade-form rounded-[3px] border border-borda bg-superficie-2 p-3">
        <legend class="sr-only">Registrar atualização</legend>
        <Campo rotulo="Etapa PDCA" dica={evento ? 'Só as etapas permitidas a partir da atual.' : undefined}>
          <select class="input" bind:value={r.status} disabled={!evento}>
            {#each etapas as e (e)}<option value={e}>{ETAPAS[e].rotulo}</option>{/each}
          </select>
        </Campo>
        <Campo rotulo="Justificativa desta atualização" obrigatorio erro={erro('nota')}>
          <input class="input" bind:value={nota} placeholder="O que está sendo registrado ou por que a etapa mudou?"
            onkeydown={(e) => e.key === 'Enter' && salvar()} />
        </Campo>
        <div class="inteiro flex justify-end">
          <button class="btn btn-primario" disabled={ocupado} onclick={salvar}>
            <Icone nome="check" tamanho={14} /> {evento ? 'Registrar atualização' : 'Registrar melhoria'}
          </button>
        </div>
      </fieldset>

      {#if melhoria}
        <div class="border-t border-borda pt-3">
          <h3 class="mb-2 flex items-center gap-2 t-cartao font-semibold"><Icone nome="historico" tamanho={15} /> Histórico do ciclo</h3>
          <ol class="flex flex-col gap-1.5">
            {#each [...melhoria.historico].reverse() as ev (ev.event_id)}
              <li class="rounded-[3px] border border-borda px-3 py-1.5">
                <div class="flex flex-wrap items-center gap-2">
                  <span class="font-mono t-legenda text-texto-3">#{ev.sequence}</span>
                  <Badge texto={ETAPAS[ev.status].rotulo} cor={ETAPAS[ev.status].cor} />
                  <span class="t-texto">{ev.change_note}</span>
                  <span class="ml-auto t-legenda text-texto-3">{dataHora(ev.created_at)} · {ev.recorded_by}</span>
                </div>
              </li>
            {/each}
          </ol>
        </div>
      {/if}
    </div>
  </div>
</section>
