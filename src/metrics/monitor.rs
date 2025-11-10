use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use sysinfo::{Pid, System};

pub struct SystemMonitor {
    running: Arc<Mutex<bool>>,
    samples: Arc<Mutex<Vec<ResourceSample>>>,
    handle: Option<thread::JoinHandle<()>>,
}

#[derive(Debug, Clone)]
pub struct ResourceSample {
    pub timestamp: Instant,
    pub cpu_percent: f64,
    pub memory_bytes: u64,
    pub virtual_memory_bytes: u64,
    pub energy_joules: Option<f64>,
}

impl SystemMonitor {
    pub fn new() -> Self {
        Self {
            running: Arc::new(Mutex::new(false)),
            samples: Arc::new(Mutex::new(Vec::new())),
            handle: None,
        }
    }

    pub fn start(&mut self, sample_interval: Duration) {
        if self.handle.is_some() {
            return;
        }

        *self.running.lock().unwrap() = true;
        self.samples.lock().unwrap().clear();

        let running = Arc::clone(&self.running);
        let samples = Arc::clone(&self.samples);
        let process_id = Pid::from_u32(std::process::id());

        let handle = thread::spawn(move || {
            let mut system = System::new_all();

            while *running.lock().unwrap() {
                system.refresh_all();

                let timestamp = Instant::now();
                let mut cpu_percent = 0.0;
                let mut memory_bytes = 0;
                let mut virtual_memory_bytes = 0;

                if let Some(process) = system.process(process_id) {
                    cpu_percent = process.cpu_usage() as f64;
                    memory_bytes = process.memory();
                    virtual_memory_bytes = process.virtual_memory();
                }

                samples.lock().unwrap().push(ResourceSample {
                    timestamp,
                    cpu_percent,
                    memory_bytes,
                    virtual_memory_bytes,
                    energy_joules: None,
                });

                thread::sleep(sample_interval);
            }
        });

        self.handle = Some(handle);
    }

    pub fn stop(&mut self) -> Vec<ResourceSample> {
        *self.running.lock().unwrap() = false;

        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }

        let samples = self.samples.lock().unwrap();
        samples.clone()
    }

    pub fn is_running(&self) -> bool {
        *self.running.lock().unwrap()
    }

    pub fn sample_count(&self) -> usize {
        self.samples.lock().unwrap().len()
    }

    pub fn clear(&mut self) {
        self.samples.lock().unwrap().clear();
    }
}

impl Default for SystemMonitor {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for SystemMonitor {
    fn drop(&mut self) {
        if self.is_running() {
            self.stop();
        }
    }
}
