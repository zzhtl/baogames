use super::*;
use crate::game::{islands::session, model::GameKind};
use rand::{SeedableRng, rngs::StdRng};

#[test]
fn all_routes_can_be_cleared_with_normal_inputs() {
    let mut failed = Vec::new();
    let mut paths = std::collections::HashSet::new();
    for level in 1..=36 {
        let mut g = Journey::new(level);
        assert!(paths.insert(g.route.map));
        assert!(g.shrine > 0. && g.loot.iter().any(|l| l.loot == Loot::Chest));
        assert!(g.total > 0 || g.route.quest == Quest::Race);
        // 不购物、不绕路寻宝，土地庙只发基础补给。
        g.gifts = [0, 9];
        let mut s = session(GameKind::Journey, level);
        for _ in 0..3600 {
            g.step(g.play_input(false), &mut s);
            if s.finished {
                break;
            }
        }
        println!(
            "{level:02} {} {} ticks={} hp={} x={:.0} y={:.0} tasks={}/{} {}",
            g.route.name,
            if s.won { "WIN" } else { "FAIL" },
            g.ticks,
            g.hp,
            g.pos.x,
            g.pos.y,
            g.collected,
            g.total,
            s.status
        );
        if !s.won {
            failed.push(level);
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

#[test]
fn all_goods_have_consistent_price_and_single_use_equipment_cannot_be_rebought() {
    let mut rng = StdRng::seed_from_u64(1);
    for (i, &(item, _, _, _)) in shop::GOODS.iter().enumerate() {
        assert_eq!(item as usize, i);
        let mut g = Journey::new(3);
        g.coins = 0;
        g.buy(i, &mut rng);
        assert_eq!((g.coins, g.owned), (0, 0));
        g.coins = 500;
        g.buy(i, &mut rng);
        assert_eq!(g.coins, 500 - g.price(i));
        if i >= 2 {
            assert!(g.has(item));
            let before = g.coins;
            g.buy(i, &mut rng);
            assert_eq!(before, g.coins);
        }
    }
}

#[test]
fn shop_stops_the_clock_and_each_fortune_is_claimed_once() {
    for gift in 0..6 {
        let mut g = Journey::new(5);
        let mut s = session(GameKind::Journey, 5);
        g.gifts = [gift, 8];
        g.shopping = true;
        let initial = g.time_left;
        for _ in 0..100 {
            g.step(default(), &mut s);
        }
        assert_eq!(g.time_left, initial);
        g.shopping = false;
        g.pos = g.loot.iter().find(|l| l.loot == Loot::Chest).unwrap().at - Vec2::Y * 35.;
        g.collect(&mut s.score);
        g.collect(&mut s.score);
        assert!(g.treasure);
        assert_eq!(g.fortunes, 1);
    }
}

#[test]
fn every_treasure_is_reachable_with_each_temple_event() {
    let mut failed = vec![];
    for level in 1..=36 {
        for pair in 0..42 {
            let mut g = Journey::new(level);
            g.gifts = [pair % 6, pair / 6];
            let mut s = session(GameKind::Journey, level);
            let mut rng = StdRng::seed_from_u64(level as u64);
            g.buy(4, &mut rng);
            for _ in 0..3000 {
                g.step(g.play_input(true), &mut s);
                if s.finished {
                    break;
                }
            }
            if !s.won || !g.treasure {
                failed.push((level, pair, g.pos, g.collected, g.total, g.hp));
                break;
            }
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

#[test]
fn healing_and_defensive_treasures_work_once_per_purchase() {
    let mut rng = StdRng::seed_from_u64(31);
    let mut g = Journey::new(1);
    g.coins = 800;
    for item in [Item::Peach, Item::Elixir, Item::Gourd, Item::Shield] {
        g.buy(item as usize, &mut rng);
    }
    assert_eq!((g.hp, g.qi, g.shield), (6, 5, 2));
    let purse = g.coins;
    g.buy(0, &mut rng);
    g.buy(1, &mut rng);
    assert_eq!(g.coins, purse);
    for _ in 0..2 {
        g.hit("hit");
    }
    assert_eq!((g.hp, g.damage), (6, 0));
    for _ in 0..6 {
        g.hit("hit");
    }
    assert_eq!(g.hp, 3);
    for _ in 0..3 {
        g.hit("hit");
    }
    assert_eq!(g.hp, 0);
}

#[test]
fn equipment_changes_attack_range_speed_mana_and_drops() {
    let mut rng = StdRng::seed_from_u64(7);
    let mut g = Journey::new(1);
    g.coins = 2000;
    for item in [
        Item::Staff,
        Item::Bracer,
        Item::Spear,
        Item::Bell,
        Item::Purse,
    ] {
        g.buy(item as usize, &mut rng);
    }
    g.ticks = 1;
    g.frozen = 1;
    g.foes[0].at = Vec2::new(157., GROUND + 34.);
    let before = g.coins;
    let mut score = 0;
    g.combat(
        Controls {
            held: true,
            ..default()
        },
        &mut score,
    );
    assert_eq!(g.coins, before + 60);
    assert_eq!(g.swing, 10);
    assert_eq!(g.qi, 3);
    g.combat(
        Controls {
            direction_pressed: IVec2::Y,
            ..default()
        },
        &mut score,
    );
    assert_eq!((g.qi, g.frozen), (0, 154));
}

#[test]
fn triple_jump_and_fan_and_pearl_protect_in_different_ways() {
    let mut rng = StdRng::seed_from_u64(33);
    let mut g = Journey::new(8);
    g.coins = 1000;
    for item in [Item::Cloud, Item::Boots, Item::Fan, Item::Pearl] {
        g.buy(item as usize, &mut rng);
    }
    for _ in 0..3 {
        g.move_player(Controls {
            secondary: true,
            movement: Vec2::X,
            ..default()
        });
    }
    assert!(g.jumps == 3 && g.pos.x > 15.);
    let mut score = 0;
    for water in [true, false] {
        g.shots.push(Shot {
            pos: g.pos + Vec2::Y * 34.,
            velocity: Vec2::X,
            water,
        });
        g.combat(
            Controls {
                primary: !water,
                ..default()
            },
            &mut score,
        );
        assert_eq!(g.hp, 5);
        assert!(g.shots.is_empty());
    }
}

#[test]
fn unopened_box_grants_only_missing_equipment() {
    let mut rng = StdRng::seed_from_u64(42);
    let mut g = Journey::new(5);
    g.coins = 5000;
    for slot in 2..14 {
        g.buy(slot, &mut rng);
    }
    g.buy(15, &mut rng);
    assert!(g.has(Item::Shield) && g.shield == 2);
    let coins = g.coins;
    g.buy(15, &mut rng);
    assert_eq!(g.coins, coins);
}

#[test]
fn empty_roads_never_complete_before_the_task_and_standing_still_loses_the_race() {
    let mut g = Journey::new(1);
    let mut s = session(GameKind::Journey, 1);
    g.pos.x = g.finish();
    g.step(default(), &mut s);
    assert!(!s.finished);
    let mut race = Journey::new(5);
    let mut s = session(GameKind::Journey, 5);
    for _ in 0..race.time_left {
        race.step(default(), &mut s);
    }
    assert!(s.finished && !s.won);
}
