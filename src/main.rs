pub mod primitives;
use std::thread;

use primitives::channels::one_shot_channels;

use crate::primitives::channels::one_shot_channels::tin;

fn main() {
    thread::scope(|s| {
        let (tx, rx) = tin();
        let t = thread::current();

        s.spawn(move || {
            tx.put("Hello");
            t.unpark();
        });
        while !rx.check_available() {
            thread::park();
        }
        assert_eq!(rx.pull(), "Hello");
    });
}
