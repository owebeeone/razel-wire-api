//! The razel comms protocol — generated from the taut IR, vendored here (decision A).
//!
//! `protocol/razel.taut.py` is the single source of truth; `protocol/regen.py` regenerates
//! [`generated`] (types + fail-closed codec) and [`crate::cbor`] (the vendored CBOR runtime).
//! The `generated_protocol_is_current` gate byte-compares the committed output against a fresh
//! generation, and `protocol_corpus_parity_via_wire_cbor` replays the taut goldens through
//! `razel-wire-cbor`'s `WireValue` codec (decision B). Nothing on the wire escapes this module.
//!
//! Consumers (razel-comms) build the typed `Request`/`Event` planes over these messages; the CLI
//! stays engine-blind — it only ever names these protocol DATA types + the codec (CLIENT_CLOSURE).

// Lints suppressed at the declaration (not in the vendored body) so the generated output stays
// byte-identical to `tautc` while the workspace build stays warning-quiet (the taut-shape D17
// convention: `unused_variables` for empty-message `from_cbor(c)`; `clippy` for the generator's
// uniform closure/`?` style).
#[allow(unused_variables, clippy::redundant_closure, clippy::needless_question_mark, clippy::all)]
pub mod generated;

/// The taut CBOR value + fail-closed `DecodeError`, re-exported so consumers frame protocol
/// messages without reaching into `crate::cbor` by path.
pub use crate::cbor::{decode as cbor_decode, encode as cbor_encode, try_decode as cbor_try_decode, Cbor, DecodeError};
