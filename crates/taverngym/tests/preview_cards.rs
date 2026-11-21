//! Patch-preview cards: every card of tools/overlays/preview.json is in the table, after the
//! frozen registry, with its golden form linked. Card effects get their own tests below.

mod common;
use common::*;
use taverngym::cards::{FROZEN_LEN, db};

fn preview_ids() -> Vec<String> {
    let spec: serde_json::Value =
        serde_json::from_str(include_str!("../../../tools/overlays/preview.json")).unwrap();
    spec["cards"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn preview_cards_are_appended_and_linked() {
    let d = db();
    for id in preview_ids() {
        let c = d.id(&id);
        assert!(c.idx() >= FROZEN_LEN, "{id} inside the frozen registry");
        let card = d.get(c);
        if card.kind == taverngym::cards::CardKind::Minion {
            let g = card
                .golden
                .unwrap_or_else(|| panic!("{id} has no golden form"));
            assert_eq!(d.get(g).normal, Some(c), "{id}_G not linked back");
        }
    }
    let _ = game(1);
}
