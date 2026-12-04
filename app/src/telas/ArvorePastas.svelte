<script lang="ts" module>
  /** Valor especial da seleção: o nó "Arquivo" (obsoletos arquivados). */
  export const ARQUIVO = '#arquivo';
</script>

<script lang="ts">
  // Árvore de pastas lógicas (etapa 3), à esquerda da lista, como a do Autodesk Vault:
  // - "Todos os documentos" (raiz), as pastas aninhadas e o "Arquivo" (obsoletos arquivados);
  // - nova pasta, renomear e remover (só vazia) pelos botões do topo;
  // - arrastar documentos da lista e soltar numa pasta move-os (soltar na raiz tira da pasta).
  // Selecionar uma pasta mostra os documentos dela e das subpastas.
  import { api } from '$lib/api';
  import { app } from '$lib/estado.svelte';
  import { toast } from '$lib/toast.svelte';
  import { dentroDe } from '$lib/tipos';
  import Icone from '$lib/ui/Icone.svelte';

  let { selecionada = $bindable('') }: { selecionada: string } = $props();

  const projeto = $derived(app.projeto!);
  /** pastas fechadas (as outras ficam abertas) */
  let fechadas = $state(new Set<string>());
  /** pasta sob o mouse durante o arrastar */
  let alvo = $state<string | null>(null);
  /** edição em linha: nova pasta (dentro de `pai`) ou renomear (`de`) */
  let edicao = $state<{ modo: 'nova'; pai: string; nome: string } | { modo: 'renomear'; de: string; nome: string } | null>(null);

  /** nome da pasta (a última parte do caminho) */
  const nome = (c: string) => c.slice(c.lastIndexOf('/') + 1);
  const nivel = (c: string) => c.split('/').length;
  /** a pasta aparece se nenhuma das de cima está fechada */
  const visivel = (c: string) => {
    const partes = c.split('/');
    return partes.slice(0, -1).every((_, i) => !fechadas.has(partes.slice(0, i + 1).join('/')));
  };
  const temFilhas = (c: string) => projeto.pastas.some((p) => p.startsWith(c + '/'));
  /** documentos na pasta e nas subpastas (sem os arquivados) */
  const contagem = (c: string) => projeto.artefatos.filter((a) => !a.arquivado && dentroDe(a.pasta, c)).length;
  const arquivados = $derived(projeto.artefatos.filter((a) => a.arquivado).length);

  function alternar(c: string) {
    const f = new Set(fechadas);
    f.has(c) ? f.delete(c) : f.add(c);
    fechadas = f;
  }

  /** Executa uma ação que devolve o projeto; mostra o erro do núcleo, se houver. */
  async function fazer(acao: () => Promise<typeof app.projeto>, ok: string) {
    if (!app.autor.trim()) {
      toast.erro('Informe o responsável na barra do topo.');
      return false;
    }
    try {
      app.projeto = await acao();
      toast.ok(ok);
      return true;
    } catch (e) {
      toast.erro((e as Error).message);
      return false;
    }
  }

  async function confirmarEdicao() {
    if (!edicao || !edicao.nome.trim()) {
      edicao = null;
      return;
    }
    const e = edicao;
    if (e.modo === 'nova') {
      const caminho = e.pai ? `${e.pai}/${e.nome.trim()}` : e.nome.trim();
      if (await fazer(() => api.criarPasta(projeto.raiz, caminho, app.autor), `Pasta "${caminho}" criada.`)) selecionada = caminho;
    } else {
      const pai = e.de.includes('/') ? e.de.slice(0, e.de.lastIndexOf('/')) : '';
      const para = pai ? `${pai}/${e.nome.trim()}` : e.nome.trim();
      if (para !== e.de && (await fazer(() => api.renomearPasta(projeto.raiz, e.de, para, app.autor), `Pasta renomeada para "${para}".`))) {
        if (dentroDe(selecionada, e.de)) selecionada = para + selecionada.slice(e.de.length);
      }
    }
    edicao = null;
  }

  async function remover() {
    if (!selecionada || selecionada === ARQUIVO) return;
    const c = selecionada;
    if (await fazer(() => api.removerPasta(projeto.raiz, c, app.autor), `Pasta "${c}" removida.`)) selecionada = c.includes('/') ? c.slice(0, c.lastIndexOf('/')) : '';
  }

  // --- arrastar e soltar -------------------------------------------------------------------------
  function aoPassar(e: DragEvent, c: string) {
    if (!e.dataTransfer?.types.includes('application/x-engvault-artefatos')) return;
    e.preventDefault();
    e.dataTransfer.dropEffect = 'move';
    alvo = c;
  }
  async function aoSoltar(e: DragEvent, c: string) {
    e.preventDefault();
    alvo = null;
    const ids: string[] = JSON.parse(e.dataTransfer?.getData('application/x-engvault-artefatos') || '[]');
    if (!ids.length) return;
    const nomes = projeto.artefatos.filter((a) => ids.includes(a.id) && a.pasta !== c);
    if (!nomes.length) return;
    await fazer(() => api.moverArtefatos(projeto.raiz, ids, c, app.autor), c ? `Movido para "${c}".` : 'Movido para a raiz do projeto.');
  }

  /** Atributos de alvo de soltura de um nó. */
  const soltavel = (c: string) => ({
    ondragover: (e: DragEvent) => aoPassar(e, c),
    ondragleave: () => (alvo = null),
    ondrop: (e: DragEvent) => aoSoltar(e, c),
  });
</script>

<section class="card flex min-h-0 flex-col">
  <div class="card-titulo">
    Pastas
    <span class="flex items-center gap-0.5 font-normal">
      <button class="btn btn-fantasma btn-sm !px-1.5" title={selecionada && selecionada !== ARQUIVO ? `Nova pasta dentro de "${selecionada}"` : 'Nova pasta'} aria-label="Nova pasta"
        onclick={() => (edicao = { modo: 'nova', pai: selecionada === ARQUIVO ? '' : selecionada, nome: '' })}><Icone nome="mais" tamanho={13} /></button>
      <button class="btn btn-fantasma btn-sm !px-1.5" title="Renomear pasta" aria-label="Renomear pasta" disabled={!selecionada || selecionada === ARQUIVO}
        onclick={() => (edicao = { modo: 'renomear', de: selecionada, nome: nome(selecionada) })}><Icone nome="editar" tamanho={13} /></button>
      <button class="btn btn-fantasma btn-sm !px-1.5" title="Remover pasta (só vazia)" aria-label="Remover pasta" disabled={!selecionada || selecionada === ARQUIVO}
        onclick={remover}><Icone nome="x" tamanho={13} /></button>
    </span>
  </div>

  <div class="min-h-0 flex-1 overflow-y-auto py-1 t-texto" role="tree" aria-label="Pastas do projeto">
    {#snippet campoEdicao(recuo: number)}
      <!-- svelte-ignore a11y_autofocus -->
      <input class="input !h-7 t-legenda" style="margin-left: {recuo}px; width: calc(100% - {recuo + 8}px)" autofocus
        placeholder="Nome da pasta" bind:value={edicao!.nome}
        onkeydown={(e) => { if (e.key === 'Enter') confirmarEdicao(); if (e.key === 'Escape') edicao = null; }} onblur={confirmarEdicao} />
    {/snippet}

    <!-- raiz -->
    <button role="treeitem" aria-selected={selecionada === ''} {...soltavel('')}
      class="flex h-7 w-full items-center gap-1.5 px-2 text-left {selecionada === '' ? 'bg-acento-suave text-acento' : 'hover:bg-superficie-2'} {alvo === '' ? 'outline-2 outline-acento' : ''}"
      onclick={() => (selecionada = '')}>
      <Icone nome="pasta" tamanho={14} /><span class="flex-1 truncate font-medium">Todos os documentos</span>
      <span class="t-legenda text-texto-3">{projeto.artefatos.filter((a) => !a.arquivado).length}</span>
    </button>
    {#if edicao?.modo === 'nova' && edicao.pai === ''}{@render campoEdicao(22)}{/if}

    {#each projeto.pastas as c (c)}
      {#if visivel(c)}
        {@const recuo = 8 + nivel(c) * 14}
        {#if edicao?.modo === 'renomear' && edicao.de === c}
          {@render campoEdicao(recuo)}
        {:else}
          <div role="treeitem" aria-selected={selecionada === c} aria-expanded={temFilhas(c) ? !fechadas.has(c) : undefined} tabindex="0" {...soltavel(c)}
            class="flex h-7 w-full cursor-pointer items-center gap-1 pr-2 {selecionada === c ? 'bg-acento-suave text-acento' : 'hover:bg-superficie-2'} {alvo === c ? 'outline-2 outline-acento' : ''}"
            style="padding-left: {recuo}px" onclick={() => (selecionada = c)} onkeydown={(e) => e.key === 'Enter' && (selecionada = c)}>
            {#if temFilhas(c)}
              <button class="text-texto-3 hover:text-texto" aria-label={fechadas.has(c) ? 'Abrir' : 'Fechar'} onclick={(e) => { e.stopPropagation(); alternar(c); }}>
                <span class="inline-block w-3 text-center transition-transform {fechadas.has(c) ? '' : 'rotate-90'}">›</span>
              </button>
            {:else}<span class="w-3"></span>{/if}
            <Icone nome="pasta" tamanho={13} /><span class="min-w-0 flex-1 truncate" title={c}>{nome(c)}</span>
            <span class="t-legenda text-texto-3">{contagem(c) || ''}</span>
          </div>
        {/if}
        {#if edicao?.modo === 'nova' && edicao.pai === c}{@render campoEdicao(recuo + 14)}{/if}
      {/if}
    {/each}

    <!-- Arquivo: obsoletos guardados fora da lista do dia a dia -->
    <div class="mx-2 my-1 border-t border-borda"></div>
    <button role="treeitem" aria-selected={selecionada === ARQUIVO}
      class="flex h-7 w-full items-center gap-1.5 px-2 text-left {selecionada === ARQUIVO ? 'bg-acento-suave text-acento' : 'text-texto-2 hover:bg-superficie-2'}"
      onclick={() => (selecionada = ARQUIVO)}>
      <Icone nome="arquivo" tamanho={14} /><span class="flex-1 truncate">Arquivo</span>
      <span class="t-legenda text-texto-3">{arquivados || ''}</span>
    </button>
  </div>
  <p class="border-t border-borda px-3 py-1.5 t-legenda text-texto-3">Arraste documentos para uma pasta para mover.</p>
</section>
