//! Patch 37.2 package "ret-b": returning minions with changes (37.2 values) that had no script
//! in the 9eb7b47 baseline.
//! Shared helpers: `super::preview` (mission, give_golden, cast_preferring, ...).

#[allow(unused_imports)]
use super::preview::*;
#[allow(unused_imports)]
use super::*;

pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![]
}
