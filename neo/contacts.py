# Check only completed simulation steps. Some vblanks occur during integration.
import struct,sys,collections
f=open(sys.argv[1],'rb')
seen=collections.Counter()
cases=[]
while data:=f.read(320):
 cars=list(struct.iter_unpack('>Hhhh4H',data))
 for i,p in enumerate(cars):
  if p[7]: continue
  for j,q in enumerate(cars):
   dz=(q[0]-p[0])&8191
   if i==j or dz>=48 or q[7] or (dz==0 and i>j):continue
   dx=p[1]-q[1]
   a=p[3] if i<int(sys.argv[2]) else int(p[3]/2)
   b=q[3] if j<int(sys.argv[2]) else int(q[3]/2)
   l=dx-a+b+((a*dz*43+256)>>9)
   h=dx+3*(a-b)+((b*dz*43+256)>>9)
   taper=(dz+4)>>3
   sign=1 if dx>=0 else -1
   overlap=max(72-taper-l*sign,60+taper-h*sign)
   seen['pairs']+=1
   if overlap>0:
    seen['bad']+=1;cases.append((overlap,seen['frames'],i,j,dz,dx,a,b))
 seen['frames']+=1
print(seen,sorted(cases,reverse=True)[:6])
assert seen['frames'] and seen['pairs'] and not cases
