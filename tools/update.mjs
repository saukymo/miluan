// Fetch only public glossary pages. Upgrade local facts after structure and client checks.
import fs from 'node:fs'
import path from 'node:path'
import {promisify} from 'node:util'
import {execFile} from 'node:child_process'
import {setTimeout as delay} from 'node:timers/promises'
const run=promisify(execFile),site='https://miluantujian.com/'
const log=s=>console.log(new Date().toISOString(),s)
const version=s=>s.match(/数据更新于[^0-9]*(\d{4}-\d{2}-\d{2})/)?.[1]
async function get(url){
 const {stdout}=await run('curl.exe',['-fsSL','--compressed','--retry','1','--max-time','25',site+url],{windowsHide:true,maxBuffer:4e6})
 return stdout
}
async function reference(){
 const home=await get('heroes'),date=version(home)
 if(!date)throw Error("No glossary version")
 const old=JSON.parse(fs.readFileSync('data/facts.json'))
 if(date<old.date)throw Error("Older glossary")
 if(date===old.date&&!process.argv.includes('--force'))return
 const cache='work/reference-'+date
 for(const p of ['snap','refs'])fs.mkdirSync(cache+'/'+p,{recursive:true})
 const write=(p,v)=>fs.writeFileSync(cache+'/'+p,v)
 write('refs/heroes',home)
 const menu=[home,await get('items'),await get('souvenirs')].join('\n')
 const pages=new Set(Array.from(menu.matchAll(/href="\/((?:hero|item)\/[\w-]+)"/g),m=>m[1]))
 write('refs/upgrades',await get('upgrades'))
 if(pages.size<400||pages.size>600)throw Error('Unexpected reference index')
 const queue=[...pages]
 async function worker(){
  while(queue.length){
   const p=queue.shift(),file='snap/'+p.replace('/','_')
   if(fs.existsSync(cache+'/'+file)&&!process.argv.includes('--force'))continue
   const html=await get(p)
   if(version(html)!==date||!html.includes('dt-head'))throw Error(p+' version conflict')
   write(file,html)
   await delay(500)
  }
 }
 await Promise.all([worker(),worker()])
 const {chromium}=await import('playwright-core')
 const browser=await chromium.launch({channel:'msedge',headless:true})
 try{
  const page=await browser.newPage()
  await page.route('**/*',r=>r.request().url().startsWith(site)&&!['image','font','media'].includes(r.request().resourceType())?r.continue():r.abort())
  await page.goto(site+'#augments',{waitUntil:'domcontentloaded',timeout:120000})
  await page.click('[data-tab=gen]')
  await page.waitForSelector('.ag.one')
  write('refs/general',await page.content())
  await page.evaluate(()=>location.hash='stages')
  await page.waitForSelector('[data-boss]')
  for(const d of [1,2,3,4,5,6]){
   await page.click('[data-pk=asc]');await page.click('[data-asc="'+(d-1)+'"]')
   await page.waitForTimeout(300)
   const data=await page.evaluate(()=>{
    const bosses=Array.from(document.querySelectorAll('[data-boss]'),b=>{
     document.querySelector('[data-boss="'+b.dataset.boss+'"]').click()
     return [b.querySelector('b').textContent,document.querySelector('.un-bv').outerHTML]
    })
    return {bosses,d:document.querySelector('[data-pk=asc]').textContent,monsters:document.querySelector('.un-mall').outerHTML}
   })
   if(data.bosses.length!==9)throw Error('Boss list incomplete')
   write('refs/units'+d+'.json',JSON.stringify(data))
  }
  await page.click('[data-pk=asc]');await page.click('[data-asc="4"]')
  for(const section of ['npc','route','tools']){
   await page.evaluate(k=>location.hash='stages-'+k,section)
   await page.waitForTimeout(600)
   if(section!=='route'){write('refs/s5'+section,await page.content());continue}
   for(const lane of ['clown','frog','cosmic']){
    await page.evaluate(k=>{for(let i=0;i<3;i++)document.querySelector('[data-act="'+i+'"][data-lane="'+k+'"]').click()},lane)
    await page.waitForTimeout(300)
    write('refs/route'+lane,await page.content())
   }
  }
 }finally{await browser.close()}
 process.env.MILUAN_CACHE=cache
 await import('./facts.mjs')
 const facts=JSON.parse(fs.readFileSync(path.join(cache,'facts.json')))
 if(facts.pages.length<103||facts.date!==date)throw Error('Partial reference update')
 process.env.MILUAN_FACTS=cache+'/facts.json'
}
let failed=false
try{await reference()}catch(e){failed=true;console.error(e)}
await import('./sync.mjs')
if(process.env.MILUAN_FACTS){
 fs.copyFileSync(process.env.MILUAN_FACTS,'data/facts.tmp')
 fs.renameSync('data/facts.tmp','data/facts.json')
 log('Updated reference')
}
if(failed)console.log('REFERENCE_UNCHANGED')
