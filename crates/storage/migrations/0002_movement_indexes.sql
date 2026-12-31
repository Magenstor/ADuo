CREATE INDEX movement_by_day ON movement (date, id) WHERE deleted_at IS NULL;

-- `deleted_at` is always empty here, but SQLite only skips the table when the index has it.
CREATE INDEX movement_by_pot ON movement (pot_id, date, kind, direction, amount_cents, deleted_at) WHERE deleted_at IS NULL;

CREATE INDEX movement_into_pot ON movement (to_pot_id, date, amount_cents, deleted_at) WHERE deleted_at IS NULL AND to_pot_id IS NOT NULL;
