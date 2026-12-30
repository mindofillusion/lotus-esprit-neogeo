const fs=require('fs'),{PNG}=require('pngjs')
const png=(name,dir=process.argv[2])=>{
 let p=fs.readFileSync(dir+'/'+name+'.ppm').subarray(-320*224*3)
 const out=new PNG({width:320,height:224})
 for(let i=0;i<320*224;i++){
   p.copy(out.data,4*i,3*i,3*i+3)
   out.data[4*i+3]=255
 }
 const bytes=PNG.sync.write(out)
 if(dir===process.argv[2]&&['view0','view4','pack0','colors','twins'].includes(name))fs.writeFileSync(name+'.png',bytes)
 return 'data:image/png;base64,'+bytes.toString('base64')
}
const images=Object.fromEntries(Object.entries({pose:9,view:5,split:5}).map(([k,n])=>[k,Array.from({length:n},(_,i)=>png(k+i))]))
const comparison=['pack0','twins','view0']
const before=comparison.map(name=>{
 const filename='docs/080-'+name+'.png'
 if(process.argv[3])fs.writeFileSync(filename,Buffer.from(png(name,process.argv[3]).split(',')[1],'base64'))
 return 'data:image/png;base64,'+fs.readFileSync(filename).toString('base64')
})
const after=comparison.map(name=>png(name))
before.unshift('data:image/png;base64,'+fs.readFileSync('docs/089-split4.png').toString('base64'))
after.unshift(images.split[4])
const colors=png('colors')
fs.writeFileSync('Vues.html',`<!doctype html><html lang="fr"><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>Lotus • 1983</title>
<style>body{margin:3vh auto;padding:0 12px;max-width:1280px;font:16px system-ui;background:#10131a;color:#fff4df}b,a{color:#ffbb70}h1{font:italic 800 clamp(26px,5vw,45px) system-ui;margin:6px 0 16px}img{width:100%;image-rendering:pixelated}button{border:none;border-radius:4px;padding:10px;background:#303846;color:white;cursor:pointer;margin:2px}button.on{background:#bd2522}input{width:100%;accent-color:#ed3d31}section{display:grid;grid-template-columns:1fr 1fr;gap:12px}main{max-width:720px;margin:auto}output{float:right}small{display:block;margin:20px auto;color:#bec6cd}@media(max-width:680px){section{grid-template-columns:1fr}}nav{margin:12px 0}section img{margin-top:8px}article{max-width:640px;margin:auto}</style>
<b>THE TRIBUTE　/　0.8.10　/　CIRCUIT 04</b><h1>Lotus Esprit Turbo 1983</h1>
<nav id="compare"><button onclick="compareAt(0)">Arcade en duo</button><button onclick="compareAt(1)">Trafic</button><button onclick="compareAt(2)">Deux joueurs</button><button onclick="compareAt(3)">Vue arrière</button></nav>
<section><div><span id="previous"></span> · Avant<img id="old" alt="Avant"></div><div>0.8.10 · Après<img id="newer" alt="Après"></div></section>
<p id="caption"></p>
<article><h2>Les 20 livrées</h2><img src="${colors}" alt="Les vingt voitures vues de dos"></article>
<main><h2>Explorer les poses et les caméras</h2><nav id="controls"><button onclick="choose('pose')">Angles</button><button onclick="choose('view')">Solo</button><button onclick="choose('split')">Duo</button></nav>
<img id="pic" alt="Capture de course"><input aria-label="Image" id="pos" type="range" oninput="show()"><output id="label"></output><button onclick="step(-1)">◀</button><button onclick="step(1)">▶</button>
<p id="info"></p></main>

<small>Sprites dérivés du modèle <a href="https://sketchfab.com/3d-models/lotus-esprit-turbo-1983-886bcf8ce52f46e3b36115e01319ec44">Lotus Esprit Turbo 1983 par esprit3d.website</a> · <a href="https://creativecommons.org/licenses/by/4.0/">CC BY 4.0</a> · Conversion en pixel art, livrées, ombres et feux de freinage ajoutés.</small>
<script>const before=${JSON.stringify(before)},after=${JSON.stringify(after)}
function compareAt(i){
 document.getElementById('previous').textContent=i===0?'0.8.9':'0.8.0'
 document.getElementById('caption').textContent=i===0?'En haut, la caméra Arcade passe de 9° à 3°. En bas, la vue Poursuite reste identique.':'Même position sur le circuit 04, avec les mêmes voitures.'
 document.getElementById('old').src=before[i];document.getElementById('newer').src=after[i]
 document.querySelectorAll('#compare button').forEach((b,j)=>b.className=i===j?'on':'')
}
compareAt(0)
const frames=${JSON.stringify(images)},modes=['Poursuite','Haute','Capot','Cockpit','Arcade']
let k
function choose(key){
 k=key;pos.max=frames[k].length-1;pos.value=k==='pose'?4:0
 const i=Object.keys(frames).indexOf(k)
 document.querySelectorAll('#controls button').forEach((b,j)=>b.className=i===j?'on':'')
 info.textContent=['Les neuf positions du volant, de −8° à +8°.','F5 change la caméra du pilote 1.','F6 change la caméra du pilote 2.'][i]
 show()
}
function step(n){pos.value=Number(pos.value)+n;show()}
function show(){let i=+pos.value;pic.src=frames[k][i];label.textContent=k==='pose'?(2*i-8)+'°':modes[i]}
choose('pose')</script></html>`)