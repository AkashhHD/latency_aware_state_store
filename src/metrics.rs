use std::time::Duration;

pub struct Metrics {
    pub critical: Vec<Duration>,
    pub normal: Vec<Duration>,
}

impl Metrics {
    pub fn new() -> Self {
        Self {
            critical: Vec::new(),
            normal: Vec::new(),
        }
    }

    pub fn record(&mut self, latency: Duration, is_critical: bool) {
        if is_critical {
            self.critical.push(latency);
        } else {
            self.normal.push(latency);
        }
    }

    fn percentile(data: &mut Vec<Duration>, p: f64) -> Duration {
        data.sort();
        let idx = ((p / 100.0) * data.len() as f64).ceil() as usize - 1;
        data[idx]
    }

    pub fn report(&mut self, label: &str) {
        println!("\n=== {} ===", label);

        if !self.critical.is_empty() {
            println!("CRITICAL:");
            println!("  p50: {:?}", Self::percentile(&mut self.critical, 50.0));
            println!("  p95: {:?}", Self::percentile(&mut self.critical, 95.0));
            println!("  p99: {:?}", Self::percentile(&mut self.critical, 99.0));
        }

        if !self.normal.is_empty() {
            println!("NORMAL:");
            println!("  p50: {:?}", Self::percentile(&mut self.normal, 50.0));
            println!("  p95: {:?}", Self::percentile(&mut self.normal, 95.0));
            println!("  p99: {:?}", Self::percentile(&mut self.normal, 99.0));
        }
    }
}
