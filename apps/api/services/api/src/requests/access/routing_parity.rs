//! A/B parity: who decides, who reads and what each may do against the legacy `request-routing.ts`
//! (`parity/gen/requests.ts`; the legacy conditions are rendered by Drizzle and their values read).

use serde_json::{Value, json};

use crate::extract::access::{Access, SessionUser};
use crate::requests::access::routing::{Scope, abilities_of, decides, oversees};

fn text(i: &Value, name: &str) -> String {
    i[name].as_str().unwrap().to_owned()
}

#[test]
fn the_routing_decides_what_the_legacy_decided() {
    parity_kit::run("requests_routing", 0.0, |i| {
        let access = Access {
            user: SessionUser {
                id: "u".into(),
                name: "U".into(),
            },
            workspace_id: "w1".into(),
            member_id: text(i, "memberId"),
            role: text(i, "role"),
        };
        let kind = text(i, "type");
        let scope = Scope::of(&access);
        let can = abilities_of(
            &access,
            &kind,
            &text(i, "status"),
            i["assigneeId"].as_str(),
            i["raisedBy"].as_str(),
        );
        json!({
            "decides": decides(&access.role, &kind),
            "oversees": oversees(&access.role),
            "decided": scope.decided,
            "readable": scope.readable,
            "waitingTypes": scope.decided,
            "escalatedToo": scope.oversees,
            "can": {"handle": can.handle, "escalate": can.escalate, "withdraw": can.withdraw, "remove": can.remove},
        })
    })
    .unwrap();
}
