// The approved Sketchfab camera has a horizontal optical axis. Keep the
// leading edge at line 101 and sample the model at its original aspect ratio.
const fs = require('node:fs'), path = require('node:path')
const {PNG} = require('pngjs')
const root = path.join(__dirname, '..')
const {width, height, data} = PNG.sync.read(fs.readFileSync(path.join(root,'art/bonnet.png')))
if(width !== 960 || height !== 1164) throw Error('unexpected windscreen capture')
const out = Buffer.alloc(320*160)
for(let x=0;x<320;x++){
  let first = true
  for(let y=37;y<160;y++){
    const v = 796 + (y-37)*3
    let r=0, g=0, n=0
    for(let i=0;i<3;i++)for(let j=0;j<2;j++){
      const p=4*((v+j)*960 + x*3+i)
      if(p+3>=data.length || data[p+3]<128)continue
      r+=data[p];g+=data[p+1];n++
    }
    if(n<3)continue
    r/=n; g/=n
    const vent = r < 100 && r < g*2+20
    const ink = first ? 13 : v>1058 ? (r>72 ? 5 : r>47 ? 4 : r>22 ? 3 : r>11 ? 2 : 1) : vent ? (r>42 ? 4 : r>22 ? 2 : 1)
      : r<100 ? 8 : r<166 ? 9 : r<225 ? 10 : g>20 ? 13 : g>9 ? 12 : 11
    out[320*y+x]=ink
    first=false
  }
}
// Give the small enamel badge a legible outline at native resolution.
for (const [j,line] of [[37,'eeeeee'],[38,'effffe'],[39,'0eeee0']])
  for (let k=0;k<6;k++) if(line[k]!=='0')out[320*j+160+k]=parseInt(line[k],16)
fs.writeFileSync(path.join(root,'data/bonnet.idx'),out)
