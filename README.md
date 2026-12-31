<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img src="assets/banner-dark.svg" alt="blood-ouch — Nasdaq OUCH 5.0 direction-separated binary order-entry codec & SoupBinTCP" width="100%" />
  </picture>
</div>

<p align="center">
  <strong>Nasdaq OUCH 5.0 direction-separated binary order-entry codec &amp; SoupBinTCP.</strong>
</p>

<p align="center">
  <a href="https://github.com/anomalyco/blood"><img src="https://img.shields.io/badge/Blood-0.0.28-dc2626?style=flat-square" alt="Blood 0.0.28" /></a>
  <img src="https://img.shields.io/badge/caps-none%20%5B%5D-dc2626?style=flat-square" alt="caps: []" />
  <a href="https://github.com/jackrdye/blood-mutants"><img src="https://img.shields.io/badge/mutants-100.00%25-238636?style=flat-square" alt="Mutation kill rate 100.00%" /></a>
  <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-1f6feb?style=flat-square" alt="MIT OR Apache-2.0" /></a>
</p>

<p align="center">
  <a href="#install">Quickstart</a> ·
  <a href="#quick-example">Demo</a> ·
  <a href="#verification--performance-scorecard">Scorecard</a> ·
  <a href="https://github.com/blood-finance">Blood Finance Org</a>
</p>

> [!WARNING]
> **Pre-alpha / unaudited.** Built on pre-alpha `anomalyco/blood` (`v0.0.28`). Not audited and not intended for production real-money funds — use synthetic data only.

## Wire-Level Edge Cases: OUCH 5.0 Tag `24` (`GroupId`) & SoupBinTCP Left-Padded Session

Real NASDAQ exchange sessions trip naive codecs on two quiet spec details — TagValue appendage framing and asymmetric SoupBinTCP padding — both verified byte-for-byte in [`ouch_tests.blood`](ouch_tests.blood):

| Spec Edge Case | Wire Layout | Verified Bytes (`ouch_tests.blood`) |
| :--- | :--- | :--- |
| **OUCH 5.0 `GroupId` appendage (Tag `24`)** | `[len=3 (1B), tag=24 (1B), group_id BE (2B)]` appended to `64 B` `OrderAccepted` (`68 B` total) | `03 18 12 34` for `Appendage.GroupId(0x1234u16)` (`MAX_APPENDAGE_BYTES = 1_024`, `MAX_APPENDAGE_COUNT = 64`) |
| **SoupBinTCP `LoginAccepted` (`'A'`, `33 B`)** | `packet_length=31` (`00 1F`), type `'A'` (`41`), **left-space-padded** 10B session + 20B ASCII sequence | `00 1F 41` + `b"   NSDQ-01"` + `b"18446744073709551615"` (`u64::MAX`) |
| **Inbound vs. Outbound `'U'` / `'M'` split** | Separate `parse_inbound` / `parse_outbound` APIs + outbound-only `Display.Conformant` (`'Z'`) | Inbound `'Z'` fails closed; outbound `Unsupported` (`'T'`, `'R'`, `'X'`, `'G'`, `'K'`, `'Q'`) keeps SoupBinTCP sequence tracking intact |

Reproduce all 14 protocol/framing test suites locally with `blood test`.

> Star `blood-ouch` to keep these OUCH 5.0 appendage and SoupBinTCP framing test vectors handy.

## Install

```sh
blood pkg add github:blood-finance/blood-ouch@v0.1.0 --name blood_ouch
```

Or pin directly in `package.blood` with zero ambient capabilities:

```blood
deps: [
    Dep {
        name: "blood_ouch"
        source: .Git {
            url: "https://github.com/blood-finance/blood-ouch"
            tag: "v0.1.0"
        }
        caps: []
    }
]
```

```sh
blood pkg lock && blood map blood_ouch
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

## Verification & Performance Scorecard

Check/lint/test/fuzz verified on Blood `0.0.28` `#43475fb3`; baseline mutants/benchmarks measured on Apple M4 Max (`macos-arm64`, Blood `0.0.26` `#26b18274`; benchmark timings vary with CPU model and machine load):

| Axis | Verified Status (`Blood 0.0.28 #43475fb3` check/lint/test/fuzz; baseline mutants/benches `0.0.26`, Apple M4 Max) |
| :--- | :--- |
| **Capability Isolation** | `caps: []` · zero production `needs {}` host services · zero floating-point arithmetic |
| **Checks & Sanitizers** | `blood check --all-errors` · `0` lint findings (`{"lexicon": true}`) · **14/14** VM & `-O3` native · `--guard=underflow` · `--asan` |
| **Timed VM Fuzzing** | `blood test --fuzz 5s` — **0 failures** (**411** cases, **23** corpus, **1,298** edges) |
| **Mutation Testing** | [`blood-mutants`](https://github.com/jackrdye/blood-mutants) unfiltered: **100.00%** (**220/220** killed, **0** survived, **0** unviable, **0** timeouts) |
| **Native `-O3` Speed** | `decode_outbound_100`: **2,255.2 ns** (22.6 ns/msg, **1.42x** vs. Rust owned-`String`, **34.4x** vs. Python) · `roundtrip_enter_order_100`: **5,945.7 ns** (59.5 ns/msg, **1.76x** vs. Rust owned-`String`, **43.1x** vs. Python) — see [bench/compare](bench/compare/README.md) |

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

## Features (`v0.1.0`)

- **Zero host capabilities (`caps: []`) & zero floats:** Pure deterministic binary codec declaring `caps: []` with zero production `needs {}` services. All prices use exact 8-byte big-endian unsigned fixed-point 4-decimal `Price4` integers (`1.0000 = 10_000`) with overflow-checked `price4_from_parts`, `price4_whole`, and `price4_frac` helpers.
- **Direction-separated OUCH 5.0 wire codec (`codec.blood`, `types.blood`):**
  - Strictly separates `parse_inbound` / `encode_inbound` (Client -> Exchange) from `parse_outbound` / `encode_outbound` (Exchange -> Client), eliminating `'U'` (Replace vs. Replaced) and `'M'` (Modify vs. Modified) ambiguity.
  - **Inbound messages:** `O` (`EnterOrder`, 47B + appendages), `U` (`ReplaceOrder`, 40B + appendages), `X` (`CancelOrder`, 9B base + optional appendages), `M` (`ModifyOrder`, 10B base + optional appendages).
  - **Outbound messages:** `S` (`SystemEvent`, 10B), `A` (`OrderAccepted`, 64B + appendages), `U` (`OrderReplaced`, 68B + appendages), `C` (`OrderCanceled`, 18B base + optional appendages), `D` (`AiqCanceled`, 32B base + optional appendages), `E` (`OrderExecuted`, 36B + appendages), `B` (`BrokenTrade`, 36B + appendages), `J` (`OrderRejected`, 29B base + optional appendages), `P` (`CancelPending`, 13B base + optional appendages), `I` (`CancelReject`, 13B base + optional appendages), `M` (`OrderModified`, 18B base + optional appendages), plus `Unsupported { msg_type, raw }` for remaining spec-defined outbound types (`'T'`, `'R'`, `'X'`, `'G'`, `'K'`, `'Q'`) so SoupBinTCP sequence tracking never breaks.
- **Strict fail-closed validation & bounded appendages:**
  - Enforces exact `payload.len() == base_len + appendage_len` on required-appendage messages and supports both bare base length and `base_len + 2 + appendage_len` on optional-appendage messages (distinguishing `Truncated`, `TrailingBytes`, and `AppendageTooLarge`).
  - Rejects silent truncation (`symbol > 8`, `cl_ord_id > 14`), non-printable/non-ASCII bytes, leading/trailing space corruption, outbound-only `Display.Conformant` (`'Z'`) on inbound messages, and invalid enum bytes across all 12 protocol enums (including Appendix B `CancelReason` with forward-compatible `Other(u8)`, Appendix D `LiquidityFlag` with `NonDisplayedAdding` `'J'` and forward-compatible `Other(u8)`, `Display.Attributable` `'A'`, and `CrossType` `'E'`/`'A'`).
  - Supports both bounded raw appendage tails (`MAX_APPENDAGE_BYTES = 1_024`) and typed TagValue appendages (`encode_appendages` / `parse_appendages` for `Firm` tag `2`, `MinQty` tag `3`, `CustomerType` tag `4`, `MaxFloor` tag `5`, `BboWeightIndicator` tag `18`, `GroupId` tag `24`, and `Raw`, bounded to `MAX_APPENDAGE_COUNT = 64`).
- **SoupBinTCP 3.00/4.0 packet framer & streaming deframer (`soupbin.blood`):**
  - Full 2-byte big-endian `packet_length` + 1-byte `packet_type` framing for `'+'` (`Debug`), `'U'` (`UnsequencedData`), `'S'` (`SequencedData`), `'R'` (`ClientHeartbeat`), `'H'` (`ServerHeartbeat`), `'Z'` (`EndOfSession`), `'L'` (`LoginRequest`), `'A'` (`LoginAccepted` with spec-compliant left-space-padded 10-byte `session`), `'J'` (`LoginRejected`), and `'O'` (`Logout`), bounded to `MAX_SOUPBIN_PAYLOAD = 4_096`.
  - Includes streaming `decode_soupbin_next(stream, offset)` and end-to-end `frame_inbound` / `unframe_inbound` / `frame_outbound` / `unframe_outbound` helpers.

## Contributing & Security

See [AGENTS.md](AGENTS.md) (for coding agents & fast repo orientation), [CONTRIBUTING.md](CONTRIBUTING.md), and [SECURITY.md](SECURITY.md).

## License

Dual-licensed under **`MIT OR Apache-2.0`** ([LICENSE-MIT](LICENSE-MIT) / [LICENSE-APACHE](LICENSE-APACHE)).
