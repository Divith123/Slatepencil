//! The Rust stages against the legacy TypeScript, and against each other.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use bench_kernel::{safe, soa};
use proptest::prelude::*;
use serde_json::json;

#[test]
fn both_rust_stages_reproduce_the_legacy_checksum() {
    parity_kit::run("bench_kernel", 0.0, |i| {
        let batches = u32::try_from(i["batches"].as_u64().unwrap()).unwrap();
        let (a, b) = (safe::checksum(batches), soa::checksum(batches));
        assert_eq!(
            a, b,
            "the SoA stage diverged from the idiomatic port at {batches} batches"
        );
        json!(a)
    })
    .unwrap();
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    /// However many batches run, the column version folds exactly what the plain version folds.
    #[test]
    fn soa_equals_safe(batches in 1u32..400) {
        prop_assert_eq!(safe::checksum(batches), soa::checksum(batches));
    }

    /// A batch never allocates more than it is owed and never panics, whatever the seed.
    #[test]
    fn a_batch_stays_within_what_is_owed(seed in any::<u32>()) {
        let batch = safe::draw(seed);
        let owed: i64 = batch.charges.iter().map(|(net, paid, _)| (net - paid).max(0)).sum();
        prop_assert!((0..=owed).contains(&batch.amount));
        let mut fold = bench_kernel::checksum::Fold::default();
        safe::run(seed, &mut fold);
        let mut again = bench_kernel::checksum::Fold::default();
        bench_kernel::soa::Soa::default().run(seed, &mut again);
        prop_assert_eq!(fold.finish(), again.finish());
    }
}
