fn main() {
    if std::env::args().any(|arg| arg == "--bench") {
        let ticks = 1_000_000u64;
        let mut realm = dg_runtime::RealmRuntime::new("bench");
        let start = std::time::Instant::now();
        let mut remaining = ticks;
        while remaining > 0 {
            let step = remaining.min(64);
            realm.tick(step).expect("bounded benchmark tick");
            remaining -= step;
        }
        let elapsed = start.elapsed();
        let micros = elapsed.as_micros().max(1);
        println!("sim_ticks={ticks}");
        println!("sim_elapsed_us={micros}");
        println!(
            "sim_ticks_per_second={}",
            u128::from(ticks) * 1_000_000 / micros
        );
        return;
    }
    match dg_harness::wire_metrics() {
        Ok((snapshot, delta)) => {
            println!("initial_snapshot_bytes={snapshot}");
            println!("move_delta_bytes={delta}");
            println!("delta_ratio_permille={}", delta * 1000 / snapshot.max(1));
        }
        Err(err) => {
            eprintln!("dg-harness: {err}");
            std::process::exit(2);
        }
    }
}
