# Security Policy (`blood-ouch`)

> **Pre-Alpha / Unaudited:** Built on pre-alpha `anomalyco/blood` (`v0.0.26`). Do not deploy in production trading or exchange-connectivity systems without an independent security and protocol audit.

## Security Scope

High-priority issues for `blood-ouch` include:
- OUCH 5.0 message framing desynchronization, direction confusion (`'U'` inbound vs. outbound), appendage length smuggling, or trailing-byte acceptance
- Silent truncation, control-byte injection, or non-ASCII byte acceptance inside fixed-width ASCII fields (`symbol`, `cl_ord_id`, `Firm`, SoupBinTCP login fields)
- Decoder traps, panics, out-of-bounds slice accesses, or integer overflows/underflows in big-endian decoding, appendage TLV bounds, or SoupBinTCP length framing
- SoupBinTCP frame-boundary desynchronization (`packet_length == 0`, length mismatch, or oversized payload acceptance)

## Private Disclosure

Do **not** file public issues for security bugs. Report privately via **GitHub Security Advisories** ("Security" -> "Report a vulnerability") with a minimal reproducer.
