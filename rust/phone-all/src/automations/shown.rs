//! What a screen gets of the restore reviews: finished sentences, and the facts that the shared rules have decided.
//!
//! The key of a review stays in [`super::reviews`]. A screen gives back only the computer and [`ReviewPage::seen`].

use super::ReviewAction;
use super::reviews::{One, Reviews};
use automation_review::{Card as Pending, Choice, Detail, Notice, Status};
use cause_words::Step;
use phone_automations::{self as rules, AutomationKey, Card};
use phone_feature::causes::{KnownNames, Language, Leads, Trouble};
use phone_feature::{ComputerKey, Facts, FonsoId};
use restore_words::{
    AutomationWords, CauseWords, CountedLink, ReviewButtons, ReviewCardWords, ReviewDetailWords,
    ReviewNoticeWords,
};
use sentences::Sentence;
use std::sync::Arc;

/// The review of one computer after its restore.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewPage {
    /// The computer that was brought back.
    pub computer: ComputerKey,
    /// Goes back with every press. `None` while the computer hasn't answered on this page, and then nothing can be pressed.
    pub seen: Option<u64>,
    /// What became of a choice, or that the review has changed. It can stand without a card.
    pub notice: Option<ReviewNotice>,
    /// The review that waits for a choice.
    pub card: Option<ReviewCard>,
}

/// What a [`ReviewNotice`] is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReviewNoticeKind {
    /// Nobody knows yet what the computer has recorded.
    UnderWay,
    /// The computer has recorded a choice. It can be another one than the person made here.
    Recorded,
    /// The person has to look again.
    Attention,
}

/// One sentence about a review or a choice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewNotice {
    /// What it's about.
    pub kind: ReviewNoticeKind,
    /// The sentence.
    pub text: Sentence,
    /// Why the computer refused the choice.
    pub causes: Vec<Trouble>,
    /// The words of the button for [`ReviewAction::Check`], where that can help.
    pub check_again: Option<Sentence>,
}

/// The card above the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewCard {
    /// Which computer was brought back.
    pub heading: Sentence,
    /// How its automations stand.
    pub intro: Option<Sentence>,
    /// Leads to the automations that can go on, with [`ReviewAction::CanGoOn`].
    pub can_go_on: ReviewLink,
    /// Leads to the reminders, with [`ReviewAction::Reminders`].
    pub reminders: ReviewLink,
    /// Whether the two links lead anywhere now.
    pub can_open: bool,
    /// The choices in their order, the first one the more likely. They stay where they are also while none can be pressed.
    pub buttons: Vec<ReviewButton>,
    /// Whether any of the buttons can be pressed.
    pub can_press: bool,
    /// The button whose choice is on its way.
    pub sending: Option<ReviewAction>,
    /// What the choices mean.
    pub advice: Option<Sentence>,
    /// The page that the person has opened from here last. A replaced review has none.
    pub detail: Option<ReviewDetail>,
}

/// A row that leads to a page of the review.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewLink {
    /// Its words.
    pub label: Sentence,
    /// The count reported by the computer, even when the phone has fewer rows.
    pub count: u32,
}

/// A choice for the whole review.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewButton {
    /// Its words.
    pub label: Sentence,
    /// What a press on it means.
    pub action: ReviewAction,
}

/// A page behind the card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReviewDetail {
    /// The automations that go on if the person switches them back on.
    CanGoOn {
        /// The title of the page.
        title: Sentence,
        /// Why they are off.
        intro: Sentence,
        /// Those that this phone has in its list of the computer.
        rows: Vec<Card>,
        /// What the choice covers beyond the rows this phone can show.
        incomplete: Option<Sentence>,
    },
    /// Reminders that were due before the restore.
    Reminders {
        /// The title of the page.
        title: Sentence,
        /// Why they are listed.
        intro: Sentence,
        /// In the order of the computer. Two that are the same are still two reminders.
        rows: Vec<ReviewReminder>,
        /// A part of them is being read.
        is_reading: bool,
        /// There are more, and [`ReviewAction::MoreReminders`] reads them. After a failed reading, too.
        can_read_more: bool,
        /// Nothing is being read, and some are missing.
        incomplete: Option<Sentence>,
    },
}

/// One reminder, by what the backup says about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewReminder {
    /// Whom it was for, when that is known.
    pub fonso: Option<FonsoId>,
    /// Whom and when. `None` for one that can't be read, which keeps its place.
    pub heading: Option<Sentence>,
    /// Its text.
    pub text: Option<Sentence>,
    /// What the backup says about its run. It never says whether the person got it.
    pub outcome: Sentence,
}

/// An automation that stays off until the review is over. An ordinary Resume isn't offered for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldAutomation {
    /// Which one.
    pub key: AutomationKey,
    /// Why it's off.
    pub label: Sentence,
    /// Why it would stay off even if the others were switched back on.
    pub causes: Vec<Trouble>,
    /// The card of its computer is about the same review. Otherwise the review has to be read first.
    pub is_on_card: bool,
}

/// Cache review pages together with their inputs. An open list of eligible automations
/// also follows changes to the ordinary overview, independently of the review.
#[derive(Debug, Default)]
pub(super) struct Shown {
    facts: Arc<Facts>,
    from: Vec<(AutomationKey, automation_review::Row)>,
    pub(super) reviews: Arc<[ReviewPage]>,
    pub(super) held: Arc<[HeldAutomation]>,
}

impl Shown {
    pub(super) fn update(
        &mut self,
        facts: &Arc<Facts>,
        rules: &rules::Automations,
        reviews: &mut Reviews,
    ) {
        let from = rules.held_for_review();
        let has_changed = reviews.take_changed();
        // The overview can change a card without changing its review or its held status.
        let lists_cards = reviews.by_computer.values().any(lists_cards);
        let is_same = Arc::ptr_eq(&self.facts, facts) && self.from == from;
        if is_same && !has_changed && !lists_cards {
            return;
        }
        let pages = facts.computers.iter().filter_map(|computer| {
            let one = reviews.by_computer.get(&computer.key)?;
            let on = On::new(facts, &computer.key, &computer.name.name);
            let holds = (from.iter()).any(|(key, _)| key.computer == computer.key);
            on.page(one, rules, holds)
        });
        self.reviews = pages.collect();
        let name = |key: &ComputerKey| Some(facts.computer_with_key(key)?.name.name.clone());
        self.held = (from.iter())
            .filter_map(|(key, row)| {
                let name = name(&key.computer)?;
                let on = On::new(facts, &key.computer, &name);
                let words = restore_words::automation_row(row, on.language, on.name, &on.names);
                let one = reviews.by_computer.get(&key.computer);
                Some(HeldAutomation {
                    key: key.clone(),
                    label: words.label?,
                    causes: on.causes(words.causes),
                    is_on_card: one.is_some_and(|one| one.rules.belongs(row)),
                })
            })
            .collect();
        self.facts = facts.clone();
        self.from = from;
    }
}

fn lists_cards(one: &One) -> bool {
    matches!(
        &one.rules.page().status,
        Status::Pending(Pending {
            detail: Some(Detail::CanGoOn),
            ..
        })
    )
}

fn number(count: usize) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}

fn action(choice: Choice) -> ReviewAction {
    match choice {
        Choice::SwitchBackOn => ReviewAction::SwitchBackOn,
        Choice::KeepAllOff => ReviewAction::KeepOff,
    }
}

/// A computer, and what is needed to put something about it into words.
struct On<'a> {
    key: &'a ComputerKey,
    name: &'a str,
    language: Language,
    names: KnownNames<'a>,
}

impl<'a> On<'a> {
    fn new(facts: &'a Facts, key: &'a ComputerKey, name: &'a str) -> Self {
        Self {
            key,
            name,
            language: facts.language,
            names: KnownNames::new(facts, key),
        }
    }

    /// Omit a computer with no review, notice or held rows. Silence is not an all-clear.
    fn page(&self, one: &One, rules: &rules::Automations, holds: bool) -> Option<ReviewPage> {
        let page = one.rules.page();
        let AutomationWords { card, notice } =
            restore_words::automations(page, self.language, self.name, &self.names);
        if card.is_none() && notice.is_none() && !holds {
            return None;
        }
        Some(ReviewPage {
            computer: self.key.clone(),
            seen: one.seen.map(|number| number.0),
            notice: notice
                .zip(page.notice.as_ref())
                .map(|(words, notice)| self.notice(words, notice)),
            card: match (&page.status, card) {
                (Status::Pending(card), Some(words)) => Some(self.card(one, card, words, rules)),
                _ => None,
            },
        })
    }

    fn notice(&self, words: ReviewNoticeWords, notice: &Notice) -> ReviewNotice {
        ReviewNotice {
            kind: match notice {
                Notice::Waiting => ReviewNoticeKind::UnderWay,
                Notice::Confirmed(_) => ReviewNoticeKind::Recorded,
                Notice::Changed
                | Notice::Unknown { .. }
                | Notice::NotSent(_)
                | Notice::Refused { .. } => ReviewNoticeKind::Attention,
            },
            text: words.notice.text,
            causes: self.causes(words.notice.causes),
            check_again: words.check_again,
        }
    }

    fn card(
        &self,
        one: &One,
        card: &Pending,
        words: ReviewCardWords,
        rules: &rules::Automations,
    ) -> ReviewCard {
        let link = |link: CountedLink| ReviewLink {
            label: link.label,
            count: number(link.count),
        };
        let button = |choice: restore_words::ChoiceWords| ReviewButton {
            label: choice.label,
            action: action(choice.choice),
        };
        ReviewCard {
            heading: words.heading,
            intro: words.intro,
            can_go_on: link(words.can_go_on),
            reminders: link(words.reminders),
            can_open: one.may_open(),
            buttons: match words.buttons {
                Some(ReviewButtons::Choices {
                    switch_back_on,
                    keep_all_off,
                }) => vec![button(switch_back_on), button(keep_all_off)],
                Some(ReviewButtons::Done(done)) => vec![button(done)],
                None => Vec::new(),
            },
            can_press: card.can_press,
            sending: card.sending.map(action),
            advice: words.advice,
            detail: words.detail.map(|detail| self.detail(one, detail, rules)),
        }
    }

    fn detail(
        &self,
        one: &One,
        words: ReviewDetailWords,
        rules: &rules::Automations,
    ) -> ReviewDetail {
        match words {
            ReviewDetailWords::CanGoOn {
                title,
                intro,
                count,
            } => {
                let rows: Vec<_> = rules
                    .restore_rows(self.key)
                    .into_iter()
                    .filter(|(_, _, row)| one.rules.can_go_on(row))
                    .map(|(_, card, _)| card)
                    .collect();
                ReviewDetail::CanGoOn {
                    title,
                    intro,
                    incomplete: restore_words::some_not_listed(self.language, rows.len(), count),
                    rows,
                }
            }
            ReviewDetailWords::Reminders(words) => {
                let is_reading = one.is_reading();
                let rows = words.rows.into_iter().map(|row| ReviewReminder {
                    fonso: row.agent_id.as_deref().map(FonsoId::from),
                    heading: row.heading,
                    // The title is the beginning of the note, so only one of them is shown.
                    text: row.note.or(row.title),
                    outcome: row.outcome,
                });
                ReviewDetail::Reminders {
                    title: words.title,
                    intro: words.intro,
                    rows: rows.collect(),
                    is_reading,
                    can_read_more: words.next_offset.is_some() && one.may_open(),
                    incomplete: words.incomplete.filter(|_| !is_reading),
                }
            }
        }
    }

    /// The same as for any other cause on a page, so that a screen draws it in the same way.
    fn causes(&self, words: Vec<CauseWords>) -> Vec<Trouble> {
        let trouble = |cause: CauseWords| Trouble {
            says: cause.text,
            short: None,
            help: cause.advice,
            doubt: None,
            reason: None,
            command: None,
            link: None,
            quotes: Vec::new(),
            step: cause.step.and_then(|step| leads(step.step)),
            can_try_again: false,
            code: None,
            details: None,
            computer: Some(self.key.as_str().to_owned()),
        };
        words.into_iter().map(trouble).collect()
    }
}

/// The steps that lead to another page without knowing more than the step itself.
fn leads(step: Step) -> Option<Leads> {
    match step {
        Step::SignInAgain | Step::OpenSignIns | Step::ReplaceKey | Step::RemoveOneKey => {
            Some(Leads::SignIns { provider: None })
        }
        Step::OpenPermissions => Some(Leads::Permissions),
        Step::OpenComputers => Some(Leads::Computers),
        _ => None,
    }
}
