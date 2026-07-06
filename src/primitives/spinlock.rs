// A spinlock is just a mutex that makes a thread busy wait while its locked;

use std::{
    cell::UnsafeCell,
    ops::{Deref, DerefMut},
    sync::atomic::AtomicBool,
};

pub struct SpinLock<T> {
    locked: AtomicBool,
    value: UnsafeCell<T>,
}

// this is done cause unsafecell isnt sync, but we want to send this to ultiple threads safely hence we make whatever is send within unsafecell to sync using unsafe
unsafe impl<T> Sync for SpinLock<T> where T: Send {}

impl<T> SpinLock<T> {
    pub fn new(value: T) -> Self {
        Self {
            locked: AtomicBool::new(false),
            value: UnsafeCell::new(value),
        }
    }

    pub fn lock(&self) -> Gaurd<'_, T> {
        while self.locked.swap(true, std::sync::atomic::Ordering::Acquire) {
            std::hint::spin_loop();
        }
        Gaurd { spinlock: self }
    }
}

// gaurd is introduced cause when we drop the lock or pass it on with unlock on another thread we want to end 'a lifetime of the current ones.
pub struct Gaurd<'a, T> {
    spinlock: &'a SpinLock<T>,
}

impl<T> Deref for Gaurd<'_, T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        return unsafe { &*self.spinlock.value.get() };
    }
}

impl<T> DerefMut for Gaurd<'_, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        return unsafe { &mut *self.spinlock.value.get() };
    }
}

impl<T> Drop for Gaurd<'_, T> {
    fn drop(&mut self) {
        self.spinlock
            .locked
            .swap(false, std::sync::atomic::Ordering::Release);
    }
}
