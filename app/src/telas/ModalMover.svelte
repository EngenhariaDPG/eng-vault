<script lang="ts">
  // Mover documentos para uma pasta (etapa 3). Alternativa ao arrastar e soltar na árvore:
  // escolhe uma pasta existente ou digita uma nova (é criada ao mover).
  import { api } from '$lib/api';
  import { app } from '$lib/estado.svelte';
  import { toast } from '$lib/toast.svelte';
  import type { Artefato } from '$lib/tipos';
  import Modal from '$lib/ui/Modal.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Icone from '$lib/ui/Icone.svelte';

  let { aberto = $bindable(false), artefatos }: { aberto?: boolean; artefatos: Artefato[] } = $props();

  let destino = $state('');
  let ocupado = $state(false);

  $effect(() => {
    if (aberto) destino = artefatos[0]?.pasta ?? '';
  });

  async function mover() {
    if (!app.projeto || !artefatos.length) return;
    if (!app.autor.trim()) {
      toast.erro('Informe o responsável na barra do topo.');
      return;
    }
    ocupado = true;
    try {
      app.projeto = await api.moverArtefatos(app.projeto.raiz, artefatos.map((a) => a.id), destino.trim(), app.autor);
      toast.ok(destino.trim() ? `Movido para "${destino.trim()}".` : 'Movido para a raiz do projeto.');
      aberto = false;
    } catch (e) {
      toast.erro((e as Error).message);
    } finally {
      ocupado = false;
    }
  }
</script>

<Modal bind:aberto titulo={artefatos.length === 1 ? `Mover — ${artefatos[0].propriedades.titulo || artefatos[0].nome}` : `Mover ${artefatos.length} documentos`} onenviar={mover}>
  <Campo rotulo="Pasta de destino" dica={'Escolha na lista ou digite um caminho novo (ex.: 02 Desenhos/Detalhes) — a pasta é criada. Vazio = raiz do projeto.'}>
    <input class="input" bind:value={destino} list="pastas-destino" placeholder="(raiz do projeto)" />
    <datalist id="pastas-destino">{#each app.projeto?.pastas ?? [] as p}<option value={p}></option>{/each}</datalist>
  </Campo>
  <p class="mt-2 t-legenda text-texto-3">Só a organização muda: o conteúdo, as versões e o histórico ficam como estão.</p>
  {#snippet rodape()}
    <button class="btn" onclick={() => (aberto = false)}>Cancelar</button>
    <button class="btn btn-primario" disabled={ocupado} onclick={mover}><Icone nome="pasta" tamanho={14} /> Mover</button>
  {/snippet}
</Modal>
