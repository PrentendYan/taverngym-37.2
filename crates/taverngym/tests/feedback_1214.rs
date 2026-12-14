//! User 12-14: Timewarped Clan Trainer and Timewarped Morchie have no minion type (neutral).

mod common;
use common::*;

#[test]
fn clan_trainer_and_morchie_are_neutral() {
    for id in ["PREVIEW_110", "PREVIEW_110_G", "PREVIEW_118", "PREVIEW_118_G"] {
        assert!(db().get(cid(id)).races.is_none(), "{id} has no minion type");
    }
}
