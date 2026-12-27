// Normalize numeric tables and Valve tooltips from the public, pre-rendered Chinese reference pages.
// Keep only game facts. No embedded HTML, website scripts, player comments or accounts.
import fs from 'node:fs'
import {load} from 'cheerio'
const cache=process.env.MILUAN_CACHE||'work'
const read=file=>fs.readFileSync(cache+'/'+file,'utf8')
const view=file=>load(read(file))
const norm=s=>s.replace(/\s+/g,' ').trim()
const title=x=>norm(x.clone().children().remove().end().text())
function content(x){
 const c=x.clone()
 c.find('br,small,span.band,dt,dd,li,h3,h4,b,em,p,.badge,.st-mon,.st-shop,.st-pot,.kt,.st-enc,.st-no,.st-gold,.st-cdh,.un-ms span,.un-mw i').each((_,e)=>{c.find(e).before(' ').after(' ')})
 return norm(c.text())
}
const map=(x,f)=>x.toArray().map(e=>f(x.filter((_,el)=>e===el))).filter(Boolean)
const strings=x=>map(x,content)
function aug(x){
 return map(x.find('.aug'),a=>[...map(a.find('.ar'),r=>content(r.find('.al'))+'  '+norm(r.find('.av').text())),...strings(a.find('.xlp>div'))].join('\n'))
}
function fields(x){
 return map(x.children('.dt-sec,.notes,.lore'),s=>{
  if(s.is('.cost-row'))return [['.cd','冷却'],['.mc','魔耗'],['.hp','生命消耗']].flatMap(([k,v])=>s.find(k).length?[v+' '+s.find(k).text()]:[]).join('  ·  ')||content(s)
  if(s.find('.vl,.sl').length)return strings(s.find('.vl,.sl')).join('    ')
  if(s.is('.lore'))return '背景  ·  '+content(s)
  return content(s)
 })
}
const hero={},items={}
let count=0
for(const file of fs.readdirSync(cache+'/snap')){
 if(!/^(hero|item)_/.test(file))continue
 const $=view('snap/'+file)
 let key=file.replaceAll('-','_')
 if(key.startsWith('hero_')){
  const x=$('.idrow'),type=norm(x.find('.sub').text()).match(/(全才|力量|敏捷|智力)\s*·\s*.+/)?.[0]
  const skills=map($('.dt.abil'),a=>{
   const name=title(a.find('.dt-name')),en=norm(a.find('.dt-name small').text()),tags=strings(a.find('.dt-tags .badge')).join(' · ')
   const augments=aug(a);count+=augments.length
   return {name,en,tags,lines:fields(a),augments}
  })
  if(!type||!skills.length)throw Error('Hero format: '+key)
  const base=[strings($('.hero-trio>div')).join('     '),[content($('.hero-vitals')),...strings($('.hero-combat>div'))].join('    ')]
  hero[key.slice(5)]={type,unlock:content(x.find('.hero-level .badge')).replace('需剧情','第二幕第二章'),base,skills}
 }else{
  const x=$('article.dt').first()
  if(!x.length)throw Error('Item page '+key)
  const more=strings($('.sec:has(.sclegend) p.sub'))
  const slots=parseInt($('.holes').first().text())||0
  const label=title(x.find('.dt-name'))
  const cost=Number(x.find('.cost').first().text().replaceAll(',',''))||0
  items[key]={label,slots,cost,lines:[...fields(x),...more],augments:aug($('.drawer-page'))}
 }
}
const pages=[]
function page(group,name,lines,level=0){pages.push({group,name,lines:lines.filter(Boolean),level})}
for(let d of [1,2,3,4,5,6]){
 const u=JSON.parse(read('refs/units'+d+'.json'))
 if(!u.d.startsWith('N'+d+' '))throw Error(u.d)
 for(const [name,html] of u.bosses){
  const $=load(html)
  page('首领',name,[content($('.un-bn')),strings($('.kt')).join('   '),...strings($('.un-notes li:not(.un-fx)')),...strings($('.un-ab'))],d)
 }
 const $=load(u.monsters)
 $('.un-act').each((i,e)=>page('怪物','第'+(i+1)+'幕',strings($(e).find('.un-mc')),d))
}
for(const lane of ['clown','frog','cosmic']){
 const $=view('refs/route'+lane)
 $('.st-col').each((_,e)=>{
  const x=$(e),name=x.find('h3').first().text()+'  ·  '+x.find('.st-lb.on b').text()
  page('路线',name,map(x.children('.st-cd'),a=>content(a)+(a.next().is('.st-bk2')?'\n'+content(a.next()):'')),5)
 })
 if(lane==='clown')page('路线','法师之巅',strings($('.k-secret')),5)
}
{
 const $=view('refs/s5npc')
 $('.st-npc').each((_,el)=>{
 const e=$(el)
 page('任务与奇遇',e.find('h4 b').first().text(),[content(e.find('h4 .badge')),...strings(e.find('li')), ...strings(e.find('p:not(.st-say,.st-tip)'))],5)
 })
}
{
 const $=view('refs/s5tools')
 $('.st-tool').each((_,el)=>page('强化工具',title($(el).find('h4'))||content($(el).find('h4')),[content($(el).find('h4')),content($(el).find('p'))]))
}
const $=view('refs/upgrades')
const trees=map($('.cat'),a=>({name:a.find('h3').text(),lines:strings(a.find('li'))}))
const g=view('refs/general')
const general=map(g('.ag.one'),a=>content(a.children('div'))+'    '+a.find('.av').text())
console.log({heroes:Object.keys(hero).length,items:Object.keys(items).length,skills:Object.values(hero).flatMap(x=>x.skills).length,augments:count,trees:trees.length,pages:pages.length,general})
if(count<569||Object.keys(items).length<369||trees.length!==8||general.length!==5)throw Error('Reference incomplete')
const date=read('refs/heroes').match(/数据更新于[^0-9]*(\d{4}-\d{2}-\d{2})/)?.[1]
if(!date)throw Error('Missing reference date')
fs.writeFileSync(cache+'/facts.json',JSON.stringify({date,hero,items,pages,trees,general}))
