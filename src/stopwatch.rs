use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU64, Ordering},
};
use std::thread;
use std::time::{Duration, Instant};

pub struct Stopwatch {
    elapsed_ms: Arc<AtomicU64>,
    running: Arc<AtomicBool>,
}

impl Stopwatch {
    pub fn new() -> Self {
        Self {
            elapsed_ms: Arc::new(AtomicU64::new(0)),
            running: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn start(&mut self) {
        self.running.store(false, Ordering::SeqCst);
        self.running = Arc::new(AtomicBool::new(true));
        self.elapsed_ms.store(0, Ordering::SeqCst);

        let elapsed_ms = Arc::clone(&self.elapsed_ms);
        let running = Arc::clone(&self.running);

        thread::spawn(move || {
            let start = Instant::now();
            while running.load(Ordering::SeqCst) {
                elapsed_ms.store(start.elapsed().as_millis() as u64, Ordering::SeqCst);
                thread::sleep(Duration::from_millis(10));
            }
        });
    }

    pub fn get_time(&self) -> f32 {
        self.elapsed_ms.load(Ordering::SeqCst) as f32 / 1000.0
    }

    pub fn stop(&mut self) {
        self.running.store(false, Ordering::SeqCst);
    }
}
