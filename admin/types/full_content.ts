export type FullContentId = 'wikipedia' | 'model' | 'map'

export type FullContentState = 'installed' | 'pending' | 'update' | 'downloading' | 'failed'

export type FullContentItem = {
  id: FullContentId
  state: FullContentState
  bytes: number
  /** Porcentaje de la descarga en curso. */
  percent: number
  /** Lo que ya ocupa en el disco una descarga sin terminar. */
  partialBytes: number
  jobId?: string
}

export type FullContentStatus = {
  items: FullContentItem[]
  /** Hay conexión con el catálogo de donde se baja Wikipedia. */
  online: boolean
  freeBytes: number
  neededBytes: number
  fits: boolean
}
