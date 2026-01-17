use crate::request::Request;
use std::collections::VecDeque;

pub struct FifoScheduler {
    queue: VecDeque<Request>,
}

impl FifoScheduler {
    pub fn new() -> Self {
        Self {
            queue: VecDeque::new(),
        }
    }

    pub fn enqueue(&mut self, req: Request) {
        self.queue.push_back(req);
    }

    pub fn dequeue(&mut self) -> Option<Request> {
        self.queue.pop_front()
    }

    // pub fn is_empty(&self) -> bool {
    //     self.queue.is_empty()
    // }
}
