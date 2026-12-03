<script lang="ts">
  // Um ícone da família dos dois programas (`./icones.ts`, F6-R07). Nome que não existe não desenha
  // nada (o teste `icones.test.ts` garante que os nomes usados existem).
  import { ICONES, TRACO } from './icones';

  let { nome, tamanho = 16 }: { nome: string; tamanho?: number } = $props();
</script>

<svg width={tamanho} height={tamanho} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width={TRACO} stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  <path d={ICONES[nome] ?? ''} />
</svg>
