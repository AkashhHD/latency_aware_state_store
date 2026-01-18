use crate::request::{Priority, Request};
use std::collections::VecDeque;
use std::time::Duration;

pub struct Scheduler {
    critical_queue: VecDeque<Request>,
    normal_queue: VecDeque<Request>,
    max_wait: Duration,
}

impl Scheduler {
    pub fn new(max_wait: Duration) -> Self {
        Self {
            critical_queue: VecDeque::new(),
            normal_queue: VecDeque::new(),
            max_wait,
        }
    }

    pub fn enqueue(&mut self, req: Request) {
        match req.priority {
            Priority::Critical => self.critical_queue.push_back(req),
            Priority::Normal => self.normal_queue.push_back(req),
        }
    }

    pub fn dequeue(&mut self) -> Option<Request> {
        // 1️⃣ Always prefer critical requests
        if let Some(req) = self.critical_queue.pop_front() {
            return Some(req);
        }

        // 2️⃣ Enforce bounded waiting for normal requests
        if let Some(req) = self.normal_queue.front() {
            if let Some(created_at) = req.created_at {
                if created_at.elapsed() >= self.max_wait {
                    return self.normal_queue.pop_front();
                }
            }
        }

        // 3️⃣ Default FIFO for normal requests
        self.normal_queue.pop_front()
    }

    // ✅ THIS is where is_empty belongs
    pub fn is_empty(&self) -> bool {
        self.critical_queue.is_empty() && self.normal_queue.is_empty()
    }
}
