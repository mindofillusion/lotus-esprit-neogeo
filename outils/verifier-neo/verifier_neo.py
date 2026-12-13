#!/usr/bin/env python3
"""Static check of generic NeoSD homebrew container bounds; no hardware claim."""
from __future__ import annotations
import argparse
import json
from pathlib import Path
import struct
import sys

MIB = 1024 * 1024
HEADER = 4096
NAMES = ('P', 'S', 'M', 'V1', 'V2', 'C')
LIMITS = {'P': 9 * MIB, 'S': 512 * 1024, 'M': 256 * 1024, 'V1': 16 * MIB, 'C': 64 * MIB}
SOURCE = 'NeoBuilderUI 1.06 readme, generic custom/homebrew conversion (2017)'

def check(path: Path) -> dict:
    errors, warnings = [], []
    length = path.stat().st_size
    with path.open('rb') as f:
        h = f.read(HEADER)
    if len(h) != HEADER:
        raise ValueError(f'header truncated: {len(h)} bytes, expected {HEADER}')
    if h[:3] != b'NEO':
        raise ValueError('invalid NEO magic')
    sizes = dict(zip(NAMES, struct.unpack_from('<6I', h, 4)))
    expected = HEADER + sum(sizes.values())
    if expected != length:
        errors.append(f'length {length} differs from header-derived length {expected}')
    for key, limit in LIMITS.items():
        if sizes[key] > limit:
            errors.append(f'{key} size {sizes[key]} exceeds {limit} bytes for the documented generic layout')
    if sizes['V2']:
        errors.append(f'V2 is nonzero ({sizes["V2"]} bytes); the cited generic homebrew format requires shared ADPCM data with V2=0')
    if sizes['V1'] + sizes['V2'] > 16 * MIB:
        errors.append('combined ADPCM size exceeds 16 MiB')
    missing = [k for k in ('P', 'S', 'M', 'V1', 'C') if not sizes[k]]
    if missing:
        warnings.append('zero-size regions: ' + ', '.join(missing) + '; partial updates are possible, but a standalone game may need them')
    warnings.append('A valid header cannot establish bank addressing, alignment acceptance, audio behavior or execution on physical NeoSD.')
    name = h[44:77].split(b'\0',1)[0].decode('ascii','replace')
    return {'path':str(path), 'name':name, 'version':h[3], 'bytes':length, 'header_bytes':HEADER,
            'regions':sizes, 'expected_bytes':expected, 'generic_layout_errors':errors,
            'warnings':warnings, 'basis':SOURCE, 'source_url':'https://stoneagegamer.com/content/flash/neosd/NeoBuilderUI_1.06.zip'}

def main(argv=None):
    p=argparse.ArgumentParser(description='Inspect a .neo header against documented generic homebrew bounds; does not modify the file.')
    p.add_argument('rom',type=Path);p.add_argument('--json',action='store_true',help='emit JSON')
    args=p.parse_args(argv)
    try: result=check(args.rom)
    except (OSError,ValueError,struct.error) as exc:
        print(f'error: {exc}',file=sys.stderr);return 2
    if args.json:print(json.dumps(result,ensure_ascii=False,indent=2))
    else:
        print(f"{result['name']} — {result['bytes']} bytes")
        print('  '.join(f'{k}={v}' for k,v in result['regions'].items()))
        for x in result['generic_layout_errors']:print('ERROR:',x)
        for x in result['warnings']:print('NOTE:',x)
        if not result['generic_layout_errors']:print('No header size errors for the documented generic layout; hardware remains unverified.')
    return 1 if result['generic_layout_errors'] else 0
if __name__=='__main__':raise SystemExit(main())
