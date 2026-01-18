use rand::Rng;
use std::thread;
use std::time::Duration;

pub fn commit_to_raft() {
    let mut rng = rand::thread_rng();

    // Base log append + replication delay (ms)
    let base: u64 = 3;

    // Network / fsync jitter (ms)
    let jitter: u64 = rng.gen_range(0..4);

    // Rare leader stalls / elections (1%)
    if rng.gen_bool(0.01) {
        thread::sleep(Duration::from_millis(100));
    }

    // Normal Raft commit delay
    thread::sleep(Duration::from_millis(base + jitter));
}
