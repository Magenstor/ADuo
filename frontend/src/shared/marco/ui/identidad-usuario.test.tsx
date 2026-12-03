import { render as renderRtl } from '@testing-library/react'
import {
  RouterProvider,
  createMemoryHistory,
  createRootRoute,
  createRouter,
} from '@tanstack/react-router'
import userEvent from '@testing-library/user-event'
import { IdentidadUsuario } from './identidad-usuario'
import { useSesion } from '@/shared/hogar/sesion-contexto'
import { useNombreVisible } from '@/shared/hogar/hogar-contexto'

// No `AppProviders`. `useSesion` is mocked at the same boundary
// `pantalla-acceso.test.tsx` uses, and `useNombreVisible` at the household
// boundary, so this file never depends on a real provider mount. A bare root
// route gives the edit-name link a real router to resolve its href against.
vi.mock('@/shared/hogar/sesion-contexto', () => ({ useSesion: vi.fn() }))
vi.mock('@/shared/hogar/hogar-contexto', () => ({ useNombreVisible: vi.fn() }))

const useSesionMock = vi.mocked(useSesion)
const useNombreVisibleMock = vi.mocked(useNombreVisible)

function render(elemento: React.ReactElement) {
  const rootRoute = createRootRoute({ component: () => elemento })
  const router = createRouter({
    routeTree: rootRoute,
    history: createMemoryHistory({ initialEntries: ['/'] }),
  })
  return renderRtl(<RouterProvider router={router} />)
}

function usuarioSesion({ nombre = 'Ana' }: { nombre?: string | null } = {}) {
  return {
    id: 'user-1',
    email: 'ana@example.com',
    nombre,
    avatarUrl: null,
  }
}

beforeEach(() => {
  vi.clearAllMocks()
  useNombreVisibleMock.mockReturnValue({
    miembro: undefined,
    guardar: vi.fn(),
  })
})

describe('IdentidadUsuario', () => {
  it("shows the user's name when present", async () => {
    useSesionMock.mockReturnValue({
      user: usuarioSesion(),
      loading: false,
      error: null,
      signIn: vi.fn(),
      signOut: vi.fn(),
    })

    const { findByText } = render(<IdentidadUsuario />)

    expect(await findByText('Ana')).toBeInTheDocument()
  })

  it('falls back to the email when `nombre` is null', async () => {
    useSesionMock.mockReturnValue({
      user: usuarioSesion({ nombre: null }),
      loading: false,
      error: null,
      signIn: vi.fn(),
      signOut: vi.fn(),
    })

    const { findByText } = render(<IdentidadUsuario />)

    expect(await findByText('ana@example.com')).toBeInTheDocument()
  })

  it('calls `signOut` once when the sign-out control is clicked', async () => {
    const signOut = vi.fn()
    useSesionMock.mockReturnValue({
      user: usuarioSesion(),
      loading: false,
      error: null,
      signIn: vi.fn(),
      signOut,
    })
    const user = userEvent.setup()

    const { findByRole } = render(<IdentidadUsuario />)
    await user.click(await findByRole('button', { name: /sign out/i }))

    expect(signOut).toHaveBeenCalledTimes(1)
  })

  // Structural only — jsdom has no layout engine, so this cannot prove the
  // rendered box is actually 44px. It proves the sign-out control carries
  // the utility classes that produce that minimum (`min-h-11`/`min-w-11` =
  // 2.75rem = 44px in Tailwind's default scale). Real verification is
  // visual, at 375px width in `pnpm dev`.
  it('sizes the sign-out control to at least a 44px touch target (structural)', async () => {
    useSesionMock.mockReturnValue({
      user: usuarioSesion(),
      loading: false,
      error: null,
      signIn: vi.fn(),
      signOut: vi.fn(),
    })

    const { findByRole } = render(<IdentidadUsuario />)
    const boton = await findByRole('button', { name: /sign out/i })

    expect(boton.className).toMatch(/\bmin-h-11\b/)
    expect(boton.className).toMatch(/\bmin-w-11\b/)
  })

  it('renders nothing when `user` is null', async () => {
    useSesionMock.mockReturnValue({
      user: null,
      loading: false,
      error: null,
      signIn: vi.fn(),
      signOut: vi.fn(),
    })

    const { container } = render(<IdentidadUsuario />)

    await vi.waitFor(() => expect(container).toBeEmptyDOMElement())
  })

  // Task 056: the name the household sees is the member's own
  // `display_name`, and it is edited from here.
  it("shows the household's visible name over the Google name", async () => {
    useSesionMock.mockReturnValue({
      user: usuarioSesion(),
      loading: false,
      error: null,
      signIn: vi.fn(),
      signOut: vi.fn(),
    })
    useNombreVisibleMock.mockReturnValue({
      miembro: {
        id: 'm-1',
        householdId: 'h-1',
        userId: 'user-1',
        nombre: 'Anita',
      },
      guardar: vi.fn(),
    })

    const { findByRole, queryByText } = render(<IdentidadUsuario />)

    const enlace = await findByRole('link', { name: /Anita/ })
    expect(enlace).toHaveAttribute('href', '/nombre')
    expect(queryByText('Ana')).toBeNull()
  })

  it('links the shown name to the edit-name screen', async () => {
    useSesionMock.mockReturnValue({
      user: usuarioSesion(),
      loading: false,
      error: null,
      signIn: vi.fn(),
      signOut: vi.fn(),
    })

    const { findByRole } = render(<IdentidadUsuario />)

    const enlace = await findByRole('link', { name: /Ana/ })
    expect(enlace).toHaveAttribute('href', '/nombre')
    expect(enlace).toHaveAccessibleDescription('Cambiar tu nombre')
  })
})
