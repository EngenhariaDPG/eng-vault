<script lang="ts">
  // Kaizen / PDCA: a lista de melhorias (esquerda, com abas por situação) e a ficha da escolhida
  // ou de uma nova (direita, `FichaMelhoria`). Cada salvamento acrescenta um evento ao histórico.
  import { onMount } from 'svelte';
  import { app } from '$lib/estado.svelte';
  import { contar, data } from '$lib/formato';
  import { ETAPAS } from '$lib/situacao';
  import { atual, type Melhoria } from '$lib/tipos';
  import Icone from '$lib/ui/Icone.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Abas from '$lib/ui/Abas.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import FichaMelhoria from './FichaMelhoria.svelte';

  /** `null` = ficha de melhoria nova */
  let selecionada = $state<string | null>(app.projeto?.melhorias[0]?.id ?? null);
  /** muda a cada "Nova melhoria" para a ficha recomeçar limpa */
  let versaoFicha = $state(0);
  let aba = $state('abertas');

  const projeto = $derived(app.projeto!);
  const encerrada = (m: Melhoria) => ['incorporated', 'not_adopted'].includes(atual(m).status);
  const FILTROS: Record<string, (m: Melhoria) => boolean> = {
    abertas: (m) => !encerrada(m),
    incorporadas: (m) => atual(m).status === 'incorporated',
    nao_adotadas: (m) => atual(m).status === 'not_adopted',
    todas: () => true,
  };
  const abas = $derived([
    { id: 'abertas', rotulo: 'Abertas', contagem: projeto.melhorias.filter(FILTROS.abertas).length },
    { id: 'incorporadas', rotulo: 'Incorporadas', contagem: projeto.melhorias.filter(FILTROS.incorporadas).length },
    { id: 'nao_adotadas', rotulo: 'Não adotadas', contagem: projeto.melhorias.filter(FILTROS.nao_adotadas).length },
    { id: 'todas', rotulo: 'Todas', contagem: projeto.melhorias.length },
  ]);
  const lista = $derived(projeto.melhorias.filter(FILTROS[aba]));
  const melhoria = $derived(projeto.melhorias.find((m) => m.id === selecionada) ?? null);

  function nova() {
    selecionada = null;
    versaoFicha++;
  }

  // "N" (atalho da suíte) = nova melhoria
  onMount(() => {
    window.addEventListener('eng:novo', nova);
    return () => window.removeEventListener('eng:novo', nova);
  });
</script>

<div class="flex h-full flex-col gap-3 px-5 py-4">
  <div>
    <h1 class="titulo-pagina">Kaizen / PDCA</h1>
    <p class="sub">{contar(projeto.melhorias.length, 'melhoria registrada', 'melhorias registradas')}. Cada salvamento acrescenta um evento ao histórico; etapas anteriores não são apagadas. Não substitui aprovação técnica formal.</p>
  </div>

  <div class="faixa self-start">
    <div class="faixa-grupo">
      <div class="faixa-botoes">
        <button class="faixa-botao destaque" onclick={nova} title="Nova melhoria (N)"><Icone nome="mais" tamanho={20} />Nova melhoria</button>
      </div>
      <div class="faixa-nome">Melhoria</div>
    </div>
  </div>

  <div class="grid min-h-0 flex-1 grid-cols-[minmax(0,1fr)_minmax(0,1.25fr)] gap-3">
    <section class="card flex min-h-0 flex-col">
      <div class="px-2 pt-1"><Abas {abas} bind:atual={aba} /></div>
      <div class="min-h-0 flex-1 overflow-y-auto">
        {#if lista.length === 0}
          <Vazio titulo="Nenhuma melhoria aqui" texto="Registre problema, linha de base, meta, ação e aprendizado.">
            {#snippet acao()}<button class="btn btn-primario" onclick={nova}><Icone nome="mais" tamanho={14} /> Nova melhoria</button>{/snippet}
          </Vazio>
        {:else}
          <table class="tabela table-fixed">
            <thead><tr><th>Melhoria</th><th class="w-36">Etapa</th><th class="w-32">Responsável</th><th class="num w-32">Atualizada</th></tr></thead>
            <tbody>
              {#each lista as m (m.id)}
                {@const e = atual(m)}
                <tr class="clicavel {selecionada === m.id ? 'selecionada' : ''}" onclick={() => (selecionada = m.id)}>
                  <td class="max-w-0">
                    <div class="truncate font-medium" title={e.title}>{e.title}</div>
                    {#if e.scope}<div class="truncate t-legenda text-texto-3">{e.scope}</div>{/if}
                  </td>
                  <td>
                    <span class="flex items-center gap-1">
                      <Badge texto={ETAPAS[e.status].rotulo} cor={ETAPAS[e.status].cor} />
                      {#if m.divergente}<span class="text-alerta" title="Atualizações concorrentes"><Icone nome="ramo" tamanho={13} /></span>{/if}
                    </span>
                  </td>
                  <td class="text-texto-2">{e.owner}</td>
                  <td class="num t-legenda text-texto-2">{data(e.created_at)} · #{e.sequence}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        {/if}
      </div>
    </section>

    <!-- a ficha recomeça quando muda a melhoria, quando chega um evento novo dela (salvo aqui ou
         trazido pelo Drive) ou ao pedir uma nova -->
    {#key `${selecionada}-${melhoria ? atual(melhoria).sequence : 'nova'}-${versaoFicha}`}
      <FichaMelhoria {melhoria} onsalva={(id) => (selecionada = id)} onnova={nova} />
    {/key}
  </div>
</div>
