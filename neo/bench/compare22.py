"""Audit captures against complete updates of the linked 68000 program."""
import csv
from pathlib import Path
import numpy as np

CASES = ('grid1', 'pass1', 'run1', 'grid2', 'curve2', 'run2')
REF = Path('mesures/0822')

class Race:
    def __init__(self, base, name, movie=False):
        self.players = n = int(name[-1])
        def path(ext):
            return Path(base)/(name+'.'+ext)
        assert path('pad').read_bytes() == (REF/(name+'.pad')).read_bytes()
        self.pad = np.fromfile(path('pad'), 'u1').reshape(-1,2)
        length = len(self.pad)
        self.ng = np.loadtxt(path('csv'), delimiter=',', dtype=int)[:,1:].reshape(-1,20,3)
        assert len(self.ng) == length
        # The duo countdown finishes three PAL refreshes later.
        first = 31 if n == 1 else 34
        raw = np.fromfile(path('a'), '>i2').reshape(-1,296).astype(int)[first:first+length]
        self.am = a = np.empty_like(self.ng)
        for j in range(n):
            k = j * 91
            a[:,j,:] = np.stack((raw[:,k+2]*65536+(raw[:,k+3]&65535),
                                  raw[:,k], raw[:,k+8]), axis=1)
        traffic = raw[:,182:].reshape(-1,19,6)[:,:20-n][:,::-1]
        a[:,n:,0] = traffic[:,:,0]*65536 + (traffic[:,:,1]&65535)
        a[:,n:,1:] = traffic[:,:,2:4]
        a[:,:,0] -= a[0,0,0]
        np.testing.assert_array_equal(a[0], self.ng[0])
        if n == 1:
            np.testing.assert_array_equal(self.am[:,0],self.ng[:,0])
        if name in ('grid1','pass1'):
            np.testing.assert_array_equal(self.am,self.ng)
        if name in ('grid2','curve2'):
            for j,hits in enumerate(((60,192,459),(89,225,409,698))):
                for trace in (self.am,self.ng):
                    actual = np.flatnonzero(np.diff(trace[:721,j,2]) < -180) + 1
                    np.testing.assert_array_equal(actual,hits)
        if not movie:
            return
        d = np.loadtxt(path('dat'), dtype=int)
        # When VBlank intersects a simulation tick, the head of the AI
        # queue can be one step ahead. Validate the drivers separately.
        at = np.searchsorted(d[:,1]-d[:,3], np.arange(length))
        observed = d[at,4:].reshape(-1,20,6)[:,:,[0,5,1]]
        np.testing.assert_array_equal(observed[:,:n,:],self.ng[:,:n,:])
        pages = np.flatnonzero(np.diff(d[:,2])) + 2
        start = np.flatnonzero(d[pages[:-1]-1,1] > 0)[0]
        self.pages = pages[start:start+length]
        self.rgb = np.memmap(path('565'), 'u1','r').reshape(-1,208,320,2)[first+3:]
        self.bgra = np.memmap(path('bgra'),'u1','r').reshape(-1,224,320,4)
        assert len(self.pages)==length and self.pages[-1]<len(self.bgra) and len(self.rgb)>=length

    def pictures(self,t):
        from PIL import Image
        return (Image.frombytes("RGB",(320,208),self.rgb[t].tobytes(),"raw","BGR;16"),
                Image.frombytes("RGB",(320,224),self.bgra[self.pages[t]].tobytes(),"raw","BGRX"))

def audit(base, movie):
    with (REF/'comparison.tmp').open('w') as f:
        out = csv.writer(f)
        out.writerow(('case','ticks_including_zero','exact_cars','total_cars','exact_p1','exact_p2',
                      'first_difference_p1','first_difference_p2','first_dz_over_6400_players'))
        for name in CASES:
            race = Race(base,name,movie)
            eq = (race.am==race.ng).all(axis=2)
            def first(mask):
                return np.flatnonzero(mask)[0] if mask.any() else ''
            dz = np.abs(race.am[:,:race.players,0]-race.ng[:,:race.players,0])
            out.writerow((name,len(eq),eq.sum(),eq.size,eq[:,0].sum(),
                          eq[:,1].sum() if race.players==2 else '', first(~eq[:,0]),
                          first(~eq[:,1]) if race.players==2 else '',first((dz>6400).any(axis=1))))
            print(name,eq.sum(),eq.size)

    (REF/'comparison.tmp').replace(REF/'comparison.csv')

if __name__ == '__main__':
    import sys
    audit(sys.argv[1],'--movie' in sys.argv)
