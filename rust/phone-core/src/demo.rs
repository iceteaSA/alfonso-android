//! What is different in a core that shows a demo: nothing of it leaves the app, and nothing is asked of Android.
//!
//! Its computers come from another driver, and no page knows of it. What stands here is what no driver can do: answering the
//! questions to Android, and refusing what would make a real phone of it.

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};

use phone_approval::{Checked, NoCheck};
use phone_feature::AndroidEnd;
use phone_join::AndroidAnswer;
use phone_store::Zeroizing;

use crate::clock::Time;
use crate::kotlin::{Answer, ApprovalKeyIs, Ask, Kind};

/// The word for a command that has no meaning in a demo.
pub(crate) const NOT_IN_THE_DEMO: &str = "not_in_the_demo";

/// The keys of a demo's files. They're only in memory, so with the end of the process nobody can open those files any more, and
/// Android's Keystore never hears of them.
///
/// Whoever has a demo keeps one of these for as long as it lasts: after a panic, the next core needs the same keys.
#[derive(Clone, Default)]
pub struct DemoKeys(Arc<Mutex<Kept>>);

#[derive(Default)]
struct Kept {
    last: u64,
    /// By the name that stands on the storage in the place of a wrapped key.
    keys: HashMap<Vec<u8>, Zeroizing<Vec<u8>>>,
}

/// Without the keys.
impl fmt::Debug for DemoKeys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DemoKeys(..)")
    }
}

impl DemoKeys {
    /// Answers in the place of Android.
    pub(crate) fn answers(&self, ask: Ask, now: Time) -> Answer {
        match ask {
            Ask::WrapKey(key) => {
                let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
                kept.last += 1;
                // With the time in it, the files of an earlier process never name a key of this one.
                let name = format!("demo key {} of {}", kept.last, now.real).into_bytes();
                kept.keys.insert(name.clone(), key);
                Answer::Key(name.into())
            }
            Ask::UnwrapKeys(name) => {
                let kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
                kept.keys
                    .get(&name)
                    .map_or(Answer::Gone, |key| Answer::Key(key.clone()))
            }
            // An approval in a demo needs no check. A real one for something invented would teach the wrong thing.
            Ask::Check { .. } | Ask::CheckFor(_) | Ask::CheckAdding(_) | Ask::CheckToRun(_) => {
                Answer::Checked(Checked::NotPossible(NoCheck::Other))
            }
            Ask::SignIn(_) => Answer::SignIn(AndroidAnswer::NotAvailable),
            Ask::LookAtApprovalKey(_) => Answer::ApprovalKey(ApprovalKeyIs::Missing),
            Ask::DeleteKey(_) => Answer::Deleted,
            // There's no passkey for something invented, and no file of it that anybody should keep.
            Ask::ForAFeature(_) => Answer::ForAFeature(AndroidEnd::Cancelled),
            Ask::MakeSmaller(_) => Answer::Smaller(None),
            Ask::NewProofKey { .. }
            | Ask::Sign { .. }
            | Ask::ApprovalKey { .. }
            | Ask::SignApproval { .. }
            | Ask::TapKey { .. }
            | Ask::SignByTap { .. } => Answer::Failed,
        }
    }
}

/// Whether a command belongs to the phone's own account or its pairings. In a demo there's nothing real behind either, and
/// signing in or pairing from there would mix it with the real app.
pub(crate) fn is_about_the_account(kind: &Kind) -> bool {
    matches!(
        kind,
        Kind::Joining(_)
            | Kind::Leave(_)
            | Kind::RemovePhone(_)
            | Kind::Unpair(_)
            | Kind::Removing(_)
            | Kind::Adding(_)
            | Kind::Account(_)
    )
}
