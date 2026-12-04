<script lang="ts">
  // A moldura da janela, igual à do Eng CRM/ERP: barra do topo (logotipo, menu, ferramentas),
  // faixa de aviso, a tela e o rodapé com os atalhos. Sem projeto aberto mostra o Início.
  //
  // Telas por endereço (`#/artefatos`, `#/kaizen`), como no Eng: Alt+1 e Alt+2 trocam.
  import { onMount } from 'svelte';
  import { api } from '$lib/api';
  import { app, definirAutor, fechar, recarregar } from '$lib/estado.svelte';
  import { salvarTema } from '$lib/preferencias';
  import { contar } from '$lib/formato';
  import Icone from '$lib/ui/Icone.svelte';
  import Toasts from '$lib/ui/Toasts.svelte';
  import Inicio from './telas/Inicio.svelte';
  import Artefatos from './telas/Artefatos.svelte';
  import Kaizen from './telas/Kaizen.svelte';
  import Configuracoes from './telas/Configuracoes.svelte';

  /** As telas do menu (a ordem é a das teclas Alt+1, Alt+2). */
  const TELAS = [
    { caminho: '/artefatos', rotulo: 'Artefatos', tecla: '1' },
    { caminho: '/kaizen', rotulo: 'Kaizen / PDCA', tecla: '2' },
    { caminho: '/configuracoes', rotulo: 'Configurações', tecla: '3' },
  ];

  let caminho = $state(lerCaminho());
  let escuro = $state(document.documentElement.classList.contains('dark'));
  let avisoInicial = $state<string | null>(null);

  function lerCaminho() {
    const c = location.hash.replace(/^#/, '');
    return TELAS.some((t) => t.caminho === c) ? c : '/artefatos';
  }

  onMount(() => {
    const aoMudar = () => (caminho = lerCaminho());
    window.addEventListener('hashchange', aoMudar);
    api.estadoInicial().then((e) => {
      app.versao = e.versao;
      avisoInicial = e.aviso;
    });
    return () => window.removeEventListener('hashchange', aoMudar);
  });

  function alternarTema() {
    escuro = !escuro;
    document.documentElement.classList.toggle('dark', escuro);
    salvarTema(escuro);
  }

  /** `true` se o foco está num campo de digitação (aí as teclas de atalho não valem). */
  function emCampo(e: KeyboardEvent) {
    const t = e.target as HTMLElement;
    return t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.tagName === 'SELECT' || t.isContentEditable);
  }

  /** Atalhos da suíte: Alt+número troca de tela, N = novo, F5 = atualizar do disco. */
  function tecla(e: KeyboardEvent) {
    if (!app.projeto) return;
    if (e.key === 'F5') {
      e.preventDefault();
      recarregar();
      return;
    }
    if (emCampo(e) || document.querySelector('[role=dialog]')) return;
    if (e.altKey && /^[0-9]$/.test(e.key)) {
      const t = TELAS.find((x) => x.tecla === e.key);
      if (t) {
        e.preventDefault();
        location.hash = '#' + t.caminho;
      }
    } else if (e.key.toLowerCase() === 'n' && !e.ctrlKey && !e.altKey && !e.metaKey) {
      // "N" = novo registro na tela atual: cada tela escuta este evento
      e.preventDefault();
      window.dispatchEvent(new CustomEvent('eng:novo'));
    }
  }

  const avisos = $derived(app.projeto?.avisos ?? []);
  const divergentes = $derived(app.projeto?.artefatos.filter((a) => a.divergente || a.reservas.length > 1).length ?? 0);
  /** reservas do responsável deste computador (lembrete no rodapé, como o "checked out to me" do Vault) */
  const minhasReservas = $derived(
    app.projeto?.artefatos.filter((a) => a.reservas.some((r) => r.autor.trim().toLowerCase() === app.autor.trim().toLowerCase())).length ?? 0,
  );
</script>

<svelte:window onkeydown={tecla} />

<div class="flex h-full flex-col">
  <header class="relative z-30 flex h-11 shrink-0 items-center gap-3 border-b border-borda bg-barra px-3">
    <!-- o logotipo do programa: a única coisa da barra que muda entre os programas da suíte -->
    <button class="flex shrink-0 items-center gap-2" title="Início" onclick={fechar}>
      <img src="/icone.svg" alt="" class="h-5 w-5" />
      <span class="t-texto font-semibold">EngVault</span>
    </button>
    {#if app.projeto}
      <span class="h-5 border-l border-borda"></span>
      <nav class="flex min-w-0 items-center gap-0.5" aria-label="Menu">
        {#each TELAS as t (t.caminho)}
          <a href={'#' + t.caminho} title={`${t.rotulo} (Alt+${t.tecla})`}
            class="flex h-7 items-center rounded-[2px] px-2.5 t-texto whitespace-nowrap transition-colors
              {caminho === t.caminho ? 'bg-acento-suave text-acento' : 'text-texto-2 hover:bg-superficie-2 hover:text-texto'}">
            {t.rotulo}
          </a>
        {/each}
      </nav>
      <div class="ml-auto"></div>
      <!-- o projeto aberto: clicar volta ao Início para trocar -->
      <button class="flex h-7 max-w-80 min-w-0 items-center gap-2 rounded-[2px] border border-borda bg-superficie px-2 t-legenda text-texto-2 hover:border-acento/50"
        title={`${app.projeto.raiz}\nClique para trocar de projeto`} onclick={fechar}>
        <Icone nome="pasta" tamanho={13} />
        <span class="truncate text-texto">{app.projeto.nome}</span>
      </button>
      <!-- quem registra as alterações neste computador (vai em cada revisão e melhoria) -->
      <label class="flex h-7 items-center gap-1.5 rounded-[2px] border border-borda bg-superficie pl-2 t-legenda text-texto-3
        {app.autor.trim() ? '' : 'border-alerta/60'}" title="Responsável pelos registros feitos neste computador">
        <Icone nome="clientes" tamanho={13} />
        <input class="h-6 w-28 bg-transparent pr-2 t-legenda text-texto outline-none placeholder:text-texto-3"
          placeholder="Responsável" value={app.autor} oninput={(e) => definirAutor(e.currentTarget.value)} />
      </label>
      <button class="btn btn-fantasma btn-sm" onclick={() => recarregar()} aria-label="Atualizar do disco" title="Atualizar do disco (F5)">
        <Icone nome="recarregar" tamanho={14} />
      </button>
    {:else}
      <div class="ml-auto"></div>
    {/if}
    <button class="btn btn-fantasma btn-sm" onclick={alternarTema} aria-label="Alternar tema" title={escuro ? 'Tema claro (papel)' : 'Tema grafite'}>
      <Icone nome={escuro ? 'sol' : 'lua'} tamanho={14} />
    </button>
  </header>

  {#if avisoInicial}
    <div class="border-b border-alerta/30 bg-alerta-suave px-4 py-2 t-texto text-alerta" role="alert">{avisoInicial}</div>
  {/if}
  {#if avisos.length}
    <!-- avisos de leitura: nada foi apagado nem alterado automaticamente -->
    <details class="border-b border-alerta/30 bg-alerta-suave px-4 py-2 t-texto text-alerta" role="alert">
      <summary class="cursor-pointer">{contar(avisos.length, 'aviso', 'avisos')} ao ler o projeto. Nenhum registro foi alterado.</summary>
      <ul class="mt-1 list-disc pl-5 t-legenda">
        {#each avisos as a}<li>{a}</li>{/each}
      </ul>
    </details>
  {/if}

  <main class="min-h-0 flex-1 overflow-y-auto">
    {#if !app.projeto}
      <Inicio />
    {:else if caminho === '/kaizen'}
      <Kaizen />
    {:else if caminho === '/configuracoes'}
      <Configuracoes />
    {:else}
      <Artefatos />
    {/if}
  </main>

  <footer class="flex h-6 shrink-0 items-center gap-4 overflow-hidden border-t border-borda bg-barra px-3 font-mono t-legenda whitespace-nowrap text-texto-3">
    {#if app.projeto}
      {#if divergentes}
        <span><span class="text-alerta">●</span> {contar(divergentes, 'artefato com conflito', 'artefatos com conflito')}</span>
      {:else}
        <span><span class="text-ok">●</span> Tudo certo</span>
      {/if}
      {#if minhasReservas}<span class="text-acento">{contar(minhasReservas, 'arquivo reservado por você', 'arquivos reservados por você')}</span>{/if}
      <span class="hidden md:inline"><span class="kbd">N</span> novo · <span class="kbd">Alt 1–3</span> telas · <span class="kbd">F5</span> atualizar do disco</span>
    {/if}
    <span class="ml-auto">EngVault {app.versao}</span>
  </footer>
</div>
<Toasts />
