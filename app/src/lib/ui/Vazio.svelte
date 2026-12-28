<script lang="ts">
  import type { Snippet } from 'svelte';
  let { titulo, texto = '', acao }: { titulo: string; texto?: string; acao?: Snippet } = $props();
</script>

<div class="flex flex-col items-center justify-center gap-2 px-6 py-12 text-center">
  <div class="t-cartao font-medium text-texto">{titulo}</div>
  {#if texto}<p class="max-w-sm t-texto text-texto-2">{texto}</p>{/if}
  {#if acao}<div class="mt-2">{@render acao()}</div>{/if}
</div>
