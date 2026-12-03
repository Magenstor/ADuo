import { useId } from 'react'
import { Link } from '@tanstack/react-router'
import { Pencil } from 'lucide-react'
import { Avatar, AvatarFallback, AvatarImage } from '@/shared/ui/avatar'
import { Button, buttonVariants } from '@/shared/ui/button'
import { cn } from '@/shared/lib/utils'
import { useSesion } from '@/shared/hogar/sesion-contexto'
import { useNombreVisible } from '@/shared/hogar/hogar-contexto'

// Header identity + sign-out, reusing the exact `Avatar` + `Button
// variant="outline"` shape already at `pantalla-acceso.tsx:34-46` — see
// design D2/D5. Reads `useSesion()` itself so `MarcoApp` stays prop-free.
//
// `user === null` is structurally unreachable under `_privado` (the guard in
// `routes/_privado.tsx` already redirected). This branch exists only to
// narrow `Usuario | null` (`shared/hogar/sesion.ts:6`).
//
// The shown name is the member's household `display_name` (task 056) once
// the household has resolved; until then, or without one, it is the Google
// name the session carries.
export function IdentidadUsuario() {
  const { user, signOut } = useSesion()
  const { miembro } = useNombreVisible()
  const descripcionId = useId()

  if (!user) return null

  const nombre = miembro?.nombre ?? user.nombre ?? user.email

  return (
    <div className="flex items-center gap-3">
      <Avatar size="sm">
        <AvatarImage src={user.avatarUrl ?? undefined} alt={nombre} />
        <AvatarFallback>{nombre.slice(0, 1).toUpperCase()}</AvatarFallback>
      </Avatar>
      <Link
        to="/nombre"
        aria-describedby={descripcionId}
        className={cn(
          buttonVariants({ variant: 'ghost', size: 'sm' }),
          'min-h-11 min-w-11 px-2',
        )}
      >
        <span className="max-w-28 truncate font-medium sm:max-w-none">
          {nombre}
        </span>
        <Pencil aria-hidden="true" />
      </Link>
      <span id={descripcionId} className="sr-only">
        Cambiar tu nombre
      </span>
      {/* min-h-11 min-w-11 tops up the shared `sm` Button (h-8 = 32px) up to
          the 44px touch-target minimum — see navegacion-app.tsx for why the
          shared default itself is left untouched. */}
      <Button
        variant="outline"
        size="sm"
        className="min-h-11 min-w-11"
        onClick={() => signOut()}
      >
        Sign out
      </Button>
    </div>
  )
}
