"""Fresh MVS boot per race. No shared screen captures or save states."""
from concurrent.futures import ThreadPoolExecutor
import os,subprocess,sys
from pathlib import Path
root=Path(sys.argv[1])
root.mkdir(parents=True,exist_ok=True)
def race(job):
    mode,track=job
    args={'solo':[], 'duo':['duo'], 'cockpit':['duo','duo-cockpit']}[mode]
    with (root/f"{mode}{track:02}.log").open("w") as log:
        subprocess.run([sys.executable,"neo/test.py",*args],env=dict(os.environ,LOTUS_TRIAL=str(track)),
                       stdout=log,stderr=subprocess.STDOUT,check=True)
    print(mode,track+1,flush=True)
with ThreadPoolExecutor(int(sys.argv[2])) as pool:
    list(pool.map(race, [(mode,t) for t in range(33) for mode in ("solo","duo","cockpit")]))
