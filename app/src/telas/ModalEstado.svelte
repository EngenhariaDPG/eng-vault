<script lang="ts">
  // Mudar o estado do artefato no ciclo de vida. Mostra só os estados permitidos a partir do atual
  // (a lista vem do núcleo) e o que cada um faz. Liberar mostra a revisão formal que vai receber.
  import { api } from '$lib/api';
  import { app } from '$lib/estado.svelte';
  import { ESTADOS, rotuloRevisao } from '$lib/situacao';
  import { toast } from '$lib/toast.svelte';
  import { ultimaRevisao, type Artefato, type EstadoCiclo } from '$lib/tipos';
  import Modal from '$lib/ui/Modal.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Icone from '$lib/ui/Icone.svelte';

  let { aberto = $bindable(false), artefato, sugerido = null }: {
    aberto?: boolean;
    artefato: Artefato | null;
    /** estado já escolhido ao abrir (ex.: botão "Liberar" da faixa) */
    sugerido?: EstadoCiclo | null;
  } = $props();

  let para = $state<EstadoCiclo | null>(null);
  let nota = $state('');
  let tentou = $state(false);
  let ocupado = $state(false);

  $effect(() => {
    if (aberto && artefato) {
      para = sugerido && artefato.estados_permitidos.includes(sugerido) ? sugerido : artefato.estados_permitidos[0] ?? null;
      nota = '';
      tentou = false;
    }
  });

  /** A revisão formal que a liberação vai dar (0 na primeira, depois 1, 2…). */
  const proximaRev = $derived(artefato ? String(artefato.ciclo.filter((e) => e.para === 'liberado').length) : '0');

  /** Texto da opção: "Voltar para Em trabalho" vira "Abrir nova revisão" saindo de Liberado. */
  function acao(e: EstadoCiclo) {
    if (!artefato) return '';
    if (e === 'em_trabalho' && artefato.estado === 'liberado') return 'Abrir nova revisão';
    if (e === 'em_trabalho' && artefato.estado === 'em_revisao') return 'Reprovar (voltar para Em trabalho)';
    if (e === 'em_trabalho' && artefato.estado === 'obsoleto') return 'Reativar';
    if (e === 'liberado') return `Liberar como ${rotuloRevisao(proximaRev)}`;
    return ESTADOS[e].acao;
  }

  async function confirmar() {
    tentou = true;
    if (!artefato || !para || !nota.trim() || !app.projeto) return;
    if (!app.autor.trim()) {
      toast.erro('Informe o responsável na barra do topo.');
      return;
    }
    ocupado = true;
    // o texto do aviso é montado antes de salvar: depois, o projeto recarregado já conta esta
    // liberação e `proximaRev` passaria para o número seguinte
    const aviso = para === 'liberado' ? `${artefato.nome} liberado como ${rotuloRevisao(proximaRev)}.` : `${artefato.nome}: ${ESTADOS[para].rotulo}.`;
    try {
      app.projeto = await api.mudarEstado(app.projeto.raiz, artefato.id, para, app.autor, nota);
      toast.ok(aviso);
      aberto = false;
    } catch (e) {
      toast.erro((e as Error).message);
    } finally {
      ocupado = false;
    }
  }
</script>

<Modal bind:aberto titulo={artefato ? `Mudar estado — ${artefato.nome}` : 'Mudar estado'} onenviar={confirmar}>
  {#if artefato}
    <div class="flex flex-col gap-3">
      <div class="flex items-center gap-2 t-texto text-texto-2">
        Estado atual: <Badge texto={ESTADOS[artefato.estado].rotulo} cor={ESTADOS[artefato.estado].cor} />
        <span class="t-legenda">· versão atual v{ultimaRevisao(artefato)?.revision_number} · {rotuloRevisao(artefato.revisao_formal)}</span>
      </div>
      {#if artefato.reservas.length}
        <p class="rounded-[3px] border border-alerta/30 bg-alerta-suave px-3 py-2 t-texto text-alerta">
          Reservado por {artefato.reservas[0].autor}. Arquivo reservado não muda de estado: registre a alteração ou cancele a reserva antes.
        </p>
      {/if}
      <div class="flex flex-col gap-1.5" role="radiogroup" aria-label="Novo estado">
        {#each artefato.estados_permitidos as e (e)}
          <label class="flex cursor-pointer items-start gap-2.5 rounded-[3px] border px-3 py-2 transition-colors
            {para === e ? 'border-acento bg-acento-suave' : 'border-borda hover:border-borda-forte'}">
            <input type="radio" class="mt-1 accent-[var(--acento)]" name="estado" value={e} bind:group={para} />
            <span class="min-w-0">
              <span class="flex items-center gap-2 t-texto font-medium">{acao(e)} <Badge texto={ESTADOS[e].rotulo} cor={ESTADOS[e].cor} /></span>
              <span class="t-legenda text-texto-3">{ESTADOS[e].explica}</span>
            </span>
          </label>
        {/each}
      </div>
      <Campo rotulo="Justificativa" obrigatorio erro={tentou && !nota.trim() ? 'Diga o motivo da mudança.' : undefined}>
        <input class="input" bind:value={nota} placeholder={para === 'liberado' ? 'Ex.: emitido para execução' : 'Ex.: comentários do cliente'} />
      </Campo>
    </div>
  {/if}
  {#snippet rodape()}
    <button class="btn" onclick={() => (aberto = false)}>Cancelar</button>
    <button class="btn btn-primario" disabled={ocupado || !para || !!artefato?.reservas.length} onclick={confirmar}>
      <Icone nome="check" tamanho={14} /> Confirmar
    </button>
  {/snippet}
</Modal>
