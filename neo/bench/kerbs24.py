"""Check the two Italy runs against the prior ROM at identical race ticks."""
import csv,sys
from pathlib import Path
import numpy as np
from compare22 import Race

with Path("mesures/0824/bordures.csv").open("w") as f:
    rows=csv.writer(f)
    rows.writerow(["test","frames","red_to_white","white_to_red"])
    red,white=0xffa80000,0xffc9c9c9
    for name in ("run1","curve2"):
        a,b=[Race(base,name,True) for base in sys.argv[1:3]]
        np.testing.assert_array_equal(a.ng,b.ng)
        rw=wr=0
        for i in range(0,len(a.pages),40):
            x,y=[r.bgra[r.pages[i:i+40]].view("<u4") for r in (a,b)]
            mask=x!=y
            before,after=x[mask],y[mask]
            to_white=(before==red)&(after==white)
            to_red=(before==white)&(after==red)
            assert np.all(to_white|to_red), (name,i)
            rw+=int(to_white.sum())
            wr+=int(to_red.sum())
        assert rw and wr
        rows.writerow([name,len(a.pages),rw,wr])
