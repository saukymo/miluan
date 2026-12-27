import {build,heroes,items,ids,cn,aff,images} from './catalog.mjs'
import fs from 'node:fs'
import {promisify} from 'node:util'
import {execFile} from 'node:child_process'
const run=promisify(execFile)
const json=f=>JSON.parse(fs.readFileSync(f,'utf8'))
const ref=json(process.env.MILUAN_FACTS||'data/facts.json'),builds=json('data/builds.json')
const online=process.argv.includes('--online')
async function stats(key){
 if(!online)return json('work/h5/'+key+'.json')
 const path=key==='heroes'?key:'heroes/'+key
 const {stdout}=await run('curl.exe',['-fsSL','--compressed','--max-time','28','--retry','1','https://midwaystats.com/data/levels/5/'+path+'.json'],{windowsHide:true})
 return JSON.parse(stdout)
}
const heroStats=await stats('heroes')
if(!Number.isFinite(Date.parse(heroStats.updated))||!Number.isFinite(Date.parse(heroStats.since)))throw Error('Missing statistics date')
if(heroStats.level!==5||heroStats.heroes.length!==Object.keys(heroes).length)throw Error('N5 overview incomplete')
const rows=heroStats.heroes.slice()
const augmented=new Map(Object.entries(aff).map(([k,v])=>[k.toLowerCase(),v]))
function modName(row){
 const k=row.key.toLowerCase()
 if(cn[k])return cn[k]
 const conf=augmented.get(k)?.AbilityValues
 const ability=Object.keys(conf||{})[0]
 if(!ability)return row.name
 const a=ability.toLowerCase(),name=cn[a]||cn[a.replace(/_dc$/,'')]
 if(!name||typeof conf[ability]!=='object')return row.name
 const labels=Object.keys(conf[ability]).map(x=>{
 const v=x.toLowerCase()
 return ({abilitycooldown:'减冷却',abilitymanacost:'减魔耗',additional_levels:'额外等级',abilitycastrange:'施法距离',abilitychargerestoretime:'充能时间',radius:'范围',duration:'持续时间',damage:'伤害'})[v]||cn[a+'_'+v]||cn[a.replace(/_dc$/,'')+'_'+v]
 })
 const result=labels.filter(x=>x&&!x.includes('$')).join(' / ').replace(/[：:%]/g,'')
 return name+' · '+(result||row.name.split(': ').at(-1))
}
function list(input,type){
 return input.map(r=>{
 const key=type==='gear'?ids[r.item_id]:r.key
 const name=type==='mod'?modName(r):items[key]?.name
 return {id:type==='mod'?'':key,name,runs:r.runs,rate:r.win_rate,pick:r.pick_rate}
 }).filter(x=>x.name&&Number.isFinite(x.rate)&&x.runs>0).sort((a,b)=>b.runs-a.runs)
}
async function worker(){
 while(rows.length){
 const row=rows.shift()
 const k=row.img.split('/').pop().split('.')[0]
 const d=await stats(row.hero_id)
 if(!heroes[k]||d.level!==5||row.hero_id!==d.hero_id||d.updated!==heroStats.updated||d.runs!==row.runs)throw Error('N5 snapshot mismatch '+k)
 const h=heroes[k]
 Object.assign(h,ref.hero[k],{runs:d.runs,rate:d.win_rate,picks:builds.picks[k],usage:[list(d.souvenirs.starting,'sv'),list(d.souvenirs.later,'sv'),list(d.augments.rows,'mod'),list(d.items.final,'gear')]})
 if(h.picks.length!==2||!h.skills.length||h.picks.some(p=>p.level!==5||p.gear.some(g=>!items[g.id])||p.sv.some(id=>!items[id]))||h.usage.some(xs=>xs.length<3))throw Error('Incomplete '+k)
 }
}
await Promise.all([worker(),worker(),worker()])
for(const [id,x] of Object.entries(items)){
 if(x.kind==='scroll'){x.lines=[];x.augments=[];x.slots=0;continue}
 const info=ref.items[id]
 if(!info||info.cost!==x.price)throw Error('Catalog mismatch: '+id)
 Object.assign(x,info)
 if(x.kind==='souvenir'&&x.desc&&!x.desc.includes('〔')&&!x.desc.includes('{')&&x.lines.length===1)x.lines=[x.desc]
}
if(Object.keys(ref.items).length+2!==Object.keys(items).length)throw Error('New item found, check pool')
const needs=(root,part)=>root===part||items[root].routes.flat().some(id=>needs(id,part))
for(const [k,h] of Object.entries(heroes)){
 const pool=[...h.shop,...h.ant]
 for(const plan of h.picks){
  const ids=plan.gear.map(g=>g.id)
  if(ids.length!==6||new Set(ids).size!==6||ids.some(id=>
   !pool.includes(id)||!items[id].routes.length||!items[id].price||
   pool.some(target=>id!==target&&needs(target,id))
  ))throw Error('Invalid final gear for '+k+' #'+plan.post)
 }
 if(!h.name||!h.attribute&& !h.type||!h.usage.every(rows=>rows.every(r=>Number.isFinite(r.pick)&&r.rate>=0&&r.rate<=1)))throw Error('Invalid hero data '+k)
}
images()
const db={build,heroes,items,date:ref.date,hot:builds.date,updated:heroStats.updated,since:heroStats.since,trees:ref.trees,pages:ref.pages,general:ref.general}
const tmp='data/new-'+process.pid+'.json'
fs.writeFileSync(tmp,JSON.stringify(db))
fs.renameSync(tmp,'data/catalog.json')
console.log('OK',build,db.date,db.updated,Object.keys(items).length,Object.keys(heroes).length)
