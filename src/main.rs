mod request;
mod scheduler;
mod fifo_scheduler;
mod raft_stub;
mod metrics;



use request::{Priority, Request, RequestType};
use scheduler::Scheduler;
use fifo_scheduler::FifoScheduler;
use raft_stub::commit_to_raft;
use metrics::Metrics;
use std::sync::{Arc, Mutex};
use rand::Rng;


// use std::thread;

use std::{thread, time::{Duration, Instant}};

const TOTAL_REQUESTS: u64 = 100000;
// const ARRIVAL_DELAY_MICROS: u64 = 200; // fast arrivals
// const RAFT_DELAY_MS: u64 = 5;          // slow processing
const BURST_START: u64 = 1000;
const BURST_END: u64 = 2500;



fn generate_workload() -> Vec<Request> {
    let mut rng = rand::thread_rng();
    let mut requests = Vec::new();

    for i in 0..TOTAL_REQUESTS {
        let mut is_critical = rng.gen_bool(0.10); // 2% baseline

        // Volatility burst
        if i >= BURST_START && i <= BURST_END {
            is_critical |= rng.gen_bool(0.30); // 20% during spike
        }

        let priority = if is_critical {
            Priority::Critical
        } else {
            Priority::Normal
        };

        let req_type = match priority {
            Priority::Critical => RequestType::ActivateKillSwitch,
            Priority::Normal => RequestType::BalanceQuery,
        };

        requests.push(Request {
            id: i,
            priority,
            request_type: req_type,
            created_at: None,
        });
    }

    requests
}



fn run_fifo(requests: Vec<Request>) {
    use std::thread;
    use std::time::Duration;

    let scheduler = Arc::new(Mutex::new(FifoScheduler::new()));
    let metrics = Arc::new(Mutex::new(Metrics::new()));

    // PRODUCER
    let producer_scheduler = Arc::clone(&scheduler);
    let producer = thread::spawn(move || {
        for req in requests {
            let mut r = req.clone();
            r.created_at = Some(Instant::now());

            producer_scheduler.lock().unwrap().enqueue(r);

            // Bursty arrival
            thread::sleep(Duration::from_micros(200));
        }
    });

    // CONSUMER
    let consumer_scheduler = Arc::clone(&scheduler);
    let consumer_metrics = Arc::clone(&metrics);
    let consumer = thread::spawn(move || {
        loop {
            let req_opt = consumer_scheduler.lock().unwrap().dequeue();
            if let Some(req) = req_opt {
                commit_to_raft();
                let start = req.created_at.unwrap();
                let is_critical = matches!(req.priority, Priority::Critical);
                consumer_metrics.lock()
                .unwrap().
                record(start.elapsed(), is_critical);
            } else {
                // avoid busy spin
                thread::sleep(Duration::from_millis(1));
            }
        }
    });

    producer.join().unwrap();

    // Let consumer drain remaining work
    thread::sleep(Duration::from_secs(2));

    metrics.lock().unwrap().report("FIFO BASELINE");
}


fn run_priority(requests: Vec<Request>) {
    use std::thread;
    use std::time::Duration;

    let scheduler = Arc::new(Mutex::new(Scheduler::new(Duration::from_millis(50))));
    let metrics = Arc::new(Mutex::new(Metrics::new()));

    // PRODUCER
    let producer_scheduler = Arc::clone(&scheduler);
    let producer = thread::spawn(move || {
        for req in requests {
            let mut r = req.clone();
            r.created_at = Some(Instant::now());

            producer_scheduler.lock().unwrap().enqueue(r);

            // Same burst rate
            thread::sleep(Duration::from_micros(200));
        }
    });

    // CONSUMER
    let consumer_scheduler = Arc::clone(&scheduler);
    let consumer_metrics = Arc::clone(&metrics);
    let consumer = thread::spawn(move || {
        loop {
            let req_opt = consumer_scheduler.lock().unwrap().dequeue();
            if let Some(req) = req_opt {
                commit_to_raft();
                let start = req.created_at.unwrap();
                let is_critical = matches!(req.priority, Priority::Critical);
                consumer_metrics.lock()
                .unwrap().
                record(start.elapsed(), is_critical);
            } else {
                thread::sleep(Duration::from_millis(1));
            }
        }
    });

    producer.join().unwrap();

    // Let consumer drain
    thread::sleep(Duration::from_secs(2));

    metrics.lock().unwrap().report("PRIORITY-AWARE");
}


fn main() {
    let workload_fifo = generate_workload();
    let workload_priority = generate_workload();

    run_fifo(workload_fifo);
    run_priority(workload_priority);
}

