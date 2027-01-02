"""Count page presentations and check timing for 33 independent MVS boots per mode."""
import csv,sys
from pathlib import Path
src=Path(sys.argv[1])
with Path("mesures/0824/fps.csv").open("w") as f:
    w=csv.writer(f)
    w.writerow(["mode","course","pages","refreshes","fps","min_pages_60","peak_sprites"])
    for mode in ("solo","duo","cockpit"):
        pages=refresh=0
        for i in range(33):
            lines=(src/f"{mode}{i:02}.log").read_text().splitlines()
            assert lines[-1].startswith("SUCCESS")
            row=next(x for x in lines if x.startswith("OK ")).split()
            assert int(row[1])==i+1 and int(row[12])>=50 and int(row[6])<=96
            w.writerow([mode,i+1,row[8],row[2],row[10],row[12],row[6]])
            pages+=int(row[8])
            refresh+=int(row[2])
        print(mode,pages,refresh,round(pages*15625/(refresh*264),4))
rows=list(csv.DictReader(Path("mesures/0824/cpu.csv").open()))
assert len(rows)==66 and all(int(r["old_late"])+int(r["new_late"])==0 for r in rows)
for side in ('old','new'):
    print(side,max(int(r[side+'_peak']) for r in rows))
