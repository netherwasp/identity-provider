use std::{
    collections::HashMap,
    error,
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use serde_json::Value;

#[derive(Debug, Clone)]
pub struct TimedCache {
    cache: Arc<Mutex<HashMap<String, (Value, Instant)>>>,
}
impl TimedCache {
    pub fn new(sweep_mins: u64) -> Self {
        let sweep_every = Duration::from_secs(sweep_mins * 60);
        let cache = Arc::new(Mutex::new(HashMap::new()));
        let bg = cache.clone();
        thread::spawn(move || {
            loop {
                thread::sleep(sweep_every);
                let now = Instant::now();
                bg.lock().unwrap().retain(|_, (_, exp)| *exp > now);
            }
        });
        Self { cache }
    }

    pub fn set(
        &mut self,
        key: String,
        val: Value,
        duration_mins: u64,
    ) -> Result<String, Box<dyn error::Error>> {
        let exp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap()
            + Duration::from_secs(duration_mins * 60);
        self.cache
            .lock()
            .unwrap()
            .insert(key.clone(), (val, Instant::now() + exp));
        Ok(key)
    }

    pub fn redeem(&mut self, key: &str) -> Result<Value, Box<dyn error::Error>> {
        match self.cache.lock().unwrap().remove(key) {
            Some((v, exp)) if exp > Instant::now() => Ok(v),
            Some(_) => Err("Value expired".into()),
            None => Err("Value not found".into()),
        }
    }
}
