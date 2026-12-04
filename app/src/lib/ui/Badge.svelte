<script lang="ts">
  // A etiqueta de situação: uma das cinco cores da suíte Eng (`$lib/situacao`).
  import { CLASSE_ETIQUETA, type Cor } from '../situacao';
  let { texto, cor = 'cinza' }: { texto: string; cor?: Cor } = $props();
</script>

<span class="inline-flex items-center rounded-[2px] border px-1.5 py-px t-legenda font-medium whitespace-nowrap {CLASSE_ETIQUETA[cor]}" data-cor={cor}>{texto}</span>
