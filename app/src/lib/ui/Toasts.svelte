<script lang="ts">
  import { toasts, remover } from '../toast.svelte';
</script>

<div class="pointer-events-none fixed right-4 bottom-4 z-50 flex w-80 flex-col gap-2">
  {#each toasts as t (t.id)}
    <div role="status"
      class="pointer-events-auto flex items-start gap-2 rounded-[4px] border px-3 py-2.5 t-texto shadow-lg
        {t.tipo === 'erro' ? 'border-perigo/30 bg-perigo-suave text-perigo' : t.tipo === 'ok' ? 'border-ok/30 bg-ok-suave text-ok' : 'border-borda bg-superficie text-texto'}">
      <span class="flex-1 leading-snug">{t.texto}</span>
      <button class="opacity-60 hover:opacity-100" aria-label="Fechar" onclick={() => remover(t.id)}>✕</button>
    </div>
  {/each}
</div>
