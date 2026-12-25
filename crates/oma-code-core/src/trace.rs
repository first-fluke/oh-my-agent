//! What the programs of a question need. Only for one measurement, this does not stay.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, PoisonError};

static HIGHEST: AtomicU32 = AtomicU32::new(0);
static ALIVE: AtomicU32 = AtomicU32::new(0);
static MOST_ALIVE: AtomicU32 = AtomicU32::new(0);
static COLLECTIONS: AtomicU32 = AtomicU32::new(0);
static REST: Mutex<Vec<u8>> = Mutex::new(Vec::new());

/// All of them in MB, but the last one.
#[derive(Debug, Clone, Copy)]
pub struct Values {
    /// The most that a watch has seen.
    pub highest: u32,
    /// What was in use after the last collection of garbage.
    pub alive: u32,
    pub most_alive: u32,
    pub collections: u32,
}

/// A new question begins.
pub fn reset() {
    for one in [&HIGHEST, &ALIVE, &MOST_ALIVE, &COLLECTIONS] {
        one.store(0, Ordering::Relaxed);
    }
    REST.lock().unwrap_or_else(PoisonError::into_inner).clear();
}

pub fn values() -> Values {
    let value = |one: &AtomicU32| one.load(Ordering::Relaxed);
    Values {
        highest: value(&HIGHEST),
        alive: value(&ALIVE),
        most_alive: value(&MOST_ALIVE),
        collections: value(&COLLECTIONS),
    }
}

pub(crate) fn seen(mb: u32) {
    HIGHEST.fetch_max(mb, Ordering::Relaxed);
}

/// Reads `gc 5 @0.106s 4%: 0.051+1.5+0.023 ms clock, 0.41+1.1/2.6/1.1+0.18 ms cpu, 12->13->8 MB, 13 MB goal, …`
pub(crate) fn said(bytes: &[u8]) {
    let mut rest = REST.lock().unwrap_or_else(PoisonError::into_inner);
    rest.extend_from_slice(bytes);
    while let Some(end) = rest.iter().position(|byte| *byte == b'\n') {
        let line: Vec<u8> = rest.drain(..=end).collect();
        let line = String::from_utf8_lossy(&line);
        if !line.starts_with("gc ") {
            continue;
        }
        let sizes = line.split(", ").find(|part| part.contains("->"));
        let alive = sizes.and_then(|sizes| sizes.rsplit("->").next());
        let alive = alive.and_then(|alive| alive.trim_end_matches(" MB").trim().parse().ok());
        let Some(alive) = alive else { continue };
        ALIVE.store(alive, Ordering::Relaxed);
        MOST_ALIVE.fetch_max(alive, Ordering::Relaxed);
        COLLECTIONS.fetch_add(1, Ordering::Relaxed);
    }
}
