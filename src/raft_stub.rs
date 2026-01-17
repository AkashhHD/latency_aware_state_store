use rand::Rng;
use std::thread;
use std::time::Duration;

pub fn commit_to_raft() {
    let mut rng = rand::thread_rng();

    // Base log append delay
    let base = 3;

    // Random fsync / network jitter
    let jitter: u64 = rng.gen_range(0..4);

    // Simulate rare leader stalls (elections)
    if rng.gen_bool(0.01) {
        thread::sleep(Duration::from_millis(100));
    }

    thread::sleep(Duration::from_millis(base + jitter));
}
