# `blood-ouch` — Cross-Language Comparison Harness

Reproducible apples-to-apples benchmarks comparing pre-alpha **Blood `0.0.26` (`-O3`)** against **Rust `1.100.1` (`-C opt-level=3`)** and **Python `3.12.11` (stdlib `struct`)** on identical NASDAQ OUCH 5.0 100-message binary encode/decode batches with exact cross-language checksum parity.

## How to Reproduce

```sh
./bench/compare/run.sh
```

## Measured Results (Apple M4 Max)

| Workload | Exact Checksum | Blood `0.0.26` (`-O3`) | Rust `1.100.1` (`-O3`, owned `String`) | Python `3.12.11` (stdlib `struct`) | Honest Takeaway |
| :--- | ---: | ---: | ---: | ---: | :--- |
| **`roundtrip_enter_order_100`** *(100 OUCH 5.0 `O` Enter Order encode + decode roundtrips, 25% carrying a 6B `MinQty` appendage, full ASCII/enum/appendage validation)* | `185713350` | **5,945.7 ns** *(59.5 ns/msg, 1.8 MiB RSS)* | **10,450.9 ns** *(104.5 ns/msg)* | 256,289.9 ns *(2,562.9 ns/msg)* | Blood is **1.76x faster than idiomatic owned-`String` Rust** and **43.1x faster than Python**. |
| **`decode_outbound_100`** *(100 mixed OUCH 5.0 outbound frames: 20 each of `A` Accepted, `E` Executed, `U` Replaced, `C` Canceled, `J` Rejected)* | `162611310` | **2,255.2 ns** *(22.6 ns/msg, ~44.3M msgs/s, 1.8 MiB RSS)* | **3,209.7 ns** *(32.1 ns/msg)* | 77,603.1 ns *(776.0 ns/msg)* | Blood is **1.42x faster than idiomatic owned-`String` Rust** and **34.4x faster than Python**. |

## Fairness & Caveats

- **Exact wire & checksum parity:** All three implementations encode/decode identical NASDAQ OUCH 5.0 big-endian binary frames, perform identical enum-byte validation, printable-ASCII right-space-padded field checks, and appendage-length verification, and assert identical per-iteration `u64` checksums (`185713350` and `162611310`).
- **Important ownership / SSO caveat:** Both `blood_ouch` and the Rust baseline materialize **owned** structs (`str` in Blood, `String` in Rust). Blood `0.0.26`'s `str` stores up to 23 bytes inline (SSO), so every OUCH `symbol` (<= 8 bytes) and `cl_ord_id` (<= 14 bytes) stays inline without heap allocation, whereas Rust's standard `String` heap-allocates each owned field (2 heap allocations per `EnterOrder`/`OrderAccepted`/`OrderReplaced`, 1 per `OrderRejected`). A zero-copy borrowed Rust parser (`&'a str` / `[u8; 8]` / `[u8; 14]`) or an SSO crate (`compact_str`) would eliminate those heap allocations and run faster than the owned `String` baseline.
- **No network or SoupBinTCP I/O:** These benchmarks isolate pure in-memory OUCH 5.0 serialization and deserialization; timings vary with CPU model, thermal state, and system load.
