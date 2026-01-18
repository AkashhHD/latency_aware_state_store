use std::fs::OpenOptions;
use std::io::Write;
use std::time::Duration;

pub struct Metrics {
    critical: Vec<Duration>,
    normal: Vec<Duration>,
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

    fn percentile(data: &mut [Duration], p: f64) -> f64 {
        if data.is_empty() {
            return 0.0;
        }
        data.sort();
        let idx = ((data.len() as f64) * p).ceil() as usize - 1;
        data[idx.min(data.len() - 1)].as_secs_f64()
    }

    pub fn write_csv(
        &mut self,
        experiment: &str,
        system: &str,
        file: &str,
    ) {
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(file)
            .unwrap();

        if self.critical.len() > 0 {
            let mut c = self.critical.clone();
            writeln!(
                f,
                "{},{},critical,{:.6},{:.6},{:.6}",
                experiment,
                system,
                Self::percentile(&mut c, 0.50),
                Self::percentile(&mut c, 0.95),
                Self::percentile(&mut c, 0.99),
            ).unwrap();
        }

        if self.normal.len() > 0 {
            let mut n = self.normal.clone();
            writeln!(
                f,
                "{},{},normal,{:.6},{:.6},{:.6}",
                experiment,
                system,
                Self::percentile(&mut n, 0.50),
                Self::percentile(&mut n, 0.95),
                Self::percentile(&mut n, 0.99),
            ).unwrap();
        }
    }
}
