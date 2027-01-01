//! The list as a whole, and each feature in the toy world of `phone-feature`: one file for each.
//! `by_hand` and `answers` have what several of them need.

mod always_allow;
mod answers;
mod artifacts;
mod automation_reviews;
mod automations;
mod budgets;
mod by_hand;
mod catalog;
mod computers;
mod connections;
mod context;
mod folders;
mod hiring;
mod history;
mod journey;
mod list;
mod mail;
mod makeup;
mod makeup_preview;
mod members;
mod notices;
mod panel;
mod profile;
mod programs;
mod project;
mod project_changes;
mod quotas;
mod reach;
mod recovery;
#[allow(dead_code, reason = "only its vaults and its passkeys are needed here")]
#[path = "../../../phone-recovery/tests/behaviour/support.rs"]
mod recovery_vaults;
mod restore;
mod run;
mod secrets;
mod setup;
mod shells;
mod signins;
mod small;
mod threads;
mod verify;

use phone_signed_fakes::computer as records;
