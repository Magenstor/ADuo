import { useId, useState } from 'react'
import type { FormEvent } from 'react'
import { useHogar, useNombreVisible } from '@/shared/hogar/hogar-contexto'
import type { Miembro } from '@/shared/hogar/hogar-repository'
import { Alert, AlertDescription } from '@/shared/ui/alert'
import { Button } from '@/shared/ui/button'
import { Input } from '@/shared/ui/input'
import { Label } from '@/shared/ui/label'
import { EstadoCarga } from '@/shared/marco/ui/estado-carga'
import { EstadoVacio } from '@/shared/marco/ui/estado-vacio'

const TITULO = 'Tu nombre'

export function PantallaNombreVisible() {
  const hogar = useHogar()
  const { miembro, guardar } = useNombreVisible()

  if (hogar.estado === 'loading') {
    return (
      <div className="flex flex-col gap-4">
        <h2 className="text-xl font-semibold">{TITULO}</h2>
        <EstadoCarga />
      </div>
    )
  }

  if (hogar.estado === 'error') {
    return (
      <div className="flex flex-col gap-4">
        <h2 className="text-xl font-semibold">{TITULO}</h2>
        <Alert variant="destructive">
          <AlertDescription>
            No se pudo cargar tu hogar. Recarga la página para intentarlo de
            nuevo.
          </AlertDescription>
        </Alert>
      </div>
    )
  }

  if (!miembro) {
    return (
      <div className="flex flex-col gap-4">
        <h2 className="text-xl font-semibold">{TITULO}</h2>
        <EstadoVacio
          titulo="Todavía no formas parte de un hogar"
          descripcion="El nombre visible pertenece a tu hogar."
        />
      </div>
    )
  }

  return (
    <div className="flex flex-col gap-4">
      <h2 className="text-xl font-semibold">{TITULO}</h2>
      {/* Keyed by member so a different signed-in member never inherits the
          previous one's draft. */}
      <FormularioNombre key={miembro.id} miembro={miembro} guardar={guardar} />
    </div>
  )
}

function FormularioNombre({
  miembro,
  guardar,
}: {
  miembro: Miembro
  guardar: (nombre: string) => Promise<boolean>
}) {
  const campoId = useId()
  const ayudaId = useId()
  const errorId = useId()
  const [borrador, setBorrador] = useState(miembro.nombre)
  const [pendiente, setPendiente] = useState(false)
  const [error, setError] = useState<string>()
  const [guardado, setGuardado] = useState(false)

  async function enviar(evento: FormEvent<HTMLFormElement>) {
    evento.preventDefault()
    setGuardado(false)
    const nombre = borrador.trim()
    if (nombre === '') {
      setError('El nombre no puede estar vacío.')
      return
    }
    setError(undefined)
    setPendiente(true)
    const ok = await guardar(nombre)
    setPendiente(false)
    if (!ok) {
      setError('No se pudo guardar el nombre. Inténtalo de nuevo.')
      return
    }
    setBorrador(nombre)
    setGuardado(true)
  }

  return (
    <form onSubmit={enviar} className="flex flex-col gap-2" noValidate>
      <Label htmlFor={campoId}>Tu nombre en el hogar</Label>
      <p id={ayudaId} className="text-sm text-muted-foreground">
        Es el nombre con el que te ven los demás miembros.
      </p>
      <div className="flex items-center gap-2">
        <Input
          id={campoId}
          className="h-11"
          autoComplete="nickname"
          value={borrador}
          onChange={(evento) => {
            setBorrador(evento.target.value)
            setGuardado(false)
          }}
          aria-invalid={error ? true : undefined}
          aria-describedby={error ? `${ayudaId} ${errorId}` : ayudaId}
        />
        <Button
          type="submit"
          className="min-h-11 min-w-11"
          disabled={pendiente}
          aria-busy={pendiente}
        >
          Guardar
        </Button>
      </div>
      {error && (
        <p id={errorId} role="alert" className="text-sm text-destructive">
          {error}
        </p>
      )}
      {guardado && (
        <p role="status" className="text-sm text-muted-foreground">
          Nombre guardado.
        </p>
      )}
    </form>
  )
}
