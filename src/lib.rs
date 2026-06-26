//! `razel-wire-api` — the codec seam. Hardened per DR55/DR48: a codec-neutral `WireValue` IR between bytes
//! and domain types (codec NOT fused to the schema); **canonical** encoding (sorted int-keyed maps, definite
//! length, full integer range — not v3's `i64`); **fail-closed** decode (typed errors, never panic — v3
//! decode was a tower of `panic!`); typed/fallible accessors; identity bridged through the canonical codec.
//! The codec INTERFACE is frozen now; the taut IR *schema* (Hello/Event/Progress) is authored later
//! (DR55 C14). SKELETON: `WireValue` is the IR; the cbor impl is a compact canonical TLV (real CBOR later).

use razel_core::Digest;

/// Codec-neutral value tree. `Int(i128)` covers the protocol's `u64 seq`/`u32` AND negatives losslessly
/// (v3's `i64` could not). Maps are **int-keyed** (field tags, not names) so a rename never moves bytes.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum WireValue {
    Int(i128),
    Bytes(Vec<u8>),
    Text(String),
    Array(Vec<WireValue>),
    Map(Vec<(i64, WireValue)>),
    Bool(bool),
    Null,
}

/// Fail-closed decode/access errors — never a panic, never a silent default.
#[derive(Clone, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum WireError {
    Malformed { detail: String },
    TrailingBytes { remaining: usize },
    NonCanonical { detail: String }, // unsorted/duplicate map keys, non-shortest form
    UnsupportedType { tag: u8 },
    WrongShape { expected: &'static str },
    MissingField { tag: i64 },
}

impl WireValue {
    pub fn as_int(&self) -> Result<i128, WireError> {
        match self { WireValue::Int(i) => Ok(*i), _ => Err(WireError::WrongShape { expected: "Int" }) }
    }
    pub fn as_text(&self) -> Result<&str, WireError> {
        match self { WireValue::Text(s) => Ok(s), _ => Err(WireError::WrongShape { expected: "Text" }) }
    }
    pub fn as_bytes(&self) -> Result<&[u8], WireError> {
        match self { WireValue::Bytes(b) => Ok(b), _ => Err(WireError::WrongShape { expected: "Bytes" }) }
    }
    /// Map field access by tag — absent ⇒ typed `MissingField`, never a panic (v3 `Cbor::get` panicked).
    pub fn field(&self, tag: i64) -> Result<&WireValue, WireError> {
        match self {
            WireValue::Map(kv) => kv.iter().find(|(k, _)| *k == tag).map(|(_, v)| v)
                .ok_or(WireError::MissingField { tag }),
            _ => Err(WireError::WrongShape { expected: "Map" }),
        }
    }
}

/// The codec: bytes ⇄ `WireValue` only (NOT domain types — that bridge is the schema layer's job).
pub trait Codec {
    /// Deterministic + canonical: ascending unique int map keys, definite length, shortest/fixed form.
    fn encode(&self, v: &WireValue) -> Vec<u8>;
    /// Fail-closed: malformed / trailing bytes / bad tag ⇒ typed `WireError`. Lenient on map-key order.
    fn decode(&self, bytes: &[u8]) -> Result<WireValue, WireError>;
    /// `decode` + verify the input was ALREADY canonical (rejects unsorted/dup keys) — anti-malleability.
    fn decode_canonical(&self, bytes: &[u8]) -> Result<WireValue, WireError>;
}

/// Identity is bridged through the canonical codec in THIS crate (REQ-CORE-001/014): the digest is of the
/// canonical bytes, so any two conformant canonical codecs agree.
pub fn canonical_digest<C: Codec>(c: &C, v: &WireValue) -> Digest {
    Digest::of(&c.encode(v))
}

pub mod conformance {
    use super::*;

    /// Round-trip: `decode(encode(v)) == v`.
    pub fn roundtrip<C: Codec>(c: &C, v: &WireValue) {
        let dec = c.decode(&c.encode(v)).expect("decode must succeed");
        assert_eq!(&dec, v, "decode(encode(v)) must equal v");
    }

    /// Canonical = key-order-independent: two maps equal-as-sets encode to BYTE-IDENTICAL output.
    pub fn canonical_is_order_independent<C: Codec>(c: &C) {
        let a = WireValue::Map(vec![(1, WireValue::Int(10)), (2, WireValue::Int(20))]);
        let b = WireValue::Map(vec![(2, WireValue::Int(20)), (1, WireValue::Int(10))]); // shuffled
        assert_eq!(c.encode(&a), c.encode(&b), "canonical encode must sort map keys (byte-identical)");
    }

    /// Byte-pinned golden: encode(v) must equal `golden` exactly, and round-trip.
    pub fn golden<C: Codec>(c: &C, v: &WireValue, golden: &[u8]) {
        assert_eq!(c.encode(v), golden, "golden vector mismatch");
        assert_eq!(&c.decode(golden).expect("golden decodes"), v, "golden round-trip");
    }

    /// Full-range integer survives round-trip (v3's i64 could not hold u64::MAX seq).
    pub fn int_full_range<C: Codec>(c: &C) {
        for v in [WireValue::Int(i128::from(u64::MAX)), WireValue::Int(-1), WireValue::Int(0)] {
            roundtrip(c, &v);
        }
    }
}
