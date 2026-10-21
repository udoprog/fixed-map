#![forbid(unsafe_code)]

use fixed_map::{Key, Set};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Key)]
#[key(bitset)]
enum Bits {
    First,
    Second,
}

#[test]
fn bitset_derive_in_forbid_unsafe_crate() {
    let set = Set::from([Bits::Second]);
    assert_eq!(Set::from_raw(set.as_raw()), set);
}
