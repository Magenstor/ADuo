use std::{env, num::NonZeroU32, panic, process};

use money::Money;

fn main() {
    let mut args = env::args().skip(1);
    let check = args.next().expect("the name of the check");
    let values: Vec<i64> = args.map(|value| value.parse().expect("a number")).collect();

    panic::set_hook(Box::new(|_| {}));
    let right = match (check.as_str(), values.as_slice()) {
        ("add_is_exact_or_overflows", &[a, b]) => {
            let result = panic::catch_unwind(|| cents(a).checked_add(cents(b)).ok());
            explain("+", a, b, result.ok(), i128::from(a) + i128::from(b))
        }
        ("sub_is_exact_or_overflows", &[a, b]) => {
            let result = panic::catch_unwind(|| cents(a).checked_sub(cents(b)).ok());
            explain("-", a, b, result.ok(), i128::from(a) - i128::from(b))
        }
        ("neg_is_exact_or_overflows", &[a]) => {
            let result = panic::catch_unwind(|| cents(a).checked_neg().ok());
            explain("-", 0, a, result.ok(), -i128::from(a))
        }
        ("split_is_even" | "split_never_overflows", &[amount, parts]) => split(amount, parts),
        (_, &[amount]) if check.starts_with("split_in_") => split(amount, parts_in_name(&check)),
        _ => {
            println!("explain.rs does not know {check}. The values that break it are {values:?}.");
            process::exit(2);
        }
    };
    if right {
        println!(
            "The real code is RIGHT here. The mistake is in proofs.rs or in the tool, not in the code."
        );
    } else {
        println!("The real code is WRONG here. Run by plain Rust, without Kani.");
    }
}

fn cents(cents: i64) -> Money {
    Money::from_cents(cents)
}

fn parts_in_name(check: &str) -> i64 {
    check
        .split('_')
        .find_map(|word| word.parse().ok())
        .expect("the number of parts in the name of the check")
}

fn written(cents: i128) -> String {
    match i64::try_from(cents) {
        Ok(cents) => Money::from_cents(cents).to_string(),
        Err(_) => format!("{cents} cents, which does not fit"),
    }
}

fn explain(sign: &str, a: i64, b: i64, result: Option<Option<Money>>, exact: i128) -> bool {
    println!("Calculate ({}) {sign} ({}).", cents(a), cents(b));
    match result {
        None => println!("The code crashes."),
        Some(None) => println!("The code answers that the amount is too large."),
        Some(Some(result)) => println!("The code answers {result}."),
    }
    println!("The exact result is {}.", written(exact));
    result == Some(i64::try_from(exact).ok().map(Money::from_cents))
}

fn split(amount: i64, count: i64) -> bool {
    const MOST_ADDED: usize = 1_000;
    const MOST_SHOWN: usize = 14;

    println!("Split {} in {count} parts.", cents(amount));
    let parts = NonZeroU32::new(u32::try_from(count).expect("parts")).expect("parts");
    let count = usize::try_from(count).expect("parts");
    let Ok(split) = panic::catch_unwind(|| {
        let split = cents(amount).split(parts);
        split
            .take(MOST_ADDED + 1)
            .map(Money::cents)
            .collect::<Vec<_>>()
    }) else {
        println!("The code crashes.");
        return false;
    };
    let shown: Vec<_> = split
        .iter()
        .take(MOST_SHOWN)
        .map(|&part| cents(part).to_string())
        .collect();
    let more = if split.len() > MOST_SHOWN {
        " | and more"
    } else {
        ""
    };
    println!("The code gives: {}{more}.", shown.join(" | "));
    if count > MOST_ADDED {
        println!("That is too many parts to add up here. Read the first ones.");
        process::exit(2);
    }

    let complete = split.len() == count;
    if !complete {
        println!("The number of parts is wrong: {}.", split.len());
    }
    let total = split.iter().map(|&part| i128::from(part)).sum();
    println!("They add up to {}.", written(total));
    let lost = i128::from(amount) - total;
    if lost != 0 {
        println!(
            "They must add up to {}. Cents of difference: {}.",
            cents(amount),
            lost.abs()
        );
    }
    let even = split
        .iter()
        .max()
        .zip(split.iter().min())
        .is_some_and(|(max, min)| max.abs_diff(*min) <= 1);
    if !even {
        println!("Two parts differ by more than one cent.");
    }
    let larger_first = split.is_sorted_by(|a, b| a.unsigned_abs() >= b.unsigned_abs());
    if !larger_first {
        println!("A larger part comes after a smaller one. The larger ones go first.");
    }
    complete && lost == 0 && even && larger_first
}
