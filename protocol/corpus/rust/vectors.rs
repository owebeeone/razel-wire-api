// GENERATED conformance vectors + byte-parity test (tautc corpus) — do not edit.
// Requires the crate root to re-export its taut types + `Cbor`/`encode`/`decode`,
// e.g. `pub use generated::*; pub use cbor::{Cbor, encode, decode};`.
#![allow(dead_code)]

#[rustfmt::skip]
pub static VECTORS: &[(&str, &str, &str)] = &[
    ("AffectedRequest", "AffectedRequest", "a10181627331"),
    ("BuildRequest", "BuildRequest", "a301627331028162733203627333"),
    ("BuiltOutput", "BuiltOutput", "a20162733102627332"),
    ("CancelAck", "CancelAck", "a20162733102f5"),
    ("CancelRequest", "CancelRequest", "a101627331"),
    ("DiagBody", "DiagBody", "a2010102627332"),
    ("Event", "Event", "a6010102a301010219012c030003a201010262733204a201f40281a2016273310262733205a20101026273320602"),
    ("Hello", "Hello", "a601260219012c03627333048100056273350643060102"),
    ("ImpactSet", "ImpactSet", "a10181627331"),
    ("NodeEvent", "NodeEvent", "a301010219012c0300"),
    ("Pong", "Pong", "a101627331"),
    ("ProtocolError", "ProtocolError", "a2010102627332"),
    ("QueryRequest", "QueryRequest", "a30162733102020381627333"),
    ("ResultPayload", "ResultPayload", "a201f40281a20162733102627332"),
    ("RunRequest", "RunRequest", "a4016273310281627332036273330481627334"),
    ("ShutdownAck", "ShutdownAck", "a101f4"),
    ("ShutdownRequest", "ShutdownRequest", "a101f4"),
    ("SubmitAck", "SubmitAck", "a101627331"),
    ("VersionInfo", "VersionInfo", "a2016273310219012c"),
    ("Welcome", "Welcome", "a3012602627332038100"),
];

/// Decode->re-encode dispatch by message name, over this crate's generated types.
pub fn reencode(message: &str, c: &crate::Cbor) -> crate::Cbor {
    match message {
        "AffectedRequest" => crate::AffectedRequest::from_cbor(c).expect("corpus decode: AffectedRequest").to_cbor(),
        "BuildRequest" => crate::BuildRequest::from_cbor(c).expect("corpus decode: BuildRequest").to_cbor(),
        "BuiltOutput" => crate::BuiltOutput::from_cbor(c).expect("corpus decode: BuiltOutput").to_cbor(),
        "CancelAck" => crate::CancelAck::from_cbor(c).expect("corpus decode: CancelAck").to_cbor(),
        "CancelRequest" => crate::CancelRequest::from_cbor(c).expect("corpus decode: CancelRequest").to_cbor(),
        "DiagBody" => crate::DiagBody::from_cbor(c).expect("corpus decode: DiagBody").to_cbor(),
        "Event" => crate::Event::from_cbor(c).expect("corpus decode: Event").to_cbor(),
        "Hello" => crate::Hello::from_cbor(c).expect("corpus decode: Hello").to_cbor(),
        "ImpactSet" => crate::ImpactSet::from_cbor(c).expect("corpus decode: ImpactSet").to_cbor(),
        "NodeEvent" => crate::NodeEvent::from_cbor(c).expect("corpus decode: NodeEvent").to_cbor(),
        "Pong" => crate::Pong::from_cbor(c).expect("corpus decode: Pong").to_cbor(),
        "ProtocolError" => crate::ProtocolError::from_cbor(c).expect("corpus decode: ProtocolError").to_cbor(),
        "QueryRequest" => crate::QueryRequest::from_cbor(c).expect("corpus decode: QueryRequest").to_cbor(),
        "ResultPayload" => crate::ResultPayload::from_cbor(c).expect("corpus decode: ResultPayload").to_cbor(),
        "RunRequest" => crate::RunRequest::from_cbor(c).expect("corpus decode: RunRequest").to_cbor(),
        "ShutdownAck" => crate::ShutdownAck::from_cbor(c).expect("corpus decode: ShutdownAck").to_cbor(),
        "ShutdownRequest" => crate::ShutdownRequest::from_cbor(c).expect("corpus decode: ShutdownRequest").to_cbor(),
        "SubmitAck" => crate::SubmitAck::from_cbor(c).expect("corpus decode: SubmitAck").to_cbor(),
        "VersionInfo" => crate::VersionInfo::from_cbor(c).expect("corpus decode: VersionInfo").to_cbor(),
        "Welcome" => crate::Welcome::from_cbor(c).expect("corpus decode: Welcome").to_cbor(),
        other => panic!("reencode: unknown message {other}"),
    }
}

#[cfg(test)]
mod conformance {
    use super::reencode;
    fn unhex(s: &str) -> Vec<u8> {
        (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
    }
    fn hexof(b: &[u8]) -> String {
        use std::fmt::Write as _;
        b.iter().fold(String::new(), |mut s, x| { let _ = write!(s, "{x:02x}"); s })
    }
    /// Parity == correctness: every golden vector (bytes from taut's Python codec)
    /// must decode and re-encode to the identical bytes via this crate's codec.
    #[test]
    fn corpus_byte_parity() {
        assert!(!super::VECTORS.is_empty(), "empty corpus");
        for (name, message, golden) in super::VECTORS {
            let out = hexof(&crate::encode(&reencode(message, &crate::decode(&unhex(golden)))));
            assert_eq!(&out, golden, "byte mismatch for {name} ({message})");
        }
    }
}
