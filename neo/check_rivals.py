"""Independent behavioural model for studying a captured Amiga grid."""
import csv
with open('mesures/rivaux.csv') as f:
    rows = list(csv.reader(f))[1:]
def capture(t):
    return [list(map(int,r[2:])) for r in rows[t*19:t*19+19]]
cars=capture(0)
exchanges=0
for t in range(1,61):
    for i,(z,x,v,bias,dx) in enumerate(cars):
        goal=3840+bias
        v=min(goal,v+1+(goal-v)//128)
        if x>=160:
            dx,x=-abs(dx),x-4
        elif x< -160:
            dx,x=abs(dx),x+4
        else:
            x+=dx
        z+=v
        if i and z>cars[i-1][0]-16384:
            z=cars[i-1][0]-16384
            if t<60:
                exchanges+=1
            prev=cars[i-1][2:]
            cars[i-1][2:]=[v,bias,dx]
            v,bias,dx=prev
        cars[i]=[z,x,v,bias,dx]
    if t<60:
        assert cars==capture(t),t
    else:
        assert cars[:-1]==capture(t)[:-1]
        print('First player contact at tick 60',cars[-1],capture(t)[-1])
print('59 x 19 rival states matched before contact, exchanges',exchanges)
