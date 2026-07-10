"""razel comms protocol — the cli↔daemon plane, authored ONCE in taut IR.

RATIFIED by dev-docs/RazelV4CommsProtocolLockdown.md (2026-07-07). This file is the
single source of truth for every message that crosses the socket: nothing on the wire
escapes the IR (decision A). The Rust binding is generated + vendored at
`src/protocol/generated.rs` by `protocol/regen.py`; the `generated_protocol_is_current`
gate byte-compares the committed output against a fresh generation.

Shape notes (lockdown §2):
  * Submit is unary-ack (`SubmitAck{invocation_id}`); the event stream is the one
    `shape="log"` method (`events.subscribe`) addressed by invocation id — the gwz
    `events.subscribe` + `operation.result` precedent.
  * `Event` is FLAT: one `kind` discriminant + per-arm optionals (taut has no unions;
    the gwz `OperationEvent` precedent). It carries NO `seq`/`invocation_id` — the
    taut-shape `LogRecord.seq` is the seq authority and `log_id` addresses the log
    (decision D).
  * Events are structured + code-only (REQ-COMMS-011/019): the vocabulary is enums +
    optional debug `detail`, never a display string the client must parse.
"""

from taut.ir.dsl import BOOL, BYTES, INT, STR, Enum, F, List, Msg, Params, Ref, method, schema, service

SCHEMA = schema(
    # ── handshake (decision G) ──────────────────────────────────────────────
    Msg("Hello",
        F("protocol_min", 1, INT),
        F("protocol_max", 2, INT),
        F("client_version", 3, STR),
        F("features", 4, List(Ref.FeatureId)),
        F("workspace_root", 5, STR, optional=True),
        F("cookie", 6, BYTES, optional=True)),
    Msg("Welcome",
        F("protocol", 1, INT),
        F("server_version", 2, STR),
        F("features", 3, List(Ref.FeatureId))),
    # Advertised capability ids. `base` is the always-present v1 floor; the enum grows
    # additively as features land (REQ-COMMS-008/018; extra ids are a wire-compatible add).
    Enum("FeatureId", base=0),

    # ── the closed Request inventory (REQ-COMMS-003) — one Msg per verb ──────
    Msg("BuildRequest",
        F("invocation_id", 1, STR),
        F("args", 2, List(STR)),
        F("cwd", 3, STR)),
    Msg("RunRequest",
        F("invocation_id", 1, STR),
        F("args", 2, List(STR)),
        F("cwd", 3, STR),
        F("run_args", 4, List(STR))),
    Msg("QueryRequest",
        F("invocation_id", 1, STR),
        F("kind", 2, Ref.QueryKind),
        F("args", 3, List(STR))),
    Msg("AffectedRequest",
        F("files", 1, List(STR))),
    Msg("CancelRequest",
        F("invocation_id", 1, STR)),
    Msg("ShutdownRequest",
        F("drain", 1, BOOL)),

    # ── unary acks / dx replies ─────────────────────────────────────────────
    # `build`/`run`/`query` all ack with the invocation id the stream is addressed by.
    Msg("SubmitAck",
        F("invocation_id", 1, STR)),
    Msg("CancelAck",
        F("invocation_id", 1, STR),
        F("accepted", 2, BOOL)),
    Msg("ShutdownAck",
        F("draining", 1, BOOL)),
    Msg("Pong",
        F("token", 1, STR, optional=True)),
    Msg("VersionInfo",
        F("server_version", 1, STR),
        F("protocol", 2, INT)),

    # ── event vocabulary (REQ-COMMS-011/019: structured, code-only) ─────────
    Enum("EventKind", accepted=0, progress=1, diagnostic=2, result=3, error=4, cancelled=5),
    # What activity a `cancelled` terminal was cancelling.
    Enum("ActivityKind", build=0, run=1, query=2, affected=3),
    # Query verb selector.
    Enum("QueryKind", targets=0, deps=1, rdeps=2, somepath=3),
    # Non-terminal diagnostic severity (code-only; NO free display strings on the wire).
    Enum("DiagCode", note=0, warning=1, deprecation=2),
    # Stable protocol error codes (terminal error arm + typed reply failures).
    Enum("ProtocolErrorCode",
         ok=0, unsupported=1, version_mismatch=2, invalid_request=3,
         not_found=4, internal=5, unknown_request=6, build_failed=7),

    # Progress vocabulary (the Progress-contract projection, minimal-faithful): a
    # structured activity + optional counters, never a preformatted string.
    Msg("NodeEvent",
        F("activity", 1, Ref.ActivityKind),
        F("completed", 2, INT, optional=True),
        F("total", 3, INT, optional=True)),
    # Non-terminal diagnostic body.
    Msg("DiagBody",
        F("code", 1, Ref.DiagCode),
        F("detail", 2, STR, optional=True)),
    # Terminal error body.
    Msg("ProtocolError",
        F("code", 1, Ref.ProtocolErrorCode),
        F("detail", 2, STR, optional=True)),
    # One built output — matches razel-host's `BuiltOutput {exec_path, host_path}`.
    Msg("BuiltOutput",
        F("exec_path", 1, STR),
        F("host_path", 2, STR)),
    # Terminal result payload: the build outputs manifest.
    Msg("ResultPayload",
        F("success", 1, BOOL),
        F("outputs", 2, List(Ref.BuiltOutput))),
    # `affected` reply: the impacted target/file set.
    Msg("ImpactSet",
        F("affected", 1, List(STR))),

    # The flat event (kind + per-arm optionals). NO seq/invocation_id — LogRecord.seq
    # is the seq authority; log_id addresses the log (decision D).
    Msg("Event",
        F("kind", 1, Ref.EventKind),
        F("node", 2, Ref.NodeEvent, optional=True),          # progress
        F("diag", 3, Ref.DiagBody, optional=True),           # diagnostic (non-terminal)
        F("result", 4, Ref.ResultPayload, optional=True),    # terminal
        F("error", 5, Ref.ProtocolError, optional=True),     # terminal
        F("cancelled_at", 6, Ref.ActivityKind, optional=True)),  # terminal

    # ── the service: 10 methods (lockdown §2) ───────────────────────────────
    service("Razel",
        method("hello", role="ctl", params=Params(hello=Ref.Hello), out=Ref.Welcome),
        method("build", role="in", params=Params(request=Ref.BuildRequest), out=Ref.SubmitAck),
        method("run", role="in", params=Params(request=Ref.RunRequest), out=Ref.SubmitAck),
        method("query", role="in", params=Params(request=Ref.QueryRequest), out=Ref.SubmitAck),
        method("events.subscribe", role="out", shape="log",
               params=Params(invocation_id=STR), out=Ref.Event),
        method("affected", role="query", params=Params(request=Ref.AffectedRequest), out=Ref.ImpactSet),
        method("version", role="dx", out=Ref.VersionInfo),
        method("ping", role="dx", out=Ref.Pong),
        method("cancel", role="ctl", params=Params(request=Ref.CancelRequest), out=Ref.CancelAck),
        method("shutdown", role="ctl", params=Params(request=Ref.ShutdownRequest), out=Ref.ShutdownAck)),
)
