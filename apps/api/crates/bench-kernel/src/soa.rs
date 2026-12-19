//! The same arithmetic over columns, with buffers that live across batches.
//!
//! Charges are three parallel arrays, not a `Vec` of structs of `String`s. Due dates are compared as
//! the integer `month * 100 + day`, which orders exactly as the text does because every date in a
//! batch is in 2026. Allocation sorts an index array by that key with a stable insertion sort (eight
//! elements), and statuses, allocation lines and the date arithmetic need no heap at all. The
//! receipt text goes into one `String` that is cleared, not reallocated.
//!
//! Parsing the typed amount back (`parse_money`) still allocates inside `domain-core`; this stage
//! does not claim to be allocation-free end to end.

use std::fmt::Write;

use domain_core::{
    calendar::{add_days, weekday_of},
    money::{parse_money, to_input_value, write_money},
};

use crate::{CHARGES, CURRENCIES, checksum::Fold, prng::Rng};

/// Reusable state for [`Soa::run`].
#[derive(Debug, Default)]
pub struct Soa {
    net: [i64; CHARGES],
    paid: [i64; CHARGES],
    due: [u32; CHARGES],
    order: [usize; CHARGES],
    text: String,
}

impl Soa {
    /// Runs one batch, folding what it produces into `fold` in the order the other stages do.
    pub fn run(&mut self, seed: u32, fold: &mut Fold) {
        let mut rng = Rng::new(seed);
        let currency = CURRENCIES
            .get(rng.int(0, 4) as usize)
            .copied()
            .unwrap_or("USD");
        for i in 0..CHARGES {
            let net = i64::from(rng.int(1, 2_000_000));
            let paid = if rng.int(0, 4) == 0 {
                net
            } else {
                i64::from(rng.int(0, u32::try_from(net).unwrap_or(0)))
            };
            let (month, day) = (rng.int(1, 12), rng.int(1, 28));
            self.set(i, net, paid, month * 100 + day);
        }
        let (today_month, today_day) = (rng.int(1, 12), rng.int(1, 28));
        let owed: i64 = self
            .net
            .iter()
            .zip(&self.paid)
            .map(|(n, p)| (n - p).max(0))
            .sum();
        let amount = i64::from(rng.int(0, u32::try_from(owed).unwrap_or(0)));

        fold.word(seed);
        self.fold_allocation(amount, fold);
        self.fold_statuses(today_month * 100 + today_day, fold);
        self.fold_receipt(amount, currency, fold);
        self.fold_week(today_month, today_day, fold);
    }

    fn set(&mut self, i: usize, net: i64, paid: i64, due: u32) {
        if let (Some(n), Some(p), Some(d)) = (
            self.net.get_mut(i),
            self.paid.get_mut(i),
            self.due.get_mut(i),
        ) {
            (*n, *p, *d) = (net, paid, due);
        }
    }

    /// Oldest due first; ties keep their order. Nothing here allocates.
    fn fold_allocation(&mut self, amount: i64, fold: &mut Fold) {
        self.sort_by_due();
        let mut remaining = amount;
        let mut lines = 0_u32;
        let mut taken = [0_i64; CHARGES];
        for &i in &self.order {
            if remaining <= 0 {
                break;
            }
            let balance =
                self.net.get(i).copied().unwrap_or(0) - self.paid.get(i).copied().unwrap_or(0);
            if balance <= 0 {
                continue;
            }
            let take = remaining.min(balance);
            if let Some(slot) = taken.get_mut(i) {
                *slot = take;
            }
            remaining -= take;
            lines += 1;
        }
        fold.word(lines);
        for &i in &self.order {
            let take = taken.get(i).copied().unwrap_or(0);
            if take > 0 {
                self.text.clear();
                self.text.push('c');
                push_number(&mut self.text, i);
                fold.text(&self.text);
                self.text.clear();
                self.text.push_str("Fee ");
                push_number(&mut self.text, i);
                fold.text(&self.text);
                fold.amount(take);
            }
        }
    }

    /// 0 paid, 1 partial, 2 unpaid, 3 overdue. Dates compare as `month * 100 + day`.
    fn fold_statuses(&self, today: u32, fold: &mut Fold) {
        for ((&net, &paid), &due) in self.net.iter().zip(&self.paid).zip(&self.due) {
            fold.word(if paid >= net {
                0
            } else if due < today {
                3
            } else if paid > 0 {
                1
            } else {
                2
            });
        }
    }

    fn fold_receipt(&mut self, amount: i64, currency: &str, fold: &mut Fold) {
        self.text.clear();
        write_money(&mut self.text, amount, currency);
        fold.text(&self.text);
        let typed = to_input_value(amount, currency);
        fold.text(&typed);
        fold.amount(parse_money(&typed, currency).unwrap_or(-1));
    }

    fn fold_week(&mut self, month: u32, day: u32, fold: &mut Fold) {
        self.text.clear();
        push_date(&mut self.text, month, day);
        if let Some(since_monday) = weekday_of(&self.text).map(|d| i64::from((d + 6) % 7))
            && let Some(monday) = add_days(&self.text, -since_monday)
            && let Some(sunday) = add_days(&monday, 6)
        {
            fold.text(&monday);
            fold.text(&sunday);
        }
    }

    /// Stable insertion sort of `order` by `due`.
    fn sort_by_due(&mut self) {
        for (slot, value) in self.order.iter_mut().enumerate() {
            *value = slot;
        }
        for i in 1..CHARGES {
            let mut j = i;
            while j > 0 {
                let (a, b) = (
                    self.order.get(j - 1).copied().unwrap_or(0),
                    self.order.get(j).copied().unwrap_or(0),
                );
                if self.due.get(a).copied().unwrap_or(0) > self.due.get(b).copied().unwrap_or(0) {
                    self.order.swap(j - 1, j);
                    j -= 1;
                } else {
                    break;
                }
            }
        }
    }
}

fn push_number(out: &mut String, n: usize) {
    let _ = write!(out, "{n}");
}

fn push_date(out: &mut String, month: u32, day: u32) {
    let _ = write!(out, "2026-{month:02}-{day:02}");
}

/// Folds seeds `1..=batches` through one reused [`Soa`].
#[must_use]
pub fn checksum(batches: u32) -> u32 {
    let mut soa = Soa::default();
    let mut fold = Fold::default();
    for seed in 1..=batches {
        soa.run(seed, &mut fold);
    }
    fold.finish()
}
