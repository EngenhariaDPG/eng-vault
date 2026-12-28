<script lang="ts">
  // Aba "Propriedades" do documento: código (gerado uma vez e fixo), título, tipo, disciplina,
  // cliente, obra, ART e propriedades livres. Mesmas travas do núcleo (`propriedades.rs`):
  // fora de "Em trabalho" fica travado, exceto no primeiro preenchimento; o tipo não muda depois
  // que o código foi gerado.
  import { untrack } from 'svelte';
  import { api } from '$lib/api';
  import { app } from '$lib/estado.svelte';
  import { dataHora } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import type { Artefato, Propriedades } from '$lib/tipos';
  import Campo from '$lib/ui/Campo.svelte';
  import Icone from '$lib/ui/Icone.svelte';
  import Badge from '$lib/ui/Badge.svelte';

  let { artefato }: { artefato: Artefato } = $props();

  // cópia editável; a tela-mãe recria esta aba quando o artefato ou as propriedades mudam
  let p = $state<Propriedades>(untrack(() => $state.snapshot(artefato.propriedades) as Propriedades));
  /** propriedades livres como lista (para editar o nome também) */
  let extras = $state<{ nome: string; valor: string }[]>(
    untrack(() => Object.entries(artefato.propriedades.extras).map(([nome, valor]) => ({ nome, valor }))),
  );
  let ocupado = $state(false);

  const cfg = $derived(app.projeto!.configuracao);
  const primeiro = $derived(artefato.historico_propriedades.length === 0);
  const travado = $derived(artefato.estado !== 'em_trabalho' && !primeiro);
  const tipoFixo = $derived(!!artefato.propriedades.codigo && !!artefato.propriedades.tipo);
  const ultimo = $derived(artefato.historico_propriedades[artefato.historico_propriedades.length - 1]);

  // primeiro preenchimento: sugere cliente e obra padrão do projeto
  $effect(() => {
    if (primeiro) {
      untrack(() => {
        if (!p.cliente) p.cliente = cfg.cliente_padrao;
        if (!p.obra) p.obra = cfg.obra_padrao;
      });
    }
  });

  async function salvar(gerar: boolean) {
    if (!app.projeto) return;
    if (!app.autor.trim()) {
      toast.erro('Informe o responsável na barra do topo.');
      return;
    }
    if (gerar && !p.tipo && cfg.modelo_codigo.includes('{TIPO}')) {
      toast.erro('Escolha o tipo do documento antes de gerar o código.');
      return;
    }
    ocupado = true;
    try {
      const dados: Propriedades = {
        ...$state.snapshot(p),
        extras: Object.fromEntries(extras.filter((e) => e.nome.trim()).map((e) => [e.nome.trim(), e.valor])),
      };
      app.projeto = await api.salvarPropriedades(app.projeto.raiz, artefato.id, dados, gerar, app.autor, '');
      const novo = app.projeto.artefatos.find((a) => a.id === artefato.id)?.propriedades.codigo;
      toast.ok(gerar && novo ? `Código ${novo} gerado.` : 'Propriedades salvas.');
    } catch (e) {
      toast.erro((e as Error).message);
    } finally {
      ocupado = false;
    }
  }
</script>

<div class="flex flex-col gap-3">
  <!-- código: a identidade do documento na lista mestra -->
  <div class="flex items-center gap-3 rounded-[3px] border border-borda bg-superficie-2 px-3 py-2">
    <div class="min-w-0 flex-1">
      <div class="rotulo !mb-0">Código do documento</div>
      {#if artefato.propriedades.codigo}
        <div class="flex items-center gap-2">
          <span class="font-mono text-lg font-semibold text-acento">{artefato.propriedades.codigo}</span>
          {#if artefato.codigo_repetido}<Badge texto="Código repetido" cor="vermelho" />{/if}
        </div>
      {:else}
        <div class="t-texto text-texto-3">Ainda sem código. Escolha o tipo e gere: {cfg.modelo_codigo.replace('{PREFIXO}', cfg.prefixo)}</div>
      {/if}
    </div>
    {#if !artefato.propriedades.codigo}
      <button class="btn btn-primario btn-sm" disabled={ocupado || travado} onclick={() => salvar(true)}><Icone nome="mais" tamanho={12} /> Gerar código</button>
    {/if}
  </div>
  {#if artefato.codigo_repetido}
    <p class="t-legenda text-perigo">Outro documento tem o mesmo código (gerado em outro computador sem internet ao mesmo tempo). Mantenha o código no documento correto e cadastre o outro como documento novo.</p>
  {/if}
  {#if travado}
    <p class="flex items-center gap-2 t-legenda text-texto-3"><Icone nome="cadeado" tamanho={12} /> {artefato.estado === 'liberado' ? 'Liberado' : 'Fora de Em trabalho'}: propriedades travadas, como no Vault. Abra nova revisão para alterar.</p>
  {:else if primeiro && artefato.estado !== 'em_trabalho'}
    <p class="t-legenda text-texto-3">Primeiro preenchimento: aceito mesmo fora de Em trabalho, para cadastrar documentos antigos.</p>
  {/if}

  <fieldset class="grade-form" disabled={travado}>
    <Campo rotulo="Título" classe="inteiro">
      <input class="input" bind:value={p.titulo} placeholder="Ex.: Plano de rigging — içamento da torre" />
    </Campo>
    <Campo rotulo="Tipo" dica={tipoFixo ? 'Fixo: o código já foi gerado com este tipo.' : undefined}>
      <select class="input" bind:value={p.tipo} disabled={tipoFixo}>
        <option value="">— sem tipo —</option>
        {#each cfg.tipos as t (t.sigla)}<option value={t.sigla}>{t.sigla} — {t.nome}</option>{/each}
      </select>
    </Campo>
    <Campo rotulo="Disciplina">
      <input class="input" bind:value={p.disciplina} list="disciplinas" placeholder="Mecânica, estrutural, elétrica…" />
      <datalist id="disciplinas"><option value="Mecânica"></option><option value="Estrutural"></option><option value="Elétrica"></option><option value="Segurança do trabalho"></option><option value="HVAC"></option><option value="Civil"></option></datalist>
    </Campo>
    <Campo rotulo="Cliente"><input class="input" bind:value={p.cliente} /></Campo>
    <Campo rotulo="Obra / local"><input class="input" bind:value={p.obra} /></Campo>
    <Campo rotulo="ART"><input class="input font-mono" bind:value={p.art} placeholder="Número da ART" /></Campo>
  </fieldset>

  <fieldset disabled={travado}>
    <div class="mb-1 flex items-center justify-between">
      <span class="rotulo !mb-0">Propriedades livres</span>
      <button class="btn btn-fantasma btn-sm" onclick={() => extras.push({ nome: '', valor: '' })}><Icone nome="mais" tamanho={12} /> Adicionar</button>
    </div>
    {#if extras.length === 0}
      <p class="t-legenda text-texto-3">Ex.: "Folha" = 1/3, "Escala" = 1:50, "Equipamento" = guindaste 70 t.</p>
    {/if}
    {#each extras as e, i}
      <div class="mb-1.5 grid grid-cols-[minmax(0,1fr)_minmax(0,1.6fr)_auto] gap-1.5">
        <input class="input" bind:value={e.nome} placeholder="Nome" />
        <input class="input" bind:value={e.valor} placeholder="Valor" />
        <button class="btn btn-fantasma btn-sm" aria-label="Remover" onclick={() => extras.splice(i, 1)}><Icone nome="x" tamanho={12} /></button>
      </div>
    {/each}
  </fieldset>

  <div class="flex items-center justify-between gap-2 border-t border-borda pt-3">
    <span class="t-legenda text-texto-3">{ultimo ? `Última alteração: ${dataHora(ultimo.created_at)} · ${ultimo.autor}` : 'Nunca preenchidas.'}</span>
    <button class="btn btn-primario" disabled={ocupado || travado} onclick={() => salvar(false)}><Icone nome="check" tamanho={14} /> Salvar propriedades</button>
  </div>
</div>
