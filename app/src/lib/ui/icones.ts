// Cópia da família de ícones da suíte Eng (ENG-CLAUDE, `app/src/lib/ui/icones.ts`), com os do
// EngVault no fim. Ao mudar um desenho lá, copie aqui também.
//
// A família de ícones dos dois programas (fase 6 do acabamento, F6-R07, docs/acabamento/fase-6.md):
// um desenho só para cada coisa, traço de 1,7 em 24×24, pontas arredondadas, sem depender de
// biblioteca. O Eng CRM e o Eng ERP usam este mesmo conjunto (`Icone.svelte`); o que muda entre eles
// é o logotipo na barra do topo. Antes da fase 6 o ERP tinha os dele (ADR 0040), com outro traço e
// outros desenhos para catálogo, contrato, OS, financeiro e configurações.
//
// Um ícone novo entra aqui, uma vez, para os dois programas. O teste `icones.test.ts` confere que
// todo nome usado nas telas existe e que não há outro conjunto de ícones no código.

/** A espessura do traço de todos os ícones. */
export const TRACO = 1.7;

/** O desenho (caminho SVG, 24×24) de cada ícone, pelo nome. */
export const ICONES: Record<string, string> = {
  // as telas (os menus dos dois programas)
  inicio: 'M4 11.5 12 5l8 6.5V20a1 1 0 0 1-1 1h-4.5v-6h-5v6H5a1 1 0 0 1-1-1z',
  painel: 'M3 13h8V3H3zm10 8h8V11h-8zM3 21h8v-6H3zm10-18v6h8V3z',
  agenda: 'M4 5h16v16H4zM4 10h16M8 3v4m8-4v4M8 14l2 2 4-4',
  vendas: 'M3 20h18M6 16l4-5 3 3 5-7M15 7h3v3',
  empresas: 'M3 21V7l9-4 9 4v14M9 21v-6h6v6M7 10h2m6 0h2M7 14h2m6 0h2',
  clientes: 'M9 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7zM2.5 20a6.5 6.5 0 0 1 13 0M16 4.5a3.5 3.5 0 0 1 0 6.5M18 14.5a6.5 6.5 0 0 1 3.5 5.5',
  funil: 'M3 4h18l-7 8v6l-4 2v-8z',
  propostas: 'M7 3h7l5 5v13H7zM14 3v5h5M10 13h6M10 17h6',
  orcamento: 'M6 3h9l4 4v14H6zM15 3v4h4M9 11h7M9 14h7M9 17h4',
  contrato: 'M6 3h9l4 4v14H6zM15 3v4h4M9 12h6M9 15.5l1.5 1.5 3-3',
  projeto: 'M5 4h14v17H5zM9 2.5h6v3H9zM8 10h5M10 13.5h6M8 17h4',
  os: 'M14.7 6.3a4 4 0 0 0-5.4 5.4L3 18v3h3l6.3-6.3a4 4 0 0 0 5.4-5.4l-2.6 2.6-2.8-2.8z',
  documentos: 'M8 3h8l4 4v12H8zM16 3v4h4M11 11h6M11 14.5h6M5 6.5V21h11',
  financeiro: 'M12 3v18M17 7H9.5a3.5 3.5 0 0 0 0 7h5a3.5 3.5 0 0 1 0 7H6',
  catalogo: 'M5 4h14v16H5zM9 8h6M9 12h6M9 16h3',
  // fase 8: a obra (um prédio em andaime); o equipamento usa o "equipamento" que já existe (o guindaste)
  obra: 'M4 21V9l6-4v16M10 21V5h6l4 4v12M3 21h18M13 9h4m-4 4h4m-4 4h4',
  lista: 'M9 6h11M9 12h11M9 18h11M4 6h.01M4 12h.01M4 18h.01',
  raiox: 'M4 4h16v16H4zM8 8h8M8 12h8M8 16h5',
  campanha: 'M3 11v2a1 1 0 0 0 1 1h2l5 4V6L6 10H4a1 1 0 0 0-1 1zM15.5 8.5a5 5 0 0 1 0 7M18.4 5.6a9 9 0 0 1 0 12.8',
  mapa: 'M12 21s-7-5.5-7-11a7 7 0 0 1 14 0c0 5.5-7 11-7 11zm0-8.5a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5z',
  config: 'M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z',
  ajuda: 'M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18zM9.5 9.5a2.5 2.5 0 1 1 3.5 2.3c-.6.3-1 .8-1 1.5v.7M12 16.5v.5',
  backup: 'M12 3c4.4 0 8 1.3 8 3s-3.6 3-8 3-8-1.3-8-3 3.6-3 8-3zM4 6v12c0 1.7 3.6 3 8 3M20 6v5M17 15v6m-3-3 3 3 3-3',
  base: 'M12 3c4.4 0 8 1.3 8 3s-3.6 3-8 3-8-1.3-8-3 3.6-3 8-3zM4 6v6c0 1.7 3.6 3 8 3s8-1.3 8-3V6M4 12v6c0 1.7 3.6 3 8 3s8-1.3 8-3v-6',
  ia: 'M12 3.5l1.8 4.7 4.7 1.8-4.7 1.8L12 16.5l-1.8-4.7-4.7-1.8 4.7-1.8zM18.5 15.5l.7 1.8 1.8.7-1.8.7-.7 1.8-.7-1.8-1.8-.7 1.8-.7z',
  prumo: 'M12 2v5M9 7h6v4l-3 10-3-10zM9 11h6',
  fluxo: 'M6 3a3 3 0 1 0 0 6 3 3 0 0 0 0-6zM12 9l3 3-3 3-3-3zM16 17h5v4h-5zM8 8l2.5 2.5M14 14l2.5 3',
  raio: 'M13 2 4 14h7l-1 8 9-12h-7z',
  equipamento: 'M5 21V5M3 21h6M5 5l14 3M5 9l4-4M17 7.6V13M15.5 13h3M17 15v1.5a1.5 1.5 0 1 1-1.5 1.5',
  visita: 'M3 21h18M5 21V8l7-5 7 5v13M9 21v-6h6v6',
  atividade: 'M4 5h16v11H8l-4 4zM8 9h8M8 12h5',
  // os canais de contato
  telefone: 'M22 16.9v3a2 2 0 0 1-2.2 2 19.8 19.8 0 0 1-8.6-3.1 19.5 19.5 0 0 1-6-6A19.8 19.8 0 0 1 2.1 4.2 2 2 0 0 1 4.1 2h3a2 2 0 0 1 2 1.7c.1 1 .4 1.9.7 2.8a2 2 0 0 1-.5 2.1L8 9.9a16 16 0 0 0 6 6l1.3-1.3a2 2 0 0 1 2.1-.4c.9.3 1.8.6 2.8.7a2 2 0 0 1 1.7 2z',
  whatsapp: 'M21 11.5a8.4 8.4 0 0 1-12.4 7.4L3 20.5l1.6-5.4A8.5 8.5 0 1 1 21 11.5zM9 9.5c.3 2 2.5 4.2 4.5 4.5l1.2-1.2 2 1-.4 1.5c-3.5.3-7.4-3.6-7.1-7.1l1.5-.4 1 2z',
  email: 'M4 5h16a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1zm-1 1 9 7 9-7',
  // as ações
  busca: 'M11 19a8 8 0 1 0 0-16 8 8 0 0 0 0 16zm10 2-4.3-4.3',
  mais: 'M12 5v14M5 12h14',
  editar: 'M12 20h9M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4z',
  lixo: 'M3 6h18M8 6V4h8v2M19 6l-1 14H6L5 6',
  copiar: 'M9 9h11v11H9zM5 15H4V4h11v1',
  imprimir: 'M6 9V2h12v7M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2M6 14h12v8H6z',
  enviar: 'M22 2 11 13M22 2l-7 20-4-9-9-4z',
  emitir: 'M5 21V3h9l5 5v13zM9 14l2 2 4-4',
  modelo: 'M5 3h9l5 5v13H5zM14 3v5h5M9 15h6M12 12v6',
  externo: 'M14 4h6v6M20 4l-9 9M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5',
  recarregar: 'M20 11a8 8 0 1 0-2.3 5.7M20 4v7h-7',
  play: 'M7 4l13 8-13 8z',
  pausa: 'M7 4h3v16H7zM14 4h3v16h-3z',
  fechar: 'M18 6 6 18M6 6l12 12',
  x: 'M18 6 6 18M6 6l12 12',
  check: 'M20 6 9 17l-5-5',
  documento: 'M21.4 11.1l-9.2 9.2a6 6 0 0 1-8.5-8.5l9.2-9.2a4 4 0 0 1 5.7 5.7l-9.2 9.2a2 2 0 0 1-2.8-2.8l8.5-8.5',
  pasta: 'M3 6h7l2 2h9v11H3z',
  // a barra do topo e os avisos
  sino: 'M18 8.5a6 6 0 0 0-12 0c0 6.5-3 8.5-3 8.5h18s-3-2-3-8.5M13.7 20.5a2 2 0 0 1-3.4 0',
  alerta: 'M12 4 2.8 19.5h18.4zM12 10v4.5M12 17.2v.3',
  sol: 'M12 17a5 5 0 1 0 0-10 5 5 0 0 0 0 10zM12 1v2m0 18v2M4.2 4.2l1.4 1.4m12.8 12.8 1.4 1.4M1 12h2m18 0h2M4.2 19.8l1.4-1.4M18.4 5.6l1.4-1.4',
  lua: 'M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8z',
  seta: 'M15 18l-6-6 6-6',
  'seta-baixo': 'M6 9l6 6 6-6',
  // EngVault
  baixar: 'M12 3v12M7 10l5 5 5-5M4 19h16',
  historico: 'M3 12a9 9 0 1 0 3-6.7M3 4v5h5M12 7v5l3 2',
  ramo: 'M6 3v12M18 9a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM6 21a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM18 9a9 9 0 0 1-9 9',
  nuvem: 'M7 18a5 5 0 1 1 .9-9.9A6 6 0 0 1 19 10a4 4 0 0 1-1 8z',
  cadeado: 'M6 11h12v10H6zM8.5 11V7.5a3.5 3.5 0 0 1 7 0V11',
  destravar: 'M6 11h12v10H6zM8.5 11V7.5a3.5 3.5 0 0 1 6.8-1.2',
  estado: 'M4 12h4l2-5 4 10 2-5h4',
  arquivo: 'M3 4h18v4H3zM5 8v12h14V8M10 12h4',
  kaizen: 'M12 3a9 9 0 1 1-8.5 6M3.5 3v6h6M9 12l2 2 4-4',
};
