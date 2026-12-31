"""Standalone listening page. Run after engine_demo.py with the same output directory."""
from pathlib import Path
import base64,csv,re,json,sys
d=Path(sys.argv[1])
data=[]
for mode in ['solo','duo']:
 rows=csv.DictReader(open('target/neo/motor-'+mode+'.csv'))
 for r in rows:
  r={k:int(v)for k,v in r.items()}
  if r['page']!=1 or r['pause']:
   data.append([]);continue
  a=[]
  for i in range(1,2 if mode=='solo' else 3):
   v=r['speed'+str(i)];key=r['key'+str(i)]
   gear=sum(v>=z for z in [66,104,142,180])
   gas=key&48==16
   target=2720 if gas and r['time']<150 else max(1080,round(7000*v/[70,115,170,228,287][gear]))
   if gas and v<27:target=max(target,1700+37*v)
   a.append([v,gear+1,target,gas])
  data.append(a)
curve=[list(map(int,p)) for p in re.findall(r'\((\d+), (\d+)\),',Path('neo/motor.rs').read_text().split('const CURVE:',1)[1].split('];',1)[0])]
assert len(curve)==15
page="""<!doctype html><html lang="fr"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>Lotus | Écoute du moteur</title>
<style>
*{box-sizing:border-box}body{margin:0 auto;padding:24px;max-width:1020px;background:#0a121b;color:#eff4ef;font:16px/1.5 system-ui}h1{font-size:clamp(23px,4vw,36px);margin:7px 0 16px;line-height:1.15}
small,label{font:600 13px monospace;letter-spacing:1px;color:#90b1c9}audio{width:100%;margin:12px 0}button{background:#1b2b3c;color:#ecf0f3;border:1px solid #49566b;font-size:15px;padding:8px 13px;border-radius:6px;cursor:pointer;margin:4px 5px 4px 0}button:hover,button[aria-pressed=true]{color:#10202a;background:#ffca66}section{display:flex;align-items:center;gap:12px;flex-wrap:wrap;margin:15px 0}b{font:600 16px monospace}span{font-size:15px}p{color:#b4cad8;font-size:14px}canvas{width:100%;height:315px;background:#111f2e;border-radius:10px;}#unit{flex:1}
</style>
<small>NEO GEO  /  YM2610  /  0.8.19</small>
<h1>Lotus Esprit Turbo SE <span style="color:#ffca66">1990</span></h1>
<audio id="clip" controls preload="auto" src="data:audio/wav;base64,AUD"></audio>
<div id="marks"></div>
<section><label>RÉGIME CIBLE</label><b id="unit"></b><button id="player" hidden>Suivre J2</button></section>
<canvas id="graph"></canvas>
<section><b style="color:#ffb34e">Couple · Nm</b><b style="color:#61dbe5">Puissance · kW</b><span id="load"></span></section>
<p>Les boutons lancent l’écoute juste avant la manœuvre. Les courbes indiquent le couple et la puissance disponibles à pleine charge, estimés d’après le graphique ProfessCars fourni. Le repère suit le régime cible calculé à partir de la vitesse et du rapport. En relâchant l’accélérateur, on entend la pression retomber. En duo, écoute J1 à gauche et J2 à droite.</p>
<p>Capture Geolith du son produit par la ROM. La séquence passe en duo à 17,66 s. Le sélecteur change le pilote suivi sur le graphique et laisse les deux canaux stéréo actifs.</p>
<script>
const frames=FRAMES,curve=CURVE,el=id=>document.getElementById(id),a=el('clip'),g=el('graph'),c=g.getContext('2d'),sel=el('player');
let which=0;sel.onclick=()=>{which=1-which;draw()};
const cues=[[.23,'Démarrage'],[1.4,'Coup de gaz'],[3.18,'Montée en régime'],[11.54,'Lever de pied'],[15.60,'Freinage'],[29.82,'Duo'],[45.42,'J1 au freinage'],[48.46,'J2 au freinage']];
for(let [s,title] of cues){let b=document.createElement('button');b.textContent=title;b.onclick=()=>{a.currentTime=s;a.play()};el('marks').appendChild(b)}
function draw(){
 const t=a.currentTime,row=frames[Math.floor(t*15625/264)]||[],n=row.length==2?which:0;
 const W=g.clientWidth,H=g.clientHeight,r=devicePixelRatio;
 if(g.width!=Math.round(W*r)||g.height!=Math.round(H*r)){g.width=Math.round(W*r);g.height=Math.round(H*r)}
 c.setTransform(r,0,0,r,0,0);c.clearRect(0,0,W,H);c.font='13px monospace';
 const X=x=>44+(x-1000)*(W-88)/6000,Y=y=>H-36-y*(H-65)/400;
 function line(pts,col,width){c.beginPath();for(let [x,y] of pts)c.lineTo(x,y);c.lineWidth=width;c.strokeStyle=col;c.stroke()}
 for(let v=0;v<=400;v+=100){line([[44,Y(v)],[W-44,Y(v)]],'#2e4255',1);c.textAlign='right';c.fillStyle='#ffb34e';c.fillText(v,36,Y(v)+4);c.textAlign='left';c.fillStyle='#61dbe5';c.fillText(v/2,W-36,Y(v)+4)}
 for(let q=1000;q<=7000;q+=W<540?2000:1000){c.textAlign='center';c.fillStyle='#b8cad9';c.fillText(q,X(q),H-12)}
 for(let i=0;i<2;i++)line(curve.map(([x,m])=>[X(x),Y(i?2*x*m/9550:m)]),i?'#61dbe5':'#ffb34e',3);
 sel.hidden=row.length!=2;sel.textContent='Suivre J'+(2-which);
 if(row.length){
 const [v,z,rpm,gas]=row[n];let idx=curve.findIndex(p=>p[0]>=rpm),[x1,m1]=curve[idx-1],[x2,m2]=curve[idx],m=m1+(m2-m1)*(rpm-x1)/(x2-x1);
 const x=X(rpm);line([[x,24],[x,H-36]],'#f5faf9',1.5);
 for(let y of [Y(m),Y(2*m*rpm/9550)]){c.beginPath();c.arc(x,y,5,0,7);c.fillStyle='#ffffff';c.fill()}
 el('unit').textContent='J'+(n+1)+' · '+v+' km/h · Rapport '+z+' · '+rpm+' tr/min';el('load').textContent=gas?'Accélérateur enfoncé':'Accélérateur relâché'
 }else{el('unit').textContent='Menu ou pause';el('load').textContent=''}
 Array.from(el('marks').children).forEach((b,i)=>b.setAttribute('aria-pressed',t>=cues[i][0]&&(!cues[i+1]||t<cues[i+1][0])));
}
let last=-1;function follow(){const n=Math.floor(a.currentTime*30);if(n!==last){last=n;draw()}if(!a.paused)requestAnimationFrame(follow)}a.onplay=follow;a.onseeked=draw;window.onresize=draw;draw();
</script></html>"""
(d/'Ecoute-Lotus.html').write_text(page.replace('FRAMES',json.dumps(data)).replace('CURVE',json.dumps(curve)).replace('AUD',base64.b64encode((d/'Lotus-0.8.19-YM2610.wav').read_bytes()).decode()),encoding='utf8')
