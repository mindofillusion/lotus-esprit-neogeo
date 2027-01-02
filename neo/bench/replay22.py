"""Reproduce the six comparisons from a user-supplied PUAE installation."""
import argparse, hashlib, os, shutil, subprocess, sys
from pathlib import Path
from compare22 import CASES, REF, audit
sys.path.insert(0,str(Path("neo").resolve()))
from replay import inputs, kit

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('bench',type=Path)
    parser.add_argument('--boot',action='store_true',help='Create new private A500 snapshots')
    parser.add_argument('--movie',action='store_true',help='Capture both emulators')
    args=parser.parse_args()
    base=args.bench.resolve()
    adf=base/'Lotus.adf'
    if hashlib.sha256(adf.read_bytes()).hexdigest()!='6a7c7cac2d122795c3e254348e4519f0838ed7e535ba10c60406c1adffe1c02d':
        raise ValueError('This bench is calibrated to the Angels disk only')
    def run(*cmd,**kw):
        subprocess.run(cmd,check=True,**kw)
    cpu=Path(os.environ.get("IR68_MUSASHI",kit/"tmp/core/m68k"))
    run("cc","-O2","-I",cpu,"neo/stream_probe.c",cpu/"m68kcpu.c",cpu/"m68kops.c","-lm","-o",base/"stream")
    run("cc","-O2","-I.",Path("neo/bench/pair.c").resolve(),"./puae.so","-lm","-o","pair",cwd=base)
    fleet=next(row.split()[1] for row in Path('target/neo/debug').read_text().splitlines() if 'FLEET' in row)
    with (base/'puae.log').open('w') as log:
        if args.boot:
            for n in ('1','2'):
                run('./pair','Lotus.adf',n,cwd=base,stdout=log,stderr=log)
        for name in CASES:
            shutil.copyfile(REF/(name+'.pad'),base/(name+'.pad'))
            with (base/(name+'.csv')).open('w') as csv:
                run(base/'stream',*inputs(Path('.')),fleet,name[-1],base/(name+'.pad'),stdout=csv)
            run('./pair','Lotus.adf',name[-1],name,*(['movie'] if args.movie else []),
                cwd=base,stdout=log,stderr=log)
            if args.movie:
                run(sys.executable,'neo/bench/geolith.py',base/name)
    audit(base,args.movie)

if __name__=='__main__':
    main()
