// there will just be a single box which can be sent to and consumed from
// itll be designed as: -> {item, is_avaiable}
// we also have to make it such that no mutex is used ie to avoid the locking and unlocking overhead hence well be using unsafe cell

use std::{
    cell::UnsafeCell,
    mem::MaybeUninit,
    sync::{Arc, atomic::AtomicBool},
};

unsafe impl<T> Sync for Tin<T> where T: Send {}

pub struct Tin<T> {
    item: UnsafeCell<MaybeUninit<T>>,
    ready: AtomicBool,
}

impl<T> Drop for Tin<T> {
    fn drop(&mut self) {
        if self.ready.load(std::sync::atomic::Ordering::Relaxed) {
            unsafe { (*self.item.get()).assume_init_drop() };
        }
    }
}

pub fn tin<T>() -> (Putter<T>, Puller<T>) {
    let tin = Arc::new(Tin::new());
    let pttr = Putter { tin: tin.clone() };
    let pllr = Puller { tin: tin.clone() };
    (pttr, pllr)
}

pub struct Putter<T> {
    tin: Arc<Tin<T>>,
}
pub struct Puller<T> {
    tin: Arc<Tin<T>>,
}

impl<T> Putter<T> {
    pub fn put(self, value: T) {
        unsafe {
            (*self.tin.item.get()).write(value);
        }
        self.tin
            .ready
            .store(true, std::sync::atomic::Ordering::Release);
    }
}

impl<T> Puller<T> {
    pub fn check_available(&self) -> bool {
        return self.tin.ready.load(std::sync::atomic::Ordering::Relaxed);
    }

    pub fn pull(self) -> T {
        if !self
            .tin
            .ready
            .swap(false, std::sync::atomic::Ordering::Acquire)
        {
            panic!("Nothing to pull");
        }
        unsafe {
            return (*self.tin.item.get()).assume_init_read();
        }
    }
}

impl<T> Tin<T> {
    pub fn new() -> Self {
        Self {
            item: UnsafeCell::new(MaybeUninit::uninit()),
            ready: AtomicBool::new(false),
        }
    }
}
