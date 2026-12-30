# Contributing to `blood-ouch`

`blood-ouch` is a zero-capability (`caps: []`) NASDAQ OUCH 5.0 low-latency binary order-entry codec and SoupBinTCP 4.0 packet framer written in Blood.

## Non-Negotiable Invariants

- **`caps: []` stays empty:** Pure binary wire codec and framer with zero `.Net`, `.Fs`, `.Clock`, or `.Process` host capabilities and zero production `needs {}` services.
- **Zero floating-point arithmetic:** All prices use exact 8-byte unsigned fixed-point 4-decimal integers (`Price4`, `u64` in 1/10,000th units, big-endian on the wire).
- **Direction-separated fail-closed wire parsing:** Keep `parse_inbound`/`encode_inbound` strictly separate from `parse_outbound`/`encode_outbound` (`'U'` is Replace on inbound and Replaced on outbound). Enforce exact base + appendage lengths (`MAX_APPENDAGE_BYTES = 1_024`), zero silent truncation of fixed-width ASCII fields (`symbol <= 8`, `cl_ord_id <= 14`), strict enum byte validation, and bounded SoupBinTCP framing. Never trap on arbitrary or truncated bytes.
- **Keep benchmarks in `bench_tests.blood`:** So downstream `caps: []` consumers pass `blood check`.

## Local Verification

```sh
blood check --all-errors
blood lint
blood test
blood test --release --engine native
blood test --release --guard=underflow
blood test --release --asan
blood test --fuzz 5s
blood bench --samples 10 --min-ms 150
blood-mutants --repo . --workers 4 --fail-under 85
```

Contributions are dual-licensed under **`MIT OR Apache-2.0`**.
