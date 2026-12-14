# emu-research

Offline tools for comparing local game data. Extracted from the Realm Revival emulators.
Keep source material and generated reports local. Only synthetic fixtures belong in this repository.

## Rust CLI

Run `cargo build --locked` or `cargo install --path . --locked` with Rust 1.93 or later.
Inventory, comparison and evidence verification need no external runtime.

```text
emu-research doctor
emu-research inventory sample build-a inputs/a research/manifests/a.json
emu-research inventory sample build-b inputs/b research/manifests/b.json
emu-research compare research/manifests/a.json research/manifests/b.json research/comparisons/a-b.json
emu-research verify research/manifests/a.json research/evidence/note.json
```

Create output directories first. Commands refuse to overwrite existing files.
The manifest records relative paths, byte counts, SHA-256 digests and header columns for UTF-8 TSV files.
Keep output outside the input tree. Use an immutable copy of the input. Nested symlinks and Windows reparse points are skipped.
A comparison reports added, removed and changed files in sorted order. Inspect the old and new header arrays for field changes.
The Rust library exposes the same ordered comparison for typed maps with default features disabled.

## Evidence

Copy the game, build, relative file and lowercase SHA-256 from the manifest.
Use `observed` for direct measurements, `reconstructed` for interpretations and `hypothesis` for predictions.
Describe one claim per file and identify the test or document in the source field.
The verifier checks provenance against the supplied manifest. It cannot certify the claim or the state of a live client.
See [manifest](schemas/manifest.json) and [evidence](schemas/evidence.json) schemas.

## Data-only Lua reader

Add the python directory to the import path of the export tool. Import
`emu_research.luadata.calls(path)` to read recorded calls or use `loads(bytes)` to read globals.
This Python 3 module handles a restricted Lua 5.1 format with little-endian 32-bit sizes and binary64 numbers.
Use only trusted local data. It does not invoke Lua or call external functions.
The reader records call arguments and rejects unsupported headers and backward jumps.

## Verification

Run cargo test --locked and cargo clippy --all-targets --locked -- -D warnings.
With PYTHONPATH set to python, run python -m unittest discover -s tests.
Licensed under AGPL-3.0-only.

## Optional static analysis and Codex integration

The four Ghidra scripts under tools/ghidra are for offline, authorized fixtures.
Set GHIDRA_INSTALL_DIR and JAVA_HOME to use the Windows wrapper tools/decomp.ps1.
It requires an explicit input file and output path and uses a disposable project.
It keeps diagnostics in the workspace. Pseudocode is a reconstruction.
ApplySymbols and ApplyStubNames consume your local TSVs, described in their headers.
No symbol databases, analyzed files or reconstructed outputs are shipped.

To use the optional Codex workflow, copy skills/emulator-research to your local skills folder.
