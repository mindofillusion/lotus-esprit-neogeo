"""On the build host compare two linked cartridges, including entire video RAM."""
import argparse
import concurrent.futures
import os
from pathlib import Path
import subprocess
import sys
import tempfile

kit = Path(os.environ["IR68_KIT"])
sys.path.insert(0, str(Path(os.environ.get("IR68_SOURCE") or kit) / "console"))
from elf68 import link

def inputs(root):
    folder = root / 'target/neo'
    code, meta = link((folder / 'lotus.o').read_bytes())
    program = folder / 'program.bin'
    assert program.read_bytes()[4096:4096+len(code)] == code
    sym = meta['symboles']
    return [str(program), *map(str, (sym['ir68_init'], sym['ir68_frame'],
                                   sym['LOTUS'], meta['initial'], meta['ram']))]

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('reference', type=Path)
    parser.add_argument('candidate', type=Path)
    parser.add_argument('--jobs', type=int, default=4)
    mode=parser.add_mutually_exclusive_group()
    mode.add_argument('--cockpit', action='store_true',
                      help='Compare race state between chase and cockpit views of the same ROM')
    mode.add_argument('--compare-0812', action='store_true',
                        help='Allow changes in the 10 solo RPM cells when testing against 0.8.12')
    mode.add_argument('--tile-pages',action='store_true',help='Resolve relocated SCB1 tile numbers to their exact bitplanes')
    args = parser.parse_args()
    env = os.environ.copy()
    env.pop('LOTUS_COMPARE_0812', None)
    env.pop('LOTUS_COMPARE_COCKPIT', None)
    if args.cockpit:
        assert args.reference.resolve()==args.candidate.resolve()
        env['LOTUS_COMPARE_COCKPIT']='1'
    if args.compare_0812:
        env['LOTUS_COMPARE_0812'] = '1'
    if env.get("LOTUS_CHECK_MOTION"):
        debug=(args.candidate/"target/neo/debug").read_text().splitlines()
        for key in ("FLEET","PERIOD"):
            offset=next(int(r.split()[1]) for r in debug if key in r)
            env["LOTUS_"+key+"_ADDR"]=str(0x100000+offset)
    base = inputs(args.reference)
    new = inputs(args.candidate)
    for artifact in ('pal.bin', 'video.bin', 'columns.bin', 'track.bin','profile.bin','sky.bin'):
        if args.tile_pages and artifact=='video.bin':
            continue
        a,b = ((root/'target/neo'/artifact).read_bytes() for root in (args.reference,args.candidate))
        assert a == b, artifact
    planes=[str(root/'target/neo/video.bin') for root in (args.reference,args.candidate)] if args.tile_pages else []
    with tempfile.TemporaryDirectory() as td:
        cpu = Path(os.environ.get('IR68_MUSASHI', kit / 'tmp/core/m68k'))
        exe = Path(td)/'replay'
        subprocess.run(['cc','-O2','-I',cpu,Path(__file__).with_suffix('.c'),
                        cpu/'m68kcpu.c',cpu/'m68kops.c','-lm','-o',exe],check=True)
        def replay(job):
            duo,track = job
            return subprocess.check_output([exe,*base,*new,str(duo),str(track),*planes],text=True,env=env)
        print('track,players,refreshes,steps,old_cycles,new_cycles,old_peak,new_peak,old_late,new_late', flush=True)
        with concurrent.futures.ThreadPoolExecutor(args.jobs) as pool:
            jobs = ((duo,k) for k in range(33) for duo in [0,1])
            for line in pool.map(replay,jobs):
                print(line,end='',flush=True)

if __name__ == '__main__':
    main()
