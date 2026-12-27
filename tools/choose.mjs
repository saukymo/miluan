// Rebuild from the reviewed N5 hot-feed snapshot. Pin posts by ID, never by a mutable rank.
// Each entry is [post, role, optional replacements by 1-based inventory slot].
// The original item must be a component, off-pool item or missing slot.
import fs from 'node:fs'
import assert from 'node:assert/strict'
import {load} from 'cheerio'
const source=process.env.MILUAN_POSTS||'work'
const catalog=JSON.parse(fs.readFileSync('data/catalog.json'))
const {heroes,items}=catalog
const picks={
 arc_warden:[[1146,'大哥 · 幽魂连射',{1:'艾莫克之鞋'}],[944,'法系 · 信标炮台',{6:'风之杖'}]],
 axe:[[444,'前排 · 旋翼反击'],[398,'输出 · 图腾螺旋',{6:'巨人之戒'}]],
 bex:[[511,'输出 · 魔物引爆',{4:'永恒遗物',5:'血精石'}],[1042,'辅助 · 护盾续航']],
 crystal_maiden:[[388,'法系 · 极寒领域'],[299,'辅助 · 冰屋保人',{1:'风之杖',2:'极',5:'永恒遗物',6:'阿哈利姆神杖'}]],
 dark_seer:[[221,'输出 · 镜像分身'],[1135,'团队 · 光环清场']],
 dawnbreaker:[[792,'大哥 · 暴击重锤',{2:'正义之斧'}],[306,'前排 · 吸血反击',{3:'守卫之眼'}]],
 dazzle:[[420,'输出 · 虚无投影',{3:'风之杖',4:'阿哈利姆神杖',5:'艾莫克之鞋',6:'欺诈师斗篷'}],[601,'辅助 · 治疗减甲',{6:'代达罗斯之殇'}]],
 gyrocopter:[[532,'法系 · 僚机弹幕',{3:'风之杖'}],[423,'大哥 · 侧翼机枪',{4:'艾莫克之鞋'}]],
 hoodwink:[[654,'大哥 · 连发暴击'],[1113,'游走 · 林间布雷',{5:'飓风长戟'}]],
 invoker:[[823,'法系 · 阳炎轰击',{1:'骑士剑',3:'三叉戟',5:'永恒遗物'}],[743,'辅助 · 灵动增益',{1:'玲珑心'}]],
 keeper_of_the_light:[[979,'输出 · 光波清场'],[781,'团队 · 全图打钱',{4:'极'}]],
 kez:[[297,'大哥 · 飞爪续航',{3:'三叉戟',5:'守卫之眼'}],[577,'大哥 · 蝴蝶暴击']],
 kunkka:[[372,'大哥 · 水刀分裂',{3:'风之杖',4:'守卫之眼'}],[1003,'法系 · 舵轮船阵']],
 largo:[[1008,'前排 · 蛙力重击',{5:'秘术师铠甲'}],[392,'辅助 · 肉盾光环',{3:'欺诈师斗篷'}]],
 legion_commander:[[129,'大哥 · 压倒暴击'],[140,'辅助 · 群体强攻',{3:'瑞斯图尔的奉献',6:'强袭胸甲'}]],
 lina:[[237,'大哥 · 炽魂连射',{4:'蝴蝶'}],[320,'法系 · 神灭连斩',{6:'艾莫克之鞋'}]],
 marci:[[660,'大哥 · 怒拳连打'],[576,'辅助 · 护卫增伤',{4:'鱼叉',5:'阿哈利姆神杖',6:'风之杖'}]],
 mars:[[223,'输出 · 双墙清场',{6:'五锋长剑'}],[400,'辅助 · 战旗治疗',{6:'莫尔迪基安的护足'}]],
 mirana:[[984,'大哥 · 弩炮连射'],[528,'辅助 · 金辉常驻',{4:'三叉戟',5:'风之杖'}]],
 muerta:[[135,'法系 · 唤魂陨星',{1:'锻星炉',6:'艾莫克之鞋'}],[157,'大哥 · 双枪弩炮']],
 oracle:[[863,'输出 · 信标炮台'],[785,'辅助 · 织焰治疗',{6:'秘术师铠甲'}]],
 shredder:[[1012,'输出 · 信标炮台'],[266,'辅助 · 锯链护盾',{2:'希瓦的守护',3:'朱红长袍',5:'秘术师铠甲',6:'极'}]],
 snapfire:[[983,'大哥 · 弩炮铁手'],[261,'团队 · 散射减甲',{4:'怪蛇之息',5:'极'}]],
 sniper:[[1013,'大哥 · 弹射弩炮'],[271,'辅助 · 榴霰清场',{2:'风之杖',3:'法术棱镜',6:'散慧对剑'}]],
 spirit_breaker:[[817,'输出 · 重击单通',{1:'骑士剑'}],[843,'游走 · 冲刺清场']],
 techies:[[1120,'输出 · 连环电击',{2:'风之杖'}],[684,'辅助 · 电击护卫',{3:'冥灵书'}]],
 troll_warlord:[[645,'大哥 · 飞斧连击'],[742,'前排 · 近战飞斧']],
 ursa:[[705,'大哥 · 太刀连击',{4:'鱼叉'}],[343,'前排 · 震地激怒',{6:'雷神之锤'}]],
 venomancer:[[559,'大哥 · 毒刺普攻',{4:'圣斧',6:'欺诈师斗篷'}],[954,'辅助 · 连锁清场',{5:'朱红长袍'}]],
 void_spirit:[[141,'大哥 · 共鸣护盾',{2:'艾莫克之鞋',3:'亲王短刀'}],[560,'输出 · 残焰清场']],
 windrunner:[[686,'大哥 · 旋风扫射'],[440,'辅助 · 全队闪避']]
}
const needs=(id,part)=>id===part||items[id].routes.flat().some(i=>needs(i,part))
const posts=new Set(), output={}
assert.deepEqual(Object.keys(picks).sort(),Object.keys(heroes).sort())
for(const [hero,plans] of Object.entries(picks)){
 const h=heroes[hero], pool=[...h.shop,...h.ant]
 const final=pool.filter(id=>items[id].routes.length&&items[id].price>0&&!pool.some(other=>other!==id&&needs(other,id)))
 const rows=JSON.parse(fs.readFileSync(source+'/popular/'+hero.replaceAll('_','-')+'.json'))
 assert.equal(plans.length,2)
 output[hero]=plans.map(([post,role,targets={}])=>{
  const row=rows.find(r=>r.id===post)
  const $=load(fs.readFileSync(source+'/posts/'+post))
  const meta=$('.pd-main p.sub').text()
  assert(row&&row.h===h.name&&row.n===5&&meta.includes('难度 N5（木偶王）')&&meta.includes('· 通关')&&meta.includes(row.h+' ·')&&!posts.has(post),'Not a verified clear: '+post)
  posts.add(post)
  const key=e=>'item_'+e.attribs.href.slice(6).replaceAll('-','_')
  const slots=$('.pd-main li a[href^="/item/"]').toArray()
  const sv=$('.pd-main p a[href^="/item/"]').toArray().map(key)
  assert(slots.length===row.gear.length&&slots.length<=6&&sv.length&&sv.every(k=>items[k]?.kind==='souvenir'),'Inventory mismatch '+post)
  const gear=Array.from({length:6},(_,i)=>{
    const e=slots[i], original=e?key(e):''
    const target=targets[i+1]
    assert.equal(!!target,!final.includes(original),hero+' '+post+' slot '+(i+1))
    if(!target){
      const mods=$(e).parent().clone().children().remove().end().text().replace(/^：/,'').trim()
      return {id:original,mods}
    }
    const id=final.find(k=>items[k].name===target)
    assert(id,hero+' cannot finish '+target)
    // Never copy a component's affixes to a different item.
    const upgrade=!!original&&needs(id,original)
    const n5=h.usage[3].find(s=>s.id===id)?.runs||0
    assert(upgrade||n5>0,'No N5 evidence for '+post+' '+target)
    return {id,mods:'',basis:upgrade?'upgrade':original?'replace':'fill',original}
  })
  assert.equal(new Set(gear.map(g=>g.id)).size,6,'Duplicate '+post)
  assert.equal(gear.filter(g=>g.basis).length,Object.keys(targets).length)
  return {post,rank:row.rank,level:5,role,gear,sv}
 })
}
const date='2026-12-26'
const plans=Object.values(output).flat(),slots=plans.flatMap(p=>p.gear)
const count=basis=>slots.filter(g=>g.basis===basis).length
console.log({total:plans.length,exact:plans.filter(p=>p.gear.every(g=>!g.basis)).length,
  unchanged:count(undefined),upgrade:count('upgrade'),replace:count('replace'),fill:count('fill')})
for(const [k,v]of Object.entries(output))heroes[k].picks=v
catalog.hot=date
fs.writeFileSync('data/builds.json',JSON.stringify({date,picks:output},null,2)+'\n')
fs.writeFileSync('data/catalog.json',JSON.stringify(catalog))
