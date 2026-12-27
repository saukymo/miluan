// Only read from Steam. Work products stay in the application directory.
import fs from 'node:fs'
import path from 'node:path'
import {execFileSync} from 'node:child_process'
import {game,dc,index} from './vpk.mjs'
const pak=index()
const read=f=>fs.readFileSync(path.join(dc,'scripts/npc',f+'.txt'),'utf8')
const text=f=>pak.get(f)().toString('utf8')
const version=()=>+fs.readFileSync(path.join(game,'dota/steam.inf'),'utf8').match(/ClientVersion=(\d+)/)[1]
export const build=version()
fs.mkdirSync('work',{recursive:true})
const viewer=path.resolve('tools/vrf/Source2Viewer-CLI.exe')
const convert=(i,o)=>execFileSync(viewer,['-i',i,'-o',o,'-q','--threads','4'],{windowsHide:true,timeout:90000})
fs.writeFileSync('work/pool.vdata_c',pak.get('scripts/dark_carnival_game_mode_item_pool.vdata_c')())
convert('work/pool.vdata_c','work/pool.vdata')
const pool=fs.readFileSync('work/pool.vdata','utf8')
const heroes={}
for(const [,key,body] of pool.matchAll(/m_sHeroName = "npc_dota_hero_(\w+)"([\s\S]*?)\n\t\}/g)){
 const group=k=>[...((body.match(new RegExp('m_'+k+'\\s*=[^\\[]*\\[([^\\]]*)\\]'))||[])[1]||'').matchAll(/"(item_\w+)"/g)].map(x=>x[1])
 heroes[key]={shop:group('Items'),ant:group('Antiques'),start:group('Souvenirs'),flex:group('FlexSouvenirPool')}
}
const enabled=[...read('herolist').matchAll(/^\s*"npc_dota_hero_(\w+)"\s*"1"/gm)].map(x=>x[1])
if(enabled.length<31||enabled.some(k=>!heroes[k]?.start.length||!heroes[k].ant.length||!heroes[k].shop.length))throw Error('Incomplete hero pools')
function kv(s) {
 const tok=[...s.matchAll(/\/\/[^\n]*|"(?:\\.|[^"\\])*"|[{}]|[^\s"{}]+/g)].map(x=>x[0]).filter(x=>!x.startsWith('//')).map(x=>x.startsWith('"')?x.slice(1,-1):x)
 let i=0
 function parse(){
  const out=Object.create(null)
  while(i<tok.length){
    const k=tok[i++]
    if(k==='}')break
    if(k.startsWith('['))continue
    const v=tok[i++]
    out[k]=v==='{'?parse():v
  }
  return out
 }
 return parse().DOTAAbilities
}
const base=kv(text('scripts/npc/items.txt')),custom=kv(read('npc_items_custom'))
const def={...base,...custom,...kv(read('npc_items_relics'))}
for(const k in custom) if(base[k])def[k]={...base[k],...custom[k]}
const aff={...kv(read('npc_items_affixes')),...kv(read('npc_items_souvenir_affixes'))}
const ids={}
for(const [,k,n] of (text('scripts/npc/npc_ability_ids.txt')+'\n'+read('npc_ability_ids_custom')).matchAll(/^\s*"(item_\w+)"\s*"(\d+)"/gm))ids[n]=k
const locale={}
for(const lang of ['schinese','english']){
 const tokens=locale[lang]={}
 for(const s of [...['items','abilities','dark_carnival_game_mode','dota'].map(k=>text('resource/localization/'+k+'_'+lang+'.txt')),fs.readFileSync(dc+'/resource/addon_'+lang+'.txt','utf8')]){
  for(let [,k,v] of s.matchAll(/^\s*"([^"]+)"\s*"((?:\\.|[^"\\])*)"/gm))
    tokens[k.toLowerCase().replace(/:n$/,'').replace(/^dota_tooltip_ability_/,'')]=v.replace(/\\"/g,'"')
 }
}
const cn=locale.schinese,en=locale.english
const clean=s=>s.replace(/<br\s*\/?>|<\/h1>|\\n/gi,' ').replace(/<[^>]*>/g,'').replace(/\s+/g,' ').trim()
function detail(k,d){
 const vals=Object.fromEntries(Object.entries(d.AbilityValues||{}).map(([key,v])=>[key.toLowerCase(),v.value??v]))
 for(const [a,b] of Object.entries(d))if(typeof b==='string')vals[a.toLowerCase()]=b
 let s=cn[k+'_description']||''
 if(k==='item_dark_carnival_relic_lightning_hands')vals.int_damage_multiplier??=vals.int_damage_pct
 s=s.replace(/%([\w.]+)%/g,(_,key)=>{let v=vals[key.toLowerCase()];return typeof v==='string'?v.trim().replace(/\s+/g,'/'):'〔见游戏〕'}).replace(/%%/g,'%')
 return clean(s)
}
const items={},icons=new Map()
const keys=Object.keys(heroes)
const by=g=>new Set(keys.flatMap(k=>heroes[k][g]))
const anti=by('ant'),shop=by('shop'),souvenirs=new Set([...by('start'),...by('flex')])
const recipes={}
for(const [k,v] of Object.entries(def)) if(v.ItemResult&&v.ItemRequirements&&(v.IsObsolete!=='1'||/^item_recipe_necronomicon(_[23])?$/.test(k))&&v.ItemRecipe==='1'){
 const rows=Object.values(v.ItemRequirements).filter(x=>typeof x==='string'&&x).map(x=>x.replaceAll('*','').split(';').filter(Boolean))
 if(rows.length)recipes[v.ItemResult]={scroll:+v.ItemCost||0,routes:rows}
}
function icon(id,kind,tex){
 for(const t of tex){
  const f='panorama/images/'+kind+'/'+t+'_png.vtex_c'
  if(pak.has(f)){icons.set(id,f);return true}
 }
 return false
}
function add(k){
 if(items[k])return
 const d=def[k]
 if(!d)throw Error('item not found '+k)
 const {routes=[],scroll=0}=recipes[k]||{}
 const id=k.slice(5)
 const special=d.AbilityTextureName?.match(/spellicons\/([\w/]+)\.png/)
 const image=(special&&icon(k,'spellicons',[special[1]]))||icon(k,'items',[k.startsWith('item_recipe_')?'recipe':null,d.AbilityTextureName?.replace(/^item_/,''),id,'dark_carnival_game_mode/'+id,id.replace(/^dc_/,'')].filter(Boolean))
 items[k]={name:cn[k]||en[k]||id,en:en[k]||id,desc:detail(k,d),price:+d.ItemCost||0,scroll,routes,kind:anti.has(k)?'ant':shop.has(k)?'shop':souvenirs.has(k)?'souvenir':'part',image}
 for(const p of routes.flat())add(p)
}
for(const k of [...anti,...shop,...souvenirs,'item_dark_carnival_unwavering_condition','item_dark_carnival_relic_monkeys_paw','item_dark_carnival_relic_riftshadow_crystal'])add(k)
for(const [k,x] of Object.entries(items))if(k.startsWith('item_recipe_'))x.kind='scroll';else if(k.startsWith('item_dark_carnival_relic_')&&!souvenirs.has(k))x.kind='locked'
items.item_dark_carnival_unwavering_condition.kind='event'
// Recompute from all leaves, including intermediate recipe scrolls. Some declared ItemCost values are stale.
function total(k,stack=[]){
 if(stack.includes(k))throw Error('Cyclic recipe '+k)
 const x=items[k]
 if(!x.routes.length)return x.price
 const totals=x.routes.map(row=>x.scroll+row.reduce((sum,id)=>sum+total(id,[...stack,k]),0))
 if(new Set(totals).size>1)throw Error('Price conflict '+k+': '+totals)
 return totals[0]
}
for(const [k,x] of Object.entries(items)){
 x.price=total(k)
 const m=k.match(/^item_(necronomicon|dagon)(?:_(\d))?$/)
 if(m&&k!=='item_necronomicon_4')x.name+=' · '+(m[2]||1)+'级'
 if(x.kind!=='souvenir'){
 const stats=[]
 for(const [key,v] of Object.entries(def[k].AbilityValues||{})){
  let n=v.value??v, label=cn[k+'_'+key.toLowerCase()]
  if(typeof n!=='string'||n==='0'||!label||!label.includes('$'))continue
  let tag=label.split('$')[1]
  let name=cn['dota_ability_variable_'+tag]
  if(name)stats.push(name.replace(/[：:%]/g,'')+' '+n.split(' ').join('/')+(label.includes('%')?'%':''))
 }
 if(stats.length)x.stats=stats.join('   ·   ')
 }
}
for(const [k,h] of Object.entries(heroes)){
 h.name=cn['npc_dota_hero_'+k]||k
 h.en=en['npc_dota_hero_'+k]||k
 h.image=icon(k,'heroes',['npc_dota_hero_'+k])
}
export {heroes,items,aff,cn,en,ids,icons,def,anti,shop,souvenirs,clean,detail}
function augmentIcons(){
 const abilities=new Map()
 for(const [id,name] of Object.entries(en)){
  const key=name.toLowerCase()
  if(!abilities.has(key))abilities.set(key,[])
  abilities.get(key).push(id.replace(/_dc$/,''))
 }
 const textures={muerta_spectral_blast:'muerta_spectral_slug',venomancer_snakekiss:'venomancer_snakebite'}
 for(const [hero,h] of Object.entries(heroes))for(const skill of h.skills){
  if(!skill.augments.length)continue
  const name=skill.en.toLowerCase()
  const id='skill_'+name.match(/[a-z0-9]+/g).join('_')
  const candidates=(abilities.get(name)||[]).filter(k=>k.startsWith(hero+'_')&&!k.endsWith('_ad')).map(k=>textures[k]||k)
  if(!icon(id,'spellicons',candidates))throw Error('Missing skill icon: '+skill.en)
 }
 for(const type of ['item_stat_bonus','item_active_bonus','item_extra_charge','support_adjacent','support_all']){
  if(!icon('augment_'+type,'items',['dark_carnival_game_mode/dark_carnival_affix_'+type]))throw Error('Missing augment icon: '+type)
 }
}
export function images(){
 augmentIcons()
 const scratch=fs.mkdtempSync('work/icons-')
 try{
  for(const [id,f] of icons)if(!fs.existsSync('data/icons/'+id+'.png'))fs.writeFileSync(path.join(scratch,id+'.vtex_c'),pak.get(f)())
  fs.mkdirSync('data/icons',{recursive:true})
  if(fs.readdirSync(scratch).length)convert(scratch,'data/icons')
 }finally{fs.rmSync(scratch,{recursive:true,force:true})}
 if(version()!==build)throw Error('Dota version changed during extraction')
}
