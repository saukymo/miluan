use super::*;

// The game uses the same symbol at multiple levels. Use names rather than
// positions so the catalog can reorder nodes without changing their icons.
pub(super) const SYMBOLS: &[(&str, &[u8])] = &[
    ("初始金钱", include_bytes!("upgrades/starting_gold.svg")),
    ("刷新降价", include_bytes!("upgrades/cheaper_rerolls.svg")),
    (
        "额外限时优惠",
        include_bytes!("upgrades/extra_limited_offer.svg"),
    ),
    ("免费刷新", include_bytes!("upgrades/free_reroll.svg")),
    (
        "额外商店栏位",
        include_bytes!("upgrades/extra_shop_slot.svg"),
    ),
    ("活力", include_bytes!("upgrades/vitality.svg")),
    ("能量", include_bytes!("upgrades/energy.svg")),
    ("强效药剂", include_bytes!("upgrades/potent_potions.svg")),
    ("额外生命", include_bytes!("upgrades/extra_life.svg")),
    (
        "额外最大生命数",
        include_bytes!("upgrades/extra_max_life.svg"),
    ),
    ("属性", include_bytes!("upgrades/attributes.svg")),
    ("全属性", include_bytes!("upgrades/all_attributes.svg")),
    ("初始强化", include_bytes!("upgrades/starting_augment.svg")),
    (
        "初始强化升级",
        include_bytes!("upgrades/starting_augment_upgrade.svg"),
    ),
    ("更大折扣", include_bytes!("upgrades/bigger_discounts.svg")),
    ("强化降价", include_bytes!("upgrades/cheaper_augments.svg")),
    ("生命降价", include_bytes!("upgrades/cheaper_lives.svg")),
    ("更多折扣", include_bytes!("upgrades/more_discounts.svg")),
    ("护身符", include_bytes!("upgrades/lucky_charm.svg")),
    (
        "传奇强化",
        include_bytes!("upgrades/legendary_augments.svg"),
    ),
    ("额外强化", include_bytes!("upgrades/extra_augments.svg")),
    ("魔法抗性", include_bytes!("upgrades/magic_resist.svg")),
    ("迅捷", include_bytes!("upgrades/swiftness.svg")),
    ("战甲", include_bytes!("upgrades/armor.svg")),
    ("闪避", include_bytes!("upgrades/evasion.svg")),
    ("强力迅捷", include_bytes!("upgrades/greater_swiftness.svg")),
    ("攻击伤害", include_bytes!("upgrades/attack_damage.svg")),
    ("攻击速度", include_bytes!("upgrades/attack_speed.svg")),
    ("攻击距离", include_bytes!("upgrades/attack_range.svg")),
    (
        "强力攻击速度",
        include_bytes!("upgrades/greater_attack_speed.svg"),
    ),
    ("吸血", include_bytes!("upgrades/lifesteal.svg")),
    ("施法距离", include_bytes!("upgrades/cast_range.svg")),
    ("技能增强", include_bytes!("upgrades/spell_amp.svg")),
    (
        "冷却时间减少",
        include_bytes!("upgrades/cooldown_reduction.svg"),
    ),
    ("作用范围", include_bytes!("upgrades/aoe.svg")),
    ("技能吸血", include_bytes!("upgrades/spell_lifesteal.svg")),
];

pub(super) fn symbol(name: &str) -> Option<&'static [u8]> {
    SYMBOLS
        .iter()
        .find(|(key, _)| *key == name)
        .map(|(_, data)| *data)
}

// Top to bottom in the client's blessings map, independent of catalog order.
pub(super) const ROWS: [&str; 8] = [
    "强化",
    "相关资源",
    "进攻",
    "技能",
    "生存",
    "商店",
    "折扣",
    "运气",
];

fn gear(node: &Upgrade, diameter: f32, lit: bool, selected: bool) -> Div {
    let face = diameter * 0.84;
    let inset = (diameter - face) * 0.5;
    let (dark, light, ink) = if selected {
        (0x754115, 0xb27a30, 0xfff6d9)
    } else if lit {
        (0x372b25, 0x57402c, 0xffdc9b)
    } else {
        (0x141623, 0x292842, 0xd5cdf9)
    };
    div()
        .relative()
        .flex_none()
        .size(px(diameter))
        .child(
            img("upgrades/cog.png")
                .size_full()
                .opacity(if lit { 1. } else { 0.6 }),
        )
        .child(
            div()
                .absolute()
                .top(px(inset))
                .left(px(inset))
                .size(px(face))
                .rounded_full()
                .border_2()
                .border_color(rgb(if lit { GOLD } else { 0x504856 }))
                .bg(linear_gradient(
                    180.,
                    linear_color_stop(rgb(dark), 0.),
                    linear_color_stop(rgb(light), 1.),
                ))
                .flex()
                .items_center()
                .justify_center()
                .map(|disk| {
                    if symbol(&node.name).is_some() {
                        disk.child(
                            svg()
                                .path(node.name.clone())
                                .size(px(diameter * 0.46))
                                .text_color(rgb(ink)),
                        )
                    } else {
                        disk.child(txt(
                            node.name.chars().next().unwrap_or('?').to_string(),
                            ink,
                            15.,
                        ))
                    }
                }),
        )
}

// A route can only contain a connected prefix. Keep simulation state separate
// from the player's progress and from the countdown's current level.
#[derive(Default)]
pub(super) struct Simulation {
    depths: std::collections::BTreeMap<String, usize>,
    focus: Option<(usize, usize)>,
}

impl Tree {
    fn cost_to(&self, depth: usize) -> u32 {
        self.nodes.iter().take(depth).map(|n| n.cost).sum()
    }
}

impl Simulation {
    fn depth(&self, route: &Tree) -> usize {
        self.depths.get(&route.name).copied().unwrap_or(0)
    }

    pub(super) fn spent(&self, routes: &[Tree]) -> u32 {
        routes.iter().map(|r| r.cost_to(self.depth(r))).sum()
    }

    pub(super) fn bonuses(&self, route: &Tree) -> Vec<String> {
        // Only the connected, paid prefix contributes, even after a rejected click.
        let mut groups: Vec<(&str, Vec<&str>)> = Vec::new();
        for node in route.nodes.iter().take(self.depth(route)) {
            if let Some((_, effects)) = groups.iter_mut().find(|(name, _)| *name == node.name) {
                effects.push(&node.effect);
            } else {
                groups.push((&node.name, vec![&node.effect]));
            }
        }
        groups
            .into_iter()
            .map(|(name, effects)| bonus_text(name, &effects))
            .collect()
    }

    pub(super) fn toggle(&mut self, routes: &[Tree], row: usize, column: usize, limit: u32) {
        let Some(route) = routes.get(row).filter(|r| column < r.nodes.len()) else {
            return;
        };
        self.focus = Some((row, column));
        let depth = self.depth(route);
        let next = if column < depth { column } else { column + 1 };
        let other = self.spent(routes) - route.cost_to(depth);
        if next < depth || other + route.cost_to(next) <= limit {
            self.depths.insert(route.name.clone(), next);
        }
    }
}

// Use the catalog's amounts and keep flat and percentage bonuses separate.
// Effects with multiple quantities or unknown wording retain their full text.
fn bonus_text(name: &str, effects: &[&str]) -> String {
    let original = || {
        effects
            .iter()
            .map(|s| s.trim_end_matches('。'))
            .collect::<Vec<_>>()
            .join("、")
    };
    if name == "初始强化升级" {
        return format!("初始强化稀有度 +{} 级", effects.len());
    }
    let mut total: u64 = 0;
    for effect in effects {
        let mut numbers = effect
            .split(|c: char| !c.is_ascii_digit())
            .filter(|s| !s.is_empty());
        let Some(n) = numbers.next().and_then(|s| s.parse::<u32>().ok()) else {
            return original();
        };
        if numbers.next().is_some() {
            return original();
        }
        total += u64::from(n);
    }
    match name {
        "护身符" => format!("运气 +{total}"),
        "更大折扣" => format!("额外折扣 +{total}%"),
        "强化降价" => format!("强化价格 −{total}%"),
        "生命降价" => format!("生命价格 −{total}%"),
        "刷新降价" => format!("刷新费用 −{total}%"),
        "初始金钱" => format!("初始金钱 +{total}"),
        "免费刷新" => format!("免费刷新 +{total} 次"),
        "额外生命" => format!("开局生命 +{total} 条"),
        "活力" => format!("每级生命上限 +{total}"),
        "能量" => format!("每级魔法上限 +{total}"),
        "强效药剂" => format!("药水效果 +{total}%"),
        "属性" => format!("主属性 +{total}（全才各 +{}）", total / 3),
        "全属性" => format!("全属性 +{total}"),
        "迅捷" => format!("移速 +{total}"),
        "强力迅捷" => format!("移速 +{total}%"),
        "战甲" => format!("护甲 +{total}"),
        "攻击伤害" => format!("攻击力 +{total}"),
        "攻击速度" => format!("攻速 +{total}"),
        "强力攻击速度" => format!("攻速 +{total}%"),
        "攻击距离" => format!("攻击距离 +{total}（近战 +{}）", total / 2),
        "施法距离" | "作用范围" => format!("{name} +{total}"),
        "魔法抗性" | "闪避" | "吸血" | "技能增强" | "冷却时间减少" | "技能吸血" =>
        {
            format!("{name} +{total}%")
        }
        _ => original(),
    }
}

impl Desk {
    fn upgrade_controls(&self, used: u32, limit: u32, narrow: bool, cx: &Context<Self>) -> Div {
        row()
            .flex_none()
            .gap_2()
            .child(bold("齿轮升级", 23.))
            .when(!narrow, |r| r.child(muted("模拟加点")))
            .child(fill())
            .child(muted("点数上限"))
            .child(
                row()
                    .w(px(if narrow { 126. } else { 160. }))
                    .h(px(30.))
                    .child(
                        Slider::new(&self.upgrade_limit)
                            .horizontal()
                            .bg(rgb(TEAL))
                            .text_color(rgb(FG)),
                    ),
            )
            .child(bold(limit.to_string(), 16.).w(px(25.)))
            .child(muted(format!("已用 {used}")).w(px(52.)))
            .child(txt(format!("剩余 {} 点", limit.saturating_sub(used)), GOLD, 16.).w(px(86.)))
            .child(button("重置", Act::ResetUpgrades, false, cx))
    }

    pub fn tree(&self, w: &Window, cx: &Context<Self>) -> Div {
        let routes = &self.db.trees;
        let mut ordered = routes.iter().enumerate().collect::<Vec<_>>();
        ordered.sort_by_key(|(_, r)| {
            ROWS.iter()
                .position(|name| *name == r.name)
                .unwrap_or(ROWS.len())
        });
        let sim = &self.simulation;
        let used = sim.spent(routes);
        let limit = self.upgrade_limit.read(cx).value().start() as u32;
        let remaining = limit.saturating_sub(used);
        let height = f32::from(w.viewport_size().height);
        // Reserve a stable area for the list so adding points never moves a target.
        let panel_height = (height * 0.26).clamp(192., 224.);
        let compact_list = panel_height < 220.;
        let line = px(if compact_list { 17. } else { 20. });
        let step = ((height - 116. - panel_height) / routes.len().max(1) as f32).clamp(49., 86.);
        let mut grid = col().w_full().max_w(px(970.)).gap_0().flex_none();
        let mut bonuses = col()
            .id("active-bonuses")
            .min_h_0()
            .flex_1()
            .overflow_y_scroll()
            .gap(px(if compact_list { 2. } else { 4. }));
        let mut activated = 0;
        let mut needed = 0;
        for (row_index, route) in ordered {
            let depth = sim.depth(route);
            let invested = route.cost_to(depth);
            if depth > 0 {
                activated += depth;
                bonuses = bonuses.child(
                    row()
                        .items_start()
                        .flex_none()
                        .gap_3()
                        .child(
                            txt(route.name.clone(), GOLD, 13.)
                                .line_height(line)
                                .w(px(60.))
                                .flex_none()
                                .font_weight(FontWeight::SEMIBOLD),
                        )
                        .child(
                            row()
                                .flex_1()
                                .min_w_0()
                                .flex_wrap()
                                .gap_x(px(if compact(w) { 10. } else { 16. }))
                                .gap_y_1()
                                .children(sim.bonuses(route).into_iter().map(|bonus| {
                                    txt(bonus, FG, 13.).line_height(line).flex_none()
                                })),
                        ),
                );
            }
            let mut lane = row().gap_0().flex_none().h(px(step)).child(
                txt(
                    route.name.clone(),
                    if depth > 0 { GOLD } else { 0xe0d4c2 },
                    16.,
                )
                .font_weight(FontWeight::SEMIBOLD)
                .w(px(98.))
                .pr_5()
                .text_right()
                .flex_none(),
            );
            let mut cost = 0;
            for (column, node) in route.nodes.iter().enumerate() {
                cost += node.cost;
                let current = sim.focus == Some((row_index, column));
                let lit = column < depth;
                let large = matches!(node.cost, 3 | 6);
                let diameter = (step - 14.).min(60.) * if large { 1. } else { 0.8 };
                if column > 0 {
                    lane = lane.child(div().flex_1().h(px(2.)).bg(rgb(if lit {
                        GOLD
                    } else {
                        0x544e58
                    })));
                }
                let shortage = cost.saturating_sub(invested + remaining);
                let action = if lit {
                    format!("点击退回 {} 点", invested - (cost - node.cost))
                } else if shortage > 0 {
                    format!("还差 {shortage} 点")
                } else {
                    format!("点击投入 {} 点", cost - invested)
                };
                let hint = format!(
                    "{}   ·   {} 点   ·   {action}\n{}",
                    node.name, node.cost, node.effect
                );
                let target = div()
                    .relative()
                    .flex_none()
                    .rounded_full()
                    .child(gear(node, diameter, lit, current && lit))
                    .when(shortage > 0, |d| d.opacity(0.53))
                    .child(
                        txt(node.cost.to_string(), if lit { GOLD } else { FG }, 13.)
                            .absolute()
                            .bottom(px(-10.))
                            .left(px(diameter * 0.5 - 10.))
                            .w(px(20.))
                            .line_height(px(16.))
                            .text_center()
                            .font_weight(FontWeight::SEMIBOLD)
                            .rounded_md()
                            .bg(rgb(BG)),
                    );
                lane = lane.child(tap(target, Act::Upgrade(row_index, column), cx).tooltip(
                    move |w, cx| gpui_component::tooltip::Tooltip::new(hint.clone()).build(w, cx),
                ));
                if current {
                    needed = shortage;
                }
            }
            grid = grid.child(lane);
        }
        let diagram = col().flex_none().items_center().pr_6().pb_3().child(grid);
        let panel = col()
            .flex_1()
            .min_h_0()
            .border_t_1()
            .border_color(rgb(LINE))
            .pt_2()
            .child(
                row()
                    .flex_none()
                    .child(bold("已激活加成", 16.))
                    .child(muted(format!("{activated} 个节点")))
                    .when(needed > 0, |r| {
                        r.child(fill())
                            .child(txt(format!("还差 {needed} 点"), GOLD, 14.))
                    }),
            )
            .child(bonuses);
        col()
            .flex_1()
            .min_h_0()
            .gap_3()
            .child(self.upgrade_controls(used, limit, compact(w), cx))
            .child(diagram)
            .child(panel)
    }
}
