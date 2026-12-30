# `blood-ouch` — Cross-Language Comparison Harness

Reproducible apples-to-apples benchmarks comparing pre-alpha **Blood `0.0.26` (`-O3`)** against **Rust `1.100.1` (`-C opt-level=3`)** and **Python `3.15.3` (stdlib `struct`)** on identical NASDAQ OUCH 5.0 100-message binary encode/decode batches with exact cross-language checksum parity.

## How to Reproduce

```sh
./bench/compare/run.sh
```

## Measured Results (Apple M4 Max)

| Workload | Exact Checksum | Blood `0.0.26` (`-O3`) | Rust `1.100.1` (`-O3`, owned `String`) | Python `3.15.3` (stdlib `struct`) | Honest Takeaway |
| :--- | ---: | ---: | ---: | ---: | :--- |
| **`roundtrip_enter_order_100`** *(100 OUCH 5.0 `O` Enter Order encode + decode roundtrips, 25% carrying a 6B `MinQty` appendage, full ASCII/enum/appendage validation)* | `185713350` | **5,721.3 ns** *(57.2 ns/msg, 1.8 MiB RSS)* | **10,411.6 ns** *(104.1 ns/msg)* | 235,811.5 ns *(2,358.1 ns/msg)* | Blood is **1.82x faster than idiomatic owned-`String` Rust** and **41.2x faster than Python**. |
| **`decode_outbound_100`** *(100 mixed OUCH 5.0 outbound frames: 20 each of `A` Accepted, `E` Executed, `U` Replaced, `C` Canceled, `J` Rejected)* | `162611310` | **1,818.7 ns** *(18.2 ns/msg, ~55.0M msgs/s, 1.8 MiB RSS)* | **2,904.1 ns** *(29.0 ns/msg)* | 65,581.4 ns *(655.8 ns/msg)* | Blood is **1.60x faster than idiomatic owned-`String` Rust** and **36.1x faster than Python**. |

## Fairness & Caveats

- **Exact wire & checksum parity:** All three implementations encode/decode identical NASDAQ OUCH 5.0 big-endian binary frames, perform identical enum-byte validation, printable-ASCII right-space-padded field checks, and appendage-length verification, and assert identical per-iteration `u64` checksums (`185713350` and `162611310`).
- **Important ownership / SSO caveat:** Both `blood_ouch` and the Rust baseline materialize **owned** structs (`str` in Blood, `String` in Rust). Blood `0.0.26`'s `str` stores up to 23 bytes inline (SSO), so every OUCH `symbol` (<= 8 bytes) and `cl_ord_id` (<= 14 bytes) stays inline without heap allocation, whereas Rust's standard `String` heap-allocates each owned field (2 heap allocations per `EnterOrder`/`OrderAccepted`/`OrderReplaced`, 1 per `OrderRejected`). A zero-copy borrowed Rust parser (`&'a str` / `[u8; 8]` / `[u8; 14]`) or an SSO crate (`compact_str`) would eliminate those heap allocations and run faster than the owned `String` baseline.
- **No network or SoupBinTCP I/O:** These benchmarks isolate pure in-memory OUCH 5.0 serialization and deserialization; timings vary with CPU model, thermal state, and system load.
