"""Validate selected structural invariants of an unpacked road atlas.

This is not a course editor, a bank planner, an emulator or a safety proof.
It contains no game data.  All data is provided by the caller.
"""
from __future__ import annotations
import argparse
import json
from pathlib import Path
import struct
import sys

RECORDS = {
    'maps': 4, 'map_groups': 5, 'column_refs': 2,
    'column_top': 3, 'column_bottom': 4, 'tile_pairs': 2,
}
LIMITS = {'slopes': 0x1000, 'models': 0x1800, 'hazards': 0x800, 'colors': 0x2000}
class Invalid(ValueError):
    pass

def need(ok: bool, message: str) -> None:
    if not ok:
        raise Invalid(message)

def check(manifest: dict, pieces: dict[str, bytes]) -> dict:
    """Check only the documented invariants; raise Invalid on the first failure."""
    ns = manifest.get('samples')
    nseg = manifest.get('segments')
    ctiles = manifest.get('c_tiles')
    need(type(ns) is int and 0 < ns <= 4096, 'samples must be in 1..4096')
    need(type(nseg) is int and nseg > 0 and nseg * 16 == ns,
         'samples must equal 16 times a positive segment count')
    need(type(ctiles) is int and 0 < ctiles <= 0x80000, 'c_tiles must be in 1..524288')
    for name in (*RECORDS, *LIMITS):
        need(name in pieces and isinstance(pieces[name], bytes), f'missing bytes: {name}')
    for name, size in LIMITS.items():
        need(len(pieces[name]) <= size, f'{name} exceeds {size} bytes of work RAM')
    need(len(pieces['slopes']) >= ns, 'slopes: fewer bytes than samples')
    need(len(pieces['hazards']) >= nseg * 8, 'hazards: fewer than 8 bytes per segment')
    need(len(pieces['colors']) > 0 and len(pieces['colors']) % 32 == 0,
         'colors must contain whole 16-word palettes')
    palettes = len(pieces['colors']) // 32
    arrays = {}
    for name, cols in RECORDS.items():
        raw = pieces[name]
        # Earlier packers can append padding; the loader accesses only samples maps.
        if name == 'maps':
            need(len(raw) >= ns * 8, 'maps: fewer than four words per sample')
            raw = raw[:ns * 8]
        need(len(raw) % (2 * cols) == 0, f'{name}: truncated record')
        arrays[name] = tuple(struct.iter_unpack('>' + 'H' * cols, raw))
        need(len(arrays[name]) <= 65536, f'{name}: exceeds 16-bit index space')
    groups, cols = arrays['map_groups'], arrays['column_refs']
    top, bottom, pairs = arrays['column_top'], arrays['column_bottom'], arrays['tile_pairs']
    def index(v: int, array: tuple, origin: str):
        need(v < len(array), f'{origin}: index {v} outside {len(array)} records')
        return array[v]
    visited_groups: set[int] = set()
    visited_cols: set[int] = set()
    visited_top: set[int] = set()
    visited_bottom: set[int] = set()
    visited_pairs: set[int] = set()
    for mapping in arrays['maps']:
        for gi in mapping:
            index(gi, groups, 'maps to map_groups')
            visited_groups.add(gi)
    for gi in visited_groups:
        for ci in groups[gi]:
            index(ci, cols, 'map_groups to column_refs')
            visited_cols.add(ci)
    for ci in visited_cols:
        ti, bi = cols[ci]
        index(ti, top, 'column_refs to column_top')
        index(bi, bottom, 'column_refs to column_bottom')
        visited_top.add(ti); visited_bottom.add(bi)
    for source, indices in ((top, visited_top), (bottom, visited_bottom)):
        for i in indices:
            for pi in source[i]:
                index(pi, pairs, 'column to tile_pairs')
                visited_pairs.add(pi)
    for pi in visited_pairs:
        word, attr = pairs[pi]
        tile = word | ((attr & 0x70) << 12)
        need(tile < ctiles, f'tile_pairs: tile {tile} outside {ctiles} C tiles')
        need(attr >> 8 < palettes, f'tile_pairs: palette {attr >> 8} outside {palettes} palettes')
    return {'samples': ns, 'segments': nseg, 'c_tiles': ctiles,
            'reachable_groups': len(visited_groups), 'reachable_columns': len(visited_cols),
            'reachable_top_rows': len(visited_top), 'reachable_bottom_rows': len(visited_bottom),
            'reachable_pairs': len(visited_pairs), 'status': 'structural checks passed',
            'scope': 'Neither ROM placement nor runtime, visual, physics, audio or hardware validation.'}

def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('manifest', type=Path, help='JSON manifest; paths relative to the manifest')
    args = ap.parse_args(argv)
    try:
        manifest = json.loads(args.manifest.read_text(encoding='utf-8'))
        need(isinstance(manifest, dict), 'manifest must be an object')
        files = manifest.get('files')
        need(isinstance(files, dict), 'files must be an object')
        pieces = {}
        for name in (*RECORDS, *LIMITS):
            need(isinstance(files.get(name), str), f'files.{name} must be a path')
            pieces[name] = (args.manifest.parent / files[name]).read_bytes()
        print(json.dumps(check(manifest, pieces), indent=2))
        return 0
    except (OSError, ValueError, TypeError) as exc:
        print(f'Invalid input: {exc}', file=sys.stderr)
        return 1

if __name__ == '__main__':
    raise SystemExit(main())

