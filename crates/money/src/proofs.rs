use std::num::NonZeroU32;

use super::{Money, Overflow};

const MOST_CENTS: i64 = 100_000_000;
const MOST_PARTS: u32 = 12;

fn any_money() -> Money {
    Money::from_cents(kani::any())
}

fn exact(cents: i128) -> Result<Money, Overflow> {
    i64::try_from(cents)
        .map(Money::from_cents)
        .map_err(|_| Overflow)
}

fn split_adds_up(parts: u32) {
    let amount = any_money();
    kani::assume((-MOST_CENTS..=MOST_CENTS).contains(&amount.cents()));

    let mut total = Money::default();
    for part in amount.split(NonZeroU32::new(parts).unwrap()) {
        total = total.checked_add(part).unwrap();
    }
    assert!(total == amount, "the parts do not add up to the amount");
}

macro_rules! split_adds_up {
    ($($name:ident: $parts:literal)*) => {$(
        #[kani::proof]
        #[kani::unwind(13)]
        fn $name() {
            split_adds_up($parts);
        }
    )*};
}

split_adds_up! {
    split_in_01_adds_up: 1
    split_in_02_adds_up: 2
    split_in_03_adds_up: 3
    split_in_04_adds_up: 4
    split_in_05_adds_up: 5
    split_in_06_adds_up: 6
    split_in_07_adds_up: 7
    split_in_08_adds_up: 8
    split_in_09_adds_up: 9
    split_in_10_adds_up: 10
    split_in_11_adds_up: 11
    split_in_12_adds_up: 12
}

#[kani::proof]
#[kani::unwind(13)]
fn split_is_even() {
    let amount = any_money();
    let parts: NonZeroU32 = kani::any();
    kani::assume(parts.get() <= MOST_PARTS);

    let mut split = amount.split(parts);
    let first = split.next().unwrap();
    let mut last = first;
    let mut count = 1;
    let mut changes = 0;
    for part in split {
        if part != last {
            changes += 1;
        }
        last = part;
        count += 1;
    }
    assert!(count == parts.get(), "the number of parts is wrong");
    assert!(changes <= 1, "the parts change more than once");
    assert!(
        first.cents().abs_diff(last.cents()) <= 1,
        "two parts differ by more than one cent"
    );
    assert!(
        first.cents().unsigned_abs() >= last.cents().unsigned_abs(),
        "a larger part comes after a smaller one"
    );
}

#[kani::proof]
fn split_never_overflows() {
    let amount = any_money();
    let parts: NonZeroU32 = kani::any();

    amount.split(parts).next();
}

#[kani::proof]
fn add_is_exact_or_overflows() {
    let (a, b) = (any_money(), any_money());
    let sum = i128::from(a.cents()) + i128::from(b.cents());

    assert!(a.checked_add(b) == exact(sum), "the sum is wrong");
}

#[kani::proof]
fn sub_is_exact_or_overflows() {
    let (a, b) = (any_money(), any_money());
    let difference = i128::from(a.cents()) - i128::from(b.cents());

    assert!(
        a.checked_sub(b) == exact(difference),
        "the subtraction is wrong"
    );
}

#[kani::proof]
fn neg_is_exact_or_overflows() {
    let amount = any_money();

    assert!(
        amount.checked_neg() == exact(-i128::from(amount.cents())),
        "the change of sign is wrong"
    );
}
