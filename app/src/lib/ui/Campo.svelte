<script lang="ts">
  import type { Snippet } from 'svelte';
  let {
    rotulo,
    erro = undefined,
    obrigatorio = false,
    dica = undefined,
    classe = '',
    children,
  }: { rotulo: string; erro?: string; obrigatorio?: boolean; dica?: string; classe?: string; children: Snippet } = $props();
</script>

<div class={classe}>
  <span class="rotulo">{rotulo}{#if obrigatorio}<span class="text-perigo"> *</span>{/if}</span>
  {@render children()}
  {#if erro}
    <p class="mt-1 t-legenda text-perigo">{erro}</p>
  {:else if dica}
    <p class="mt-1 t-legenda text-texto-3">{dica}</p>
  {/if}
</div>
