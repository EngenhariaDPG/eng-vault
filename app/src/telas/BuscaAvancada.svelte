<script lang="ts" module>
  // Busca avançada dos documentos (etapa 2): texto livre + filtros por tipo, estado, cliente e
  // obra, "só reservados por mim" e "ocultar obsoletos". Buscas salvas ficam neste computador,
  // por projeto (como as "saved searches" do Vault, que também são por usuário).
  import type { Artefato, EstadoCiclo } from '$lib/tipos';

  /** Os filtros da busca. */
  export interface Filtro {
    texto: string;
    tipo: string;
    estado: EstadoCiclo | '';
    cliente: string;
    obra: string;
    minhas: boolean;
    ocultarObsoletos: boolean;
  }

  /** Busca vazia (mostra tudo). */
  export function filtroVazio(): Filtro {
    return { texto: '', tipo: '', estado: '', cliente: '', obra: '', minhas: false, ocultarObsoletos: false };
  }

  /** Normaliza para comparar sem acento nem maiúsculas ("Sabiá" = "sabia"). */
  const norm = (s: string) => s.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase();

  /** `true` se o artefato passa no filtro. `autor` = o responsável deste computador. */
  export function passa(a: Artefato, f: Filtro, autor: string): boolean {
    const p = a.propriedades;
    if (f.texto.trim()) {
      const alvo = norm([p.codigo ?? '', p.titulo, a.nome, p.cliente, p.obra, p.art, p.disciplina, ...Object.values(p.extras)].join(' '));
      if (!norm(f.texto).split(/\s+/).every((t) => alvo.includes(t))) return false;
    }
    if (f.tipo && p.tipo !== f.tipo) return false;
    if (f.estado && a.estado !== f.estado) return false;
    if (f.cliente && norm(p.cliente) !== norm(f.cliente)) return false;
    if (f.obra && norm(p.obra) !== norm(f.obra)) return false;
    if (f.minhas && !a.reservas.some((r) => norm(r.autor.trim()) === norm(autor.trim()))) return false;
    if (f.ocultarObsoletos && a.estado === 'obsoleto') return false;
    return true;
  }

  /** Quantos filtros (além do texto) estão ligados. */
  export function filtrosLigados(f: Filtro): number {
    return [f.tipo, f.estado, f.cliente, f.obra].filter(Boolean).length + Number(f.minhas) + Number(f.ocultarObsoletos);
  }
</script>

<script lang="ts">
  import { app } from '$lib/estado.svelte';
  import { ESTADOS } from '$lib/situacao';
  import Icone from '$lib/ui/Icone.svelte';

  let { filtro = $bindable() }: { filtro: Filtro } = $props();

  let aberta = $state(false);
  const projeto = $derived(app.projeto!);
  const unicos = (k: 'cliente' | 'obra') =>
    [...new Set(projeto.artefatos.map((a) => a.propriedades[k]).filter(Boolean))].sort((a, b) => a.localeCompare(b));

  // --- buscas salvas (localStorage, por projeto; falha de storage = sem buscas salvas) --------
  const chave = $derived(`engvault-buscas-${projeto.id}`);
  let salvas = $state<{ nome: string; filtro: Filtro }[]>([]);
  $effect(() => {
    try {
      salvas = JSON.parse(localStorage.getItem(chave) ?? '[]');
    } catch {
      salvas = [];
    }
  });
  function gravarSalvas() {
    try {
      localStorage.setItem(chave, JSON.stringify(salvas));
    } catch {
      /* sem storage: a busca vale só nesta sessão */
    }
  }
  let nomeNova = $state('');
  function salvarBusca() {
    const nome = nomeNova.trim();
    if (!nome) return;
    salvas = [...salvas.filter((s) => s.nome !== nome), { nome, filtro: $state.snapshot(filtro) as Filtro }];
    gravarSalvas();
    nomeNova = '';
  }
  function removerBusca(nome: string) {
    salvas = salvas.filter((s) => s.nome !== nome);
    gravarSalvas();
  }

  const ligados = $derived(filtrosLigados(filtro));
</script>

<div class="flex flex-col gap-2 border-b border-borda px-3 py-2">
  <div class="flex items-center gap-2">
    <label class="flex h-7 min-w-0 flex-1 items-center gap-2 rounded-[2px] border border-borda bg-superficie px-2 t-legenda text-texto-3">
      <Icone nome="busca" tamanho={13} />
      <input class="w-full bg-transparent text-texto outline-none placeholder:text-texto-3" placeholder="Buscar por código, título, arquivo, cliente, obra, ART…" bind:value={filtro.texto} />
    </label>
    <button class="btn btn-sm {aberta || ligados ? 'border-acento/50 text-acento' : ''}" onclick={() => (aberta = !aberta)} aria-expanded={aberta}>
      Filtros{ligados ? ` (${ligados})` : ''}
    </button>
    {#if salvas.length}
      <select class="input !h-7 !w-40 t-legenda" aria-label="Buscas salvas"
        onchange={(e) => { const s = salvas.find((x) => x.nome === e.currentTarget.value); if (s) filtro = structuredClone(s.filtro); e.currentTarget.value = ''; }}>
        <option value="">Buscas salvas…</option>
        {#each salvas as s (s.nome)}<option value={s.nome}>{s.nome}</option>{/each}
      </select>
    {/if}
  </div>

  {#if aberta}
    <div class="grid grid-cols-4 gap-2">
      <select class="input !h-7 t-legenda" bind:value={filtro.tipo} aria-label="Tipo">
        <option value="">Todos os tipos</option>
        {#each projeto.configuracao.tipos as t (t.sigla)}<option value={t.sigla}>{t.sigla} — {t.nome}</option>{/each}
      </select>
      <select class="input !h-7 t-legenda" bind:value={filtro.estado} aria-label="Estado">
        <option value="">Todos os estados</option>
        {#each Object.entries(ESTADOS) as [e, info] (e)}<option value={e}>{info.rotulo}</option>{/each}
      </select>
      <select class="input !h-7 t-legenda" bind:value={filtro.cliente} aria-label="Cliente">
        <option value="">Todos os clientes</option>
        {#each unicos('cliente') as c}<option value={c}>{c}</option>{/each}
      </select>
      <select class="input !h-7 t-legenda" bind:value={filtro.obra} aria-label="Obra">
        <option value="">Todas as obras</option>
        {#each unicos('obra') as o}<option value={o}>{o}</option>{/each}
      </select>
    </div>
    <div class="flex flex-wrap items-center gap-x-4 gap-y-1.5 t-legenda">
      <label class="flex items-center gap-1.5"><input type="checkbox" class="accent-[var(--acento)]" bind:checked={filtro.minhas} /> Só reservados por mim</label>
      <label class="flex items-center gap-1.5"><input type="checkbox" class="accent-[var(--acento)]" bind:checked={filtro.ocultarObsoletos} /> Ocultar obsoletos</label>
      <button class="btn btn-fantasma btn-sm" onclick={() => (filtro = filtroVazio())}>Limpar</button>
      <span class="ml-auto flex items-center gap-1.5">
        <input class="input !h-7 !w-44 t-legenda" placeholder="Nome para salvar a busca" bind:value={nomeNova} onkeydown={(e) => e.key === 'Enter' && salvarBusca()} />
        <button class="btn btn-sm" disabled={!nomeNova.trim()} onclick={salvarBusca}>Salvar busca</button>
      </span>
    </div>
    {#if salvas.length}
      <div class="flex flex-wrap gap-1.5 t-legenda">
        {#each salvas as s (s.nome)}
          <span class="flex items-center gap-1 rounded-[2px] border border-borda px-1.5 py-px">
            <button class="hover:text-acento" onclick={() => (filtro = structuredClone(s.filtro))}>{s.nome}</button>
            <button class="text-texto-3 hover:text-perigo" aria-label={`Apagar a busca ${s.nome}`} onclick={() => removerBusca(s.nome)}><Icone nome="x" tamanho={10} /></button>
          </span>
        {/each}
      </div>
    {/if}
  {/if}
</div>
