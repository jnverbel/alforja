/**
 * Contenido que baja «Descargar todo». Los tamaños son de diciembre de 2026: el de Wikipedia
 * se reemplaza por el del catálogo cuando hay conexión.
 */
export const FULL_CONTENT = {
  wikipedia: { resourceId: 'wikipedia_es_all_maxi', bytes: 36_500_000_000 },
  model: { name: 'qwen3:8b', bytes: 5_200_000_000 },
  map: { country: 'CO', resourceId: 'co', maxzoom: 15, bytes: 605_000_000 },
} as const

/** Los mapas se publican a diario; solo se ofrece uno nuevo cuando el instalado ya envejeció. */
export const MAP_UPDATE_AFTER_DAYS = 180
