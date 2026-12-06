//! The contract of [`CertificatePins`]: the behavior that every store of pins must have.
//!
//! A store runs the contract with [`pins_contract!`](crate::pins_contract), which takes a
//! function that makes a fresh store with no pin. The contract needs the feature `contract` of
//! this crate, and the crate that runs it needs `proptest`.
#![expect(
    clippy::missing_panics_doc,
    reason = "each function of the contract panics when its store breaks the contract"
)]

use std::collections::HashMap;
use std::sync::Arc;

use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};

use super::{CertificatePins, Fingerprint, Pin, host_port};

/// A function that makes a fresh store with no pin.
pub type Make<'a> = &'a dyn Fn() -> Arc<dyn CertificatePins>;

/// Runs the contract of [`CertificatePins`] on the stores that `$make` makes. `$make` is a
/// function with no argument that gives an `Arc<dyn CertificatePins>`.
#[macro_export]
macro_rules! pins_contract {
    ($make:expr) => {
        $crate::pins_contract!(
            @each $make,
            pins_a_pin_reads_back,
            pins_no_pin_reads_none,
            pins_a_second_pin_replaces_the_first,
            pins_forget_removes_a_pin,
            pins_forget_with_no_pin,
            pins_keys_stay_apart,
            pins_keep_the_mark_of_the_roots,
            pins_follow_a_model
        );
    };
    (@each $make:expr, $($name:ident),+) => {
        $(
            #[test]
            fn $name() {
                $crate::pins::contract::$name(&$make);
            }
        )+
    };
}

fn print(byte: u8) -> Pin {
    Pin::Fingerprint(Fingerprint::from_bytes([byte; 32]))
}

/// A pin reads back.
pub fn pins_a_pin_reads_back(make: Make<'_>) {
    let pins = make();
    pins.pin("game.example.org:4201", print(1)).unwrap();
    assert_eq!(
        pins.pin_of("game.example.org:4201").unwrap(),
        Some(print(1))
    );
}

/// A key with no pin reads as none.
pub fn pins_no_pin_reads_none(make: Make<'_>) {
    assert_eq!(make().pin_of("game.example.org:4201").unwrap(), None);
}

/// A second pin of a key replaces the first.
pub fn pins_a_second_pin_replaces_the_first(make: Make<'_>) {
    let pins = make();
    pins.pin("game.example.org:4201", print(1)).unwrap();
    pins.pin("game.example.org:4201", print(2)).unwrap();
    assert_eq!(
        pins.pin_of("game.example.org:4201").unwrap(),
        Some(print(2))
    );
}

/// A forget removes the pin, and says that there was one.
pub fn pins_forget_removes_a_pin(make: Make<'_>) {
    let pins = make();
    pins.pin("game.example.org:4201", print(1)).unwrap();
    assert!(pins.forget("game.example.org:4201").unwrap());
    assert_eq!(pins.pin_of("game.example.org:4201").unwrap(), None);
}

/// A forget of a key with no pin says that there was none.
pub fn pins_forget_with_no_pin(make: Make<'_>) {
    assert!(!make().forget("game.example.org:4201").unwrap());
}

/// Two ports of one host keep their own pins.
pub fn pins_keys_stay_apart(make: Make<'_>) {
    let pins = make();
    pins.pin("game.example.org:4201", print(1)).unwrap();
    pins.pin("game.example.org:4202", print(2)).unwrap();
    assert!(pins.forget("game.example.org:4201").unwrap());
    assert_eq!(
        [
            pins.pin_of("game.example.org:4201").unwrap(),
            pins.pin_of("game.example.org:4202").unwrap(),
        ],
        [None, Some(print(2))]
    );
}

/// The mark of the roots reads back, and a fingerprint replaces it.
pub fn pins_keep_the_mark_of_the_roots(make: Make<'_>) {
    let pins = make();
    pins.pin("game.example.org:4201", Pin::Roots).unwrap();
    let marked = pins.pin_of("game.example.org:4201").unwrap();
    pins.pin("game.example.org:4201", print(1)).unwrap();
    assert_eq!(
        [marked, pins.pin_of("game.example.org:4201").unwrap()],
        [Some(Pin::Roots), Some(print(1))]
    );
}

/// One call on a store.
#[derive(Clone, Debug)]
enum Op {
    Pin(String, Pin),
    Forget(String),
    Read(String),
}

/// A host of any form that a world can name: a name, an IPv4 or IPv6 address, or text with
/// dots, quotes, brackets and upper-case letters.
fn hosts() -> impl Strategy<Value = String> {
    prop_oneof![
        "[a-zA-Z0-9.\"'\\[\\]= -]{1,12}",
        any::<std::net::Ipv4Addr>().prop_map(|address| address.to_string()),
        any::<std::net::Ipv6Addr>().prop_map(|address| address.to_string()),
    ]
}

/// Keys from a small set of hosts and ports, so that the calls meet the same keys again.
fn operations() -> impl Strategy<Value = Vec<Op>> {
    let key = (prop::sample::select(vec![0_usize, 1, 2]), 1_u16..=3);
    (
        prop::collection::vec(hosts(), 3),
        prop::collection::vec((0_u8..3, key, any::<Option<[u8; 32]>>()), 1..24),
    )
        .prop_map(|(hosts, calls)| {
            calls
                .into_iter()
                .map(|(call, (host, port), bytes)| {
                    let key = host_port(&hosts[host], port);
                    match call {
                        0 => Op::Pin(
                            key,
                            bytes.map_or(Pin::Roots, |bytes| {
                                Pin::Fingerprint(Fingerprint::from_bytes(bytes))
                            }),
                        ),
                        1 => Op::Forget(key),
                        _ => Op::Read(key),
                    }
                })
                .collect()
        })
}

/// Any sequence of pins, forgets and reads gives the answers of a map.
pub fn pins_follow_a_model(make: Make<'_>) {
    let mut runner = TestRunner::new(Config {
        cases: 64,
        ..Config::default()
    });
    runner
        .run(&operations(), |operations| {
            let pins = make();
            let mut model = HashMap::new();
            for op in operations {
                match op {
                    Op::Pin(key, pin) => {
                        pins.pin(&key, pin).unwrap();
                        model.insert(key, pin);
                    }
                    Op::Forget(key) => {
                        prop_assert_eq!(pins.forget(&key).unwrap(), model.remove(&key).is_some());
                    }
                    Op::Read(key) => {
                        prop_assert_eq!(pins.pin_of(&key).unwrap(), model.get(&key).copied());
                    }
                }
            }
            Ok(())
        })
        .unwrap();
}
