<script lang="ts">
  // Configurações do projeto (etapas 2 e 3): código dos documentos, categorias (tipos) com regras
  // próprias — ciclo de vida, modelo de código e padrão de revisão —, padrão da revisão formal e
  // cliente/obra padrão. Salvar grava um evento novo (vale o mais recente) — nada é reescrito.
  import { untrack } from 'svelte';
  import { api } from '$lib/api';
  import { app } from '$lib/estado.svelte';
  import { dataHora } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import type { DadosConfiguracao } from '$lib/tipos';
  import Campo from '$lib/ui/Campo.svelte';
  import Icone from '$lib/ui/Icone.svelte';

  const projeto = $derived(app.projeto!);

  /** Cópia editável só dos dados (o evento tem também id, autor e data). */
  function copiar(): DadosConfiguracao {
    const c = $state.snapshot(app.projeto!.configuracao);
    return { prefixo: c.prefixo, modelo_codigo: c.modelo_codigo, tipos: c.tipos, padrao_revisao: c.padrao_revisao, cliente_padrao: c.cliente_padrao, obra_padrao: c.obra_padrao };
  }
  let d = $state<DadosConfiguracao>(untrack(copiar));
  let ocupado = $state(false);

  /** Siglas em uso: não podem ser removidas (o núcleo também confere). */
  const emUso = $derived(new Set(projeto.artefatos.map((a) => a.propriedades.tipo).filter(Boolean)));

  /** Exemplo do código com o modelo atual (sequência 12, primeiro tipo). */
  const exemplo = $derived.by(() => {
    const tipo = d.tipos[0]?.sigla.toUpperCase() || 'TIPO';
    return d.modelo_codigo
      .replace('{PREFIXO}', d.prefixo.toUpperCase())
      .replace('{TIPO}', tipo)
      .replace('{ANO}', String(new Date().getFullYear()))
      .replace(/\{SEQ(?::(\d))?\}/, (_, n) => '12'.padStart(Number(n ?? 4), '0'));
  });

  const MODELOS = ['{PREFIXO}-{TIPO}-{SEQ}', '{PREFIXO}-{ANO}-{TIPO}-{SEQ:3}', '{TIPO}-{SEQ}', '{PREFIXO}-{SEQ:5}'];

  async function salvar() {
    if (!app.autor.trim()) {
      toast.erro('Informe o responsável na barra do topo.');
      return;
    }
    ocupado = true;
    try {
      app.projeto = await api.salvarConfiguracao(projeto.raiz, $state.snapshot(d), app.autor);
      d = copiar();
      toast.ok('Configuração salva. Vale para os próximos códigos e liberações.');
    } catch (e) {
      toast.erro((e as Error).message);
    } finally {
      ocupado = false;
    }
  }
</script>

<div class="mx-auto flex w-full max-w-6xl flex-col gap-3 px-5 py-4">
  <div class="flex items-end justify-between gap-4">
    <div>
      <h1 class="titulo-pagina">Configurações do projeto</h1>
      <p class="sub">
        {projeto.configuracao.autor ? `Última alteração: ${dataHora(projeto.configuracao.created_at)} · ${projeto.configuracao.autor}.` : 'Configuração de fábrica (ainda não alterada).'}
        Ficam na pasta do projeto: valem para todos os computadores.
      </p>
    </div>
    <button class="btn btn-primario" disabled={ocupado} onclick={salvar}><Icone nome="check" tamanho={14} /> Salvar configuração</button>
  </div>

  <div class="grid grid-cols-2 gap-3">
    <section class="card">
      <div class="card-titulo">Código dos documentos</div>
      <div class="flex flex-col gap-3 p-4">
        <Campo rotulo="Prefixo da empresa" dica="Letras e números, sem espaços.">
          <input class="input font-mono uppercase" bind:value={d.prefixo} maxlength="10" />
        </Campo>
        <Campo rotulo="Modelo do código" dica={'Marcadores: {PREFIXO} {TIPO} {ANO} {SEQ} (4 dígitos) ou {SEQ:n}. A sequência é por tipo (e por ano, se usar {ANO}).'}>
          <input class="input font-mono" bind:value={d.modelo_codigo} list="modelos" />
          <datalist id="modelos">{#each MODELOS as m}<option value={m}></option>{/each}</datalist>
        </Campo>
        <div class="rounded-[3px] border border-borda bg-superficie-2 px-3 py-2 t-texto">
          Exemplo: <span class="font-mono font-semibold text-acento">{exemplo}</span>
        </div>
        <p class="t-legenda text-texto-3">Códigos já gerados não mudam: o modelo novo vale para os próximos.</p>
      </div>
    </section>

    <section class="card">
      <div class="card-titulo">Revisão formal e padrões</div>
      <div class="flex flex-col gap-3 p-4">
        <div>
          <span class="rotulo">Padrão da revisão (ao liberar)</span>
          <div class="flex flex-col gap-1.5">
            {#each [{ v: 'numeros', t: 'Números', e: 'Rev. 0, Rev. 1, Rev. 2…' }, { v: 'letras', t: 'Letras', e: 'Rev. A, Rev. B, Rev. C…' }] as o (o.v)}
              <label class="flex cursor-pointer items-center gap-2 rounded-[3px] border px-3 py-2 {d.padrao_revisao === o.v ? 'border-acento bg-acento-suave' : 'border-borda'}">
                <input type="radio" class="accent-[var(--acento)]" name="padrao" value={o.v} bind:group={d.padrao_revisao} />
                <span class="t-texto font-medium">{o.t}</span><span class="t-legenda text-texto-3">{o.e}</span>
              </label>
            {/each}
          </div>
          <p class="mt-1 t-legenda text-texto-3">As revisões já dadas ficam como estão; a próxima liberação usa o padrão novo.</p>
        </div>
        <Campo rotulo="Cliente padrão" dica="Sugerido nos documentos novos."><input class="input" bind:value={d.cliente_padrao} /></Campo>
        <Campo rotulo="Obra padrão"><input class="input" bind:value={d.obra_padrao} /></Campo>
      </div>
    </section>
  </div>

  <section class="card">
    <div class="card-titulo">
      Categorias (tipos de documento)
      <button class="btn btn-sm" onclick={() => d.tipos.push({ sigla: '', nome: '', ciclo: 'simples', modelo_codigo: null, padrao_revisao: null })}><Icone nome="mais" tamanho={12} /> Adicionar categoria</button>
    </div>
    <p class="border-b border-borda px-4 py-2 t-legenda text-texto-3">
      Cada categoria pode ter regras próprias. <b>Ciclo</b>: "Simples" libera direto; "Com revisão" exige passar por Em revisão (conferência);
      "Sem ciclo" é só versões (fotos, correspondência, registros). <b>Modelo</b> e <b>Revisão</b> vazios = os do projeto.
    </p>
    <table class="tabela table-fixed">
      <thead><tr><th class="w-24">Sigla</th><th>Nome</th><th class="w-36">Ciclo de vida</th><th class="w-28">Revisão</th><th class="w-52">Modelo do código</th><th class="w-28">Em uso</th><th class="w-12"></th></tr></thead>
      <tbody>
        {#each d.tipos as t, i}
          {@const usado = emUso.has(t.sigla.toUpperCase())}
          <tr>
            <td><input class="input !h-7 font-mono uppercase" bind:value={t.sigla} maxlength="6" disabled={usado} title={usado ? 'Em uso: a sigla não muda' : ''} /></td>
            <td><input class="input !h-7" bind:value={t.nome} /></td>
            <td>
              <select class="input !h-7 t-legenda" bind:value={t.ciclo} aria-label="Ciclo de vida">
                <option value="simples">Simples</option>
                <option value="com_revisao">Com revisão</option>
                <option value="sem_ciclo">Sem ciclo</option>
              </select>
            </td>
            <td>
              <select class="input !h-7 t-legenda" bind:value={t.padrao_revisao} aria-label="Padrão de revisão">
                <option value={null}>Do projeto</option>
                <option value="numeros">0, 1, 2…</option>
                <option value="letras">A, B, C…</option>
              </select>
            </td>
            <td>
              <input class="input !h-7 font-mono t-legenda" placeholder="do projeto" aria-label="Modelo do código"
                value={t.modelo_codigo ?? ''} oninput={(e) => (t.modelo_codigo = e.currentTarget.value.trim() ? e.currentTarget.value : null)} />
            </td>
            <td class="t-legenda text-texto-2">{usado ? `${projeto.artefatos.filter((a) => a.propriedades.tipo === t.sigla.toUpperCase()).length} documento(s)` : '—'}</td>
            <td>
              <button class="btn btn-fantasma btn-sm" disabled={usado} aria-label="Remover tipo" title={usado ? 'Em uso: não pode ser removido' : 'Remover'}
                onclick={() => d.tipos.splice(i, 1)}><Icone nome="x" tamanho={12} /></button>
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  </section>
</div>
