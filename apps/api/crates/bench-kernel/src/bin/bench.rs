//! `bench <stage> <batches>`: runs the workload and prints one JSON line.
//!
//! The batches are timed after a warm-up of one tenth of them. Peak resident memory is read by the
//! caller from `/usr/bin/time -l`; this process only reports what it can see for itself.

#![forbid(unsafe_code)]

use std::time::Instant;

use bench_kernel::{safe, soa};

fn main() -> std::process::ExitCode {
    let mut args = std::env::args().skip(1);
    let stage = args.next().unwrap_or_default();
    let batches: u32 = args.next().and_then(|n| n.parse().ok()).unwrap_or(0);
    if batches == 0 || !matches!(stage.as_str(), "safe" | "soa") {
        eprintln!("usage: bench <safe|soa> <batches>");
        return std::process::ExitCode::from(2);
    }
    let run = |n: u32| {
        if stage == "safe" {
            safe::checksum(n)
        } else {
            soa::checksum(n)
        }
    };
    let _ = run((batches / 10).max(1));
    let started = Instant::now();
    let checksum = run(batches);
    let ms = started.elapsed().as_secs_f64() * 1000.0;
    println!(
        "{{\"stage\":\"{stage}\",\"batches\":{batches},\"checksum\":{checksum},\"ms\":{ms:.3}}}"
    );
    std::process::ExitCode::SUCCESS
}
