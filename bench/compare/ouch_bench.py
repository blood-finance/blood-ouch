#!/usr/bin/env python3
"""Idiomatic Python stdlib baseline matching blood_ouch bench_tests.blood with exact checksum parity."""

import statistics
import struct
import time

MAX_APPENDAGE_BYTES = 1_024
SYMBOLS = ("AAPL", "MSFT", "NVDA", "AMZN")
SIDES = (b"B", b"S", b"T", b"E")
VALID_SIDES = frozenset(b"BSTE")
VALID_TIF = frozenset(b"0356E")
VALID_INBOUND_DISPLAY = frozenset(b"YNA")
VALID_OUTBOUND_DISPLAY = frozenset(b"YNAZ")
VALID_CAP = frozenset(b"APRO")
VALID_ISO = frozenset(b"YN")
VALID_CROSS = frozenset(b"NOCHSREA")
VALID_STATE = frozenset(b"LD")

ENTER_HDR = struct.Struct(">BIBI8sQBBBBB14sH")
ACC_HDR = struct.Struct(">BQIBI8sQBBQBBBB14sH")
RPL_HDR = struct.Struct(">BQIIBI8sQBBQBBBB14sH")
CXL_HDR = struct.Struct(">BQIIB")
EXE_STRUCT = struct.Struct(">BQIIQBQH")
REJ_HDR = struct.Struct(">BQIH14s")


def pad_ascii(s: str, width: int, allow_empty: bool) -> bytes:
    raw = s.encode("ascii")
    assert len(raw) <= width
    if not allow_empty:
        assert raw and raw[0] != 0x20
    assert not raw or raw[-1] != 0x20
    assert all(0x20 <= b <= 0x7E for b in raw)
    return raw.ljust(width, b" ")


def read_ascii(raw: bytes, allow_empty: bool) -> str:
    assert all(0x20 <= b <= 0x7E for b in raw)
    if not allow_empty:
        assert raw[0] != 0x20
    return raw.rstrip(b" ").decode("ascii")


def encode_enter_order(
    user_ref: int,
    side: bytes,
    qty: int,
    sym: str,
    price: int,
    cl_ord_id: str,
    appendages: bytes,
) -> bytes:
    assert len(appendages) <= MAX_APPENDAGE_BYTES
    base = ENTER_HDR.pack(
        ord("O"),
        user_ref,
        side[0],
        qty,
        pad_ascii(sym, 8, False),
        price,
        ord("0"),
        ord("Y"),
        ord("A"),
        ord("Y"),
        ord("N"),
        pad_ascii(cl_ord_id, 14, True),
        len(appendages),
    )
    return base + appendages


def parse_enter_order(wire: bytes) -> tuple:
    assert len(wire) >= 47 and wire[0] == ord("O")
    _, user_ref, side, qty, sym_b, price, tif, disp, cap, iso, cross, cid_b, app_len = ENTER_HDR.unpack_from(wire, 0)
    assert app_len <= MAX_APPENDAGE_BYTES and len(wire) == 47 + app_len
    assert side in VALID_SIDES and tif in VALID_TIF and disp in VALID_INBOUND_DISPLAY
    assert cap in VALID_CAP and iso in VALID_ISO and cross in VALID_CROSS
    sym = read_ascii(sym_b, False)
    cid = read_ascii(cid_b, True)
    app = wire[47 : 47 + app_len]
    return (user_ref, side, qty, sym, price, tif, disp, cap, iso, cross, cid, app)


def run_roundtrip_enter_order_100() -> int:
    cs = 0
    for idx in range(100):
        app = b"\x05\x03\x00\x00\x00\x64" if idx % 4 == 0 else b""
        wire = encode_enter_order(
            1_000 + idx,
            SIDES[idx % 4],
            100 + idx * 10,
            SYMBOLS[idx % 4],
            1_854_250 + idx * 25,
            "ORD-2026-0001",
            app,
        )
        dec = parse_enter_order(wire)
        cs += dec[0] + dec[2] + dec[4] + len(dec[11])
    return cs


def build_outbound_batch() -> list:
    batch = []
    for idx in range(100):
        ts = 34_200_000_000_000 + idx * 1_000
        kind = idx % 5
        if kind == 0:
            batch.append(
                ACC_HDR.pack(
                    ord("A"), ts, 2_000 + idx, SIDES[idx % 4][0], 100 + idx * 5,
                    pad_ascii(SYMBOLS[idx % 4], 8, False), 1_854_250 + idx * 25,
                    ord("0"), ord("Y"), 900_000 + idx, ord("A"), ord("Y"), ord("N"), ord("L"),
                    pad_ascii("ORD-2026-0001", 14, True), 0,
                )
            )
        elif kind == 1:
            batch.append(
                EXE_STRUCT.pack(
                    ord("E"), ts, 2_000 + idx, 50 + idx, 1_854_300 + idx * 10,
                    ord("A"), 700_000 + idx, 0,
                )
            )
        elif kind == 2:
            batch.append(
                RPL_HDR.pack(
                    ord("U"), ts, 2_000 + idx, 3_000 + idx, SIDES[idx % 4][0], 200 + idx * 5,
                    pad_ascii(SYMBOLS[idx % 4], 8, False), 1_855_000 + idx * 25,
                    ord("0"), ord("Y"), 950_000 + idx, ord("P"), ord("N"), ord("N"), ord("L"),
                    pad_ascii("RPL-2026-0002", 14, True), 0,
                )
            )
        elif kind == 3:
            batch.append(CXL_HDR.pack(ord("C"), ts, 2_000 + idx, 25 + idx, ord("U")))
        else:
            batch.append(REJ_HDR.pack(ord("J"), ts, 2_000 + idx, 100 + idx, pad_ascii("REJ-2026-0003", 14, True)))
    return batch


def run_decode_outbound_100(batch: list) -> int:
    cs = 0
    for wire in batch:
        t = wire[0]
        if t == ord("A"):
            _, ts, uref, side, qty, sym_b, px, tif, disp, oref, cap, iso, cross, st, cid_b, alen = ACC_HDR.unpack_from(wire, 0)
            assert alen <= MAX_APPENDAGE_BYTES and len(wire) == 64 + alen
            assert side in VALID_SIDES and tif in VALID_TIF and disp in VALID_OUTBOUND_DISPLAY
            assert cap in VALID_CAP and iso in VALID_ISO and cross in VALID_CROSS and st in VALID_STATE
            read_ascii(sym_b, False)
            read_ascii(cid_b, True)
            cs += uref + qty + px + oref
        elif t == ord("E"):
            _, ts, uref, shares, px, liq, mnum, alen = EXE_STRUCT.unpack_from(wire, 0)
            assert alen <= MAX_APPENDAGE_BYTES and len(wire) == 36 + alen and 0x20 <= liq <= 0x7E
            cs += uref + shares + px + mnum
        elif t == ord("U"):
            _, ts, ouref, nuref, side, qty, sym_b, px, tif, disp, oref, cap, iso, cross, st, cid_b, alen = RPL_HDR.unpack_from(wire, 0)
            assert alen <= MAX_APPENDAGE_BYTES and len(wire) == 68 + alen
            assert side in VALID_SIDES and tif in VALID_TIF and disp in VALID_OUTBOUND_DISPLAY
            assert cap in VALID_CAP and iso in VALID_ISO and cross in VALID_CROSS and st in VALID_STATE
            read_ascii(sym_b, False)
            read_ascii(cid_b, True)
            cs += ouref + nuref + px + oref
        elif t == ord("C"):
            assert len(wire) == 18 or (len(wire) >= 20 and len(wire) == 20 + struct.unpack_from(">H", wire, 18)[0])
            _, ts, uref, dec, rsn = CXL_HDR.unpack_from(wire, 0)
            assert 0x21 <= rsn <= 0x7E
            cs += uref + dec
        elif t == ord("J"):
            assert len(wire) == 29 or (len(wire) >= 31 and len(wire) == 31 + struct.unpack_from(">H", wire, 29)[0])
            _, ts, uref, rsn, cid_b = REJ_HDR.unpack_from(wire, 0)
            read_ascii(cid_b, True)
            cs += uref + rsn
        else:
            raise ValueError("unknown type")
    return cs


def bench(name: str, expected_cs: int, iters: int, fn):
    cs = fn()
    assert cs == expected_cs, f"checksum mismatch for {name}: {cs} != {expected_cs}"
    for _ in range(50):
        fn()
    vals = []
    for _ in range(10):
        t0 = time.perf_counter_ns()
        for _ in range(iters):
            fn()
        vals.append((time.perf_counter_ns() - t0) / iters)
    print(f"{name}: median={statistics.median(vals):.1f} ns/iter (checksum={expected_cs})")


if __name__ == "__main__":
    bench("python_roundtrip_enter_order_100", 185_713_350, 500, run_roundtrip_enter_order_100)
    batch = build_outbound_batch()
    bench("python_decode_outbound_100", 162_611_310, 1_000, lambda: run_decode_outbound_100(batch))
