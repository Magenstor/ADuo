import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
} from 'react'
import type { ComponentType, ReactNode } from 'react'
import { actualizarNombreVisible, resolverHogar } from './hogar-repository'
import type {
  ErrorHogar,
  Hogar,
  Miembro,
  ResolucionHogar,
} from './hogar-repository'
import { useSesion } from './sesion-contexto'

export type EstadoHogar =
  | { estado: 'loading' }
  | { estado: 'ready'; hogar: Hogar; miembros: Miembro[] }
  | { estado: 'sin-hogar' }
  | { estado: 'error'; error: ErrorHogar }

type RecursoHogar = ComponentType<{
  hogar: Hogar
  alError: (error: ErrorHogar) => void
  children?: ReactNode
}>

const ContextoHogar = createContext<EstadoHogar | undefined>(undefined)

export type NombreVisible = {
  miembro: Miembro | undefined
  guardar: (nombre: string) => Promise<boolean>
}

const ContextoNombreVisible = createContext<NombreVisible | undefined>(
  undefined,
)

const CARGANDO: EstadoHogar = { estado: 'loading' }

// A resolution is only meaningful for the session it was resolved for, so
// the stored state carries that session's identity. Comparing it against the
// current session DURING render is what keeps a child from observing the
// previous household on the render where the session has already changed
// but no effect has run yet.
type ResolucionAlmacenada = { sesion: string; estado: EstadoHogar }

function estadoDesdeResolucion(resolucion: ResolucionHogar): EstadoHogar {
  return resolucion
}

function estadoVisible(
  almacenada: ResolucionAlmacenada | undefined,
  sesion: string | undefined,
): EstadoHogar {
  return almacenada && almacenada.sesion === sesion
    ? almacenada.estado
    : CARGANDO
}

export function HogarProvider({
  children,
  recurso: Recurso,
}: {
  children: ReactNode
  recurso?: RecursoHogar
}) {
  const { user, loading: cargandoSesion } = useSesion()
  const sesion = cargandoSesion || !user ? undefined : user.id
  const [almacenada, setAlmacenada] = useState<ResolucionAlmacenada>()
  const generacion = useRef(0)
  const estado = estadoVisible(almacenada, sesion)

  useEffect(() => {
    const actual = ++generacion.current
    if (sesion === undefined) {
      // Absent session: discard the prior result so a later sign-in of the
      // same user starts from `loading` rather than from what it last saw.
      setAlmacenada(undefined)
      return
    }

    void resolverHogar(sesion).then((resolucion) => {
      if (generacion.current === actual)
        setAlmacenada({ sesion, estado: estadoDesdeResolucion(resolucion) })
    })
    return () => {
      // Unmount (or a Strict Mode replay) retires this generation so its
      // in-flight resolution can never publish.
      generacion.current++
    }
  }, [sesion])

  const reportarErrorRecurso = useCallback((error: ErrorHogar) => {
    setAlmacenada((previa) =>
      previa?.estado.estado === 'ready'
        ? { sesion: previa.sesion, estado: { estado: 'error', error } }
        : previa,
    )
  }, [])

  const miembro =
    estado.estado === 'ready'
      ? estado.miembros.find((candidato) => candidato.userId === sesion)
      : undefined

  const guardar = useCallback(
    async (nombre: string): Promise<boolean> => {
      if (!miembro || sesion === undefined) return false
      let guardado: Miembro
      try {
        guardado = await actualizarNombreVisible(miembro.id, nombre)
      } catch {
        return false
      }
      // Only `miembros` is replaced: keeping the `hogar` object identical is
      // what stops `HogarProvider` from rebuilding the household's list
      // resources for a rename. A save that lands after the session changed
      // belongs to the old session and is not published.
      setAlmacenada((previa) =>
        previa?.sesion === sesion && previa.estado.estado === 'ready'
          ? {
              sesion,
              estado: {
                ...previa.estado,
                miembros: previa.estado.miembros.map((actual) =>
                  actual.id === guardado.id ? guardado : actual,
                ),
              },
            }
          : previa,
      )
      return true
    },
    [miembro, sesion],
  )

  const nombreVisible = useMemo(
    () => ({ miembro, guardar }),
    [miembro, guardar],
  )

  return (
    <ContextoHogar.Provider value={estado}>
      <ContextoNombreVisible.Provider value={nombreVisible}>
        {estado.estado === 'ready' && Recurso ? (
          <Recurso hogar={estado.hogar} alError={reportarErrorRecurso}>
            {children}
          </Recurso>
        ) : (
          children
        )}
      </ContextoNombreVisible.Provider>
    </ContextoHogar.Provider>
  )
}

export function useHogar(): EstadoHogar {
  const estado = useContext(ContextoHogar)
  if (!estado)
    throw new Error('useHogar() must be called within a <HogarProvider>')
  return estado
}

export function useNombreVisible(): NombreVisible {
  const nombreVisible = useContext(ContextoNombreVisible)
  if (!nombreVisible)
    throw new Error(
      'useNombreVisible() must be called within a <HogarProvider>',
    )
  return nombreVisible
}
