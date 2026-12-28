<script lang="ts">
  // Registrar uma alteração (o check-in do Vault): um artefato novo (versão 1) ou uma versão nova
  // de um existente. Responsável e justificativa são obrigatórios (o núcleo também confere). Na
  // versão nova o usuário diz de qual versão partiu — fica gravado e permite ver divergências.
  // Se o usuário tinha reservado o arquivo, o núcleo devolve a reserva ao gravar.
  // No artefato novo pede também tipo e título e já gera o código (etapa 2), com cliente e obra
  // padrão do projeto — o resto das propriedades se completa depois, na aba Propriedades.
  import { api } from '$lib/api';
  import { app, definirAutor } from '$lib/estado.svelte';
  import { dataHora } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import { propriedadesVazias, ultimaRevisao, type Artefato } from '$lib/tipos';
  import Modal from '$lib/ui/Modal.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Icone from '$lib/ui/Icone.svelte';

  let {
    aberto = $bindable(false),
    artefato = null,
    base = null,
    pastaInicial = '',
    onregistrado,
  }: {
    aberto?: boolean;
    /** `null` = artefato novo */
    artefato?: Artefato | null;
    /** pasta onde o artefato novo entra (a escolhida na árvore) */
    pastaInicial?: string;
    /** versão-base sugerida (`null` = a mais recente; com reserva, a da reserva) */
    base?: string | null;
    onregistrado?: (artefatoId: string) => void;
  } = $props();

  let arquivo = $state('');
  let baseEscolhida = $state<string | null>(null);
  let nota = $state('');
  // só no artefato novo
  let tipo = $state('');
  let titulo = $state('');
  let gerarCodigo = $state(true);
  let local = $state('');
  let tentou = $state(false);
  let ocupado = $state(false);

  // ao abrir: limpa o formulário e põe a base sugerida (ou a mais recente)
  $effect(() => {
    if (aberto) {
      arquivo = '';
      nota = '';
      tipo = '';
      titulo = '';
      gerarCodigo = true;
      local = pastaInicial;
      tentou = false;
      baseEscolhida = base ?? (artefato ? ultimaRevisao(artefato)?.revision_id : null) ?? null;
    }
  });

  const nomeArquivo = $derived(arquivo.split(/[\\/]/).pop() ?? '');

  async function escolher() {
    const titulo = artefato ? `Arquivo alterado de ${artefato.nome}` : 'Selecione um arquivo de engenharia';
    const a = await api.escolherArquivo(titulo);
    if (a) arquivo = a;
  }

  async function registrar() {
    tentou = true;
    if (!arquivo || !app.autor.trim() || !nota.trim() || !app.projeto) return;
    ocupado = true;
    try {
      const raiz = app.projeto.raiz;
      app.projeto = artefato
        ? await api.adicionarRevisao(raiz, artefato.id, baseEscolhida, arquivo, app.autor, nota)
        : await api.adicionarArtefato(raiz, arquivo, app.autor, nota, local.trim() || null);
      // o artefato registrado: o existente, ou o novo (o que tem o arquivo e só uma versão, sem propriedades)
      const id = artefato?.id ?? app.projeto.artefatos.find((a) => a.nome === nomeArquivo && a.revisoes.length === 1 && !a.historico_propriedades.length)?.id;
      // artefato novo: grava tipo, título, cliente e obra padrão e gera o código
      if (!artefato && id && (tipo || titulo.trim())) {
        const cfg = app.projeto.configuracao;
        const props = { ...propriedadesVazias(), tipo, titulo: titulo.trim(), cliente: cfg.cliente_padrao, obra: cfg.obra_padrao };
        try {
          app.projeto = await api.salvarPropriedades(raiz, id, props, gerarCodigo && !!tipo, app.autor, '');
        } catch (e) {
          toast.erro(`Arquivo registrado, mas as propriedades não: ${(e as Error).message}`);
        }
      }
      toast.ok(artefato ? `Versão nova de "${artefato.nome}" registrada.` : `"${nomeArquivo}" registrado como versão 1.`);
      aberto = false;
      if (id) onregistrado?.(id);
    } catch (e) {
      toast.erro((e as Error).message);
    } finally {
      ocupado = false;
    }
  }
</script>

<Modal bind:aberto titulo={artefato ? `Registrar alteração — ${artefato.nome}` : 'Adicionar artefato'} onenviar={registrar}>
  <div class="flex flex-col gap-3">
    <Campo rotulo="Arquivo" obrigatorio erro={tentou && !arquivo ? 'Escolha o arquivo.' : undefined}
      dica={artefato ? 'O arquivo que você editou no CAD, na planilha ou no editor.' : 'Qualquer formato: DWG, PDF, XLSX, TEX, imagens…'}>
      <div class="flex gap-2">
        <input class="input font-mono" readonly value={arquivo} placeholder="Nenhum arquivo escolhido" title={arquivo} />
        <button class="btn shrink-0" onclick={escolher}><Icone nome="pasta" tamanho={14} /> Escolher…</button>
      </div>
    </Campo>

    {#if !artefato}
      <div class="grade-form">
        <Campo rotulo="Tipo de documento">
          <select class="input" bind:value={tipo}>
            <option value="">— definir depois —</option>
            {#each app.projeto?.configuracao.tipos ?? [] as t (t.sigla)}<option value={t.sigla}>{t.sigla} — {t.nome}</option>{/each}
          </select>
        </Campo>
        <Campo rotulo="Título">
          <input class="input" bind:value={titulo} placeholder="Ex.: Memorial de patolamento" />
        </Campo>
        <Campo rotulo="Pasta" classe="inteiro" dica="Vazio = raiz do projeto. Um caminho novo cria a pasta.">
          <input class="input" bind:value={local} list="pastas-novo" placeholder="(raiz do projeto)" />
          <datalist id="pastas-novo">{#each app.projeto?.pastas ?? [] as p}<option value={p}></option>{/each}</datalist>
        </Campo>
        <label class="inteiro flex items-center gap-2 t-texto {tipo ? '' : 'opacity-50'}">
          <input type="checkbox" class="accent-[var(--acento)]" bind:checked={gerarCodigo} disabled={!tipo} /> Gerar o código agora
        </label>
      </div>
    {/if}

    {#if artefato}
      <Campo rotulo="Versão-base" dica="A versão que você abriu para editar. Partir de uma versão antiga cria um caminho paralelo, que fica marcado.">
        <select class="input" bind:value={baseEscolhida}>
          {#each [...artefato.revisoes].reverse() as r (r.revision_id)}
            <option value={r.revision_id}>v{r.revision_number} · {dataHora(r.created_at)} · {r.author} — {r.change_note}</option>
          {/each}
        </select>
      </Campo>
    {/if}

    <Campo rotulo="Responsável" obrigatorio erro={tentou && !app.autor.trim() ? 'Informe quem está registrando.' : undefined}>
      <input class="input" value={app.autor} oninput={(e) => definirAutor(e.currentTarget.value)} placeholder="Nome ou iniciais" />
    </Campo>

    <Campo rotulo="Justificativa / descrição da mudança" obrigatorio erro={tentou && !nota.trim() ? 'Descreva o que mudou e por quê.' : undefined}>
      <textarea class="input resize-y" rows="3" bind:value={nota} placeholder="Ex.: ajuste de furação conforme revisão do requisito R-014"></textarea>
    </Campo>
  </div>
  {#snippet rodape()}
    <button class="btn" onclick={() => (aberto = false)}>Cancelar</button>
    <button class="btn btn-primario" disabled={ocupado} onclick={registrar}>
      <Icone nome="check" tamanho={14} /> Registrar
    </button>
  {/snippet}
</Modal>
