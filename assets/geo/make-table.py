#!/usr/bin/env python3
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.
"""Turns DB-IP Lite's country CSV (https://db-ip.com/db/download/ip-to-country-lite, CC BY 4.0)
into EDM's compact table, `assets/geo/country.bin.gz` (the format is in
`crates/edm-core/src/geo.rs`). Usage: make-table.py dbip-country-lite.csv [out.bin.gz]
Each range is cut to whole blocks (IPv4 /24, IPv6 /32: a block belongs to the range holding its
first address), neighbouring blocks of one country are joined, and unassigned ("ZZ") and unknown
codes are left out; the table keeps where each run of blocks starts and its country, gzipped."""
import gzip
import ipaddress
import struct
import sys


def read(path):
    """Per family, the runs `(first block, last block, country)` of the CSV, unsorted."""
    v4, v6 = [], []
    with open(path, newline="") as f:
        for line in f:
            parts = line.strip().split(",")
            if len(parts) != 3 or len(parts[2]) != 2 or not parts[2].isalpha() or parts[2] == "ZZ":
                continue
            a, b = ipaddress.ip_address(parts[0]), ipaddress.ip_address(parts[1])
            shift = 8 if a.version == 4 else 96
            lo, hi = -(-int(a) >> shift), int(b) >> shift  # blocks whose first address is inside
            if lo <= hi:
                (v4 if a.version == 4 else v6).append((lo, hi, parts[2].upper()))
    return v4, v6


def join(ranges):
    ranges.sort()
    out = []
    for first, last, cc in ranges:
        if out and out[-1][2] == cc and out[-1][1] + 1 == first:
            out[-1] = (out[-1][0], last, cc)
        else:
            out.append((first, last, cc))
    return out


def varint(n):
    out = bytearray()
    while n >= 0x80:
        out.append(n & 0x7F | 0x80)
        n >>= 7
    out.append(n)
    return bytes(out)


def entries(ranges, index, last):
    """Where each run starts and its country's number (0 where none), a gap made explicit."""
    out, end = [], None
    for first, last, cc in ranges:
        if end is not None and first != end and end <= last:
            out.append((end, 0))
        out.append((first, index[cc]))
        end = last + 1
    if end is not None and end <= last:
        out.append((end, 0))
    return out


def section(items):
    out, before = bytearray(struct.pack(">I", len(items))), 0
    for start, code in items:
        out += varint(start - before) + bytes([code])
        before = start
    return bytes(out)


def main():
    src = sys.argv[1]
    dst = sys.argv[2] if len(sys.argv) > 2 else "assets/geo/country.bin.gz"
    v4, v6 = map(join, read(src))
    codes = sorted({cc for _, _, cc in v4 + v6})
    assert len(codes) < 256
    index = {cc: i + 1 for i, cc in enumerate(codes)}
    out = b"EGE2" + struct.pack(">H", len(codes)) + "".join(codes).encode()
    out += section(entries(v4, index, (1 << 24) - 1)) + section(entries(v6, index, (1 << 32) - 1))
    with open(dst, "wb") as f:
        f.write(gzip.compress(out, 9, mtime=0))
    print(f"{len(v4)} IPv4 and {len(v6)} IPv6 runs, {len(codes)} countries")


main()
