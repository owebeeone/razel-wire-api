#!/usr/bin/env python3
"""Regenerate razel-wire-api's taut protocol binding from the taut source.

Drives `tautc` to regenerate the checked-in Rust protocol artifacts from
`protocol/razel.taut.py`, plus the golden corpus and the neutral IR json:

    tautc gen    protocol/razel.taut.py -o <tmp> -l rust --api-only --with-runtime
        <tmp>/rust/api.rs  -> src/protocol/generated.rs   (types + fail-closed codec)
        <tmp>/rust/cbor.rs -> src/cbor.rs                 (vendored hardened CBOR runtime)
        (<tmp>/rust/ext.rs is emitted but NOT vendored — razel does not use the
         forward-compat extension runtime; copying it would add an unreferenced file.)
    tautc corpus protocol/razel.taut.py -o protocol/corpus -l rust
        writes protocol/corpus/golden.json + protocol/corpus/rust/vectors.rs in place
    export IR  -> protocol/ir.json   (the service inventory the method_inventory gate reads)

DEVIATION (recorded — RazelV4CommsProtocolLockdown §3): gwz's `regen.py` provisions a
`uv` venv pinned to a PyPI `taut-proto` RELEASE and drops PYTHONPATH so the wheel wins.
razel instead pins the LOCAL editable taut source via PYTHONPATH, because the
fail-closed-by-default Rust codec flip (D1) is NOT yet released to PyPI — the released
wheel would emit the deprecated fail-open codec. The default source location is
`/Users/owebeeone/limbo/taut-dev/taut/src` (override with `RAZEL_TAUT_SRC`).

    TODO(taut>=0.8.0 released): switch this generator to gwz's PyPI/uv pin (regen.py
    provisions `taut-proto==<ver>` and drops PYTHONPATH), delete RAZEL_TAUT_SRC, and
    make `generated_protocol_is_current` a hard (non-skipping) gate. Tracked as the
    lockdown's local-pin deviation.

Usage:
    python3 protocol/regen.py            # regenerate + write the tracked artifacts
    python3 protocol/regen.py --check    # verify only; write nothing; nonzero exit on drift
    RAZEL_TAUT_SRC=/path/to/taut/src python3 protocol/regen.py   # override the taut source
"""
from __future__ import annotations

import filecmp
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

# This file lives at razel-wire-api/protocol/regen.py -> the crate root is two levels up.
WIRE_API = Path(__file__).resolve().parent.parent
SCHEMA = "protocol/razel.taut.py"       # relative to WIRE_API
CORPUS_DIR = "protocol/corpus"          # relative to WIRE_API
IR_JSON = "protocol/ir.json"            # relative to WIRE_API
# A dead-simple IR-DERIVED method inventory (sorted, one per line) the `method_inventory_vs_ir`
# gate `include_str!`s + splits — the raw-OS wall bans std::fs/std::process in a member's tests,
# so the daemon gate cannot re-run tautc nor read ir.json at runtime; it embeds this instead.
INVENTORY = "protocol/service_inventory.txt"  # relative to WIRE_API
GEN_COPIES = [
    ("api.rs", "src/protocol/generated.rs"),
    ("cbor.rs", "src/cbor.rs"),
]
DEFAULT_TAUT_SRC = "/Users/owebeeone/limbo/taut-dev/taut/src"


def fail(msg: str):
    print(f"regen: error: {msg}", file=sys.stderr)
    raise SystemExit(1)


def log(msg: str):
    print(f"regen: {msg}")


def taut_src() -> Path:
    src = Path(os.environ.get("RAZEL_TAUT_SRC", DEFAULT_TAUT_SRC))
    if not (src / "taut" / "cli.py").exists():
        fail(f"taut source not found at {src} (set RAZEL_TAUT_SRC). "
             f"This is the recorded pre-release LOCAL pin; see the module docstring TODO.")
    return src


def taut_env() -> dict:
    env = dict(os.environ)
    env["PYTHONPATH"] = str(taut_src())
    env["PYTHONUTF8"] = "1"
    env["PYTHONIOENCODING"] = "utf-8"
    return env


def run(cmd, **kwargs) -> subprocess.CompletedProcess:
    log("$ " + " ".join(str(c) for c in cmd))
    return subprocess.run([str(c) for c in cmd], **kwargs)


def tautc(*args) -> list:
    return [sys.executable, "-m", "taut.cli", *args]


def gen_into(out_dir: Path) -> None:
    cmd = tautc("gen", SCHEMA, "-o", out_dir, "-l", "rust", "--api-only", "--with-runtime")
    if run(cmd, cwd=WIRE_API, env=taut_env()).returncode != 0:
        fail("tautc gen failed")


def corpus_write() -> None:
    cmd = tautc("corpus", SCHEMA, "-o", CORPUS_DIR, "-l", "rust")
    if run(cmd, cwd=WIRE_API, env=taut_env()).returncode != 0:
        fail("tautc corpus (write) failed")


def corpus_is_current() -> bool:
    cmd = tautc("corpus", SCHEMA, "-o", CORPUS_DIR, "-l", "rust", "--check")
    return run(cmd, cwd=WIRE_API, env=taut_env()).returncode == 0


def export_ir() -> str:
    """Export the neutral IR json (the method_inventory_vs_ir gate reads services[].methods)."""
    script = (
        "from taut.ir.load import load_schema;"
        "from taut.ir.export import schema_json;"
        "import json,sys;"
        f"print(json.dumps(schema_json(load_schema({str(WIRE_API / SCHEMA)!r})), indent=2))"
    )
    proc = run([sys.executable, "-c", script], cwd=WIRE_API, env=taut_env(),
               capture_output=True, text=True)
    if proc.returncode != 0:
        fail(f"IR export failed: {proc.stderr.strip()}")
    return proc.stdout


def inventory_text() -> str:
    """The service method inventory, sorted, one name per line (IR-derived)."""
    script = (
        "from taut.ir.load import load_schema;"
        f"s=load_schema({str(WIRE_API / SCHEMA)!r});"
        "print('\\n'.join(sorted(m.name for sv in s.services.values() for m in sv.methods)))"
    )
    proc = run([sys.executable, "-c", script], cwd=WIRE_API, env=taut_env(),
               capture_output=True, text=True)
    if proc.returncode != 0:
        fail(f"inventory export failed: {proc.stderr.strip()}")
    return proc.stdout.strip() + "\n"


def _emitted(out_dir: Path, name: str) -> Path:
    path = out_dir / "rust" / name
    if not path.exists():
        fail(f"expected generated file missing: {path}")
    return path


def do_write() -> list:
    changed = []
    tmp = Path(tempfile.mkdtemp(prefix="razel-taut-gen-"))
    try:
        gen_into(tmp)
        for name, dest in GEN_COPIES:
            src = _emitted(tmp, name)
            dest_path = WIRE_API / dest
            if not (dest_path.exists() and filecmp.cmp(src, dest_path, shallow=False)):
                changed.append(dest)
            dest_path.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(src, dest_path)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)

    ir_text = export_ir()
    ir_path = WIRE_API / IR_JSON
    if not (ir_path.exists() and ir_path.read_text() == ir_text):
        changed.append(IR_JSON)
    ir_path.write_text(ir_text)

    inv_text = inventory_text()
    inv_path = WIRE_API / INVENTORY
    if not (inv_path.exists() and inv_path.read_text() == inv_text):
        changed.append(INVENTORY)
    inv_path.write_text(inv_text)

    if not corpus_is_current():
        changed.append(f"{CORPUS_DIR}/")
    corpus_write()
    if not corpus_is_current():
        fail("corpus still reports drift after regeneration — unexpected")
    return changed


def do_check() -> int:
    drift = []
    tmp = Path(tempfile.mkdtemp(prefix="razel-taut-check-"))
    try:
        gen_into(tmp)
        for name, dest in GEN_COPIES:
            src = _emitted(tmp, name)
            dest_path = WIRE_API / dest
            if not (dest_path.exists() and filecmp.cmp(src, dest_path, shallow=False)):
                drift.append(dest)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)

    ir_path = WIRE_API / IR_JSON
    if not (ir_path.exists() and ir_path.read_text() == export_ir()):
        drift.append(IR_JSON)
    inv_path = WIRE_API / INVENTORY
    if not (inv_path.exists() and inv_path.read_text() == inventory_text()):
        drift.append(INVENTORY)
    if not corpus_is_current():
        drift.append(CORPUS_DIR)

    if drift:
        print("regen: DRIFT — committed files do not match the generator:", file=sys.stderr)
        for path in drift:
            print(f"  - {path}", file=sys.stderr)
        print("regen: run `python3 protocol/regen.py` to update them.", file=sys.stderr)
        return 1
    log("OK — committed protocol artifacts are current.")
    return 0


def main() -> None:
    if "--check" in sys.argv:
        raise SystemExit(do_check())
    changed = do_write()
    if changed:
        log("updated:")
        for path in changed:
            print(f"  - {path}")
        log("done. Review the diff and commit.")
    else:
        log("no changes — already current.")


if __name__ == "__main__":
    main()
