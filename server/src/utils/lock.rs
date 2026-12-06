use crate::utils::logger::{log, Level};
use serde_json::json;
use std::sync::{Mutex, MutexGuard};

pub fn lock_or_recover<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| {
        log(Level::Error, "mutex_poisoned", json!({}));
        mutex.clear_poison();
        poisoned.into_inner()
    })
}
