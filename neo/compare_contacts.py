"""Generate a host-only test with and without a post-contact lane change.
The experimental rule is inserted only in target/neo/ab.rs.
Run after neo/build.sh. See neo/README.md for the compilation commands.
"""
from pathlib import Path
src=Path('neo/cart.rs').read_text()
def extract(start,end):
 a=src.index(start)
 return src[a:src.index(end,a)]
code='mod motor; mod body;\nstatic TRACKS:&[u8;8448]=include_bytes!("track.bin");\n'+extract('#[derive(Copy, Clone)]','#[no_mangle]\npub unsafe extern "C" fn ir68_init')+extract('const LINE:', '// Match the road atlas')
init=extract('    let mut side = -41i16;', 'const LINE:')
variant="""
            if !human && extra {
                let path=&mut *core::ptr::addr_of_mut!(PATHS).cast::<ir68_race::Rival>().add(id as usize);
                if (path.lane-q.x).abs()<65 {
                    path.lane=if q.x>0 || (q.x==0 && id&1==0) {-79} else {79};
                    path.goal=path.lane;
                }
            }
"""
assert code.count('p.speed = p.speed.min(q.speed);')==1
code=code.replace('p.speed = p.speed.min(q.speed);','p.speed = p.speed.min(q.speed);'+variant)
code+='\nstatic mut extra:bool=false; unsafe fn start(){ LOTUS.rank=0;'+init
code+="""
fn main(){unsafe{
 for choice in [false,true] {
  extra=choice;
  for n in 1..=2{
   let (mut stuck,mut worst,mut steps,mut slow,mut reverse,mut hits,mut finish,mut trailing,mut overtakes)=(0,0,0,0,0,0,0,0,0);
   let mut unresolved=0;
   for track in 0..33 {
    LOTUS.course=track;LOTUS.players=n;
    start();
    let mut wait=[0;20];
    let mut queue=[0;20];
    let mut same=[0;20];
    let mut leader=[99;20];
    for frame in 0..4300 {
     LOTUS.time=150+frame;
     let prev=LOTUS.cars;
     // Same lane-keeping controller for both versions, with two braking events.
     for i in 0..n {
      let brake=(frame>=184+75*i && frame<200+75*i);
      let lane=if n==1 {-5} else if i==0 {-44} else {44};
      let dx=prev[i as usize].x-lane;
      let k=if brake {32} else if dx>7 {20} else if dx< -7 {24} else {16};
      drive::<false>(i,k,0);
     }
     for i in n..20 {drive::<true>(i,0,0);}
     contacts();
     for i in 0..20 {
      let p=LOTUS.cars[i];
      if p.place>0 {continue;}
      let ai=i>=n as usize;
      if p.z<prev[i].z {reverse+=1;}
      if p.flash==24 {hits+=1;}
      if ai {
       steps+=1;
       if frame>100&&p.speed<50 {slow+=1;}
       if p.z<=prev[i].z {wait[i]+=1;}else{wait[i]=0;}
       if wait[i]==50 {stuck+=1;}
       worst=worst.max(wait[i]);
      }
      let mut qid=99;
      for j in 0..20{
       if i==j {continue;}
       let q=LOTUS.cars[j];
       if q.place>0 {continue;}
       let gap=(q.z-p.z)&8191;
       let dx=p.x-q.x;
       if gap==48 && dx.abs()<65 {qid=j;}
       if ai && j>=n as usize && prev[i].z<=prev[j].z && p.z>q.z {overtakes+=1;}
       if gap<48 {
        let a=if ai {p.steer/2}else{p.steer};
        let b=if j>=n as usize {q.steer/2}else{q.steer};
        let width=if dx<0 {body::clearance(-(gap as i16),b,a,72)} else {body::clearance(gap as i16,a,b,72)};
        if dx.abs()<width {unresolved+=1;}
       }
      }
      if ai && qid!=99 {
       trailing+=1;
       if leader[i]==qid {same[i]+=1;}else{same[i]=1;}
       queue[i]=queue[i].max(same[i]);
      }
      leader[i]=qid;
     }
     if LOTUS.cars[0].place>0 && (n==1||LOTUS.cars[1].place>0) {finish+=1;break;}
    }
    println!("track {} {} {} queue {}",choice,n,track+1,queue.iter().max().unwrap());
   }
   println!("result extra={} players={} finish={} unresolved={} steps={} slow={} stopped1s={} max_stopped={} retreats={} hits={} following={} passes={}",choice,n,finish,unresolved,steps,slow,stuck,worst,reverse,hits,trailing,overtakes);
  }
 }
}}
"""
Path('target/neo/ab.rs').write_text(code)
