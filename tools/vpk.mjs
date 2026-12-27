import fs from 'node:fs'
import path from 'node:path'
export const game=process.env.DOTA_GAME || String.raw`D:\Games\Steam\steamapps\common\dota 2 beta\game`
export const dc=path.join(game,"dota_addons/dark_carnival")
export const pak=path.join(game,"dota/pak01")
export function index(prefix=pak) {
 const dir=fs.readFileSync(prefix+'_dir.vpk')
 if(dir.readUInt32LE(0)!==0x55aa1234||dir.readUInt32LE(4)!==2)throw Error('Unsupported VPK header')
 let i=28
 function next(){ const j=dir.indexOf(0,i);if(j<0)throw Error("invalid VPK");const s=dir.toString('utf8',i,j);i=j+1;return s }
 const files=new Map()
 for(let ext;(ext=next());)for(let p;(p=next());)for(let n;(n=next());){
   const file=(p==' '?'':p+'/')+n+'.'+ext
   const pre=dir.readUInt16LE(i+4),num=dir.readUInt16LE(i+6),offset=dir.readUInt32LE(i+8),len=dir.readUInt32LE(i+12)
   i+=18
   const at=i
   files.set(file,()=>{
      const result=Buffer.alloc(pre+len)
      dir.copy(result,0,at,at+pre)
      if(num===0x7fff)dir.copy(result,pre,28+dir.readUInt32LE(8)+offset,28+dir.readUInt32LE(8)+offset+len)
      else if(len){
        const fd=fs.openSync(prefix+'_'+String(num).padStart(3,'0')+'.vpk','r')
        try{ if(fs.readSync(fd,result,pre,len,offset)!==len)throw Error('Short read '+file) }finally{fs.closeSync(fd)}
      }
      return result
   })
   i+=pre
 }
 return files
}
