//! Patch-preview cards (`PREVIEW_<NNN>`, data in `tools/overlays/preview.json`, applied to
//! `data/cards.json` by `tools/preview_cards.py`). Values follow the official reveal text and
//! may change at release. Golden forms use the normal form's script (`me.g()` = 2 when golden).

use super::*;

pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![]
}
