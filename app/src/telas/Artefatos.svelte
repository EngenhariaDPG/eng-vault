<script lang="ts">
  // Artefatos: a lista de arquivos controlados (esquerda) e o detalhe do escolhido (direita), no
  // vocabulário do Autodesk Vault:
  // - versão (v1, v2…) = cada arquivo registrado; revisão (Rev. 0, Rev. 1…) = emissão formal;
  // - reservar (check-out) / registrar alteração (check-in);
  // - estados: Em trabalho, Em revisão, Liberado, Obsoleto;
  // - propriedades com código automático, busca avançada e lista mestra (etapa 2);
  // - pastas lógicas, mover (botão ou arrastar) e arquivamento dos obsoletos (etapa 3).
  // A faixa de ferramentas segue a dos programas da suíte Eng.
  import { onMount } from 'svelte';
  import { api } from '$lib/api';
  import { app, recarregar } from '$lib/estado.svelte';
  import { contar, data, dataHora, hashCurto } from '$lib/formato';
  import { ESTADOS, rotuloRevisao } from '$lib/situacao';
  import { toast } from '$lib/toast.svelte';
  import { dentroDe, nomeDoTipo, ultimaRevisao, type Artefato, type EstadoCiclo, type EventoReserva, type Revisao } from '$lib/tipos';
  import Icone from '$lib/ui/Icone.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Abas from '$lib/ui/Abas.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import ModalAlteracao from './ModalAlteracao.svelte';
  import ModalEstado from './ModalEstado.svelte';
  import ModalReserva from './ModalReserva.svelte';
  import ModalListaMestra from './ModalListaMestra.svelte';
  import AbaPropriedades from './AbaPropriedades.svelte';
  import ArvorePastas, { ARQUIVO } from './ArvorePastas.svelte';
  import ModalMover from './ModalMover.svelte';
  import BuscaAvancada, { filtroVazio, passa, filtrosLigados, type Filtro } from './BuscaAvancada.svelte';

  let selecionado = $state<string | null>(app.projeto?.artefatos[0]?.id ?? null);
  let filtro = $state<Filtro>(filtroVazio());
  let aba = $state('propriedades');
  let modalLista = $state(false);
  /** pasta escolhida na árvore ("" = todos; `ARQUIVO` = arquivados) */
  let pastaAtual = $state('');
  let modalMover = $state(false);

  // modais
  let modalAlteracao = $state(false);
  let alteracaoArtefato = $state<Artefato | null>(null);
  let alteracaoBase = $state<string | null>(null);
  let modalEstado = $state(false);
  let estadoSugerido = $state<EstadoCiclo | null>(null);
  let modalReserva = $state(false);
  let reservaModo = $state<'reservar' | 'cancelar'>('reservar');
  let reservaAlvo = $state<EventoReserva | null>(null);

  const projeto = $derived(app.projeto!);
  /** documentos em ordem de código (os sem código no fim, por nome), filtrados pela busca */
  const lista = $derived(
    projeto.artefatos
      // pasta: a escolhida e as subpastas; os arquivados só aparecem no nó "Arquivo"
      .filter((a) => (pastaAtual === ARQUIVO ? a.arquivado : !a.arquivado && dentroDe(a.pasta, pastaAtual)))
      .filter((a) => passa(a, filtro, app.autor))
      .sort((a, b) => {
        const ca = a.propriedades.codigo, cb = b.propriedades.codigo;
        if (!!ca !== !!cb) return ca ? -1 : 1;
        return (ca ?? '').localeCompare(cb ?? '') || a.nome.localeCompare(b.nome);
      }),
  );
  /** ids do resultado da busca (pasta + filtros) para a lista mestra (`null` = tudo) */
  const idsDaBusca = $derived(filtro.texto.trim() || filtrosLigados(filtro) || pastaAtual ? lista.map((a) => a.id) : null);
  const artefato = $derived(projeto.artefatos.find((a) => a.id === selecionado) ?? null);
  const totalVersoes = $derived(projeto.artefatos.reduce((n, a) => n + a.revisoes.length, 0));

  /** `true` se o responsável deste computador é quem reservou. */
  const minha = (r: EventoReserva) => r.autor.trim().toLowerCase() === app.autor.trim().toLowerCase();
  const reservaMinha = $derived(artefato?.reservas.find(minha) ?? null);
  const reservaDeOutro = $derived(artefato?.reservas.find((r) => !minha(r)) ?? null);
  const editavel = $derived(artefato?.estado === 'em_trabalho');

  /** Número da versão-base, para "a partir da v2". */
  function numeroDaBase(a: Artefato, r: Revisao): number | null {
    const base = a.revisoes.find((x) => x.revision_id === r.parent_revision_id)
      ?? a.revisoes.find((x) => x.sha256 === r.parent_sha256 && x.revision_number < r.revision_number);
    return base?.revision_number ?? null;
  }

  /** Revisões formais por versão ("v3" → ["0"]), para marcar as versões liberadas. */
  const revisoesDaVersao = $derived.by(() => {
    const m = new Map<string, string[]>();
    for (const e of artefato?.ciclo ?? []) {
      if (e.revisao_formal !== null) m.set(e.revision_id, [...(m.get(e.revision_id) ?? []), e.revisao_formal]);
    }
    return m;
  });

  /** Atividade = mudanças de estado + reservas, da mais nova para a mais antiga. */
  const atividade = $derived.by(() => {
    if (!artefato) return [];
    const nVersao = (id: string | null) => artefato.revisoes.find((v) => v.revision_id === id)?.revision_number;
    const itens = [
      ...artefato.ciclo.map((e) => ({
        id: e.event_id, quando: e.created_at, autor: e.autor, nota: e.nota, icone: 'estado',
        texto: e.para === 'liberado' ? `Liberado como ${rotuloRevisao(e.revisao_formal)} (v${nVersao(e.revision_id)})`
          : e.de === 'liberado' && e.para === 'em_trabalho' ? 'Nova revisão aberta'
          : `${ESTADOS[e.de].rotulo} → ${ESTADOS[e.para].rotulo}`,
      })),
      ...artefato.historico_reservas.map((e) => ({
        id: e.event_id, quando: e.created_at, autor: e.autor, nota: e.nota, icone: e.acao === 'reservar' ? 'cadeado' : 'destravar',
        texto: e.acao === 'reservar' ? `Reservado para edição em ${e.computador} (a partir da v${nVersao(e.revision_id)})`
          : e.acao === 'concluir' ? `Reserva devolvida com a v${nVersao(e.revision_id)}`
          : e.acao === 'cancelar' ? 'Reserva cancelada' : 'Reserva de outra pessoa liberada à força',
      })),
    ];
    return itens.sort((a, b) => b.quando.localeCompare(a.quando));
  });

  // --- ações -----------------------------------------------------------------------------------

  function novoArtefato() {
    alteracaoArtefato = null;
    alteracaoBase = null;
    modalAlteracao = true;
  }

  /** Check-in: registra versão nova. A base sugerida é a da própria reserva, se houver. */
  function registrarAlteracao(base: string | null = null) {
    if (!artefato) return;
    alteracaoArtefato = artefato;
    alteracaoBase = base ?? reservaMinha?.revision_id ?? null;
    modalAlteracao = true;
  }

  function abrirEstado(sugerido: EstadoCiclo | null = null) {
    estadoSugerido = sugerido;
    modalEstado = true;
  }

  function abrirReserva(modo: 'reservar' | 'cancelar', r: EventoReserva | null = null) {
    reservaModo = modo;
    reservaAlvo = r;
    modalReserva = true;
  }

  async function exportar(r: Revisao) {
    const destino = await api.escolherDestino(r.file_name);
    if (!destino) return;
    try {
      await api.exportarRevisao(projeto.raiz, r.revision_id, destino);
      toast.ok(`v${r.revision_number} exportada para ${destino}`);
    } catch (e) {
      toast.erro((e as Error).message);
    }
  }

  /** Arquiva o obsoleto escolhido (ou o devolve à lista, se já está no Arquivo). */
  async function alternarArquivo() {
    if (!artefato || !app.autor.trim()) {
      if (!app.autor.trim()) toast.erro('Informe o responsável na barra do topo.');
      return;
    }
    try {
      const arquivar = !artefato.arquivado;
      app.projeto = await api.arquivar(projeto.raiz, artefato.id, arquivar, app.autor);
      toast.ok(arquivar ? 'Documento arquivado (fica no nó Arquivo).' : 'Documento de volta à lista.');
    } catch (e) {
      toast.erro((e as Error).message);
    }
  }

  /** Começa a arrastar uma linha: leva o id do documento para a árvore de pastas. */
  function arrastar(e: DragEvent, a: Artefato) {
    e.dataTransfer?.setData('application/x-engvault-artefatos', JSON.stringify([a.id]));
    if (e.dataTransfer) e.dataTransfer.effectAllowed = 'move';
  }

  /** Exporta a versão liberada (a que vai para o cliente). */
  function exportarLiberada() {
    const v = artefato?.revisoes.find((x) => x.revision_id === artefato?.versao_liberada);
    if (v) exportar(v);
  }

  // "N" (atalho da suíte) = adicionar artefato
  onMount(() => {
    const novo = () => novoArtefato();
    window.addEventListener('eng:novo', novo);
    return () => window.removeEventListener('eng:novo', novo);
  });
</script>

<div class="flex h-full flex-col gap-3 px-5 py-4">
  <div>
    <h1 class="titulo-pagina">Artefatos</h1>
    <p class="sub">{contar(projeto.artefatos.length, 'artefato', 'artefatos')} · {contar(totalVersoes, 'versão', 'versões')} · projeto criado em {data(projeto.criado_em)}</p>
  </div>

  <!-- faixa de ferramentas (como a dos programas de CAD); os grupos seguem o Autodesk Vault -->
  <div class="faixa self-start">
    <div class="faixa-grupo">
      <div class="faixa-botoes">
        <button class="faixa-botao destaque" onclick={novoArtefato} title="Adicionar artefato (N)"><Icone nome="mais" tamanho={20} />Adicionar artefato</button>
        <button class="faixa-botao" disabled={!artefato?.versao_liberada} onclick={exportarLiberada} title="Exportar a versão com a última revisão formal"><Icone nome="baixar" tamanho={20} />Exportar liberada</button>
      </div>
      <div class="faixa-nome">Arquivo</div>
    </div>
    <div class="faixa-grupo">
      <div class="faixa-botoes">
        <button class="faixa-botao" disabled={!artefato || !editavel || !!artefato?.reservas.length} onclick={() => abrirReserva('reservar')}
          title={!editavel ? 'Só arquivos Em trabalho podem ser reservados' : 'Reservar para editar (check-out)'}><Icone nome="cadeado" tamanho={20} />Reservar</button>
        <button class="faixa-botao" disabled={!artefato || !editavel || !!reservaDeOutro} onclick={() => registrarAlteracao()}
          title="Registrar alteração (check-in)"><Icone nome="editar" tamanho={20} />Registrar alteração</button>
        <button class="faixa-botao" disabled={!artefato?.reservas.length} onclick={() => abrirReserva('cancelar', reservaMinha ?? reservaDeOutro)}><Icone nome="destravar" tamanho={20} />Cancelar reserva</button>
      </div>
      <div class="faixa-nome">Edição</div>
    </div>
    <div class="faixa-grupo">
      <div class="faixa-botoes">
        <button class="faixa-botao" disabled={!artefato?.estados_permitidos.includes('liberado')} onclick={() => abrirEstado('liberado')}><Icone nome="emitir" tamanho={20} />Liberar</button>
        <button class="faixa-botao" disabled={!artefato || !artefato.estados_permitidos.length} onclick={() => abrirEstado()}
          title={artefato?.sem_ciclo ? 'A categoria deste documento não tem ciclo de vida' : ''}><Icone nome="estado" tamanho={20} />Mudar estado</button>
      </div>
      <div class="faixa-nome">Ciclo de vida</div>
    </div>
    <div class="faixa-grupo">
      <div class="faixa-botoes">
        <button class="faixa-botao" disabled={!artefato} onclick={() => (modalMover = true)} title="Mover para outra pasta (ou arraste para a árvore)"><Icone nome="pasta" tamanho={20} />Mover</button>
        <button class="faixa-botao" disabled={!artefato || (artefato.estado !== 'obsoleto' && !artefato.arquivado)} onclick={alternarArquivo}
          title={artefato?.arquivado ? 'Tirar do Arquivo' : 'Arquivar (só obsoletos)'}><Icone nome="arquivo" tamanho={20} />{artefato?.arquivado ? 'Desarquivar' : 'Arquivar'}</button>
      </div>
      <div class="faixa-nome">Organizar</div>
    </div>
    <div class="faixa-grupo">
      <div class="faixa-botoes">
        <button class="faixa-botao" disabled={!projeto.artefatos.length} onclick={() => (modalLista = true)} title="Lista mestra em PDF ou planilha"><Icone nome="lista" tamanho={20} />Lista mestra</button>
      </div>
      <div class="faixa-nome">Relatórios</div>
    </div>
    <div class="faixa-grupo">
      <div class="faixa-botoes">
        <button class="faixa-botao" onclick={() => recarregar()} title="Atualizar do disco (F5)"><Icone nome="recarregar" tamanho={20} />Atualizar</button>
      </div>
      <div class="faixa-nome">Projeto</div>
    </div>
  </div>

  <div class="grid min-h-0 flex-1 grid-cols-[13.5rem_minmax(0,1.25fr)_minmax(0,1fr)] gap-3">
    <ArvorePastas bind:selecionada={pastaAtual} />
    <!-- lista de artefatos -->
    <section class="card flex min-h-0 flex-col">
      <div class="card-titulo">
        <span class="min-w-0 truncate">{pastaAtual === ARQUIVO ? 'Arquivo' : pastaAtual || 'Todos os documentos'}</span>
        <span class="font-normal t-legenda text-texto-3">{lista.length === projeto.artefatos.length ? contar(lista.length, 'documento', 'documentos') : `${lista.length} de ${projeto.artefatos.length}`}</span>
      </div>
      <BuscaAvancada bind:filtro />
      <div class="min-h-0 flex-1 overflow-y-auto">
        {#if projeto.artefatos.length === 0}
          <Vazio titulo="Nenhum arquivo registrado ainda" texto="Adicione o primeiro arquivo do projeto: ele vira a versão 1, Em trabalho.">
            {#snippet acao()}<button class="btn btn-primario" onclick={novoArtefato}><Icone nome="mais" tamanho={14} /> Adicionar artefato</button>{/snippet}
          </Vazio>
        {:else}
          {#if lista.length === 0}
            <Vazio titulo="Nada encontrado" texto="Nenhum documento passa nesta busca. Limpe os filtros para ver todos." />
          {/if}
          <table class="tabela table-fixed" class:hidden={lista.length === 0}>
            <thead><tr><th class="w-32">Código</th><th>Título / arquivo</th><th class="w-16">Tipo</th><th class="num w-14">Ver.</th><th class="w-20">Rev.</th><th class="w-28">Estado</th><th class="w-24">Reserva</th></tr></thead>
            <tbody>
              {#each lista as a (a.id)}
                {@const ultima = ultimaRevisao(a)}
                <tr class="clicavel {selecionado === a.id ? 'selecionada' : ''}" onclick={() => (selecionado = a.id)}
                  draggable="true" ondragstart={(e) => arrastar(e, a)}>
                  <td class="max-w-0 font-mono t-legenda">
                    {#if a.propriedades.codigo}
                      <span class="truncate font-semibold {a.codigo_repetido ? 'text-perigo' : ''}" title={a.codigo_repetido ? 'Código repetido em outro documento' : a.propriedades.codigo}>{a.propriedades.codigo}</span>
                    {:else}<span class="text-texto-3">—</span>{/if}
                  </td>
                  <td class="max-w-0">
                    <span class="flex min-w-0 items-center gap-1.5">
                      <span class="truncate font-medium" title={a.propriedades.titulo || a.nome}>{a.propriedades.titulo || a.nome}</span>
                      {#if a.divergente || a.ciclo_divergente}<span class="shrink-0 text-alerta" title="Versões ou estados paralelos"><Icone nome="ramo" tamanho={13} /></span>{/if}
                      {#if a.revisoes.some((r) => !r.disponivel)}<span class="shrink-0 text-alerta" title="Conteúdo ainda não sincronizado pelo Drive"><Icone nome="nuvem" tamanho={13} /></span>{/if}
                    </span>
                    {#if a.propriedades.titulo}<span class="block truncate t-legenda text-texto-3" title={ultima ? `${a.nome} · alterado em ${dataHora(ultima.created_at)}` : a.nome}>{a.nome}</span>{/if}
                  </td>
                  <td class="font-mono t-legenda text-texto-2" title={a.propriedades.tipo ? nomeDoTipo(projeto.configuracao, a.propriedades.tipo) : ''}>{a.propriedades.tipo || ''}</td>
                  <td class="num font-mono">v{ultima?.revision_number}</td>
                  <td class="font-mono t-legenda whitespace-nowrap {a.revisao_formal === null ? 'text-texto-3' : ''}">{rotuloRevisao(a.revisao_formal)}</td>
                  <td>{#if a.sem_ciclo}<Badge texto="Só versões" cor="cinza" />{:else}<Badge texto={ESTADOS[a.estado].rotulo} cor={ESTADOS[a.estado].cor} />{/if}</td>
                  <td class="max-w-0">
                    {#if a.reservas.length > 1}
                      <Badge texto="Conflito" cor="vermelho" />
                    {:else if a.reservas.length === 1}
                      <span class="flex min-w-0 items-center gap-1 t-legenda {minha(a.reservas[0]) ? 'text-acento' : 'text-texto-2'}" title={`Reservado por ${a.reservas[0].autor} em ${a.reservas[0].computador}`}>
                        <Icone nome="cadeado" tamanho={12} /><span class="truncate">{minha(a.reservas[0]) ? 'Você' : a.reservas[0].autor}</span>
                      </span>
                    {/if}
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
        {/if}
      </div>
    </section>

    <!-- detalhe do artefato escolhido -->
    <section class="card flex min-h-0 flex-col">
      <div class="card-titulo">
        <span class="flex min-w-0 items-center gap-2"><Icone nome="documento" tamanho={15} />
          {#if artefato?.propriedades.codigo}<span class="shrink-0 font-mono text-acento">{artefato.propriedades.codigo}</span>{/if}
          <span class="truncate" title={artefato?.nome}>{artefato ? artefato.propriedades.titulo || artefato.nome : 'Detalhe do documento'}</span></span>
        {#if artefato}
          <span class="flex shrink-0 items-center gap-1.5 font-normal">
            {#if artefato.revisao_formal !== null}<span class="font-mono t-legenda text-texto-2">{rotuloRevisao(artefato.revisao_formal)}</span>{/if}
            <Badge texto={ESTADOS[artefato.estado].rotulo} cor={ESTADOS[artefato.estado].cor} />
          </span>
        {/if}
      </div>
      {#if !artefato}
        <Vazio titulo="Selecione um artefato" texto="Versões, estado e reservas aparecem aqui." />
      {:else}
        <!-- onde está + avisos do artefato: arquivado, reserva, conflito, divergência, travado -->
        <div class="flex flex-col gap-2 px-3 pt-3">
          <div class="flex items-center gap-1.5 t-legenda text-texto-3">
            <Icone nome="pasta" tamanho={12} />
            <button class="truncate hover:text-acento" title="Mostrar a pasta" onclick={() => (pastaAtual = artefato!.arquivado ? ARQUIVO : artefato!.pasta)}>{artefato.pasta || 'Raiz do projeto'}</button>
            {#if artefato.propriedades.tipo}<span>· {nomeDoTipo(projeto.configuracao, artefato.propriedades.tipo)}</span>{/if}
            {#if artefato.sem_ciclo}<span>· só versões (categoria sem ciclo de vida)</span>{/if}
          </div>
          {#if artefato.arquivado}
            <div class="flex items-center gap-2 rounded-[3px] border border-borda bg-superficie-2 px-3 py-2 t-texto text-texto-2">
              <Icone nome="arquivo" tamanho={16} />
              <span class="min-w-0 flex-1">Arquivado: obsoleto guardado com todo o histórico, fora da lista do dia a dia e da lista mestra.</span>
              <button class="btn btn-sm" onclick={alternarArquivo}>Desarquivar</button>
            </div>
          {/if}
          {#if artefato.reservas.length > 1}
            <div class="flex items-start gap-2 rounded-[3px] border border-perigo/30 bg-perigo-suave px-3 py-2 t-texto text-perigo">
              <Icone nome="alerta" tamanho={16} />
              <span>Conflito de reserva: {artefato.reservas.map((r) => `${r.autor} (${r.computador})`).join(' e ')} reservaram ao mesmo tempo, provavelmente offline. Combinem quem registra primeiro; o outro cancela a reserva.</span>
            </div>
          {:else if artefato.reservas.length === 1}
            {@const r = artefato.reservas[0]}
            <div class="flex items-center gap-2 rounded-[3px] border px-3 py-2 t-texto {minha(r) ? 'border-acento/40 bg-acento-suave text-texto' : 'border-alerta/30 bg-alerta-suave text-alerta'}">
              <Icone nome="cadeado" tamanho={16} />
              <span class="min-w-0 flex-1">
                {minha(r) ? 'Você reservou' : `Reservado por ${r.autor}`} em {r.computador}, desde {dataHora(r.created_at)}{r.nota ? ` — ${r.nota}` : ''}
              </span>
              {#if minha(r)}
                <button class="btn btn-sm btn-primario" onclick={() => registrarAlteracao()}><Icone nome="editar" tamanho={12} /> Registrar alteração</button>
              {/if}
            </div>
          {/if}
          {#if artefato.divergente}
            <div class="flex items-start gap-2 rounded-[3px] border border-alerta/30 bg-alerta-suave px-3 py-2 t-texto text-alerta">
              <Icone nome="ramo" tamanho={16} />
              <span>Há versões paralelas: a versão atual tem uma "irmã" que parte da mesma base. Nenhuma foi sobrescrita — compare e registre a versão que une as duas; isso encerra o aviso.</span>
            </div>
          {/if}
          {#if !editavel}
            <div class="flex items-center gap-2 rounded-[3px] border border-borda bg-superficie-2 px-3 py-2 t-texto text-texto-2">
              <Icone nome="cadeado" tamanho={16} />
              <span class="min-w-0 flex-1">{ESTADOS[artefato.estado].rotulo}: travado para alterações.</span>
              <button class="btn btn-sm" onclick={() => abrirEstado('em_trabalho')}>
                {artefato.estado === 'liberado' ? 'Abrir nova revisão' : artefato.estado === 'obsoleto' ? 'Reativar' : 'Voltar para Em trabalho'}
              </button>
            </div>
          {/if}
        </div>

        <div class="px-2"><Abas abas={[{ id: 'propriedades', rotulo: 'Propriedades' }, { id: 'versoes', rotulo: 'Versões', contagem: artefato.revisoes.length }, { id: 'atividade', rotulo: 'Atividade', contagem: atividade.length }]} bind:atual={aba} /></div>

        <div class="min-h-0 flex-1 overflow-y-auto p-3">
          {#if aba === 'propriedades'}
            <!-- recria a aba quando muda o documento ou chega uma alteração das propriedades -->
            {#key `${artefato.id}-${artefato.historico_propriedades.length}-${artefato.estado}`}
              <AbaPropriedades {artefato} />
            {/key}
          {:else if aba === 'versoes'}
            <ol class="relative flex flex-col gap-2 border-l border-borda-forte pl-4">
              {#each [...artefato.revisoes].reverse() as r, i (r.revision_id)}
                {@const nBase = numeroDaBase(artefato, r)}
                {@const revs = revisoesDaVersao.get(r.revision_id) ?? []}
                <li class="relative">
                  <!-- o ponto da linha do tempo: a versão atual em destaque -->
                  <span class="absolute top-3 -left-[21px] h-2.5 w-2.5 rounded-full border-2 {i === 0 ? 'border-acento bg-acento' : 'border-borda-forte bg-superficie'}"></span>
                  <div class="rounded-[3px] border border-borda bg-superficie-2 px-3 py-2">
                    <div class="flex flex-wrap items-center gap-2">
                      <span class="font-mono font-semibold {i === 0 ? 'text-acento' : ''}">v{r.revision_number}</span>
                      {#if i === 0}<Badge texto="Atual" cor="azul" />{/if}
                      {#each revs as rev}<Badge texto={rotuloRevisao(rev)} cor="verde" />{/each}
                      {#if !r.disponivel}<Badge texto="Conteúdo ainda não sincronizado" cor="amarelo" />{/if}
                      <span class="ml-auto t-legenda text-texto-3">{dataHora(r.created_at)}</span>
                    </div>
                    <p class="mt-1 t-texto">{r.change_note}</p>
                    <div class="mt-1 flex flex-wrap items-center gap-x-3 gap-y-0.5 t-legenda text-texto-3">
                      <span>Responsável: <span class="text-texto-2">{r.author}</span></span>
                      {#if nBase}<span>a partir da v{nBase}</span>{/if}
                      {#if r.file_name !== artefato.nome}<span title="Nome do arquivo nesta versão">arquivo: {r.file_name}</span>{/if}
                      <span class="codigo" title={`SHA-256: ${r.sha256}`}>{hashCurto(r.sha256)}</span>
                    </div>
                    <div class="mt-2 flex gap-1.5">
                      <button class="btn btn-sm" disabled={!r.disponivel} onclick={() => exportar(r)}><Icone nome="baixar" tamanho={12} /> Exportar</button>
                      {#if i !== 0 && editavel && !reservaDeOutro}<button class="btn btn-sm btn-fantasma" onclick={() => registrarAlteracao(r.revision_id)}><Icone nome="ramo" tamanho={12} /> Nova versão a partir desta</button>{/if}
                    </div>
                  </div>
                </li>
              {/each}
            </ol>
          {:else if atividade.length === 0}
            <Vazio titulo="Sem atividade ainda" texto="Reservas e mudanças de estado aparecem aqui." />
          {:else}
            <ol class="flex flex-col gap-1.5">
              {#each atividade as it (it.id)}
                <li class="flex items-start gap-2.5 rounded-[3px] border border-borda px-3 py-2">
                  <span class="mt-0.5 text-texto-3"><Icone nome={it.icone} tamanho={14} /></span>
                  <div class="min-w-0 flex-1">
                    <div class="flex flex-wrap items-center gap-x-2">
                      <span class="t-texto">{it.texto}</span>
                      <span class="ml-auto t-legenda text-texto-3">{dataHora(it.quando)} · {it.autor}</span>
                    </div>
                    {#if it.nota}<p class="t-legenda text-texto-2">{it.nota}</p>{/if}
                  </div>
                </li>
              {/each}
            </ol>
          {/if}
        </div>
      {/if}
    </section>
  </div>
</div>

<ModalAlteracao bind:aberto={modalAlteracao} artefato={alteracaoArtefato} base={alteracaoBase} pastaInicial={pastaAtual === ARQUIVO ? '' : pastaAtual} onregistrado={(id) => (selecionado = id)} />
<ModalEstado bind:aberto={modalEstado} {artefato} sugerido={estadoSugerido} />
<ModalReserva bind:aberto={modalReserva} {artefato} modo={reservaModo} reserva={reservaAlvo} />
<ModalListaMestra bind:aberto={modalLista} {idsDaBusca} />
<ModalMover bind:aberto={modalMover} artefatos={artefato ? [artefato] : []} />
