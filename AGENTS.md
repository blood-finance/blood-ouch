# `blood-ouch` — Agent & Contributor Guide

Nasdaq OUCH 5.0 binary order-entry codec with TLV appendages and `SoupBinTCP` framing (`caps: []`). (Verified on Blood `0.0.28`.)

## 1. Fast Orientation
```sh
blood map .                  # Package modules & public symbols
blood show blood_ouch.Error  # Inspect typed error / core definitions
```

## 2. File Map
- `types.blood` — OUCH 5.0 inbound/outbound message types, TLV appendages, and Error variants
- `codec.blood` — Big-endian fixed + TLV OUCH 5.0 encoder/decoder
- `soupbin.blood` — `SoupBinTCP` 4.0 length-prefixed session framing
- `ouch_tests.blood / bench_tests.blood` — Roundtrip, malformed-TLV, fuzz, and benchmark suites

## 3. Hard Invariants
- Strict `caps: []` and zero floats.
- Fail closed on truncated frames, unknown message/appendage types, or out-of-bounds TLV lengths.
- Keep `bench_*` functions strictly in `bench_tests.blood` and `blood lint` at `0` findings.

## 4. Mandatory Verification Gate
```sh
blood check --all-errors && blood lint
blood test && blood test --release --engine native
blood test --release --guard=underflow && blood test --release --asan
blood test --fuzz 5s
blood-mutants --repo . --diff origin/main --fail-under 90
```
