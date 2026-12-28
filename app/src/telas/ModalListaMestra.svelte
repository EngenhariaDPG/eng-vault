<script lang="ts">
  // Exportar a lista mestra de documentos em PDF (para o cliente) ou planilha (para conferir).
  // Escopo: todos os documentos ou só o resultado da busca atual; obsoletos opcionais.
  import { api } from '$lib/api';
  import { app } from '$lib/estado.svelte';
  import { toast } from '$lib/toast.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import Icone from '$lib/ui/Icone.svelte';

  let { aberto = $bindable(false), idsDaBusca }: {
    aberto?: boolean;
    /** ids do resultado da busca atual (`null` = a busca está vazia) */
    idsDaBusca: string[] | null;
  } = $props();

  let formato = $state<'pdf' | 'xlsx'>('pdf');
  let escopo = $state<'todos' | 'busca'>('todos');
  let obsoletos = $state(false);
  let ocupado = $state(false);

  $effect(() => {
    if (aberto) escopo = idsDaBusca ? 'busca' : 'todos';
  });

  async function exportar() {
    if (!app.projeto) return;
    const nome = `Lista mestra - ${app.projeto.nome.replace(/[\\/:*?"<>|]/g, '-')}.${formato}`;
    const destino = await api.escolherDestino(nome);
    if (!destino) return;
    ocupado = true;
    try {
      await api.exportarListaMestra(app.projeto.raiz, formato, destino, escopo === 'busca' ? idsDaBusca : null, obsoletos, app.autor || '—');
      toast.ok(`Lista mestra gravada em ${destino}`);
      aberto = false;
    } catch (e) {
      toast.erro((e as Error).message);
    } finally {
      ocupado = false;
    }
  }
</script>

<Modal bind:aberto titulo="Lista mestra de documentos" onenviar={exportar}>
  <div class="flex flex-col gap-3">
    <p class="t-texto text-texto-2">Uma linha por documento: código, título, tipo, revisão, estado, data da liberação, versão, cliente e obra.</p>
    <div class="grid grid-cols-2 gap-2" role="radiogroup" aria-label="Formato">
      {#each [{ v: 'pdf', t: 'PDF', d: 'Para mandar ao cliente ou anexar (A4 deitado).' }, { v: 'xlsx', t: 'Planilha (.xlsx)', d: 'Com filtros, para conferir e ordenar.' }] as f (f.v)}
        <label class="flex cursor-pointer items-start gap-2 rounded-[3px] border px-3 py-2 {formato === f.v ? 'border-acento bg-acento-suave' : 'border-borda hover:border-borda-forte'}">
          <input type="radio" class="mt-1 accent-[var(--acento)]" name="formato" value={f.v} bind:group={formato} />
          <span><span class="t-texto font-medium">{f.t}</span><br /><span class="t-legenda text-texto-3">{f.d}</span></span>
        </label>
      {/each}
    </div>
    <div class="flex flex-col gap-1.5 t-texto">
      <label class="flex items-center gap-2"><input type="radio" class="accent-[var(--acento)]" name="escopo" value="todos" bind:group={escopo} /> Todos os documentos do projeto</label>
      <label class="flex items-center gap-2 {idsDaBusca ? '' : 'opacity-50'}"><input type="radio" class="accent-[var(--acento)]" name="escopo" value="busca" bind:group={escopo} disabled={!idsDaBusca} />
        Só o resultado da busca atual{idsDaBusca ? ` (${idsDaBusca.length})` : ''}</label>
      <label class="mt-1 flex items-center gap-2"><input type="checkbox" class="accent-[var(--acento)]" bind:checked={obsoletos} /> Incluir obsoletos</label>
    </div>
  </div>
  {#snippet rodape()}
    <button class="btn" onclick={() => (aberto = false)}>Cancelar</button>
    <button class="btn btn-primario" disabled={ocupado} onclick={exportar}><Icone nome="baixar" tamanho={14} /> Exportar…</button>
  {/snippet}
</Modal>
