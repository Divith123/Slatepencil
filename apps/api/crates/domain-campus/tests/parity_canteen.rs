//! A/B parity: the canteen's rules against `packages/shared/src/canteen`, which
//! `parity/gen/canteen.ts` ran on 200 seeded inputs each (edges included).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use domain_campus::canteen::{
    ALLERGENS, Cover, DIETS, DietBlock, DishDiet, OrderLine, Period, PersonDiet, SaleVerdict,
    WalletNow, balance_after, block_sentence, covers_day, decide_sale, delta_fits, describe_block,
    diet_blocks, enrolment_problem, enrolment_state, long_date, order_problem, price_lines,
    tidy_list,
};
use serde_json::{Value, json};

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap().to_owned())
        .collect()
}

fn period(v: &Value) -> Period {
    Period {
        from_day: v["fromDay"].as_str().unwrap().to_owned(),
        to_day: v["toDay"].as_str().unwrap().to_owned(),
    }
}

fn cover(v: &Value) -> Cover {
    Cover {
        enrolment_id: v["enrolmentId"].as_str().unwrap().to_owned(),
        slot: v["slot"].as_str().unwrap().to_owned(),
        from_day: v["fromDay"].as_str().unwrap().to_owned(),
        to_day: v["toDay"].as_str().unwrap().to_owned(),
        weekdays: v["weekdays"].as_i64(),
    }
}

#[test]
fn diets_block_dishes_and_say_why_in_the_same_words() {
    parity_kit::run("canteen_diet_blocks", 0.0, |i| {
        let person = i
            .get("person")
            .filter(|p| !p.is_null())
            .map(|p| PersonDiet {
                allergens: strings(&p["allergens"]),
                diets: strings(&p["diets"]),
            });
        let dish = &i["dish"];
        let dish = DishDiet {
            allergens: strings(&dish["allergens"]),
            diets: strings(&dish["diets"]),
            checked: dish["checked"].as_bool().unwrap(),
        };
        let blocks = diet_blocks(person.as_ref(), &dish);
        let wire: Vec<Value> = blocks
            .iter()
            .map(|b| match b {
                DietBlock::Allergen(a) => json!({"kind": "allergen", "allergen": a}),
                DietBlock::Diet(d) => json!({"kind": "diet", "diet": d}),
                DietBlock::Unchecked => json!({"kind": "unchecked"}),
            })
            .collect();
        json!({
            "blocks": wire,
            "reasons": blocks.iter().map(describe_block).collect::<Vec<_>>(),
            "sentence": block_sentence(i["dishName"].as_str().unwrap(), &blocks),
        })
    })
    .unwrap();
}

#[test]
fn lists_are_tidied_alike() {
    parity_kit::run("canteen_tidy_list", 0.0, |i| {
        let allowed: &[&str] = if i["which"] == "allergens" {
            &ALLERGENS
        } else {
            &DIETS
        };
        json!(tidy_list(allowed, &strings(&i["values"])))
    })
    .unwrap();
}

#[test]
fn movements_fit_and_balances_move_alike() {
    parity_kit::run("canteen_delta_fits", 0.0, |i| {
        json!(delta_fits(
            i["kind"].as_str().unwrap(),
            i["delta"].as_i64().unwrap()
        ))
    })
    .unwrap();
    parity_kit::run("canteen_balance_after", 0.0, |i| {
        json!(balance_after(
            i["balance"].as_i64().unwrap(),
            i["delta"].as_i64().unwrap()
        ))
    })
    .unwrap();
}

#[test]
fn a_wallet_is_judged_alike() {
    parity_kit::run("canteen_decide_sale", 0.0, |i| {
        let w = &i["wallet"];
        let wallet = WalletNow {
            balance: w["balance"].as_i64().unwrap(),
            daily_limit: w["dailyLimit"].as_i64(),
            spent_today: w["spentToday"].as_i64().unwrap(),
        };
        match decide_sale(&wallet, i["total"].as_i64().unwrap()) {
            SaleVerdict::Ok => json!({"ok": true}),
            SaleVerdict::Short { missing } => {
                json!({"ok": false, "reason": "short", "missing": missing})
            }
            SaleVerdict::Limit { left } => json!({"ok": false, "reason": "limit", "left": left}),
        }
    })
    .unwrap();
}

#[test]
fn orders_are_refused_and_priced_alike() {
    parity_kit::run("canteen_order_problem", 0.0, |i| {
        let lines: Vec<(&str, i64)> = i["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| (l["itemId"].as_str().unwrap(), l["qty"].as_i64().unwrap()))
            .collect();
        json!(order_problem(&lines))
    })
    .unwrap();
    parity_kit::run("canteen_price_lines", 0.0, |i| {
        let lines: Vec<OrderLine> = i["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| OrderLine {
                item_id: l["itemId"].as_str().unwrap().to_owned(),
                name: l["name"].as_str().unwrap().to_owned(),
                slot: l["slot"].as_str().unwrap().to_owned(),
                unit_price: l["unitPrice"].as_i64().unwrap(),
                qty: l["qty"].as_i64().unwrap(),
                plan_meal: l["planMeal"].as_bool().unwrap(),
            })
            .collect();
        let covers: Vec<Cover> = i["covers"].as_array().unwrap().iter().map(cover).collect();
        let priced = price_lines(
            &lines,
            &covers,
            i["day"].as_str().unwrap(),
            &strings(&i["usedSlots"]),
        );
        json!({
            "total": priced.total,
            "coveredSlots": priced.covered_slots,
            "lines": priced.lines.iter().map(|l| json!({
                "itemId": l.line.item_id,
                "coveredQty": l.covered_qty,
                "enrolmentId": l.enrolment_id,
                "lineTotal": l.line_total,
            })).collect::<Vec<_>>(),
        })
    })
    .unwrap();
    parity_kit::run("canteen_covers_day", 0.0, |i| {
        json!(covers_day(&cover(&i["cover"]), i["day"].as_str().unwrap()))
    })
    .unwrap();
}

#[test]
fn meal_plans_start_and_stand_alike() {
    parity_kit::run("canteen_enrolment_problem", 0.0, |i| {
        let same: Vec<Period> = i["sameSlot"]
            .as_array()
            .unwrap()
            .iter()
            .map(period)
            .collect();
        json!(enrolment_problem(
            &period(&i["period"]),
            i["today"].as_str().unwrap(),
            &same
        ))
    })
    .unwrap();
    parity_kit::run("canteen_enrolment_state", 0.0, |i| {
        json!(
            enrolment_state(
                &period(&i["period"]),
                i["status"] == "cancelled",
                i["today"].as_str().unwrap()
            )
            .as_str()
        )
    })
    .unwrap();
}

#[test]
fn days_are_written_out_alike() {
    parity_kit::run("canteen_long_date", 0.0, |i| {
        json!(long_date(i["day"].as_str().unwrap()))
    })
    .unwrap();
}
