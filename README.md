# `blood-ouch`

> **Experimental / Pre-Alpha — Unaudited:** Built on pre-alpha `anomalyco/blood` (`v0.0.26`). Implements a strict **NASDAQ OUCH 5.0** binary order-entry parser/encoder and **SoupBinTCP 3.00/4.0** packet framer. Not audited for production trading or exchange-connectivity systems.

**`blood-ouch`** is a zero-capability (`caps: []`), zero-float NASDAQ OUCH 5.0 low-latency binary order-entry codec and SoupBinTCP 3.00/4.0 framer written in [Blood](https://github.com/anomalyco/blood).

## Verification & Performance Scorecard

| Axis | Verified Status (`Blood 0.0.26 #26b18274`, Apple M4 Max) |
| :--- | :--- |
| **Capability Isolation** | `caps: []` · zero production `needs {}` host services · zero floating-point arithmetic |
| **Checks & Sanitizers** | `blood check --all-errors` · `0` lint findings (`{"lexicon": true}`) · **14/14** VM & `-O3` native · `--guard=underflow` · `--asan` |
| **Timed VM Fuzzing** | `blood test --fuzz 5s` — **0 failures** (**411** cases, **23** corpus, **1,298** edges) |
| **Mutation Testing** | [`blood-mutants`](https://github.com/jackrdye/blood-mutants) unfiltered: **100.00%** (**220/220** killed, **0** survived, **0** unviable, **0** timeouts) |
| **Native `-O3` Speed** | `decode_outbound_100`: **2,255.2 ns** (22.6 ns/msg, **1.42x** vs. Rust owned-`String`, **34.4x** vs. Python) · `roundtrip_enter_order_100`: **5,945.7 ns** (59.5 ns/msg, **1.76x** vs. Rust owned-`String`, **43.1x** vs. Python) — see [bench/compare](bench/compare/README.md) |

## Features (`v0.1.0`)

- **Zero host capabilities (`caps: []`) & zero floats:** Pure deterministic binary codec declaring `caps: []` with zero production `needs {}` services. All prices use exact 8-byte big-endian unsigned fixed-point 4-decimal `Price4` integers (`1.0000 = 10_000`) with overflow-checked `price4_from_parts`, `price4_whole`, and `price4_frac` helpers.
- **Direction-separated OUCH 5.0 wire codec (`codec.blood`, `types.blood`):**
  - Strictly separates `parse_inbound` / `encode_inbound` (Client -> Exchange) from `parse_outbound` / `encode_outbound` (Exchange -> Client), eliminating `'U'` (Replace vs. Replaced) and `'M'` (Modify vs. Modified) ambiguity.
  - **Inbound messages:** `O` (`EnterOrder`, 47B + appendages), `U` (`ReplaceOrder`, 40B + appendages), `X` (`CancelOrder`, 9B base + optional appendages), `M` (`ModifyOrder`, 10B base + optional appendages).
  - **Outbound messages:** `S` (`SystemEvent`, 10B), `A` (`OrderAccepted`, 64B + appendages), `U` (`OrderReplaced`, 68B + appendages), `C` (`OrderCanceled`, 18B base + optional appendages), `D` (`AiqCanceled`, 32B base + optional appendages), `E` (`OrderExecuted`, 36B + appendages), `B` (`BrokenTrade`, 36B base + optional appendages), `J` (`OrderRejected`, 29B base + optional appendages), `P` (`CancelPending`, 13B base + optional appendages), `I` (`CancelReject`, 13B base + optional appendages), `M` (`OrderModified`, 18B base + optional appendages), plus `Unsupported { msg_type, raw }` for remaining spec-defined outbound types (`'T'`, `'R'`, `'X'`, `'G'`, `'K'`, `'Q'`) so SoupBinTCP sequence tracking never breaks.
- **Strict fail-closed validation & bounded appendages:**
  - Enforces exact `payload.len() == base_len + appendage_len` on required-appendage messages and supports both bare base length and `base_len + 2 + appendage_len` on optional-appendage messages (distinguishing `Truncated`, `TrailingBytes`, and `AppendageTooLarge`).
  - Rejects silent truncation (`symbol > 8`, `cl_ord_id > 14`), non-printable/non-ASCII bytes, leading/trailing space corruption, outbound-only `Display.Conformant` (`'Z'`) on inbound messages, and invalid enum bytes across all 12 protocol enums (including Appendix B `CancelReason` with forward-compatible `Other(u8)`, Appendix D `LiquidityFlag` with `NonDisplayedAdding` `'J'` and forward-compatible `Other(u8)`, `Display.Attributable` `'A'`, and `CrossType` `'E'`/`'A'`).
  - Supports both bounded raw appendage tails (`MAX_APPENDAGE_BYTES = 1_024`) and typed TagValue appendages (`encode_appendages` / `parse_appendages` for `Firm` tag `2`, `MinQty` tag `3`, `CustomerType` tag `4`, `MaxFloor` tag `5`, `BboWeightIndicator` tag `18`, `GroupId` tag `24`, and `Raw`, bounded to `MAX_APPENDAGE_COUNT = 64`).
- **SoupBinTCP 3.00/4.0 packet framer & streaming deframer (`soupbin.blood`):**
  - Full 2-byte big-endian `packet_length` + 1-byte `packet_type` framing for `'+'` (`Debug`), `'U'` (`UnsequencedData`), `'S'` (`SequencedData`), `'R'` (`ClientHeartbeat`), `'H'` (`ServerHeartbeat`), `'Z'` (`EndOfSession`), `'L'` (`LoginRequest`), `'A'` (`LoginAccepted` with spec-compliant left-space-padded 10-byte `session`), `'J'` (`LoginRejected`), and `'O'` (`Logout`), bounded to `MAX_SOUPBIN_PAYLOAD = 4_096`.
  - Includes streaming `decode_soupbin_next(stream, offset)` and end-to-end `frame_inbound` / `unframe_inbound` / `frame_outbound` / `unframe_outbound` helpers.

## Install

```sh
blood pkg add github:blood-finance/blood-ouch@v0.1.0 --name blood_ouch
```

## Quick Example

```blood
namespace example

pub fn demo_ouch_roundtrip() -> u64 fails { blood_ouch.Error } {
    let appendages: Vec<u8> = blood_ouch.encode_appendages([
        blood_ouch.Appendage.Firm("NSDQ"),
        blood_ouch.Appendage.MinQty(100u32),
        blood_ouch.Appendage.GroupId(7u16),
    ])?

    let order: blood_ouch.InboundMessage = blood_ouch.InboundMessage.Enter(blood_ouch.EnterOrder {
        user_ref_num: 1_001u32,
        side: blood_ouch.Side.Buy,
        quantity: 500u32,
        symbol: "AAPL",
        price: blood_ouch.price4_from_parts(185, 4250)?,
        time_in_force: blood_ouch.TimeInForce.Day,
        display: blood_ouch.Display.Visible,
        capacity: blood_ouch.Capacity.Agency,
        intermarket_sweep_eligibility: blood_ouch.IsoEligibility.Eligible,
        cross_type: blood_ouch.CrossType.Continuous,
        cl_ord_id: "ORD-2026-0001",
        appendages,
    })

    let frame: Vec<u8> = blood_ouch.frame_inbound(order)?
    match blood_ouch.unframe_inbound(frame)? {
        .Enter(decoded) => decoded.price
        _ => 0
    }
}
```

## Verification & Benchmarks

Verified on Apple M4 Max (`macos-arm64`, Blood `0.0.26` `#26b18274`; benchmark timings vary with CPU model and machine load):

```sh
blood check --all-errors
blood lint
blood test
blood test --release --engine native
blood test --release --guard=underflow
blood test --release --asan
blood test --fuzz 5s
blood bench --samples 10 --min-ms 150
./bench/compare/run.sh
```

| Benchmark | Exact Checksum | Blood `0.0.26` (`-O3`) | Rust `1.100.1` (`-O3`, owned `String`) | Python `3.12.11` (stdlib) | Peak RSS |
| :--- | ---: | ---: | ---: | ---: | ---: |
| `blood_ouch.bench_roundtrip_enter_order_100` | `185713350` | **5,945.7 ns/iter** (59.5 ns/msg) | 10,450.9 ns/iter | 256,289.9 ns/iter | 1.8 MiB |
| `blood_ouch.bench_decode_outbound_100` | `162611310` | **2,255.2 ns/iter** (22.6 ns/msg) | 3,209.7 ns/iter | 77,603.1 ns/iter | 1.8 MiB |

See [bench/compare/README.md](bench/compare/README.md) for the reproducible comparison harness and ownership/SSO caveats.

## Contributing & Security

See [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md).

## License

Dual-licensed under **`MIT OR Apache-2.0`** ([LICENSE-MIT](LICENSE-MIT) / [LICENSE-APACHE](LICENSE-APACHE)).
