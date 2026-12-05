-- 009 · Un miembro no cambia de hogar
-- Corrige members_editarme de 007 · Esquema docs/05-Esquema-BD.md 5
--
-- members_editarme solo comprobaba user_id = auth.uid(). Un miembro podia
-- poner en SU fila el household_id de otro hogar y pasar a ser miembro de
-- ese hogar: leer sus listas, sus articulos, sus miembros y su auditoria.
-- Bastaba un PATCH sin filtro y con return=minimal. Con un filtro, o con un
-- RETURNING que lea columnas de la fila, Postgres exige ademas que la fila
-- nueva pase members_leer, y eso lo frenaba, pero solo por casualidad.
--
-- Una politica no compara la fila vieja con la nueva, asi que van dos
-- cerrojos, y cada uno basta por si solo:
--
-- 1. Permiso de columna. El cliente solo puede escribir display_name, lo
--    unico que edita la aplicacion (tarea 056). InsForge da UPDATE sobre la
--    tabla entera a anon y authenticated, y un permiso de tabla vale para
--    todas sus columnas: hay que quitarlo antes de devolver la columna.
--    set_auditoria() sigue escribiendo updated_at y updated_by, porque
--    Postgres solo pide permiso para las columnas que nombra la sentencia,
--    no para las que cambia un trigger.
--
-- 2. La politica. La fila nueva tiene que seguir en un hogar del usuario.
--    Sirve si algun dia se devuelve el UPDATE de tabla entera. Postgres
--    comprueba la politica ANTES de escribir la fila, asi que
--    hogares_del_usuario() todavia ve al usuario en su hogar de siempre y la
--    mudanza no se valida a si misma.

REVOKE UPDATE ON household_members FROM anon, authenticated;
GRANT UPDATE (display_name) ON household_members TO authenticated;

ALTER POLICY members_editarme ON household_members
  USING (user_id = auth.uid())
  WITH CHECK (user_id = auth.uid() AND household_id IN (SELECT hogares_del_usuario()));
