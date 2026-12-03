import { createFileRoute } from '@tanstack/react-router'
import { PantallaNombreVisible } from '@/shared/hogar/ui/pantalla-nombre-visible'

export const Route = createFileRoute('/_privado/nombre')({
  component: PantallaNombreVisible,
})
