<script lang="ts">
  // Início (sem projeto aberto): criar um projeto, abrir uma pasta ou escolher um recente.
  // A pasta pode ser local ou estar dentro do Google Drive for desktop (o EngVault não fala com
  // o Google: quem sincroniza é o Drive).
  import { onMount } from 'svelte';
  import { api } from '$lib/api';
  import { app, abrir } from '$lib/estado.svelte';
  import { dataHora } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import type { Recente } from '$lib/tipos';
  import Icone from '$lib/ui/Icone.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';

  let recentes = $state<Recente[] | null>(null);
  let nome = $state('');
  let ocupado = $state(false);

  onMount(async () => {
    recentes = (await api.estadoInicial()).recentes;
  });

  async function criar() {
    if (!nome.trim()) {
      toast.erro('Informe o nome do projeto antes de escolher a pasta.');
      return;
    }
    const pasta = await api.escolherPasta('Escolha a pasta do projeto');
    if (!pasta) return;
    ocupado = true;
    try {
      app.projeto = await api.criarProjeto(pasta, nome);
      toast.ok(`Projeto "${app.projeto.nome}" criado.`);
      nome = '';
    } catch (e) {
      toast.erro((e as Error).message);
    } finally {
      ocupado = false;
    }
  }

  async function abrirPasta() {
    const pasta = await api.escolherPasta('Selecione a pasta que contém ENGVAULT_DATA');
    if (pasta) await abrir(pasta);
  }

  async function esquecer(r: Recente) {
    recentes = await api.esquecerRecente(r.path);
  }
</script>

<div class="mx-auto flex w-full max-w-6xl flex-col gap-4 px-6 py-8">
  <div>
    <h1 class="titulo-pagina">Projetos</h1>
    <p class="sub">Cada versão fica guardada sem ser sobrescrita, com responsável e justificativa; reserva, ciclo de vida e revisão formal como no Autodesk Vault. Use uma pasta local ou uma pasta do Google Drive for desktop.</p>
  </div>

  <div class="grid grid-cols-[minmax(0,22rem)_minmax(0,1fr)] gap-4">
    <section class="card self-start">
      <div class="card-titulo">Começar</div>
      <div class="flex flex-col gap-3 p-4">
        <label>
          <span class="rotulo">Nome do novo projeto</span>
          <input class="input" placeholder="Ex.: Unique Sabiá — Plano de rigging" bind:value={nome}
            onkeydown={(e) => e.key === 'Enter' && criar()} />
        </label>
        <button class="btn btn-primario" disabled={ocupado} onclick={criar}>
          <Icone nome="mais" tamanho={14} /> Criar na pasta escolhida…
        </button>
        <div class="flex items-center gap-2 t-legenda text-texto-3"><span class="flex-1 border-t border-borda"></span>ou<span class="flex-1 border-t border-borda"></span></div>
        <button class="btn" onclick={abrirPasta}>
          <Icone nome="pasta" tamanho={14} /> Abrir projeto existente…
        </button>
      </div>
    </section>

    <section class="card min-w-0">
      <div class="card-titulo">Recentes neste computador</div>
      {#if recentes === null}
        <Carregando />
      {:else if recentes.length === 0}
        <Vazio titulo="Nenhum projeto aberto ainda" texto="Crie um projeto ou abra uma pasta EngVault existente." />
      {:else}
        <table class="tabela table-fixed">
          <thead><tr><th>Projeto</th><th>Pasta</th><th class="num w-40">Último acesso</th><th class="w-12"></th></tr></thead>
          <tbody>
            {#each recentes as r (r.path)}
              <tr class="clicavel" onclick={() => abrir(r.path)}>
                <td class="font-medium">{r.name}</td>
                <td class="max-w-0 truncate t-legenda text-texto-2" title={r.path}>{r.path}</td>
                <td class="num t-legenda text-texto-2">{dataHora(r.last_opened)}</td>
                <td>
                  <button class="btn btn-fantasma btn-sm" title="Tirar da lista (a pasta não é apagada)" aria-label="Tirar da lista"
                    onclick={(e) => { e.stopPropagation(); esquecer(r); }}>
                    <Icone nome="x" tamanho={12} />
                  </button>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
    </section>
  </div>
</div>
