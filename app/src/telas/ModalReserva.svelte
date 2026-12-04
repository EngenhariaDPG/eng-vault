<script lang="ts">
  // Reserva (check-out do Vault):
  // - modo "reservar": exporta a versão atual para editar (opcional) e marca "em edição por mim";
  // - modo "cancelar": devolve a própria reserva sem registrar versão, ou força a de outra pessoa
  //   (com justificativa, que fica no histórico).
  import { api } from '$lib/api';
  import { app } from '$lib/estado.svelte';
  import { dataHora } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import { ultimaRevisao, type Artefato, type EventoReserva } from '$lib/tipos';
  import Modal from '$lib/ui/Modal.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Icone from '$lib/ui/Icone.svelte';

  let { aberto = $bindable(false), artefato, modo, reserva = null }: {
    aberto?: boolean;
    artefato: Artefato | null;
    modo: 'reservar' | 'cancelar';
    /** no modo cancelar: a reserva a fechar */
    reserva?: EventoReserva | null;
  } = $props();

  let exportar = $state(true);
  let nota = $state('');
  let tentou = $state(false);
  let ocupado = $state(false);

  $effect(() => {
    if (aberto) {
      exportar = true;
      nota = '';
      tentou = false;
    }
  });

  /** A reserva é de outra pessoa (cancelar = forçar). */
  const deOutro = $derived(!!reserva && reserva.autor.trim().toLowerCase() !== app.autor.trim().toLowerCase());

  async function confirmar() {
    tentou = true;
    if (!artefato || !app.projeto) return;
    if (!app.autor.trim()) {
      toast.erro('Informe o responsável na barra do topo.');
      return;
    }
    if (modo === 'cancelar' && deOutro && !nota.trim()) return;
    ocupado = true;
    try {
      const raiz = app.projeto.raiz;
      if (modo === 'reservar') {
        const versao = ultimaRevisao(artefato)!;
        // exporta primeiro: se o usuário desistir na caixa "salvar como", nada é reservado
        if (exportar) {
          const destino = await api.escolherDestino(versao.file_name);
          if (!destino) return;
          await api.exportarRevisao(raiz, versao.revision_id, destino);
        }
        app.projeto = await api.reservar(raiz, artefato.id, app.autor, nota);
        toast.ok(`${artefato.nome} reservado para você. Ao terminar, use "Registrar alteração".`);
      } else if (reserva) {
        app.projeto = await api.cancelarReserva(raiz, artefato.id, reserva.event_id, app.autor, deOutro, nota);
        toast.ok(deOutro ? `Reserva de ${reserva.autor} liberada (registrado no histórico).` : 'Reserva cancelada.');
      }
      aberto = false;
    } catch (e) {
      toast.erro((e as Error).message);
    } finally {
      ocupado = false;
    }
  }

  const titulo = $derived(
    !artefato ? '' : modo === 'reservar' ? `Reservar para editar — ${artefato.nome}`
      : deOutro ? `Forçar liberação da reserva — ${artefato.nome}` : `Cancelar reserva — ${artefato.nome}`,
  );
</script>

<Modal bind:aberto {titulo} onenviar={confirmar}>
  {#if artefato}
    <div class="flex flex-col gap-3">
      {#if modo === 'reservar'}
        <p class="t-texto text-texto-2">
          Os outros computadores vão ver que você está editando este arquivo, a partir da
          <span class="font-mono">v{ultimaRevisao(artefato)?.revision_number}</span>. Registrar a alteração devolve a reserva.
        </p>
        <label class="flex items-center gap-2 t-texto">
          <input type="checkbox" class="accent-[var(--acento)]" bind:checked={exportar} />
          Exportar a versão atual para editar (escolher onde salvar)
        </label>
        <Campo rotulo="Observação" dica="Opcional. Ex.: ajuste do raio conforme sondagem.">
          <input class="input" bind:value={nota} />
        </Campo>
        <p class="t-legenda text-texto-3">Sem servidor não há trava rígida: se outro computador reservar offline ao mesmo tempo, o conflito aparece quando o Drive sincronizar.</p>
      {:else if reserva}
        <p class="t-texto text-texto-2">
          Reservado por <span class="font-medium text-texto">{reserva.autor}</span> em {reserva.computador}, desde {dataHora(reserva.created_at)}.
          {#if deOutro}Se a pessoa ainda estiver editando, a alteração dela vai ficar como versão paralela.{:else}Nenhuma versão é registrada.{/if}
        </p>
        {#if deOutro}
          <Campo rotulo="Justificativa" obrigatorio erro={tentou && !nota.trim() ? 'Explique por que está forçando.' : undefined}>
            <input class="input" bind:value={nota} placeholder="Ex.: reservado por engano, combinado por telefone" />
          </Campo>
        {/if}
      {/if}
    </div>
  {/if}
  {#snippet rodape()}
    <button class="btn" onclick={() => (aberto = false)}>Voltar</button>
    <button class="btn {deOutro && modo === 'cancelar' ? 'btn-perigo' : 'btn-primario'}" disabled={ocupado} onclick={confirmar}>
      <Icone nome={modo === 'reservar' ? 'check' : 'x'} tamanho={14} />
      {modo === 'reservar' ? 'Reservar' : deOutro ? 'Forçar liberação' : 'Cancelar reserva'}
    </button>
  {/snippet}
</Modal>
