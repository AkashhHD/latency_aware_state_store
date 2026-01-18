mod request;
mod scheduler;
mod fifo_scheduler;
mod raft_stub;
mod metrics;


use std::sync::atomic::{AtomicBool, Ordering};
use request::{Priority, Request, RequestType};
use scheduler::Scheduler;
use fifo_scheduler::FifoScheduler;
use raft_stub::commit_to_raft;
use metrics::Metrics;
use std::sync::{Arc, Mutex};
use rand::Rng;
use std::fs::File;
use std::io::Write;


// use std::thread;

use std::time::Instant;

const TOTAL_REQUESTS: u64 = 100000;
// const ARRIVAL_DELAY_MICROS: u64 = 200; // fast arrivals
// const RAFT_DELAY_MS: u64 = 5;          // slow processing
const BURST_START: u64 = 1000;
const BURST_END: u64 = 2500;





fn generate_workload() -> Vec<Request> {
    let mut rng = rand::thread_rng();
    let mut requests = Vec::new();

    for i in 0..TOTAL_REQUESTS {
        let mut is_critical = rng.gen_bool(0.10);

        // Volatility burst
        if i >= BURST_START && i <= BURST_END {
            is_critical |= rng.gen_bool(0.35); 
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
    let done = Arc::new(AtomicBool::new(false));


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
            // thread::sleep(Duration::from_micros(50));
      

        }
        
    }
);

    // CONSUMER
    let done_consumer = Arc::clone(&done);

    let consumer_scheduler = Arc::clone(&scheduler);
    let consumer_metrics = Arc::clone(&metrics);
    let consumer = thread::spawn(move || {
        while !done_consumer.load(Ordering::Relaxed) {
    if let Some(req) = consumer_scheduler.lock().unwrap().dequeue() {
        commit_to_raft();
        let start = req.created_at.unwrap();
        let is_critical = matches!(req.priority, Priority::Critical);
        consumer_metrics.lock().unwrap().record(start.elapsed(), is_critical);
    } else {
        thread::sleep(Duration::from_millis(1));
    }
}

    });

    producer.join().unwrap();

   // Wait until queue is empty
while !scheduler.lock().unwrap().is_empty() {
    thread::sleep(Duration::from_millis(10));
}

// Stop consumer
done.store(true, Ordering::Relaxed);
consumer.join().unwrap();

// Export CSV
let mut m = metrics.lock().unwrap();
m.write_csv("crisis", "fifo", "results.csv");


}


fn run_priority(requests: Vec<Request>) {
    use std::thread;
    use std::time::Duration;
    let done = Arc::new(AtomicBool::new(false));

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
            // thread::sleep(Duration::from_micros(50));
   

        }
    });

    // CONSUMER
    let done_consumer = Arc::clone(&done);
    let consumer_scheduler = Arc::clone(&scheduler);
    let consumer_metrics = Arc::clone(&metrics);
    let consumer = thread::spawn(move || {
        while !done_consumer.load(Ordering::Relaxed) {
    if let Some(req) = consumer_scheduler.lock().unwrap().dequeue() {
        commit_to_raft();
        let start = req.created_at.unwrap();
        let is_critical = matches!(req.priority, Priority::Critical);
        consumer_metrics.lock().unwrap().record(start.elapsed(), is_critical);
    } else {
        thread::sleep(Duration::from_millis(1));
    }
}

    });

    producer.join().unwrap();

    while !scheduler.lock().unwrap().is_empty() {
    thread::sleep(Duration::from_millis(10));
}

done.store(true, Ordering::Relaxed);
consumer.join().unwrap();

let mut m = metrics.lock().unwrap();
m.write_csv("crisis", "priority", "results.csv");


}


fn main() {
    let mut f = File::create("results.csv").unwrap();
    writeln!(f, "experiment,system,request_type,p50,p95,p99").unwrap();

    let workload_fifo = generate_workload();
    let workload_priority = generate_workload();

    run_fifo(workload_fifo);
    run_priority(workload_priority);
}


