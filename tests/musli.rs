#![cfg(feature = "musli02")]

use fixed_map::{Key, Map, Set};
use musli::{Decode, Encode};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Key, Encode, Decode)]
enum Part {
    One,
    Two,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Key, Encode, Decode)]
enum Composite {
    Simple,
    Part(Part),
    Option(Option<Part>),
    Boolean(bool),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Key, Encode, Decode)]
#[key(bitset)]
enum Bits {
    First,
    Second,
    Third,
}

fn roundtrip<T>(value: &T) -> T
where
    T: Encode<musli::mode::Binary>
        + for<'de> Decode<'de, musli::mode::Binary, musli::alloc::Global>,
{
    let bytes = musli::storage::to_vec(value).unwrap();
    musli::storage::from_slice(&bytes).unwrap()
}

#[test]
fn map_unit() {
    let mut map = Map::new();
    map.insert(Part::Two, 2u32);
    assert_eq!(roundtrip(&map), map);
    assert_eq!(roundtrip(&Map::<Part, u32>::new()), Map::new());
}

#[test]
fn map_composite() {
    let mut map = Map::new();
    map.insert(Composite::Simple, String::from("simple"));
    map.insert(Composite::Part(Part::Two), String::from("two"));
    map.insert(Composite::Option(None), String::from("none"));
    map.insert(Composite::Boolean(true), String::from("true"));
    assert_eq!(roundtrip(&map), map);
}

#[test]
fn map_bitset() {
    let mut map = Map::new();
    map.insert(Bits::First, 1u8);
    map.insert(Bits::Third, 3u8);
    assert_eq!(roundtrip(&map), map);
}

#[test]
fn set_unit() {
    let set = Set::from([Part::One]);
    assert_eq!(roundtrip(&set), set);
    assert_eq!(roundtrip(&Set::<Part>::new()), Set::new());
}

#[test]
fn set_composite() {
    let set = Set::from([
        Composite::Part(Part::One),
        Composite::Option(Some(Part::Two)),
        Composite::Boolean(false),
    ]);
    assert_eq!(roundtrip(&set), set);
}

#[test]
fn set_bitset() {
    let set = Set::from([Bits::Second, Bits::Third]);
    assert_eq!(roundtrip(&set), set);
}

#[test]
fn set_as_sequence() {
    let set = Set::from([Part::Two, Part::One]);
    let bytes = musli::storage::to_vec(&set).unwrap();
    let parts: Vec<Part> = musli::storage::from_slice(&bytes).unwrap();
    assert_eq!(parts, [Part::One, Part::Two]);
}

#[cfg(feature = "hashbrown")]
#[test]
fn dynamic_keys() {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Key, Encode, Decode)]
    enum Dynamic {
        Simple,
        Number(u32),
    }

    let set = Set::from([Dynamic::Simple, Dynamic::Number(7), Dynamic::Number(42)]);
    assert_eq!(roundtrip(&set), set);

    let mut map = Map::new();
    map.insert(Dynamic::Number(7), 7u64);
    map.insert(Dynamic::Simple, 0u64);
    assert_eq!(roundtrip(&map), map);
}
