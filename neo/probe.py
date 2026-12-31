"""Trace the real linked 68000 program after each completed update."""
import os, subprocess, tempfile
from pathlib import Path
from replay import inputs
kit = Path(os.environ["IR68_KIT"])
cpu = Path(os.environ.get("IR68_MUSASHI",kit/"tmp/core/m68k"))
debug = Path("target/neo/debug").read_text().splitlines()
fleet = next(row.split()[1] for row in debug if 'FLEET' in row)
with tempfile.TemporaryDirectory() as tmp:
    exe = Path(tmp)/"probe"
    subprocess.run(["cc","-O2","-I",cpu,"neo/grid_probe.c",cpu/"m68kcpu.c",
                    cpu/"m68kops.c","-lm","-o",exe],check=True)
    for turn in (0,-16,23):
        with open(f'target/neo/probe{turn}.csv','w') as f:
            subprocess.run([exe,*inputs(Path('.')),fleet,str(turn)],stdout=f,check=True)
        import csv
        with open(f'mesures/italie-{turn}.csv') as ref, open(f'target/neo/probe{turn}.csv') as out:
            rows=list(csv.reader(out))
            target=list(csv.reader(ref))
        assert len(rows)==len(target)==657
        hits=[]
        for i,(r,a) in enumerate(zip(rows,target)):
            assert len(r)==len(a)==61 and int(r[0])==i
            for j,(actual,expected) in enumerate(zip(r,a)):
                if actual!=expected:
                    raise ValueError(f'pad={turn}, t={i}, column={j}: {actual} != {expected}')
            if i and int(rows[i-1][3])-int(r[3])>100:
                hits.append(i)
        print(f'pad={turn:3d}  657 samples x 20 cars x (z,x,v) OK  impacts {hits}')
