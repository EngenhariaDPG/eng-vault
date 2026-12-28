<script lang="ts">
  let {
    abas,
    atual = $bindable(),
  }: { abas: { id: string; rotulo: string; contagem?: number }[]; atual: string } = $props();
</script>

<div class="flex gap-1 overflow-x-auto border-b border-borda" role="tablist">
  {#each abas as a (a.id)}
    <button role="tab" aria-selected={atual === a.id}
      class="-mb-px shrink-0 border-b-2 px-3 whitespace-nowrap py-2 t-texto font-medium transition-colors
        {atual === a.id ? 'border-acento text-texto' : 'border-transparent text-texto-2 hover:text-texto'}"
      onclick={() => (atual = a.id)}>
      {a.rotulo}{#if a.contagem !== undefined}<span class="ml-1.5 font-mono t-legenda text-texto-3">{a.contagem}</span>{/if}
    </button>
  {/each}
</div>
