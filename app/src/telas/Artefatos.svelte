<script lang="ts">
  // Artefatos e revisões: a lista de arquivos controlados (esquerda) e o histórico do escolhido
  // (direita). A faixa de ferramentas no topo segue a dos programas da suíte Eng.
  import { onMount } from 'svelte';
  import { api } from '$lib/api';
  import { app, recarregar } from '$lib/estado.svelte';
  import { contar, data, dataHora, hashCurto } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import { ultimaRevisao, type Artefato, type Revisao } from '$lib/tipos';
  import Icone from '$lib/ui/Icone.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import ModalAlteracao from './ModalAlteracao.svelte';

  let selecionado = $state<string | null>(app.projeto?.artefatos[0]?.id ?? null);
  let busca = $state('');
  let modal = $state(false);
  let modalArtefato = $state<Artefato | null>(null);
  let modalBase = $state<string | null>(null);

  const projeto = $derived(app.projeto!);
  const lista = $derived(
    projeto.artefatos.filter((a) => a.nome.toLowerCase().includes(busca.trim().toLowerCase())),
  );
  const artefato = $derived(projeto.artefatos.find((a) => a.id === selecionado) ?? null);
  const totalRevisoes = $derived(projeto.artefatos.reduce((n, a) => n + a.revisoes.length, 0));

  /** Número da revisão-base, para mostrar "a partir da R2". */
  function numeroDaBase(a: Artefato, r: Revisao): number | null {
    const base = a.revisoes.find((x) => x.revision_id === r.parent_revision_id)
      ?? a.revisoes.find((x) => x.sha256 === r.parent_sha256 && x.revision_number < r.revision_number);
    return base?.revision_number ?? null;
  }

  function novoArtefato() {
    modalArtefato = null;
    modalBase = null;
    modal = true;
  }

  function novaRevisao(base: string | null = null) {
    if (!artefato) return;
    modalArtefato = artefato;
    modalBase = base;
    modal = true;
  }

  async function exportar(r: Revisao) {
    const destino = await api.escolherDestino(r.file_name);
    if (!destino) return;
    try {
      await api.exportarRevisao(projeto.raiz, r.revision_id, destino);
      toast.ok(`R${r.revision_number} exportada para ${destino}`);
    } catch (e) {
      toast.erro((e as Error).message);
    }
  }

  // "N" (atalho da suíte) = adicionar artefato
  onMount(() => {
    const novo = () => novoArtefato();
    window.addEventListener('eng:novo', novo);
    return () => window.removeEventListener('eng:novo', novo);
  });
</script>

<div class="flex h-full flex-col gap-3 px-5 py-4">
  <div class="flex items-end justify-between gap-4">
    <div>
      <h1 class="titulo-pagina">Artefatos e revisões</h1>
      <p class="sub">{contar(projeto.artefatos.length, 'artefato', 'artefatos')} · {contar(totalRevisoes, 'revisão', 'revisões')} · projeto criado em {data(projeto.criado_em)}</p>
    </div>
  </div>

  <!-- faixa de ferramentas (como a dos programas de CAD) -->
  <div class="faixa self-start">
    <div class="faixa-grupo">
      <div class="faixa-botoes">
        <button class="faixa-botao destaque" onclick={novoArtefato} title="Adicionar artefato (N)"><Icone nome="mais" tamanho={20} />Adicionar artefato</button>
        <button class="faixa-botao" disabled={!artefato} onclick={() => novaRevisao()}><Icone nome="editar" tamanho={20} />Nova revisão</button>
        <button class="faixa-botao" disabled={!artefato?.revisoes.length} onclick={() => artefato && exportar(ultimaRevisao(artefato)!)}><Icone nome="baixar" tamanho={20} />Exportar atual</button>
      </div>
      <div class="faixa-nome">Arquivo</div>
    </div>
    <div class="faixa-grupo">
      <div class="faixa-botoes">
        <button class="faixa-botao" onclick={() => recarregar()} title="Atualizar do disco (F5)"><Icone nome="recarregar" tamanho={20} />Atualizar</button>
      </div>
      <div class="faixa-nome">Projeto</div>
    </div>
  </div>

  <div class="grid min-h-0 flex-1 grid-cols-[minmax(0,1.15fr)_minmax(0,1fr)] gap-3">
    <!-- lista de artefatos -->
    <section class="card flex min-h-0 flex-col">
      <div class="card-titulo">
        Artefatos
        <label class="flex h-7 w-56 items-center gap-2 rounded-[2px] border border-borda bg-superficie px-2 font-normal t-legenda text-texto-3">
          <Icone nome="busca" tamanho={13} />
          <input class="w-full bg-transparent text-texto outline-none placeholder:text-texto-3" placeholder="Filtrar por nome" bind:value={busca} />
        </label>
      </div>
      <div class="min-h-0 flex-1 overflow-y-auto">
        {#if projeto.artefatos.length === 0}
          <Vazio titulo="Nenhum arquivo registrado ainda" texto="Adicione o primeiro arquivo do projeto: ele vira a revisão 1.">
            {#snippet acao()}<button class="btn btn-primario" onclick={novoArtefato}><Icone nome="mais" tamanho={14} /> Adicionar artefato</button>{/snippet}
          </Vazio>
        {:else}
          <table class="tabela table-fixed">
            <thead><tr><th>Arquivo</th><th class="num w-14">Rev.</th><th class="w-40">Alterada em</th><th class="w-32">Responsável</th><th class="w-36">Situação</th></tr></thead>
            <tbody>
              {#each lista as a (a.id)}
                {@const ultima = ultimaRevisao(a)}
                <tr class="clicavel {selecionado === a.id ? 'selecionada' : ''}" onclick={() => (selecionado = a.id)}>
                  <td class="max-w-0 truncate font-medium" title={a.nome}>{a.nome}</td>
                  <td class="num font-mono">R{ultima?.revision_number}</td>
                  <td class="whitespace-nowrap text-texto-2">{ultima ? dataHora(ultima.created_at) : ''}</td>
                  <td class="text-texto-2">{ultima?.author}</td>
                  <td>
                    {#if a.divergente}<Badge texto="Divergente" cor="amarelo" />
                    {:else if a.revisoes.some((r) => !r.disponivel)}<Badge texto="Aguardando Drive" cor="amarelo" />
                    {:else}<Badge texto="Em dia" cor="verde" />{/if}
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
        {/if}
      </div>
    </section>

    <!-- histórico do artefato escolhido -->
    <section class="card flex min-h-0 flex-col">
      <div class="card-titulo">
        <span class="flex min-w-0 items-center gap-2"><Icone nome="historico" tamanho={15} /><span class="truncate">{artefato ? artefato.nome : 'Histórico de revisões'}</span></span>
        {#if artefato}<button class="btn btn-sm" onclick={() => novaRevisao()}><Icone nome="editar" tamanho={12} /> Nova revisão</button>{/if}
      </div>
      <div class="min-h-0 flex-1 overflow-y-auto p-3">
        {#if !artefato}
          <Vazio titulo="Selecione um artefato" texto="O histórico completo aparece aqui." />
        {:else}
          {#if artefato.divergente}
            <div class="mb-3 flex items-start gap-2 rounded-[3px] border border-alerta/30 bg-alerta-suave px-3 py-2 t-texto text-alerta">
              <Icone nome="ramo" tamanho={16} />
              <span>Há revisões paralelas: mais de uma parte da mesma versão. Nenhuma foi sobrescrita — compare e registre a revisão que une as duas.</span>
            </div>
          {/if}
          <ol class="relative flex flex-col gap-2 border-l border-borda-forte pl-4">
            {#each [...artefato.revisoes].reverse() as r, i (r.revision_id)}
              {@const nBase = numeroDaBase(artefato, r)}
              <li class="relative">
                <!-- o ponto da linha do tempo: a revisão atual em destaque -->
                <span class="absolute top-3 -left-[21px] h-2.5 w-2.5 rounded-full border-2 {i === 0 ? 'border-acento bg-acento' : 'border-borda-forte bg-superficie'}"></span>
                <div class="rounded-[3px] border border-borda bg-superficie-2 px-3 py-2">
                  <div class="flex flex-wrap items-center gap-2">
                    <span class="font-mono font-semibold {i === 0 ? 'text-acento' : ''}">R{r.revision_number}</span>
                    {#if i === 0}<Badge texto="Atual" cor="azul" />{/if}
                    {#if !r.disponivel}<Badge texto="Conteúdo ainda não sincronizado" cor="amarelo" />{/if}
                    <span class="ml-auto t-legenda text-texto-3">{dataHora(r.created_at)}</span>
                  </div>
                  <p class="mt-1 t-texto">{r.change_note}</p>
                  <div class="mt-1 flex flex-wrap items-center gap-x-3 gap-y-0.5 t-legenda text-texto-3">
                    <span>Responsável: <span class="text-texto-2">{r.author}</span></span>
                    {#if nBase}<span>a partir da R{nBase}</span>{/if}
                    {#if r.file_name !== artefato.nome}<span title="Nome do arquivo nesta revisão">arquivo: {r.file_name}</span>{/if}
                    <span class="codigo" title={`SHA-256: ${r.sha256}`}>{hashCurto(r.sha256)}</span>
                  </div>
                  <div class="mt-2 flex gap-1.5">
                    <button class="btn btn-sm" disabled={!r.disponivel} onclick={() => exportar(r)}><Icone nome="baixar" tamanho={12} /> Exportar</button>
                    {#if i !== 0}<button class="btn btn-sm btn-fantasma" onclick={() => novaRevisao(r.revision_id)}><Icone nome="ramo" tamanho={12} /> Revisar a partir desta</button>{/if}
                  </div>
                </div>
              </li>
            {/each}
          </ol>
        {/if}
      </div>
    </section>
  </div>
</div>

<ModalAlteracao bind:aberto={modal} artefato={modalArtefato} base={modalBase} onregistrado={(id) => (selecionado = id)} />
