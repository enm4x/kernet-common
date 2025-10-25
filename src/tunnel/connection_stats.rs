
use std::{cell::UnsafeCell, sync::atomic::{AtomicU8, Ordering}};

#[repr(C, align(64))]
pub struct WorkingLoopData {
    pub buf0: UnsafeCell<StatsSnapshot>,
    pub buf1: UnsafeCell<StatsSnapshot>,
    pub active_idx: AtomicU8,
}

#[repr(C, align(64))]
#[derive(Copy, Clone, Default)]
pub struct StatsSnapshot {
    pub rx_packets_count: u64,
    pub tx_packets_count: u64,
    pub rx_total_len: u64,
    pub tx_total_len: u64,
    pub running: u8,
}

#[allow(dead_code)]
#[inline]
pub fn read_snapshot(wld: &WorkingLoopData) -> StatsSnapshot {
    // Pair with writer's Release
    let idx = wld.active_idx.load(Ordering::Acquire);
    let src = if idx == 0 { wld.buf0.get() } else { wld.buf1.get() };
    
    unsafe { *src }
}