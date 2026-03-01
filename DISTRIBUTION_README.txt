================================================================================
                         MWire CLI — Distribution Package
                                  Version 1.1.0
================================================================================

CONTENTS
--------
  mwire.exe      — MWire CLI binary (Windows x86_64)
  LICENSE.txt    — MIT License
  README.txt     — This file

OVERVIEW
--------
MWire (Magenta Wire Format) is a high-performance, schema-agnostic binary
serialization format for JSON data. It encodes JSON arrays into compact binary
streams using schema tables and delta encoding, achieving 50-87% size reduction
compared to raw JSON.

Key capabilities:
  • Schema-agnostic: works with any JSON structure
  • MTS1 stream format: automatic schema table + delta encoding for arrays
  • LZ4 compression: optional whole-body compression
  • CRC32 integrity: every stream is checksummed
  • Full transparency: inspect any .mtf file record by record
  • Round-trip verified: zero-loss encode/decode confirmed by verify command

QUICK START
-----------
1. Open a terminal (PowerShell or Command Prompt)

2. Navigate to the folder containing mwire.exe, or add it to your PATH:
     set PATH=%PATH%;C:\path\to\mwire

3. Encode JSON to MTF:
     mwire encode -i data.json -o data.mtf
     mwire encode -i data.json -o data.mtf --compress

4. Decode MTF to JSON:
     mwire decode -i data.mtf -o output.json --pretty

5. Inspect MTF contents:
     mwire inspect data.mtf
     mwire inspect data.mtf --verbose --first 1 --last 10

6. Verify data integrity:
     mwire verify data.mtf
     mwire verify data.mtf --strict --source data.json

COMMANDS
--------
  encode       Convert JSON to binary MTF format
               • JSON array of objects → MTS1 stream (schema table + delta)
               • Single JSON object → legacy MTF packet
               Flags: -i <input> -o <output> [--compress]

  decode       Convert MTF back to JSON
               • Auto-detects MTS1 stream vs legacy packet
               • Decompresses LZ4 automatically
               Flags: -i <input> -o <output> [--pretty]

  inspect      View internal structure of MTF files
               • Shows stream header, schema table, per-record frames
               • Snapshot (📸) vs Delta (📝) frame indicators
               • Changed field highlighting for delta frames
               Flags: [--verbose] [--first N] [--last M] [--show-all]

  verify       Round-trip integrity verification
               • MTF: decode → re-encode → decode → compare
               • JSON: encode → decode → compare
               • Source reconciliation against original JSON
               Flags: [--strict] [--source <file>]

  stats        Dataset statistics analysis
               Flags: [--json]

  benchmark    Encode/decode performance measurement
               Flags: [-n iterations] [--compress] [--json]

  stress-test  Synthetic high-volume testing
               Flags: [-c count] [--delta] [--compress]

EXAMPLES
--------
  # Encode a 25,000-record dataset with compression
  mwire encode -i telemetry.json -o telemetry.mtf --compress

  # Inspect first 5 records with full state reconstruction
  mwire inspect telemetry.mtf --first 1 --last 5 --verbose

  # Verify against source JSON with strict comparison
  mwire verify telemetry.mtf --strict --source telemetry.json

  # View statistics
  mwire stats telemetry.mtf

  # Performance benchmark
  mwire benchmark telemetry.json -n 5000 --compress

SIZE EFFICIENCY
---------------
Tested with 25,957-record Spotify dataset (10.0 MB JSON):

  Raw JSON:                 10,511,483 bytes
  MTS1 stream:               4,440,224 bytes  (57.8% smaller)
  MTS1 stream + LZ4:         1,340,041 bytes  (87.3% smaller)

HOW IT WORKS
------------
MTS1 Stream Format:
  1. Schema Extraction — All unique field names collected, sorted, stored once
  2. Snapshot Frames — Every 10th record encoded with all fields
  3. Delta Frames — Intermediate records encode only changed fields
  4. Whole-Body LZ4 — All frames compressed as one block (when --compress used)
  5. CRC32 Checksum — Integrity footer

The decoder automatically detects MTS1 streams vs legacy packets by checking
the first 4 bytes for the "MTS1" magic. No special flags needed.

SYSTEM REQUIREMENTS
-------------------
  • Windows 10 or later (x86_64)
  • No additional runtime dependencies
  • No installation required — self-contained binary

TROUBLESHOOTING
---------------
  "Unsupported version: 77"
    → You are using an older build. Update to the latest mwire.exe.

  "Checksum mismatch"
    → File may be corrupted. Re-encode from source JSON.

  "cannot find the path specified"
    → Check that file paths are correct relative to your current directory.

  "Stream too short" / "Truncated frame data"
    → The .mtf file is incomplete. Re-encode from source.

LICENSE
-------
MIT License — See LICENSE.txt for full text.

REPOSITORY
----------
https://github.com/ndourc/mwire

================================================================================
                     MWire: Fast. Compact. Verified.
================================================================================
