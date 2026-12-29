use jiff::civil::date;
use proptest::prelude::*;

use super::*;

const DAILY: PotId = PotId(Uuid::from_u128(1));
const CUSHION: PotId = PotId(Uuid::from_u128(2));
const HOUSE: PotId = PotId(Uuid::from_u128(3));
const FUND: PotId = PotId(Uuid::from_u128(4));

const PAYROLL: AccountId = AccountId(Uuid::from_u128(1));
const SAVINGS: AccountId = AccountId(Uuid::from_u128(2));
const INVESTMENT: AccountId = AccountId(Uuid::from_u128(3));

const ANA: PersonId = PersonId(Uuid::from_u128(1));

const ALL_DAYS: RangeInclusive<Date> = Date::MIN..=Date::MAX;

fn amount(cents: i64) -> Amount {
    Amount::new(Money::from_cents(cents)).unwrap()
}

fn pots(initials: [i64; 4]) -> Vec<Pot> {
    [
        (DAILY, PAYROLL),
        (CUSHION, SAVINGS),
        (HOUSE, SAVINGS),
        (FUND, INVESTMENT),
    ]
    .into_iter()
    .zip(initials)
    .map(|((id, account), initial)| Pot {
        id,
        account,
        name: String::new(),
        initial: Money::from_cents(initial),
    })
    .collect()
}

fn account(id: AccountId) -> Account {
    Account {
        id,
        name: String::new(),
    }
}

fn on(date: Date, kind: MovementKind) -> Movement {
    Movement {
        id: MovementId(Uuid::nil()),
        date,
        note: String::new(),
        kind,
    }
}

fn expense(pot: PotId, category: Option<CategoryId>, cost: Cost) -> MovementKind {
    MovementKind::Expense(Expense {
        pot,
        concept: String::new(),
        category,
        tags: Vec::new(),
        cost,
    })
}

fn own_expense(pot: PotId, cents: i64) -> MovementKind {
    expense(pot, None, Cost::own(amount(cents)))
}

fn shared_with_ana(cents: i64, part: i64) -> Result<Cost, MovementError> {
    let share = Share {
        person: ANA,
        amount: amount(part),
    };
    Cost::shared(amount(cents), share)
}

fn shared_expense(pot: PotId, cents: i64, part: i64) -> MovementKind {
    expense(pot, None, shared_with_ana(cents, part).unwrap())
}

fn earned(pot: PotId, cents: i64) -> MovementKind {
    MovementKind::Income(Income {
        pot,
        concept: String::new(),
        tags: Vec::new(),
        amount: amount(cents),
    })
}

fn transfer(from: PotId, to: PotId, cents: i64) -> MovementKind {
    MovementKind::Transfer(Transfer::new(from, to, amount(cents)).unwrap())
}

fn adjustment(pot: PotId, cents: i64) -> MovementKind {
    MovementKind::Adjustment(Adjustment::new(pot, Money::from_cents(cents)).unwrap())
}

fn repayment(pot: PotId, cents: i64, direction: Direction) -> MovementKind {
    MovementKind::Repayment(Repayment {
        pot,
        person: ANA,
        amount: amount(cents),
        direction,
    })
}

/// A movement next to what it has to do, written down from the raw cents.
#[derive(Clone, Debug)]
struct Entry {
    movement: Movement,
    changes: Vec<(PotId, i64)>,
    spending: i64,
    income: i64,
}

/// Few days, so that many movements fall on the edge of a balance or a period.
fn days() -> impl Strategy<Value = Date> {
    (1..=9_i8).prop_map(|day| date(2026, 12, day))
}

fn any_pots() -> impl Strategy<Value = Vec<Pot>> {
    prop::array::uniform4(-1_000_000..=1_000_000_i64).prop_map(pots)
}

fn two_pots() -> impl Strategy<Value = Vec<PotId>> {
    prop::sample::subsequence(vec![DAILY, CUSHION, HOUSE, FUND], 2).prop_shuffle()
}

fn amount_and_part(most: i64) -> impl Strategy<Value = (i64, i64)> {
    (1..=most).prop_flat_map(|cents| (Just(cents), 1..=cents))
}

fn entry(most: i64) -> impl Strategy<Value = Entry> {
    let pot = || prop::sample::select(vec![DAILY, CUSHION, HOUSE, FUND]);
    let pot_and_cents = || (pot(), 1..=most);

    let effects = prop_oneof![
        pot_and_cents().prop_map(|(pot, cents)| {
            let out = cents.strict_neg();
            (own_expense(pot, cents), vec![(pot, out)], cents, 0)
        }),
        (pot(), amount_and_part(most)).prop_map(|(pot, (cents, part))| {
            let out = cents.strict_neg();
            let own = cents.strict_sub(part);
            (shared_expense(pot, cents, part), vec![(pot, out)], own, 0)
        }),
        pot_and_cents().prop_map(|(pot, cents)| (earned(pot, cents), vec![(pot, cents)], 0, cents)),
        (two_pots(), 1..=most).prop_map(|(pots, cents)| {
            let changes = vec![(pots[0], cents.strict_neg()), (pots[1], cents)];
            (transfer(pots[0], pots[1], cents), changes, 0, 0)
        }),
        pot_and_cents().prop_map(|(pot, cents)| (adjustment(pot, cents), vec![(pot, cents)], 0, 0)),
        pot_and_cents().prop_map(|(pot, cents)| {
            let out = cents.strict_neg();
            (adjustment(pot, out), vec![(pot, out)], 0, 0)
        }),
        pot_and_cents().prop_map(|(pot, cents)| {
            let received = repayment(pot, cents, Direction::Received);
            (received, vec![(pot, cents)], 0, 0)
        }),
        pot_and_cents().prop_map(|(pot, cents)| {
            let paid = repayment(pot, cents, Direction::Paid);
            (paid, vec![(pot, cents.strict_neg())], 0, 0)
        }),
    ];
    (days(), effects).prop_map(|(day, (kind, changes, spending, income))| Entry {
        movement: on(day, kind),
        changes,
        spending,
        income,
    })
}

/// Everyday amounts, far from the limits.
fn everyday() -> impl Strategy<Value = Vec<Entry>> {
    prop::collection::vec(entry(1_000_000), 0..40)
}

/// Amounts up to the largest one. Few of them, so that some lists still fit.
fn huge() -> impl Strategy<Value = Vec<Entry>> {
    prop::collection::vec(entry(i64::MAX), 0..5)
}

fn movements(entries: &[Entry]) -> Vec<Movement> {
    entries.iter().map(|entry| entry.movement.clone()).collect()
}

fn exact_balance(pot: &Pot, day: Date, entries: &[Entry]) -> i128 {
    entries
        .iter()
        .filter(|entry| entry.movement.date <= day)
        .flat_map(|entry| &entry.changes)
        .filter(|(changed, _)| *changed == pot.id)
        .map(|(_, cents)| i128::from(*cents))
        .sum::<i128>()
        .strict_add(pot.initial.cents().into())
}

fn exact_total(entries: &[Entry], period: &RangeInclusive<Date>, of: fn(&Entry) -> i64) -> i128 {
    entries
        .iter()
        .filter(|entry| period.contains(&entry.movement.date))
        .map(|entry| i128::from(of(entry)))
        .sum()
}

/// In `i128`, to compare it with a sum that may not fit in a `Money`.
fn cents(money: Result<Money, Overflow>) -> Result<i128, Overflow> {
    money.map(|money| money.cents().into())
}

/// All the money of some pots, once every movement counts.
fn sum_of_pots(pots: &[Pot], movements: &[Movement]) -> i128 {
    pots.iter()
        .map(|pot| cents(pot.balance_on(Date::MAX, movements)).unwrap())
        .sum()
}

proptest! {
    #[test]
    fn pot_balance_is_the_initial_plus_its_movements(
        pots in any_pots(), entries in everyday(), day in days(),
    ) {
        let movements = movements(&entries);

        for pot in &pots {
            prop_assert_eq!(
                cents(pot.balance_on(day, &movements)),
                Ok(exact_balance(pot, day, &entries))
            );
        }
    }

    #[test]
    fn account_balances_add_up_to_all_the_pots(
        pots in any_pots(), entries in everyday(), day in days(),
    ) {
        let movements = movements(&entries);

        let accounts = [PAYROLL, SAVINGS, INVESTMENT]
            .map(|id| cents(account(id).balance_on(day, &pots, &movements)).unwrap());

        prop_assert_eq!(
            accounts.into_iter().sum::<i128>(),
            pots.iter().map(|pot| exact_balance(pot, day, &entries)).sum::<i128>()
        );
    }

    #[test]
    fn spending_is_your_part_of_the_expenses_of_the_period(
        entries in everyday(), first in days(), last in days(),
    ) {
        let period = first..=last;

        prop_assert_eq!(
            cents(spending(&period, &movements(&entries))),
            Ok(exact_total(&entries, &period, |entry| entry.spending))
        );
    }

    #[test]
    fn income_is_the_income_of_the_period(
        entries in everyday(), first in days(), last in days(),
    ) {
        let period = first..=last;

        prop_assert_eq!(
            cents(income(&period, &movements(&entries))),
            Ok(exact_total(&entries, &period, |entry| entry.income))
        );
    }

    #[test]
    fn huge_amounts_are_exact_or_overflow(pots in any_pots(), entries in huge()) {
        let movements = movements(&entries);

        for pot in &pots {
            if let Ok(balance) = cents(pot.balance_on(Date::MAX, &movements)) {
                prop_assert_eq!(balance, exact_balance(pot, Date::MAX, &entries));
            }
        }
        if let Ok(spent) = cents(spending(&ALL_DAYS, &movements)) {
            prop_assert_eq!(spent, exact_total(&entries, &ALL_DAYS, |entry| entry.spending));
        }
        if let Ok(earned) = cents(income(&ALL_DAYS, &movements)) {
            prop_assert_eq!(earned, exact_total(&entries, &ALL_DAYS, |entry| entry.income));
        }
    }

    #[test]
    fn a_transfer_only_moves_money_between_pots(
        pots in any_pots(),
        entries in everyday(),
        day in days(),
        ends in two_pots(),
        moved in 1..=1_000_000_i64,
    ) {
        let before = movements(&entries);
        let extra = on(day, transfer(ends[0], ends[1], moved));
        prop_assert_eq!(extra.change_to(ends[0]), Ok(Money::from_cents(moved.strict_neg())));
        prop_assert_eq!(extra.change_to(ends[1]), Ok(Money::from_cents(moved)));

        let mut after = before.clone();
        after.push(extra);

        prop_assert_eq!(sum_of_pots(&pots, &after), sum_of_pots(&pots, &before));
        prop_assert_eq!(spending(&ALL_DAYS, &after), spending(&ALL_DAYS, &before));
        prop_assert_eq!(income(&ALL_DAYS, &after), income(&ALL_DAYS, &before));
    }

    #[test]
    fn a_shared_expense_takes_it_all_from_the_pot_and_spends_only_your_part(
        (whole, part) in amount_and_part(i64::MAX),
    ) {
        let movement = on(Date::MAX, shared_expense(DAILY, whole, part));

        prop_assert_eq!(movement.change_to(DAILY), Ok(Money::from_cents(whole.strict_neg())));
        prop_assert_eq!(movement.spending(), Ok(Money::from_cents(whole.strict_sub(part))));
        prop_assert_eq!(movement.income(), Money::default());
    }

    #[test]
    fn a_part_above_the_amount_is_refused(
        (part, whole) in (2..=i64::MAX).prop_flat_map(|part| (Just(part), 1..part)),
    ) {
        prop_assert_eq!(shared_with_ana(whole, part), Err(MovementError::ShareAboveAmount));
    }

    #[test]
    fn adjustments_and_repayments_change_the_balance_but_not_spending_or_income(
        moved in 1..=i64::MAX,
    ) {
        let out = moved.strict_neg();
        let cases = [
            (adjustment(DAILY, moved), moved),
            (adjustment(DAILY, out), out),
            (repayment(DAILY, moved, Direction::Received), moved),
            (repayment(DAILY, moved, Direction::Paid), out),
        ];
        for (kind, change) in cases {
            let movement = on(Date::MAX, kind);

            prop_assert_eq!(movement.change_to(DAILY), Ok(Money::from_cents(change)));
            prop_assert_eq!(movement.spending(), Ok(Money::default()));
            prop_assert_eq!(movement.income(), Money::default());
        }
    }

    #[test]
    fn the_order_of_the_movements_does_not_matter(
        pots in any_pots(),
        (entries, shuffled) in everyday()
            .prop_flat_map(|entries| (Just(entries.clone()), Just(entries).prop_shuffle())),
        day in days(),
    ) {
        let (movements, shuffled) = (movements(&entries), movements(&shuffled));

        for pot in &pots {
            prop_assert_eq!(pot.balance_on(day, &shuffled), pot.balance_on(day, &movements));
        }
        prop_assert_eq!(spending(&ALL_DAYS, &shuffled), spending(&ALL_DAYS, &movements));
        prop_assert_eq!(income(&ALL_DAYS, &shuffled), income(&ALL_DAYS, &movements));
    }
}

#[test]
fn a_dinner_shared_in_half_is_half_spending_and_half_debt() {
    let cost = shared_with_ana(6_000, 3_000).unwrap();
    let dinner = on(date(2026, 12, 23), expense(DAILY, None, cost));

    assert_eq!(dinner.change_to(DAILY), Ok(Money::from_cents(-6_000)));
    assert_eq!(dinner.spending(), Ok(Money::from_cents(3_000)));
    assert_eq!(
        cost.share(),
        Some(Share {
            person: ANA,
            amount: amount(3_000)
        })
    );
}

#[test]
fn an_expense_lent_in_full_is_not_spending() {
    let lent = on(date(2026, 12, 23), shared_expense(DAILY, 6_000, 6_000));

    assert_eq!(lent.change_to(DAILY), Ok(Money::from_cents(-6_000)));
    assert_eq!(lent.spending(), Ok(Money::default()));
}

#[test]
fn an_amount_is_always_above_zero() {
    for cents in [0, -1, i64::MIN] {
        assert_eq!(
            Amount::new(Money::from_cents(cents)),
            Err(MovementError::AmountNotAboveZero),
            "{cents}"
        );
    }
    assert_eq!(amount(1).money(), Money::from_cents(1));
}

#[test]
fn an_adjustment_of_zero_is_refused() {
    assert_eq!(
        Adjustment::new(DAILY, Money::default()),
        Err(MovementError::ZeroAdjustment)
    );
}

#[test]
fn a_transfer_to_the_same_pot_is_refused() {
    assert_eq!(
        Transfer::new(DAILY, DAILY, amount(1)),
        Err(MovementError::SamePot)
    );
}

#[test]
fn checked_data_reads_back_as_it_was_given() {
    let cost = shared_with_ana(6_000, 2_000).unwrap();
    let transfer = Transfer::new(DAILY, CUSHION, amount(1)).unwrap();
    let adjustment = Adjustment::new(FUND, Money::from_cents(-1)).unwrap();

    assert_eq!(cost.amount(), amount(6_000));
    assert_eq!(
        cost.share(),
        Some(Share {
            person: ANA,
            amount: amount(2_000)
        })
    );
    assert_eq!(
        (transfer.from(), transfer.to(), transfer.amount()),
        (DAILY, CUSHION, amount(1))
    );
    assert_eq!(
        (adjustment.pot(), adjustment.change()),
        (FUND, Money::from_cents(-1))
    );
}

#[test]
fn the_initial_balance_counts_on_any_date() {
    let pot = &pots([50_000, 0, 0, 0])[0];

    for day in [Date::MIN, date(2026, 1, 31), Date::MAX] {
        assert_eq!(
            pot.balance_on(day, &[]),
            Ok(Money::from_cents(50_000)),
            "{day}"
        );
    }
}

#[test]
fn an_old_movement_changes_the_balance_from_its_own_day() {
    let pot = &pots([50_000, 0, 0, 0])[0];
    let movements = [on(date(2025, 12, 31), own_expense(DAILY, 2_000))];

    let cases = [
        (date(2025, 12, 30), 50_000),
        (date(2025, 12, 31), 48_000),
        (date(2026, 1, 1), 48_000),
        (date(2026, 12, 29), 48_000),
    ];
    for (day, balance) in cases {
        assert_eq!(
            pot.balance_on(day, &movements),
            Ok(Money::from_cents(balance)),
            "{day}"
        );
    }
}

#[test]
fn a_month_includes_its_first_and_last_day_and_no_other() {
    let december = date(2026, 12, 1)..=date(2026, 12, 31);
    // Each day has its own digit, so the sum says which ones were counted.
    let days = [
        (date(2026, 11, 30), 1),
        (date(2026, 12, 1), 10),
        (date(2026, 12, 31), 100),
        (date(2027, 1, 1), 1_000),
    ];

    let spent = days.map(|(day, cents)| on(day, own_expense(DAILY, cents)));
    let earned = days.map(|(day, cents)| on(day, earned(DAILY, cents)));

    assert_eq!(spending(&december, &spent), Ok(Money::from_cents(110)));
    assert_eq!(income(&december, &earned), Ok(Money::from_cents(110)));
}

#[test]
fn a_balance_that_does_not_fit_overflows() {
    let pots = pots([i64::MAX, i64::MAX, 1, i64::MIN]);
    let movements = [
        on(date(2026, 12, 1), earned(DAILY, 1)),
        on(date(2026, 12, 1), own_expense(FUND, 1)),
    ];

    assert_eq!(pots[0].balance_on(Date::MAX, &movements), Err(Overflow));
    assert_eq!(pots[3].balance_on(Date::MAX, &movements), Err(Overflow));
    assert_eq!(
        account(SAVINGS).balance_on(Date::MAX, &pots, &[]),
        Err(Overflow)
    );
}

#[test]
fn spending_and_income_that_do_not_fit_overflow() {
    let movements = [
        on(date(2026, 12, 1), own_expense(DAILY, i64::MAX)),
        on(date(2026, 12, 1), own_expense(DAILY, 1)),
        on(date(2026, 12, 1), earned(DAILY, i64::MAX)),
        on(date(2026, 12, 1), earned(DAILY, 1)),
    ];

    assert_eq!(spending(&ALL_DAYS, &movements), Err(Overflow));
    assert_eq!(income(&ALL_DAYS, &movements), Err(Overflow));
}

/// The invented December of the approved design. The rows it cuts off are one sum per category,
/// and the initial balances are the ones that lead to the pots it shows.
#[test]
fn the_december_of_the_design_adds_up() {
    const FOOD: CategoryId = CategoryId(Uuid::from_u128(1));
    const LEISURE: CategoryId = CategoryId(Uuid::from_u128(2));
    const TRANSPORT: CategoryId = CategoryId(Uuid::from_u128(3));
    const HOME: CategoryId = CategoryId(Uuid::from_u128(4));
    const MORTGAGE: CategoryId = CategoryId(Uuid::from_u128(5));

    let december = date(2026, 12, 1)..=date(2026, 12, 31);
    let pots = pots([49_180, 400_000, 190_000, 335_000]);
    let dinner_with_ana = shared_with_ana(6_000, 3_000).unwrap();
    let expenses = [
        (1, HOUSE, MORTGAGE, Cost::own(amount(62_000))),
        (10, DAILY, FOOD, Cost::own(amount(14_860))),
        (10, DAILY, LEISURE, Cost::own(amount(2_600))),
        (10, DAILY, TRANSPORT, Cost::own(amount(4_200))),
        (10, DAILY, HOME, Cost::own(amount(1_290))),
        (14, DAILY, HOME, Cost::own(amount(4_600))),
        (16, DAILY, FOOD, Cost::own(amount(6_350))),
        (18, DAILY, LEISURE, Cost::own(amount(1_850))),
        (19, DAILY, LEISURE, Cost::own(amount(2_200))),
        (21, DAILY, FOOD, Cost::own(amount(4_800))),
        (22, DAILY, TRANSPORT, Cost::own(amount(4_200))),
        (23, DAILY, LEISURE, dinner_with_ana),
        (24, DAILY, FOOD, Cost::own(amount(5_230))),
    ]
    .map(|(day, pot, category, cost)| on(date(2026, 12, day), expense(pot, Some(category), cost)));
    let movements: Vec<_> = expenses
        .into_iter()
        .chain([
            on(date(2026, 12, 1), earned(DAILY, 200_000)),
            on(date(2026, 12, 1), transfer(DAILY, CUSHION, 20_000)),
            on(date(2026, 12, 1), transfer(DAILY, HOUSE, 62_000)),
            on(date(2026, 12, 20), earned(DAILY, 15_000)),
        ])
        .collect();
    let today = date(2026, 12, 25);

    assert_eq!(
        income(&december, &movements),
        Ok(Money::from_cents(215_000))
    );
    assert_eq!(
        spending(&december, &movements),
        Ok(Money::from_cents(117_180))
    );

    let spending_where = |keep: fn(CategoryId) -> bool| {
        let kept = movements.iter().filter(|movement| match &movement.kind {
            MovementKind::Expense(expense) => expense.category.is_some_and(keep),
            _ => false,
        });
        spending(&december, kept)
    };
    assert_eq!(
        spending_where(|category| category != MORTGAGE),
        Ok(Money::from_cents(55_180))
    );
    assert_eq!(
        spending_where(|category| category == LEISURE),
        Ok(Money::from_cents(9_650))
    );

    let balances = [124_000, 420_000, 190_000, 335_000].map(Money::from_cents);
    for (pot, balance) in pots.iter().zip(balances) {
        assert_eq!(pot.balance_on(today, &movements), Ok(balance));
    }
    assert_eq!(sum_of_pots(&pots, &movements), 1_069_000);

    let accounts = [
        (PAYROLL, 124_000),
        (SAVINGS, 610_000),
        (INVESTMENT, 335_000),
    ];
    for (id, balance) in accounts {
        assert_eq!(
            account(id).balance_on(today, &pots, &movements),
            Ok(Money::from_cents(balance))
        );
    }
}
