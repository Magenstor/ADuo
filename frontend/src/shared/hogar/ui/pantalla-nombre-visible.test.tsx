import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { PantallaNombreVisible } from './pantalla-nombre-visible'
import { useHogar, useNombreVisible } from '@/shared/hogar/hogar-contexto'

// Task 056: "Formulario para editar el propio `display_name`, prerrellenado
// con el nombre de Google."
vi.mock('@/shared/hogar/hogar-contexto', () => ({
  useHogar: vi.fn(),
  useNombreVisible: vi.fn(),
}))

const useHogarMock = vi.mocked(useHogar)
const useNombreVisibleMock = vi.mocked(useNombreVisible)

const ana = { id: 'm-1', householdId: 'h-1', userId: 'u-1', nombre: 'Ana' }

function preparar(guardar = vi.fn().mockResolvedValue(true)) {
  useHogarMock.mockReturnValue({
    estado: 'ready',
    hogar: { id: 'h-1', nombre: 'Casa' },
    miembros: [ana],
  })
  useNombreVisibleMock.mockReturnValue({ miembro: ana, guardar })
  return guardar
}

beforeEach(() => {
  vi.resetAllMocks()
})

describe('PantallaNombreVisible', () => {
  it('prefills the field with the current visible name', () => {
    preparar()

    render(<PantallaNombreVisible />)

    expect(screen.getByLabelText('Tu nombre en el hogar')).toHaveValue('Ana')
  })

  it('saves the trimmed name and confirms it', async () => {
    const guardar = preparar()
    render(<PantallaNombreVisible />)

    const campo = screen.getByLabelText('Tu nombre en el hogar')
    await userEvent.clear(campo)
    await userEvent.type(campo, '  Anita  ')
    await userEvent.click(screen.getByRole('button', { name: 'Guardar' }))

    expect(guardar).toHaveBeenCalledWith('Anita')
    expect(await screen.findByRole('status')).toHaveTextContent(
      'Nombre guardado.',
    )
  })

  it('rejects a blank name without saving', async () => {
    const guardar = preparar()
    render(<PantallaNombreVisible />)

    await userEvent.clear(screen.getByLabelText('Tu nombre en el hogar'))
    await userEvent.type(screen.getByLabelText('Tu nombre en el hogar'), '   ')
    await userEvent.click(screen.getByRole('button', { name: 'Guardar' }))

    expect(guardar).not.toHaveBeenCalled()
    expect(screen.getByRole('alert')).toHaveTextContent(
      'El nombre no puede estar vacío.',
    )
  })

  it('says so when the save fails and keeps what was typed', async () => {
    preparar(vi.fn().mockResolvedValue(false))
    render(<PantallaNombreVisible />)

    const campo = screen.getByLabelText('Tu nombre en el hogar')
    await userEvent.clear(campo)
    await userEvent.type(campo, 'Anita')
    await userEvent.click(screen.getByRole('button', { name: 'Guardar' }))

    expect(await screen.findByRole('alert')).toHaveTextContent(
      'No se pudo guardar el nombre. Inténtalo de nuevo.',
    )
    expect(campo).toHaveValue('Anita')
  })

  it('shows loading until the household resolves', () => {
    useHogarMock.mockReturnValue({ estado: 'loading' })
    useNombreVisibleMock.mockReturnValue({
      miembro: undefined,
      guardar: vi.fn(),
    })

    render(<PantallaNombreVisible />)

    expect(screen.getByRole('status')).toHaveTextContent('Cargando…')
    expect(screen.queryByLabelText('Tu nombre en el hogar')).toBeNull()
  })

  it('explains that there is no name to edit without a household', () => {
    useHogarMock.mockReturnValue({ estado: 'sin-hogar' })
    useNombreVisibleMock.mockReturnValue({
      miembro: undefined,
      guardar: vi.fn(),
    })

    render(<PantallaNombreVisible />)

    expect(
      screen.getByRole('heading', {
        name: 'Todavía no formas parte de un hogar',
      }),
    ).toBeInTheDocument()
    expect(screen.queryByLabelText('Tu nombre en el hogar')).toBeNull()
  })
})
