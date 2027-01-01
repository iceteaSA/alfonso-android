//! The question before the first call with a provider: the person has to know to whom their voice goes, and has to say yes to that.
//!
//! The computer chooses a route first, for every call. Until it's certain that the person has agreed to where that one leads, the route
//! request is all that leaves: it does not name the Fonso, and Android does not prepare media for the call. After the yes the route is
//! looked at once more, because the computer's setting can have changed below the question.
//!
//! A question belongs to one tap on the phone, by the number of that call, and to the provider that it names. It's used up by its first
//! answer. Whatever changes below it takes it away without an answer: the session with the computer ends, the Fonso moves, the app goes
//! to the back, the phone leaves its account. A question lives in memory only, so no later core can go on with it.
//!
//! The yes counts for this phone and its account, for one company, and for the text that was read. Each has a line of its own in
//! `sent.db`, which begins anew when the phone leaves its account. Whether the microphone is allowed is Android's own question and says
//! nothing about this one.

use phone_store::KeptOfFeature;
use phone_views::FonsoId;

use super::{CallConsent, Calling, Event};

/// Under which name the yes is kept. No feature of the app has it.
const CALLS: &str = "calls";

/// A key is this and the name of the company, as the person has read it. Builds that asked about all providers at once have kept their yes
/// under another key, and nobody looks at that one any more.
const AGREED_TO: &str = "voice-agreed-to:";

/// The text that was read. **A change of what it says needs another number here,** and then everybody is asked again.
const TEXT: &[u8] = b"3";

/// The yes to this company, as it's kept.
pub(super) fn kept(provider: &str) -> KeptOfFeature {
    KeptOfFeature {
        feature: CALLS.to_owned(),
        key: format!("{AGREED_TO}{provider}"),
        computer: None,
        value: TEXT.to_vec(),
    }
}

/// The companies to which the person has agreed. Anything else that stands there is no yes.
pub(crate) fn agreed(all: &[KeptOfFeature]) -> Vec<String> {
    let names = all.iter().filter_map(|its| {
        let name = its.key.strip_prefix(AGREED_TO)?;
        (*its == kept(name)).then(|| name.to_owned())
    });
    names.collect()
}

/// See the head of this module.
#[derive(Default)]
pub(super) struct Consent {
    /// What was selected on the phone, even when the call was placed from the list of Fonsos.
    pub(super) chosen: Option<FonsoId>,
}

impl Calling {
    /// Whether the person has agreed to any provider. Then a call that begins is one, and not only a look at where it would go.
    pub fn has_consent(&self) -> bool {
        self.calls.has_agreed()
    }

    /// The question that stands on the screen.
    pub fn question(&self) -> Option<CallConsent> {
        let notice = self.calls.needs_consent()?;
        let with = self.with.as_ref();
        let (_, fonso, _) = with.filter(|(number, ..)| *number == notice.call)?;
        Some(CallConsent {
            call: notice.call.into(),
            fonso: fonso.clone(),
            provider: notice.provider,
            gets_updates: notice.gets_updates,
        })
    }

    /// The route lookup and its question both belong to the same attempt, on one computer.
    pub(super) fn selecting(&self) -> Option<(&FonsoId, u32)> {
        let (call, on) = self.calls.selecting()?;
        let (_, fonso, _) = self.with.as_ref().filter(|(number, ..)| *number == call)?;
        Some((fonso, on.0))
    }

    pub fn discards_selection(&mut self) {
        if let Some((call, _)) = self.calls.selecting() {
            self.tell(Event::DiscardSelection(call));
        }
    }

    /// The storage has the yes. One that is only being written, or that couldn't be written, counts for its own call and no other.
    pub fn consent_was_kept(&mut self, provider: String) {
        self.tell(Event::Agreed(provider));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_yes_to_the_text_of_today_counts_and_only_for_its_company() {
        assert_eq!(kept("OpenAI").key, "voice-agreed-to:OpenAI");
        assert_eq!(kept("OpenAI").value, b"3");
        assert!(agreed(&[]).is_empty());
        assert_eq!(agreed(&[kept("OpenAI")]), ["OpenAI"]);
        assert_eq!(
            agreed(&[kept("Google"), kept("OpenAI")]),
            ["Google", "OpenAI"]
        );
        let other = |change: fn(&mut KeptOfFeature)| {
            let mut its = kept("OpenAI");
            change(&mut its);
            its
        };
        let others = [
            other(|its| its.value = b"2".to_vec()),
            other(|its| its.value = b"".to_vec()),
            other(|its| its.value = b"3: openai".to_vec()),
            other(|its| its.value = b"\xff\xfe".to_vec()),
            other(|its| its.feature = "rooms".to_owned()),
            other(|its| its.key = "OpenAI".to_owned()),
            // As earlier builds have kept it.
            other(|its| {
                its.key = "voice-providers-agreed".to_owned();
                its.value = b"2: openai google".to_vec();
            }),
        ];
        for other in others {
            assert!(agreed(std::slice::from_ref(&other)).is_empty(), "{other:?}");
        }
    }
}
