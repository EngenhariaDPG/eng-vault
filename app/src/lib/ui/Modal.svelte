<script lang="ts">
  import type { Snippet } from 'svelte';

  let {
    aberto = $bindable(false),
    titulo,
    largura = 'max-w-xl',
    onenviar,
    children,
    rodape,
  }: {
    aberto?: boolean;
    titulo: string;
    largura?: string;
    onenviar?: () => void;
    children: Snippet;
    rodape?: Snippet;
  } = $props();

  let caixa: HTMLDivElement | undefined = $state();

  function tecla(e: KeyboardEvent) {
    if (!aberto) return;
    if (e.key === 'Escape') {
      e.preventDefault();
      e.stopPropagation();
      aberto = false;
    } else if (e.key === 'Enter' && (e.ctrlKey || e.metaKey) && onenviar) {
      e.preventDefault();
      onenviar();
    }
  }

  $effect(() => {
    if (aberto && caixa) {
      const alvo = caixa.querySelector<HTMLElement>('[autofocus], input:not([type=hidden]):not([disabled]), select, textarea');
      setTimeout(() => alvo?.focus(), 0);
    }
  });
</script>

<svelte:window onkeydown={tecla} />

{#if aberto}
  <div class="fixed inset-0 z-40 flex items-start justify-center overflow-y-auto bg-black/55 p-4 pt-[8vh]" role="presentation"
    onmousedown={(e) => { if (e.target === e.currentTarget) aberto = false; }}>
    <div bind:this={caixa} class="card w-full {largura} flex max-h-[84vh] flex-col" role="dialog" aria-modal="true" aria-label={titulo}>
      <div class="flex items-center justify-between border-b border-borda bg-superficie-2 px-4 py-2">
        <h2 class="t-cartao font-semibold">{titulo}</h2>
        <button class="btn btn-fantasma btn-sm" aria-label="Fechar" onclick={() => (aberto = false)}>✕</button>
      </div>
      <div class="overflow-y-auto px-4 py-4">
        {@render children()}
      </div>
      {#if rodape}
        <div class="flex items-center justify-end gap-2 border-t border-borda bg-superficie-2 px-4 py-2.5">
          {#if onenviar}<span class="mr-auto t-legenda text-texto-3"><span class="kbd">Ctrl</span>+<span class="kbd">Enter</span> salva</span>{/if}
          {@render rodape()}
        </div>
      {/if}
    </div>
  </div>
{/if}
