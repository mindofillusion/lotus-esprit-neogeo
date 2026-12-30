// Bake indexed pixel art from the 200 Sketchfab renders. See docs/Sketchfab.md.
const fs=require('node:fs'),path=require('node:path')
const {PNG}=require('pngjs')
const root=path.join(__dirname,'..')
const graphics=fs.readFileSync(path.join(root,'data/graphics.bin'))
const cars=graphics.subarray(graphics.readUInt32LE(110*4))
// The straight-on image of each Amiga depth stage.
const sizes=[4,11,16,21,26,30,33,36,39,42,45,48,51,54,57,60,62].map(i=>{
 const p=cars.readUInt32BE(i*4)
 return [cars.readUInt16BE(p),cars.readUInt16BE(p+2)]
})
const logo=['1000111011101010111','1000101001001010100','1000101001001010001','1110111001001110111']
const axles=[],intermediate=[],frames=[],unique=new Set()
function render(data,box,pose,high,level,arcade){
 const [x0,y0,x1,y1]=box
 const [size,h]=level<17?sizes[level]:[Math.round((level-17+6)*64/39),level-17+6]
 const angle=pose*Math.PI/90,c=Math.cos(angle),s=Math.sin(angle)
 const pitch=(arcade?arcade.pitch:high?12:3)*Math.PI/180
 // Keep the rear track at the original scale. Side area grows with yaw.
 const native=[64,67,67,70,72]
 const w=arcade?arcade.width:Math.round(size*(Math.abs(pose)<=4?native[Math.abs(pose)]/64:(x1-x0)/326))
 const dx=(x1-x0)/w,dy=(y1-y0)/h
 const buf=Buffer.alloc(6+w*h)
 buf[0]=w;buf[1]=h
 const point=(side,axle,height)=>{
   const z=axle*c+side*s
   const f=2208/(1380-z)
   return [(435+f*(side*c-axle*s)-x0)/dx,(168+f*(z*Math.sin(pitch)+(50-height)*Math.cos(pitch))-y0)/dy]
 }
 if(!arcade&&high&&level===0){
   // Track centres in hundredths of a native pixel, measured from the
   // centre of the bottom edge. Store them once at the reference scale.
   const axle=z=>{
      const [x,y]=point(0,z,0)
      return [Math.round(100*(x-w/2)),Math.round(100*(h-y))]
   }
   axles.push([...axle(123),...axle(-123)])
 }
 for(let k=0;k<2;k++){
   let [x,y]=point(k?74:-74,123,0)
   buf[2+k*2]=Math.round(x);buf[3+k*2]=Math.min(h,Math.round(y))
 }
 const [mid,cy]=point(0,201,65)
 const put=(x,y,k)=>{if(x>=0&&x<w&&y>=0&&y<h)buf[6+y*w+x]=k}
 const get=(x,y)=>x>=0&&x<w&&y>=0&&y<h?buf[6+y*w+x]:0
 // Area sample and classify materials before applying any livery.
 for(let y=0;y<h;y++)for(let x=0;x<w;x++){
  let a=0,red=0,g=0,b=0
  const xa=Math.round(x0+x*dx),xb=Math.round(x0+(x+1)*dx)
  const ya=Math.round(y0+y*dy),yb=Math.round(y0+(y+1)*dy)
  for(let j=ya;j<yb;j++)for(let i=xa;i<xb;i++){
    let p=4*(864*j+i),alpha=data[p+3]
    a+=alpha;red+=data[p]*alpha;g+=data[p+1]*alpha;b+=data[p+2]*alpha
  }
  if(a<105*(xb-xa)*(yb-ya))continue
  red/=a;g/=a;b/=a
  let k
  if(red>g*1.48+12&&red>b*1.4+10){
    k=red<60?1:red<97?10:red<152?11:red<213?12:red<249?13:14
    if(red>215&&g>40)k=15
  }else{
    const lum=(red+2*g+b)/4
    k=lum<35?1:lum<58?2:lum<82?3:lum<119?4:lum<175?5:6
    if(y>h*.55&&k>=3&&k<5&&Math.abs(pose)>=5)k++
    if(y<h*.35&&k>2&&k<6&&((x+y*2)%17)<3)k++
  }
  put(x,y,k)
 }
 // Ink silhouette, hard shoulder highlights, dark window and tyre edges.
 const src=Buffer.from(buf)
 for(let y=0;y<h;y++)for(let x=0;x<w;x++){
   const k=src[6+y*w+x]
   if(!k)continue
   const above=y?src[6+(y-1)*w+x]:0
   if(h>=9&&k>=10){
    if(!above||above<=3)put(x,y,k>=13?15:13)
    else if(!get(x-1,y)||!get(x+1,y)||!get(x,y+1))put(x,y,10)
    else if(k===14&&above===14)put(x,y,13)
   }else if(y>h*.64&&k<=3&&(!get(x-1,y)||!get(x+1,y)||!get(x,y+1)))put(x,y,1)
 }
 // Rear panel projects with the mesh. Keep lens, lettering and brake pixels
 // independent from the body colour, even when the car is only a few dots.
 // Occlusion under the rear axle, fading towards the front wheel.
 if(h>=12){
   const low=Array.from({length:w},(_,x)=>{
     for(let y=h-1;y>=0;y--)if(get(x,y))return y
     return 0
   })
   let l=0,r=w-1
   while(l<w&&low[l]<h*.78)l++
   while(r>0&&low[r]<h*.78)r--
   for(let x=l;x<=r;x++){
     const target=Math.round(h-2-Math.abs(x-mid)*(.035+(high ? .06 : 0)))
     for(let y=low[x]+1;y<target;y++)put(x,y,1)
   }
 }
 if(h<=5){
   for(let x=0;x<w;x++){
    put(x,0,x===0||x===w-1?0:14)
    put(x,h-1,1)
    if(h>1)put(x,h-2,x===0||x===w-1?8:13)
   }
   if(h===1)put(w>>1,0,14)
   if(h>=4)for(let x=1;x<w-1;x++)put(x,1,2)
   return buf
 }
 // The far edge hides the rear panel as the view approaches profile.
 if(Math.abs(pose)>=40)return buf
 const left=point(-74,201,65)[0],right=point(74,201,65)[0]
 const half=Math.max(1,Math.round(h*.078))
 const row=x=>Math.round(cy+(x-mid)*s*(Math.sin(pitch)-.012)/Math.max(.35,c-.146)-.5)
 const start=Math.round(left),end=Math.round(right)
 for(let x=start;x<end;x++){
   const y=row(x)
   const u=Math.abs((x+.5-mid)/(x+.5<mid?mid-left:right-mid))
   if(h>=12){
    put(x,y-half-1,10)
    if(h>=19)put(x,y-half-2,14)
    put(x,y+half+1,14)
    put(x,y+half+2,12)
   }
   for(let t=-half;t<=half;t++){
     let k=1
     if(u>(end-start>=39?Math.max(.39,22/(end-start)):.39)&&u<.98&&t<half&&(t> -half||half===1)){
       k=u>.81?7:u>.61&&u<.71?6:8
       if(t===half-1&&half>1&&k===8)k=9
     }
     if(u<.27&&end-start<39&&Math.abs(t)<half)k=4
     put(x,y+t,k)
   }
 }
 if(end-start>=39){
   for(let y=0;y<4;y++)for(let x=0;x<19;x++)
     if(logo[y][x]==='1')put(Math.round(mid)-10+x,row(mid)+y-2,6)
 }
 if(h<=12){
   for(let k of [-1,1])put(Math.floor(mid+k*(end-start)*.34),row(mid),8)
 }
 return buf
}
function capture(file){
 const raw=fs.readFileSync(path.join(process.argv[2],file))
 const {width,height,data}=PNG.sync.read(raw)
 if(width!==864||height!==336)throw Error(file)
 unique.add(require('node:crypto').createHash('sha256').update(data).digest('hex'))
 let l=864,r=0,t=336,b=0
 for(let y=0;y<336;y++)for(let x=0;x<864;x++)if(data[(y*864+x)*4+3]>127){
   l=Math.min(l,x);r=Math.max(r,x+1);t=Math.min(t,y);b=Math.max(b,y+1)
 }
 if(!l||!t||r>=864||b>=336||l>=r)throw Error('Clipped or empty '+file)
 return {data,box:[l,t,r,b]}
}
for(const high of [false,true])for(let n=0;n<91;n++){
 const side=n<15||n>=76
 const id=n<15?n:n>=76?n-61:n-15
 const file=(side?'side':'se')+(high?12:3)+'p'+id+'.png'
 const {data,box}=capture(file)
 for(let level=0;level<sizes.length;level++)frames.push(render(data,box,n-45,high,level))
 // Traffic advances continuously. Reduce the source at the target height
 // rather than resizing lettering and lens pixels from another sprite.
 if(high&&Math.abs(n-45)<=20)for(let h=6;h<=54;h++)
   intermediate.push(render(data,box,n-45,high,17+h-6))
}
if(unique.size!==182)throw Error('Duplicate camera frames')
frames.push(...intermediate)
function writeBank(file,poses){
 const table=Buffer.alloc(poses.length*4)
 let pos=table.length
 poses.forEach((f,i)=>{table.writeUInt32LE(pos,i*4);pos+=f.length})
 fs.writeFileSync(path.join(root,'data',file),Buffer.concat([table,...poses]))
}
// Match the reference bounding boxes and the rear panel centre at each
// steering step. Read only the original dimensions, never the source pixels.
const plan=require('../art/plan.json').find(p=>p.id==='classic')
// Check each elevation independently. The 3-degree straight pose is
// also captured by the standard traffic series.
const arcade=[]
for(const pitch of [9,3]){
 if(!plan.pitch.includes(pitch))throw Error('Missing Arcade elevation')
 unique.clear()
 arcade.push(...plan.angles.map((angle,i)=>{
  const {data,box}=capture(plan.id+pitch+'p'+i+'.png')
  const offset=cars.readUInt32BE(i*4)
  const width=cars.readUInt16BE(offset)
  if(cars.readUInt16BE(offset+2)!==sizes[0][1])throw Error('Unexpected Arcade height')
  return render(data,box,(90-angle)/2,pitch>3,0,{pitch,width})
 }))
 if(unique.size!==9||plan.angles.length!==9)throw Error('Missing or duplicate Arcade pose')
}
writeBank('rear.idx',frames)
writeBank('arcade.idx',arcade)
fs.writeFileSync(path.join(root,'data/axles.rs'),'[\n'+axles.map(a=>'    ['+a.join(', ')+'],').join('\n')+'\n]\n')
