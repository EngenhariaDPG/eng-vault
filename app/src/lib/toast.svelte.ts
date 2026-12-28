export type TipoToast = 'ok' | 'erro' | 'info';
export interface Toast {
  id: number;
  tipo: TipoToast;
  texto: string;
}

let seq = 0;
export const toasts = $state<Toast[]>([]);

function adicionar(tipo: TipoToast, texto: string, ms = 3500) {
  const id = ++seq;
  toasts.push({ id, tipo, texto });
  setTimeout(() => remover(id), tipo === 'erro' ? ms * 2 : ms);
}

export function remover(id: number) {
  const i = toasts.findIndex((t) => t.id === id);
  if (i >= 0) toasts.splice(i, 1);
}

export const toast = {
  ok: (t: string) => adicionar('ok', t),
  erro: (t: string) => adicionar('erro', t),
  info: (t: string) => adicionar('info', t),
};
