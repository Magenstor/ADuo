CREATE TABLE account (
    id TEXT NOT NULL PRIMARY KEY CHECK (id GLOB '????????-????-7???-[89ab]???-????????????' AND id NOT GLOB '*[^0-9a-f-]*' AND length(replace(id, '-', '')) = 32),
    name TEXT NOT NULL CHECK (name <> ''),
    position INTEGER NOT NULL,
    archived_at TEXT CHECK (archived_at IS strftime('%Y-%m-%dT%H:%M:%fZ', archived_at)),
    created_at TEXT NOT NULL CHECK (created_at IS strftime('%Y-%m-%dT%H:%M:%fZ', created_at)),
    updated_at TEXT NOT NULL CHECK (updated_at IS strftime('%Y-%m-%dT%H:%M:%fZ', updated_at)),
    deleted_at TEXT CHECK (deleted_at IS strftime('%Y-%m-%dT%H:%M:%fZ', deleted_at))
) STRICT;

CREATE TABLE pot (
    id TEXT NOT NULL PRIMARY KEY CHECK (id GLOB '????????-????-7???-[89ab]???-????????????' AND id NOT GLOB '*[^0-9a-f-]*' AND length(replace(id, '-', '')) = 32),
    account_id TEXT NOT NULL REFERENCES account (id),
    name TEXT NOT NULL CHECK (name <> ''),
    initial_cents INTEGER NOT NULL,
    is_available INTEGER NOT NULL CHECK (is_available IN (0, 1)),
    color INTEGER NOT NULL CHECK (color >= 1),
    position INTEGER NOT NULL,
    archived_at TEXT CHECK (archived_at IS strftime('%Y-%m-%dT%H:%M:%fZ', archived_at)),
    created_at TEXT NOT NULL CHECK (created_at IS strftime('%Y-%m-%dT%H:%M:%fZ', created_at)),
    updated_at TEXT NOT NULL CHECK (updated_at IS strftime('%Y-%m-%dT%H:%M:%fZ', updated_at)),
    deleted_at TEXT CHECK (deleted_at IS strftime('%Y-%m-%dT%H:%M:%fZ', deleted_at))
) STRICT;

CREATE TABLE category (
    id TEXT NOT NULL PRIMARY KEY CHECK (id GLOB '????????-????-7???-[89ab]???-????????????' AND id NOT GLOB '*[^0-9a-f-]*' AND length(replace(id, '-', '')) = 32),
    name TEXT NOT NULL CHECK (name <> ''),
    archived_at TEXT CHECK (archived_at IS strftime('%Y-%m-%dT%H:%M:%fZ', archived_at)),
    created_at TEXT NOT NULL CHECK (created_at IS strftime('%Y-%m-%dT%H:%M:%fZ', created_at)),
    updated_at TEXT NOT NULL CHECK (updated_at IS strftime('%Y-%m-%dT%H:%M:%fZ', updated_at)),
    deleted_at TEXT CHECK (deleted_at IS strftime('%Y-%m-%dT%H:%M:%fZ', deleted_at))
) STRICT;

CREATE TABLE tag (
    id TEXT NOT NULL PRIMARY KEY CHECK (id GLOB '????????-????-7???-[89ab]???-????????????' AND id NOT GLOB '*[^0-9a-f-]*' AND length(replace(id, '-', '')) = 32),
    name TEXT NOT NULL CHECK (name <> ''),
    created_at TEXT NOT NULL CHECK (created_at IS strftime('%Y-%m-%dT%H:%M:%fZ', created_at)),
    updated_at TEXT NOT NULL CHECK (updated_at IS strftime('%Y-%m-%dT%H:%M:%fZ', updated_at)),
    deleted_at TEXT CHECK (deleted_at IS strftime('%Y-%m-%dT%H:%M:%fZ', deleted_at))
) STRICT;

-- `initial_debt_cents` is above zero when the person owes you.
CREATE TABLE person (
    id TEXT NOT NULL PRIMARY KEY CHECK (id GLOB '????????-????-7???-[89ab]???-????????????' AND id NOT GLOB '*[^0-9a-f-]*' AND length(replace(id, '-', '')) = 32),
    name TEXT NOT NULL CHECK (name <> ''),
    initial_debt_cents INTEGER NOT NULL,
    archived_at TEXT CHECK (archived_at IS strftime('%Y-%m-%dT%H:%M:%fZ', archived_at)),
    created_at TEXT NOT NULL CHECK (created_at IS strftime('%Y-%m-%dT%H:%M:%fZ', created_at)),
    updated_at TEXT NOT NULL CHECK (updated_at IS strftime('%Y-%m-%dT%H:%M:%fZ', updated_at)),
    deleted_at TEXT CHECK (deleted_at IS strftime('%Y-%m-%dT%H:%M:%fZ', deleted_at))
) STRICT;

-- Without `every_months` the charge happens once.
CREATE TABLE recurring_charge (
    id TEXT NOT NULL PRIMARY KEY CHECK (id GLOB '????????-????-7???-[89ab]???-????????????' AND id NOT GLOB '*[^0-9a-f-]*' AND length(replace(id, '-', '')) = 32),
    name TEXT NOT NULL CHECK (name <> ''),
    amount_cents INTEGER NOT NULL CHECK (amount_cents > 0),
    is_estimate INTEGER NOT NULL CHECK (is_estimate IN (0, 1)),
    category_id TEXT REFERENCES category (id),
    pot_id TEXT NOT NULL REFERENCES pot (id),
    every_months INTEGER CHECK (every_months >= 1),
    day INTEGER NOT NULL CHECK (day BETWEEN 1 AND 31),
    next_date TEXT NOT NULL CHECK (next_date IS date(next_date)),
    created_at TEXT NOT NULL CHECK (created_at IS strftime('%Y-%m-%dT%H:%M:%fZ', created_at)),
    updated_at TEXT NOT NULL CHECK (updated_at IS strftime('%Y-%m-%dT%H:%M:%fZ', updated_at)),
    deleted_at TEXT CHECK (deleted_at IS strftime('%Y-%m-%dT%H:%M:%fZ', deleted_at))
) STRICT;

CREATE TABLE movement (
    id TEXT NOT NULL PRIMARY KEY CHECK (id GLOB '????????-????-7???-[89ab]???-????????????' AND id NOT GLOB '*[^0-9a-f-]*' AND length(replace(id, '-', '')) = 32),
    kind TEXT NOT NULL,
    date TEXT NOT NULL CHECK (date IS date(date)),
    note TEXT NOT NULL,
    amount_cents INTEGER NOT NULL,
    pot_id TEXT NOT NULL REFERENCES pot (id),
    to_pot_id TEXT REFERENCES pot (id),
    concept TEXT CHECK (concept <> ''),
    category_id TEXT REFERENCES category (id),
    person_id TEXT REFERENCES person (id),
    owed_cents INTEGER,
    direction TEXT CHECK (direction IN ('received', 'paid')),
    recurring_charge_id TEXT REFERENCES recurring_charge (id),
    charge_date TEXT CHECK (charge_date IS date(charge_date)),
    created_at TEXT NOT NULL CHECK (created_at IS strftime('%Y-%m-%dT%H:%M:%fZ', created_at)),
    updated_at TEXT NOT NULL CHECK (updated_at IS strftime('%Y-%m-%dT%H:%M:%fZ', updated_at)),
    deleted_at TEXT CHECK (deleted_at IS strftime('%Y-%m-%dT%H:%M:%fZ', deleted_at)),
    CHECK (kind IN ('expense', 'income', 'transfer', 'adjustment', 'repayment')),
    CHECK (CASE kind WHEN 'adjustment' THEN amount_cents <> 0 ELSE amount_cents > 0 END),
    CHECK ((kind = 'transfer') = (to_pot_id IS NOT NULL)),
    CHECK (to_pot_id <> pot_id),
    CHECK ((kind IN ('expense', 'income')) = (concept IS NOT NULL)),
    CHECK (kind = 'expense' OR category_id IS NULL),
    CHECK ((kind = 'repayment') = (direction IS NOT NULL)),
    CHECK ((kind = 'repayment' OR owed_cents IS NOT NULL) = (person_id IS NOT NULL)),
    CHECK (owed_cents IS NULL OR (kind = 'expense' AND owed_cents BETWEEN 1 AND amount_cents)),
    CHECK (kind = 'expense' OR recurring_charge_id IS NULL),
    CHECK ((recurring_charge_id IS NULL) = (charge_date IS NULL))
) STRICT;

CREATE UNIQUE INDEX movement_charge_once ON movement (recurring_charge_id, charge_date) WHERE deleted_at IS NULL;

CREATE TABLE movement_tag (
    id TEXT NOT NULL PRIMARY KEY CHECK (id GLOB '????????-????-7???-[89ab]???-????????????' AND id NOT GLOB '*[^0-9a-f-]*' AND length(replace(id, '-', '')) = 32),
    movement_id TEXT NOT NULL REFERENCES movement (id),
    tag_id TEXT NOT NULL REFERENCES tag (id),
    created_at TEXT NOT NULL CHECK (created_at IS strftime('%Y-%m-%dT%H:%M:%fZ', created_at)),
    updated_at TEXT NOT NULL CHECK (updated_at IS strftime('%Y-%m-%dT%H:%M:%fZ', updated_at)),
    deleted_at TEXT CHECK (deleted_at IS strftime('%Y-%m-%dT%H:%M:%fZ', deleted_at))
) STRICT;

CREATE UNIQUE INDEX movement_tag_once ON movement_tag (movement_id, tag_id) WHERE deleted_at IS NULL;

CREATE TABLE salary_split (
    id TEXT NOT NULL PRIMARY KEY CHECK (id GLOB '????????-????-7???-[89ab]???-????????????' AND id NOT GLOB '*[^0-9a-f-]*' AND length(replace(id, '-', '')) = 32),
    pot_id TEXT NOT NULL REFERENCES pot (id),
    amount_cents INTEGER NOT NULL CHECK (amount_cents > 0),
    created_at TEXT NOT NULL CHECK (created_at IS strftime('%Y-%m-%dT%H:%M:%fZ', created_at)),
    updated_at TEXT NOT NULL CHECK (updated_at IS strftime('%Y-%m-%dT%H:%M:%fZ', updated_at)),
    deleted_at TEXT CHECK (deleted_at IS strftime('%Y-%m-%dT%H:%M:%fZ', deleted_at))
) STRICT;

CREATE UNIQUE INDEX salary_split_once ON salary_split (pot_id) WHERE deleted_at IS NULL;

-- A limit holds from its month until the next row of its category. Without a limit, it ends.
CREATE TABLE budget (
    id TEXT NOT NULL PRIMARY KEY CHECK (id GLOB '????????-????-7???-[89ab]???-????????????' AND id NOT GLOB '*[^0-9a-f-]*' AND length(replace(id, '-', '')) = 32),
    category_id TEXT NOT NULL REFERENCES category (id),
    from_month TEXT NOT NULL CHECK (from_month IS date(from_month, 'start of month')),
    limit_cents INTEGER CHECK (limit_cents > 0),
    created_at TEXT NOT NULL CHECK (created_at IS strftime('%Y-%m-%dT%H:%M:%fZ', created_at)),
    updated_at TEXT NOT NULL CHECK (updated_at IS strftime('%Y-%m-%dT%H:%M:%fZ', updated_at)),
    deleted_at TEXT CHECK (deleted_at IS strftime('%Y-%m-%dT%H:%M:%fZ', deleted_at))
) STRICT;

CREATE UNIQUE INDEX budget_once ON budget (category_id, from_month) WHERE deleted_at IS NULL;

CREATE TABLE category_rule (
    id TEXT NOT NULL PRIMARY KEY CHECK (id GLOB '????????-????-7???-[89ab]???-????????????' AND id NOT GLOB '*[^0-9a-f-]*' AND length(replace(id, '-', '')) = 32),
    contains TEXT NOT NULL CHECK (contains <> ''),
    category_id TEXT NOT NULL REFERENCES category (id),
    pot_id TEXT REFERENCES pot (id),
    position INTEGER NOT NULL,
    created_at TEXT NOT NULL CHECK (created_at IS strftime('%Y-%m-%dT%H:%M:%fZ', created_at)),
    updated_at TEXT NOT NULL CHECK (updated_at IS strftime('%Y-%m-%dT%H:%M:%fZ', updated_at)),
    deleted_at TEXT CHECK (deleted_at IS strftime('%Y-%m-%dT%H:%M:%fZ', deleted_at))
) STRICT;

CREATE TABLE setting (
    id TEXT NOT NULL PRIMARY KEY CHECK (id GLOB '????????-????-7???-[89ab]???-????????????' AND id NOT GLOB '*[^0-9a-f-]*' AND length(replace(id, '-', '')) = 32),
    key TEXT NOT NULL CHECK (key <> ''),
    value TEXT NOT NULL,
    created_at TEXT NOT NULL CHECK (created_at IS strftime('%Y-%m-%dT%H:%M:%fZ', created_at)),
    updated_at TEXT NOT NULL CHECK (updated_at IS strftime('%Y-%m-%dT%H:%M:%fZ', updated_at)),
    deleted_at TEXT CHECK (deleted_at IS strftime('%Y-%m-%dT%H:%M:%fZ', deleted_at))
) STRICT;

CREATE UNIQUE INDEX setting_once ON setting (key) WHERE deleted_at IS NULL;
