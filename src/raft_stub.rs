use crate::request::Request;
use std::thread;
use std::time::Duration;

pub fn commit_to_raft(req: &Request) {
    // Simulate Raft replication delay
    thread::sleep(Duration::from_millis(5));
}
