use std::num::NonZeroU32;

use proptest::prelude::*;

use super::{Money, Overflow, ParseMoneyError};

/// Any amount, with more weight on everyday ones and on both ends.
fn amounts() -> impl Strategy<Value = Money> {
    prop_oneof![
        any::<i64>(),
        -1_000_000..=1_000_000_i64,
        Just(i64::MIN),
        Just(i64::MAX),
    ]
    .prop_map(Money::from_cents)
}

fn from_exact(cents: i128) -> Result<Money, Overflow> {
    i64::try_from(cents)
        .map(Money::from_cents)
        .map_err(|_| Overflow)
}

fn split(cents: i64, parts: u32) -> Vec<i64> {
    Money::from_cents(cents)
        .split(NonZeroU32::new(parts).unwrap())
        .map(Money::cents)
        .collect()
}

proptest! {
    #[test]
    fn split_adds_up_to_the_amount(amount in amounts(), parts in 1..=500_u32) {
        let split = split(amount.cents(), parts);

        prop_assert_eq!(split.len(), usize::try_from(parts).unwrap());
        prop_assert_eq!(
            split.into_iter().map(i128::from).sum::<i128>(),
            i128::from(amount.cents())
        );
    }

    #[test]
    fn split_is_even_and_puts_the_larger_parts_first(amount in amounts(), parts in 1..=500_u32) {
        let split = split(amount.cents(), parts);

        let smallest = split.iter().min().unwrap();
        let largest = split.iter().max().unwrap();
        prop_assert!(smallest.abs_diff(*largest) <= 1);
        prop_assert!(split.is_sorted_by(|a, b| a.unsigned_abs() >= b.unsigned_abs()));
    }

    #[test]
    fn add_is_exact_or_overflows(a in amounts(), b in amounts()) {
        let exact = i128::from(a.cents()).strict_add(b.cents().into());

        prop_assert_eq!(a.checked_add(b), from_exact(exact));
    }

    #[test]
    fn sub_is_exact_or_overflows(a in amounts(), b in amounts()) {
        let exact = i128::from(a.cents()).strict_sub(b.cents().into());

        prop_assert_eq!(a.checked_sub(b), from_exact(exact));
    }

    #[test]
    fn written_amount_reads_back_the_same(amount in amounts()) {
        prop_assert_eq!(format!("{amount}").parse(), Ok(amount));
        prop_assert_eq!(format!("{amount:+}").parse(), Ok(amount));
    }

    #[test]
    fn written_sum_reads_as_the_sum(a in amounts(), b in amounts()) {
        let sum = a.checked_add(b).map_err(ParseMoneyError::Overflow);

        prop_assert_eq!(format!("{a}+{b}").parse::<Money>(), sum);
    }

    #[test]
    fn reading_any_text_never_panics(text in any::<String>(), near_miss in "[0-9.,+−€ -]{0,24}") {
        let _ = text.parse::<Money>();
        let _ = near_miss.parse::<Money>();
    }
}

#[test]
fn split_gives_the_leftover_cents_to_the_first_parts() {
    let cases: [(i64, u32, &[i64]); 8] = [
        (1000, 3, &[334, 333, 333]),
        (-1000, 3, &[-334, -333, -333]),
        (2, 4, &[1, 1, 0, 0]),
        (0, 2, &[0, 0]),
        (i64::MAX, 1, &[9_223_372_036_854_775_807]),
        (i64::MIN, 1, &[-9_223_372_036_854_775_808]),
        (
            i64::MAX,
            2,
            &[4_611_686_018_427_387_904, 4_611_686_018_427_387_903],
        ),
        (
            i64::MIN,
            3,
            &[
                -3_074_457_345_618_258_603,
                -3_074_457_345_618_258_603,
                -3_074_457_345_618_258_602,
            ],
        ),
    ];
    for (cents, parts, expected) in cases {
        assert_eq!(split(cents, parts), expected, "{cents} in {parts}");
    }
}

#[test]
fn split_works_with_the_most_parts() {
    let parts = Money::from_cents(3).split(NonZeroU32::MAX);

    assert_eq!(parts.len(), 4_294_967_295);
    assert_eq!(
        parts.take(5).map(Money::cents).collect::<Vec<_>>(),
        [1, 1, 1, 0, 0]
    );
}

#[test]
fn arithmetic_overflows_at_both_ends() {
    let [min, max, cent] = [i64::MIN, i64::MAX, 1].map(Money::from_cents);

    assert_eq!(max.checked_add(cent), Err(Overflow));
    assert_eq!(min.checked_sub(cent), Err(Overflow));
    assert_eq!(min.checked_neg(), Err(Overflow));
}

#[test]
fn neg_changes_the_sign() {
    for (cents, expected) in [(0, 0), (1250, -1250), (-1250, 1250), (i64::MAX, -i64::MAX)] {
        assert_eq!(
            Money::from_cents(cents).checked_neg(),
            Ok(Money::from_cents(expected))
        );
    }
}

#[test]
fn reads_amounts() {
    let cases = [
        ("12,50", 1250),
        ("12.5", 1250),
        ("1.200,50", 120_050),
        ("8+4,50", 1250),
        ("45 €", 4500),
        ("1.200", 120_000),
        ("0", 0),
        ("-0", 0),
        ("0,05", 5),
        ("0.50", 50),
        ("12,5", 1250),
        ("1200", 120_000),
        ("1200.50", 120_050),
        ("1.234.567,89", 123_456_789),
        ("12.345.678", 1_234_567_800),
        ("+5", 500),
        ("-5", -500),
        ("−5", -500),
        ("- 5 €", -500),
        ("  45\u{a0}€ ", 4500),
        ("8 € + 4,50 €", 1250),
        ("10+-2", 800),
        ("1+2+3", 600),
        ("92.233.720.368.547.758,07", i64::MAX),
        ("-92.233.720.368.547.758,08", i64::MIN),
    ];
    for (text, cents) in cases {
        assert_eq!(text.parse(), Ok(Money::from_cents(cents)), "{text:?}");
    }
}

#[test]
fn refuses_empty_text() {
    for text in ["", "  ", "\u{a0}\t\n"] {
        assert_eq!(
            text.parse::<Money>(),
            Err(ParseMoneyError::Empty),
            "{text:?}"
        );
    }
}

#[test]
fn refuses_text_that_is_not_an_amount() {
    let cases = [
        // Thousands in the wrong place
        "1200.500",
        "0.500",
        "1.20.300",
        "1.200.50",
        "1..200",
        "1234.567,50",
        "12.34,50",
        // A separator without digits on both sides
        "12,",
        ",50",
        "12.",
        ".50",
        ".500",
        ",",
        ".",
        // Separators of another country
        "1,200.50",
        "1,200,300",
        "1 200",
        // Signs
        "10-2",
        "++5",
        "8+",
        "8++4",
        "+",
        "-",
        "--5",
        "-+5",
        "5-",
        // The euro sign
        "€",
        "€45",
        "45 € €",
        "45€€",
        "4€5",
        // Not digits
        "abc",
        "12a",
        "1e3",
        "٣",
        "8+abc",
        "8+4,50+abc",
    ];
    for text in cases {
        assert_eq!(
            text.parse::<Money>(),
            Err(ParseMoneyError::NotAnAmount),
            "{text:?}"
        );
    }
}

#[test]
fn refuses_a_third_decimal_instead_of_rounding() {
    for text in ["12,345", "1,200", "12.3456", "1.200,505", "12,340"] {
        assert_eq!(
            text.parse::<Money>(),
            Err(ParseMoneyError::TooManyDecimals),
            "{text:?}"
        );
    }
}

#[test]
fn refuses_an_amount_that_does_not_fit() {
    let cases = [
        "92.233.720.368.547.758,08",
        "-92.233.720.368.547.758,09",
        "92.233.720.368.547.758,07 + 0,01",
        "999999999999999999999999999999",
    ];
    for text in cases {
        assert_eq!(
            text.parse::<Money>(),
            Err(ParseMoneyError::Overflow(Overflow)),
            "{text:?}"
        );
    }
}

#[test]
fn writes_the_spanish_format() {
    let cases = [
        (0, "0,00 €"),
        (5, "0,05 €"),
        (-5, "−0,05 €"),
        (99_999, "999,99 €"),
        (100_000, "1.000,00 €"),
        (123_450, "1.234,50 €"),
        (-123_450, "−1.234,50 €"),
        (123_456_789, "1.234.567,89 €"),
        (i64::MAX, "92.233.720.368.547.758,07 €"),
        (i64::MIN, "−92.233.720.368.547.758,08 €"),
    ];
    for (cents, text) in cases {
        assert_eq!(Money::from_cents(cents).to_string(), text);
    }
}

#[test]
fn writes_the_plus_sign_only_when_asked_and_above_zero() {
    let cases = [
        (0, "0,00 €"),
        (123_450, "+1.234,50 €"),
        (-123_450, "−1.234,50 €"),
    ];
    for (cents, text) in cases {
        assert_eq!(format!("{:+}", Money::from_cents(cents)), text);
    }
}

#[test]
fn precision_does_not_cut_the_amount() {
    assert_eq!(format!("{:.2}", Money::from_cents(123_450)), "1.234,50 €");
}
