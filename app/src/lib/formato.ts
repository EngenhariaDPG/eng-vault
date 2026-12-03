// Formatação para a tela. As datas chegam em UTC (RFC 3339) e aparecem na hora local do
// computador — a versão egui mostrava UTC, o que confundia em Juiz de Fora (UTC−3).

const DATA_HORA = new Intl.DateTimeFormat('pt-BR', { dateStyle: 'short', timeStyle: 'short' });
const DATA = new Intl.DateTimeFormat('pt-BR', { dateStyle: 'short' });

/** "03/12/2026 08:41" na hora local. */
export function dataHora(iso: string): string {
  const d = new Date(iso);
  return isNaN(d.getTime()) ? iso : DATA_HORA.format(d);
}

/** "03/12/2026" na hora local. */
export function data(iso: string): string {
  const d = new Date(iso);
  return isNaN(d.getTime()) ? iso : DATA.format(d);
}

/** Hash curto para mostrar (os 12 primeiros caracteres); o completo fica no `title`. */
export function hashCurto(sha: string): string {
  return sha.slice(0, 12);
}

/** Plural simples: `contar(2, 'revisão', 'revisões')` → "2 revisões". */
export function contar(n: number, um: string, varios: string): string {
  return `${n} ${n === 1 ? um : varios}`;
}
