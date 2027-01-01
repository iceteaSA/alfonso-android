//! Puts the page of the permissions into the person's language. `permission_words` has the sentences and says when each of them holds. Here
//! they only get the places that they have on this app's cards.

use std::sync::Arc;

use permission_words::Reading;
use permission_words::permissions::{
    self as shared, Around, Command, LeftOutSays, Line, NoteSays, Role,
};
use phone_approval::NotHere;
use phone_feature::Facts;
use phone_permissions::{
    Asking, Effect, HolderPage, Kept, Mail, Note, Page, Place, PlaceState, RemovalState, Row, Seen,
    SignedChange, SignedState, StoppedBy,
};
use phone_views::Now;
use sentences::{Of, Piece, Sentence};

use super::endings::with_words;
use crate::permissions::{
    AskingWords, ChoiceWords, ConfirmAllWords, ConfirmWords, HolderPageWords, HolderWords,
    InsteadWords, LeftOutWords, ListWords, PartWords, PermissionLines, PermissionWords,
    PermissionsFound, PermissionsShown, PermissionsWords, ProblemWords, QuestionWords, SheetWords,
    StateWords, StoppedWords, WentBackWords,
};

/// All words of a page, and when the age of the list has other ones, on the steady clock.
///
/// The note that the words say in the place of an empty list goes from the page, so that each one that is left has words of its own.
pub(super) fn of_the_page(
    shown: &mut PermissionsShown,
    asking: Option<&Asking>,
    cannot_sign: Option<&NotHere>,
    facts: &Facts,
    now: Now,
) -> (PermissionsWords, Option<phone_views::Millis>) {
    with_words(facts, now.real, |around| {
        words(shown, asking, cannot_sign, around, now)
    })
}

/// The same without facts, for a test that has made the page itself.
#[doc(hidden)]
pub fn permissions_in_words(
    shown: &mut PermissionsShown,
    asking: Option<&Asking>,
    cannot_sign: Option<&NotHere>,
    around: &Around<'_>,
    now: Now,
) -> PermissionsWords {
    words(shown, asking, cannot_sign, around, now).0
}

fn words(
    shown: &mut PermissionsShown,
    asking: Option<&Asking>,
    cannot_sign: Option<&NotHere>,
    around: &Around<'_>,
    now: Now,
) -> (PermissionsWords, Option<phone_views::Millis>) {
    let app = around.app;
    let language = app.language;
    let said_by_empty = said_by_empty(shown, around);
    let (mut list, mut holder, mut changes_at) = (None, None, None);
    let (notes, said, rows) = match &*shown {
        PermissionsShown::Holders(page) => {
            let (mut words, at) = list_words(page, around, now);
            if !page.nothing && said_by_empty.is_none() {
                // The page has a sign of its own for a computer that is waited for.
                words.empty = None;
            }
            (list, changes_at) = (Some(words), at);
            (&page.notes[..], &page.said[..], Vec::new())
        }
        PermissionsShown::Search(found) => {
            let (words, at) = search_words(found, around, now);
            (list, changes_at) = (Some(words), at);
            let rows = found.found.iter().flat_map(|found| &found.rows);
            (&found.notes[..], &found.said[..], rows.collect())
        }
        PermissionsShown::Holder(page) => {
            holder = Some(holder_page_words(page, around));
            (&page.notes[..], &page.said[..], page.rows.iter().collect())
        }
        PermissionsShown::Question => (&[][..], &[][..], Vec::new()),
    };
    // Each computer keeps a row of its own, because its reason stands below it.
    let notes = notes.iter().enumerate();
    let notes = notes.filter(|(at, _)| Some(*at) != said_by_empty);
    let notes = notes.map(|(_, note)| lines(shared::note(note, app)));
    let said = said.iter().map(|said| shared::said(said, language).0);
    let words = PermissionsWords {
        list,
        holder,
        notes: notes.collect(),
        said: said.collect(),
        rows: rows.iter().map(|row| row_words(row, around)).collect(),
        reading: reading(around),
        asking: asking.map(|asking| asking_words(asking, cannot_sign, around)),
    };
    if let Some(at) = said_by_empty {
        leave_out(shown, at);
    }
    (words, changes_at)
}

/// Which of the notes stands in the place of a list without anybody, or of the permissions of a holder who has none: that a computer is
/// still starting. It gives no reason, so nothing else than its words belongs to it.
fn said_by_empty(shown: &PermissionsShown, around: &Around<'_>) -> Option<usize> {
    let app = around.app;
    let notes = match shown {
        PermissionsShown::Holders(page) if page.holders.is_empty() => &page.notes,
        PermissionsShown::Holder(page) if page.rows.is_empty() => &page.notes,
        _ => return None,
    };
    let is_starting = |note: &Note| matches!(note, Note::StillStarting { .. });
    let place = notes.iter().position(is_starting)?;
    let empty = match shown {
        PermissionsShown::Holders(page) => shared::page(page, app).empty,
        PermissionsShown::Holder(page) => shared::empty_holder(page, app.language),
        PermissionsShown::Search(_) | PermissionsShown::Question => None,
    };
    (empty? == shared::note(&notes[place], app).title).then_some(place)
}

fn leave_out(shown: &mut PermissionsShown, note: usize) {
    let notes = match shown {
        PermissionsShown::Holders(page) => &mut page.notes,
        PermissionsShown::Holder(page) => &mut page.notes,
        PermissionsShown::Search(_) | PermissionsShown::Question => return,
    };
    let left = notes.iter().enumerate().filter(|(at, _)| *at != note);
    *notes = left.map(|(_, note)| note.clone()).collect();
}

fn lines(says: NoteSays) -> PermissionLines {
    PermissionLines {
        title: says.title,
        text: says.text,
    }
}

/// The list has this sentence, too, but only while it's empty.
fn reading(around: &Around<'_>) -> Sentence {
    let says = shared::asking(&Asking::Reading, around.app).status;
    says.unwrap_or_else(|| Sentence {
        language: around.app.language,
        pieces: Vec::new(),
    })
}

fn list_words(
    page: &Page,
    around: &Around<'_>,
    now: Now,
) -> (ListWords, Option<phone_views::Millis>) {
    let language = around.app.language;
    let says = shared::page(page, around.app);
    let checked = page.checked_at;
    let checked = checked.map(|at| shared::checked(at, now.steady, language));
    let went_back = says.restored.into_iter();
    let holders = page.holders.iter();
    let words = ListWords {
        title: says.title,
        intro: says.intro,
        search: says.search,
        fonsos: says.fonsos,
        others: says.other,
        empty: says.empty,
        went_back: went_back
            .map(|(notice, dismiss)| WentBackWords { notice, dismiss })
            .collect(),
        holders: holders.map(|one| holder_words(one, around)).collect(),
        checked: checked.as_ref().map(|checked| checked.words.clone()),
    };
    (words, checked.and_then(|checked| checked.changes_at))
}

fn search_words(
    found: &PermissionsFound,
    around: &Around<'_>,
    now: Now,
) -> (ListWords, Option<phone_views::Millis>) {
    let page = Page {
        holders: found.found.iter().map(|one| one.holder.clone()).collect(),
        nothing: false,
        checked_at: found.checked_at,
        notes: Arc::new([]),
        said: Vec::new(),
        went_back: Vec::new(),
    };
    let (mut words, changes_at) = list_words(&page, around, now);
    let is_nobody = found.found.is_empty();
    words.empty = is_nobody.then(|| shared::no_match(&found.text, around.app.language));
    (words, changes_at)
}

fn holder_words(row: &phone_permissions::HolderRow, around: &Around<'_>) -> HolderWords {
    let says = shared::holder(row, around.app.language);
    HolderWords {
        title: says.title,
        count: says.count,
        note: says.note,
    }
}

fn holder_page_words(page: &HolderPage, around: &Around<'_>) -> HolderPageWords {
    let language = around.app.language;
    let confirm_all = page.confirm_all.iter().map(|all| {
        let (heading, button) = shared::confirm_all(all, language);
        ConfirmAllWords {
            title: heading.title,
            count: heading.text,
            button,
        }
    });
    HolderPageWords {
        holder: holder_words(&page.holder, around),
        empty: shared::empty_holder(page, language),
        confirm_all: confirm_all.collect(),
    }
}

// One permission

/// The app's own lines of a permission. The shared words give one list with those of the computer among them, always in the same order.
struct Lines {
    all: std::collections::VecDeque<Line>,
}

impl Lines {
    /// The next line, if it has this role.
    fn next(&mut self, role: Role) -> Option<Sentence> {
        self.next_line(role).and_then(sentence)
    }

    fn next_line(&mut self, role: Role) -> Option<Line> {
        let is_next = self.all.front().is_some_and(|line| line.role == role);
        is_next.then(|| self.all.pop_front()).flatten()
    }

    /// Leaves out what the computer has written. The screen has it already.
    fn skips(&mut self, role: Role, is_there: bool) {
        if is_there {
            self.next_line(role);
        }
    }

    /// So many lines of the end.
    fn last(&mut self, count: usize) -> Vec<Line> {
        let from = self.all.len().saturating_sub(count);
        self.all.split_off(from).into()
    }

    fn how_many(&self, role: Role) -> usize {
        self.all.iter().filter(|line| line.role == role).count()
    }
}

/// A line of the app is one sentence. `None` for what a computer has written.
fn sentence(line: Line) -> Option<Sentence> {
    first_line(&line.says)
}

fn first_line(says: &Reading) -> Option<Sentence> {
    let paragraphs = card_words::filed::paragraphs(&says.text)?;
    paragraphs.into_iter().flat_map(|one| one.lines).next()
}

/// The computers of whose removal elsewhere the shared words say something, one line for each.
fn removals(place: &Place) -> usize {
    match &place.state {
        PlaceState::Kept(Kept::Removing { on } | Kept::Everywhere { on }) => on.len(),
        PlaceState::Kept(Kept::Failed { on }) => on.len(),
        _ => 0,
    }
}

/// Whether a sentence has the name of this computer in it.
fn names(words: &Sentence, place: &Place) -> bool {
    let key = place.computer.key.as_str();
    words.pieces.iter().any(
        |piece| matches!(piece, Piece::Name { of: Of::Computer, id: Some(id), .. } if id == key),
    )
}

/// The same thing keeps it from counting on each of its computers, and that is said once.
fn is_stopped_alike(row: &Row) -> bool {
    let first = row.places.first().and_then(|one| one.stopped_by.as_ref());
    let is_over = |state: &_| matches!(state, PlaceState::Revoked { .. } | PlaceState::Kept(_));
    let is_alike = |place: &Place| {
        let is_new = place.seen == Seen::WithTheList && place.waiting.is_none();
        place.stopped_by.as_ref() == first && is_new && !is_over(&place.state)
    };
    first.is_some() && row.elsewhere.is_empty() && row.places.iter().all(is_alike)
}

fn row_words(row: &Row, around: &Around<'_>) -> PermissionWords {
    let says = shared::row(row, around);
    let mut lines = Lines {
        all: says.lines.into(),
    };

    // What it covers.
    let is_broad = row.effect == Effect::Allowed && row.broad;
    let mut mark = is_broad.then(|| lines.next(Role::Status)).flatten();
    lines.skips(Role::Status, row.held_by.is_some());
    let worker = row.through_worker.then(|| lines.next(Role::Status));
    let is_mail = matches!(row.mail, Some(Mail::Rule(_)));
    let has_scope = row.line.is_some() || !is_mail && row.sentence.is_some();
    lines.skips(Role::Scope, has_scope);
    let mail = std::iter::from_fn(|| lines.next(Role::Scope)).collect();
    let methods = lines.next(Role::Limits);
    if row.effect != Effect::Allowed {
        mark = lines.next(Role::Status);
    }

    // The end, whose lines can be counted.
    let mut problems = Vec::new();
    while lines
        .all
        .back()
        .is_some_and(|its| its.role == Role::Problem)
    {
        problems.extend(lines.all.pop_back());
    }
    problems.reverse();
    let to_confirm = |place: &&Place| place.can_confirm;
    let waiting_to_confirm = row.places.iter().filter(to_confirm);
    let waiting_to_confirm = waiting_to_confirm.filter(|place| place.waiting.is_some());
    let mut waits = lines.last(waiting_to_confirm.count()).into_iter();
    let stops = match is_stopped_alike(row) {
        true => 1,
        false => row
            .places
            .iter()
            .filter(|its| its.stopped_by.is_some())
            .count(),
    };
    let stopped = lines.last(stops);
    let is_on_computer = row.offer == phone_permissions::Offer::OnComputer;
    let on_computer = lines.last(usize::from(is_on_computer)).pop();
    let elsewhere = lines.last(row.elsewhere.len());

    // Where, and until when.
    let has_left = row.fonso_is_on.is_some() && !row.places.is_empty();
    let has_places = lines.how_many(Role::Places) > usize::from(has_left);
    let places = has_places.then(|| lines.next(Role::Places)).flatten();
    let ends = lines.next(Role::Ends);
    let left = lines.next(Role::Places);
    let doesnt_count = (!row.counts).then(|| lines.next(Role::Warning));
    let old = row
        .places
        .iter()
        .filter(|its| its.seen != Seen::WithTheList);
    let old = old.filter_map(|_| lines.next(Role::Warning)).collect();

    // What is going on, and behind it what else has to be known.
    let still_counts = match has_still_counts(row) {
        true => lines.all.pop_back(),
        false => None,
    };
    let waits_only = |place: &&Place| {
        !place.can_confirm
            && place.waiting.is_some()
            && !matches!(place.state, PlaceState::Signed { .. })
    };
    let waiting = lines.last(row.places.iter().filter(waits_only).count());
    let also = waiting.into_iter().chain(still_counts).chain(elsewhere);

    let with_problem = row.places.iter().filter(|place| place.problem.is_some());
    // The names of the computers are in front of all of their words, or of none.
    let is_named = problems.len() > with_problem.clone().count();
    let mut problems = problems.into_iter();
    let problems = with_problem.map(|_| {
        let from = is_named.then(|| problems.next()).flatten();
        problems.next();
        ProblemWords {
            from: from.and_then(sentence),
        }
    });
    let confirms = row.places.iter().filter(to_confirm).filter_map(|place| {
        let key = &place.computer.key;
        let is_its = |button: &&shared::Button| button.command == Command::Confirm(key.clone());
        Some(ConfirmWords {
            computer: key.clone(),
            waits: place
                .waiting
                .as_ref()
                .and_then(|_| waits.next())
                .and_then(sentence),
            button: says.buttons.iter().find(is_its)?.words.clone(),
        })
    });
    let is_main = |button: &&shared::Button| !matches!(button.command, Command::Confirm(_));
    PermissionWords {
        row: row.key.clone(),
        mark,
        worker: worker.flatten(),
        mail,
        methods,
        reach: places.into_iter().chain(ends).collect(),
        left,
        doesnt_count: doesnt_count.flatten(),
        old,
        states: states(lines, row),
        also: also.filter_map(sentence).collect(),
        on_computer: on_computer.and_then(sentence),
        stopped: stopped
            .into_iter()
            .filter_map(|line| stopped_words(line, row))
            .collect(),
        confirms: confirms.collect(),
        problems: problems.collect(),
        button: says
            .buttons
            .iter()
            .find(is_main)
            .map(|its| its.words.clone()),
    }
}

/// Whether the shared words have a line about all the computers on which it still counts. It comes only while a change is on its way, and not
/// where nobody knows whether that has arrived.
fn has_still_counts(row: &Row) -> bool {
    row.places.iter().any(|place| {
        let is_plain = place.waiting.is_none() && place.stopped_by.is_none();
        match &place.state {
            PlaceState::Revoking { .. } => is_plain,
            PlaceState::Pending { .. } => is_plain && row.effect != Effect::Refused,
            PlaceState::Signed { change, state } => {
                let is_open = matches!(
                    state,
                    SignedState::UnderWay | SignedState::Telling | SignedState::Unsure
                );
                is_plain && *change == SignedChange::AllowAgain && is_open
            }
            PlaceState::Kept(Kept::Removing { on }) => {
                on.iter().any(|one| one.state != RemovalState::Removed)
            }
            _ => false,
        }
    })
}

/// What is left is what goes on, computer by computer, and what a computer has written about it. That is among the rows.
fn states(lines: Lines, row: &Row) -> Vec<StateWords> {
    let mut places = row.places.iter();
    let mut removals_left = 0;
    let mut states = Vec::new();
    for words in lines.all.into_iter().filter_map(sentence) {
        let computer = if removals_left > 0 {
            removals_left -= 1;
            None
        } else if let Some(place) = places.clone().find(|place| names(&words, place)) {
            let is_later = |one: &&Place| one.computer.key != place.computer.key;
            places.by_ref().take_while(is_later).for_each(drop);
            removals_left = removals(place);
            Some(place.computer.key.clone())
        } else {
            // Without a name it's the same on all of them. What is known of other computers follows then without another line between.
            removals_left = row.places.iter().map(removals).sum();
            row.places.first().map(|first| first.computer.key.clone())
        };
        states.push(StateWords { words, computer });
    }
    states
}

fn stopped_words(line: Line, row: &Row) -> Option<StoppedWords> {
    let leads_to = line.leads_to.as_ref().and_then(|key| {
        let by = row.places.iter().filter_map(|its| its.stopped_by.as_ref());
        let mut refusals = by.filter_map(|by| match by {
            StoppedBy::Refusal(other) => Some(other),
            StoppedBy::Another => None,
        });
        refusals.find(|other| other.row == *key).cloned()
    });
    Some(StoppedWords {
        words: sentence(line)?,
        leads_to,
    })
}

// What is asked

fn asking_words(
    asking: &Asking,
    cannot_sign: Option<&NotHere>,
    around: &Around<'_>,
) -> AskingWords {
    let app = around.app;
    match asking {
        Asking::Ask(question) => {
            let says = shared::question(question, app);
            // The computer's own words come first: what it covers, who holds it, and its sentence. The screen has all of them from the question. Only
            // the sentence can come translated, when it's nothing but names of actions.
            let mut paragraphs = says.paragraphs.into_iter();
            let has_sentence =
                question.sentence.is_some() && !matches!(question.mail, Some(Mail::Rule(_)));
            let sentence =
                has_sentence.then(|| paragraphs.nth(1 + usize::from(question.held_by.is_some())));
            let ours = paragraphs.filter_map(|one| card_words::filed::paragraphs(&one.text));
            let after = says.afterwards.into_iter().chain(says.silent);
            let choices = says.choices.into_iter();
            AskingWords::Question(QuestionWords {
                title: says.title,
                whom: says.whom,
                sentence: sentence.flatten().as_ref().and_then(first_line),
                mail: ours.flatten().flat_map(|one| one.lines).collect(),
                afterwards: after.chain(says.elsewhere).collect(),
                choices: choices
                    .map(|one| ChoiceWords {
                        title: one.label.title,
                        text: one.label.text,
                        button: one.button,
                    })
                    .collect(),
            })
        }
        Asking::Sign(sheet) => {
            let says = shared::sheet(sheet, cannot_sign, app);
            let parts = says.parts.into_iter();
            AskingWords::Sheet(SheetWords {
                title: says.title,
                some: says.some,
                parts: parts
                    .map(|part| PartWords {
                        reach: part.where_.into_iter().chain(part.ends).collect(),
                    })
                    .collect(),
                left_out: left_out(says.left_out),
                afterwards: says.afterwards,
                button: says.button,
                scroll: says.scroll,
                blocked: says.blocked,
                not_signed: says.not_signed,
            })
        }
        _ => {
            let says = shared::asking(asking, app);
            AskingWords::Instead(InsteadWords {
                title: says.status,
                left_out: left_out(says.left_out),
            })
        }
    }
}

fn left_out(all: Vec<LeftOutSays>) -> Vec<LeftOutWords> {
    all.into_iter()
        .map(|one| LeftOutWords {
            name: first_line(&one.subject),
            reason: one.reason,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use phone_permissions::{
        AllowedOn, ComputerName, Elsewhere, Ends, EndsWith, HolderKey, MailRule, MailTo, Module,
        NotRevoked, OtherRow, RemovalOn, TheirWords, Waiting, WhichComputer,
    };

    use super::super::endings::tests::question;
    use super::*;

    fn written(text: &str) -> TheirWords {
        TheirWords::of(text, 200).expect("something to read")
    }

    fn computer(name: &str) -> Arc<ComputerName> {
        Arc::new(ComputerName {
            key: format!("key of {name}").as_str().into(),
            name: name.into(),
            mark: None,
        })
    }

    fn elsewhere(name: &str) -> WhichComputer {
        WhichComputer {
            paired: None,
            name: Some(name.into()),
            short_id: "5c0e91ab".into(),
        }
    }

    fn states() -> Vec<PlaceState> {
        let removal = |state| RemovalOn {
            computer: elsewhere("attic"),
            state,
        };
        let refused = NotRevoked::Refused { code: None };
        let signed = |change, state| PlaceState::Signed { change, state };
        vec![
            PlaceState::Allowed,
            PlaceState::Revoking {
                asks_the_person: false,
            },
            PlaceState::Revoked {
                stopping: true,
                why: None,
            },
            PlaceState::Pending {
                since: None,
                message: Some(written("It ends when the print is done.")),
                why: None,
            },
            PlaceState::NotKnown,
            PlaceState::NotReached,
            PlaceState::NotRevoked(refused, None),
            PlaceState::Kept(Kept::Here),
            PlaceState::Kept(Kept::Removing {
                on: [
                    removal(RemovalState::Removed),
                    removal(RemovalState::Queued),
                ]
                .into(),
            }),
            PlaceState::Kept(Kept::Everywhere {
                on: [removal(RemovalState::Removed)].into(),
            }),
            PlaceState::Kept(Kept::Unreadable),
            PlaceState::Kept(Kept::Failed {
                on: [AllowedOn {
                    computer: elsewhere("attic"),
                    state: phone_permissions::AllowedState::Active,
                }]
                .into(),
            }),
            signed(SignedChange::AllowAgain, SignedState::Telling),
            signed(SignedChange::AllowAgain, SignedState::NotKnown),
            signed(SignedChange::Confirm, SignedState::NotReached),
            signed(SignedChange::Confirm, SignedState::Refused),
        ]
    }

    fn row(places: Vec<Place>) -> Row {
        Row {
            key: "mail".into(),
            parent: None,
            holder: HolderKey::Fonso("juniper".into()),
            held_by: Some(written("held by a program")),
            through_worker: true,
            subject: written("Send mail"),
            sentence: Some(written("the computer's sentence")),
            line: Some(written("the computer's line")),
            read: None,
            module: Arc::new(Module {
                id: "plexus".into(),
                name: "Gmail".into(),
            }),
            identity: None,
            broad: true,
            effect: Effect::Allowed,
            everywhere: false,
            counts: false,
            methods: ["GET".into()].into(),
            mail: Some(Mail::Rule(MailRule {
                account: "mila@harbour.example".into(),
                from: ["walks@harbour.example".into()].into(),
                to: MailTo::Anyone,
                connection: None,
                sent_from: None,
                reads_like_another: false,
            })),
            ends: Ends {
                at: Some(5_000),
                over: false,
                with: Some(EndsWith::Itself),
            },
            fonso_is_on: Some(computer("laptop")),
            places,
            elsewhere: Vec::new(),
            revoked: false,
            removed_only_on: None,
            offer: phone_permissions::Offer::Revoke,
        }
    }

    fn place(name: &str, state: PlaceState) -> Place {
        Place {
            computer: computer(name),
            seen: Seen::WithTheList,
            state,
            stopped_by: None,
            waiting: None,
            can_confirm: false,
            problem: None,
            read_problem: None,
        }
    }

    fn refusal() -> StoppedBy {
        StoppedBy::Refusal(OtherRow {
            row: "no".into(),
            holder: HolderKey::AnyFonso,
            words: written("Never"),
            names_actions: false,
            mail: None,
        })
    }

    /// The computer writes these names in English. A question and a permission that is left out show them translated, but only when every
    /// name is known: half a translation would hide the rest.
    #[test]
    fn the_names_of_signed_actions_come_in_the_persons_language() {
        let facts = Facts {
            language: sentences::Language::German,
            ..Facts::default()
        };
        let says = |names: &str, names_actions| {
            let mut asked = question(phone_permissions::Change::Revoke);
            asked.held_by = Some(written("Juniper"));
            asked.sentence = Some(written(names));
            asked.names_actions = names_actions;
            let left = phone_permissions::LeftOut {
                row: OtherRow {
                    row: "more".into(),
                    holder: HolderKey::AnyFonso,
                    words: written(names),
                    names_actions,
                    mail: None,
                },
                why: phone_permissions::WhyLeftOut::Changed,
            };
            with_words(&facts, 1_000, |around| {
                let asked = Asking::Ask(Box::new(asked));
                let AskingWords::Question(asks) = asking_words(&asked, None, around) else {
                    panic!("it's a question");
                };
                assert_eq!(asks.mail, [], "it stands there only once");
                let left = Asking::NothingLeft(vec![left]);
                let AskingWords::Instead(instead) = asking_words(&left, None, around) else {
                    panic!("nothing is asked");
                };
                [&asks.sentence, &instead.left_out[0].name]
                    .map(|one| one.as_ref().map(sentences::text))
            })
        };
        let german = Some("Einen Kommentar schreiben".to_owned());
        assert_eq!(says("Post a comment", true), [german.clone(), german]);
        assert_eq!(says("Post a comment, Merge everything", true), [None, None]);
        assert_eq!(says("Post a comment", false), [None, None]);
    }

    /// The screen puts these beside the permissions by their place, so one without a translated name keeps its place and its reason.
    #[test]
    fn each_permission_that_is_left_out_keeps_its_reason_when_only_one_name_is_known() {
        use phone_permissions::{LeftOut, WhyLeftOut};

        let facts = Facts {
            language: sentences::Language::German,
            ..Facts::default()
        };
        let left = |names: &str, names_actions, why| LeftOut {
            row: OtherRow {
                row: names.into(),
                holder: HolderKey::AnyFonso,
                words: written(names),
                names_actions,
                mail: None,
            },
            why,
        };
        let all = vec![
            left("Merge everything", true, WhyLeftOut::Changed),
            left("Post a comment", true, WhyLeftOut::NotReady),
            left("Website: reading only", false, WhyLeftOut::NotPossible),
        ];
        with_words(&facts, 1_000, |around| {
            let shared = shared::asking(&Asking::NothingLeft(all.clone()), around.app);
            let reasons: Vec<_> = shared.left_out.into_iter().map(|one| one.reason).collect();
            let says = asking_words(&Asking::NothingLeft(all.clone()), None, around);
            let AskingWords::Instead(instead) = says else {
                panic!("nothing is asked");
            };
            let names = instead.left_out.iter();
            let names = names.map(|one| one.name.as_ref().map(sentences::text));
            assert_eq!(
                names.collect::<Vec<_>>(),
                [None, Some("Einen Kommentar schreiben".into()), None]
            );
            let ours: Vec<_> = instead.left_out.iter().map(|one| &one.reason).collect();
            assert_eq!(ours, reasons.iter().collect::<Vec<_>>());
            let different: std::collections::BTreeSet<_> =
                reasons.iter().map(sentences::text).collect();
            assert_eq!(different.len(), 3, "each has its own: {different:?}");
        });
    }

    /// How often each sentence is there.
    fn counted(words: impl IntoIterator<Item = Sentence>) -> BTreeMap<String, usize> {
        let mut all = BTreeMap::new();
        for one in words {
            *all.entry(sentences::text(&one)).or_default() += 1;
        }
        all
    }

    fn all_of(words: PermissionWords) -> impl Iterator<Item = Sentence> {
        let confirms = words.confirms.into_iter().filter_map(|one| one.waits);
        let first = words.mark.into_iter().chain(words.worker);
        let first = first.chain(words.mail).chain(words.methods);
        let where_ = words.reach.into_iter().chain(words.left);
        let how = words.doesnt_count.into_iter().chain(words.old);
        let how = how.chain(words.states.into_iter().map(|one| one.words));
        let more = words.also.into_iter().chain(words.on_computer);
        let more = more.chain(words.stopped.into_iter().map(|one| one.words));
        let more = more.chain(confirms);
        let more = more.chain(words.problems.into_iter().filter_map(|one| one.from));
        first.chain(where_).chain(how).chain(more)
    }

    /// Two computers in each pair of states, and what can stand around that.
    fn rows() -> impl Iterator<Item = Row> {
        let pairs = states().into_iter().flat_map(|first| {
            let second = states().into_iter().map(Some).chain([None]);
            second.map(move |second| (first.clone(), second))
        });
        pairs.flat_map(|(first, second)| {
            (0..32).map(move |around: u32| {
                let is = |bit: u32| around & (1 << bit) != 0;
                let mut places = vec![place("studio", first.clone())];
                places.extend(second.clone().map(|state| place("home-pc", state)));
                if is(0) {
                    places[0].seen = Seen::NotSince(None);
                }
                if is(1) {
                    let last = places.last_mut().expect("one at least");
                    last.waiting = Some(Waiting::NeedsCheck);
                    last.can_confirm = is(2);
                }
                if is(2) {
                    places[0].stopped_by = Some(refusal());
                }
                if is(3) {
                    places[0].problem = Some(written("It doesn't work."));
                }
                let mut row = row(places);
                if is(4) {
                    row.elsewhere.push(Elsewhere {
                        computer: elsewhere("work-mac"),
                        state: phone_permissions::AllowedState::Active,
                        why: phone_permissions::NotHere::NotPaired,
                    });
                    row.offer = phone_permissions::Offer::OnComputer;
                    (row.broad, row.counts, row.through_worker) = (false, true, false);
                    (row.held_by, row.line, row.fonso_is_on) = (None, None, None);
                }
                if is(3) {
                    row.effect = Effect::Refused;
                }
                row
            })
        })
    }

    fn with_rows(mut looks: impl FnMut(&Row, &Around<'_>)) {
        with_words(&Facts::default(), 1_000, |around| {
            for row in rows() {
                looks(&row, around);
            }
        });
    }

    /// The card shows what the computer has written from the row itself. Everything else has to come through here, each once.
    #[test]
    fn every_sentence_of_the_shared_words_gets_a_place_on_the_card() {
        with_rows(|row, around| {
            let shared = shared::row(row, around).lines;
            let theirs = |line: &Line| line.says.as_written.is_some();
            let shared = shared.into_iter().filter(|line| !theirs(line));
            let shared = counted(shared.filter_map(sentence));
            let ours = counted(all_of(row_words(row, around)));
            assert_eq!(ours, shared, "{:?}", row.places);
        });
    }

    /// A color says how it stands on one computer, so each line has to know of which computer it speaks.
    #[test]
    fn what_goes_on_at_a_computer_is_said_of_that_computer() {
        with_rows(|row, around| {
            let words = row_words(row, around);
            for state in &words.states {
                let named: Vec<_> = row
                    .places
                    .iter()
                    .filter(|place| names(&state.words, place))
                    .collect();
                if let ([only], Some(computer)) = (&named[..], &state.computer) {
                    assert_eq!(only.computer.key, *computer, "{:?}", row.places);
                }
            }
            for (confirm, place) in words
                .confirms
                .iter()
                .zip(row.places.iter().filter(|place| place.can_confirm))
            {
                let waits = confirm.waits.as_ref().expect("it says what it waits for");
                assert!(names(waits, place));
            }
            assert_eq!(
                words.mark.is_some(),
                row.broad || row.effect != Effect::Allowed
            );
            assert_eq!(words.worker.is_some(), row.through_worker);
            assert_eq!(words.left.is_some(), row.fonso_is_on.is_some());
            for stopped in &words.stopped {
                assert_eq!(
                    stopped.leads_to.as_ref().map(|to| &to.row),
                    Some(&"no".into())
                );
            }
        });
    }

    /// What has ended everywhere is said once, and each line about a further computer keeps its place without being taken for one of ours.
    #[test]
    fn what_is_gone_everywhere_is_said_once_for_all_computers() {
        let revoked = PlaceState::Revoked {
            stopping: false,
            why: None,
        };
        let everywhere = PlaceState::Kept(Kept::Everywhere {
            on: ["attic", "cellar"]
                .map(|name| RemovalOn {
                    computer: elsewhere(name),
                    state: RemovalState::Removed,
                })
                .into(),
        });
        let places = [revoked, everywhere];
        let named = ["studio", "home-pc"].into_iter().zip(places);
        let mut row = row(named.map(|(name, state)| place(name, state)).collect());
        row.revoked = true;
        with_words(&Facts::default(), 1_000, |around| {
            let states = row_words(&row, around).states;
            let says = |state: &StateWords| sentences::text(&state.words);
            let says: Vec<_> = states.iter().map(says).collect();
            assert_eq!(
                says,
                [
                    "Revoked on all computers.",
                    "attic: Revoked",
                    "cellar: Revoked"
                ]
            );
            let of: Vec<_> = states
                .iter()
                .map(|state| state.computer.is_some())
                .collect();
            assert_eq!(of, [true, false, false]);
        });
    }

    /// Nobody knows whether it still counts there, so the line about that isn't there, and the last warning belongs to its computer.
    #[test]
    fn a_change_that_may_have_arrived_is_said_of_its_computer() {
        let mut row = row(vec![place("studio", PlaceState::NotKnown)]);
        row.fonso_is_on = None;
        with_words(&Facts::default(), 1_000, |around| {
            let words = row_words(&row, around);
            assert_eq!(words.also, []);
            assert_eq!(words.states.len(), 1);
            assert_eq!(words.states[0].computer, Some("key of studio".into()));
        });
    }

    /// Each note has words of its own on this page, and what is left out is what the shared words leave out.
    #[test]
    fn an_empty_page_and_its_notes_say_everything_once() {
        let starting = |name: &str| Note::StillStarting {
            computer: computer(name),
            takes_long: false,
        };
        let unread = Note::ModuleUnread {
            computer: computer("studio"),
            module: Arc::new(Module {
                id: "claustrum".into(),
                name: "Credential Vault".into(),
            }),
            has_older_rows: false,
            why: None,
        };
        let holder = phone_permissions::HolderRow {
            key: HolderKey::AnyFonso,
            name: None,
            needs_id: false,
            count: 0,
        };
        let page = HolderPage {
            holder,
            rows: Vec::new(),
            checked_at: Some(1_000),
            notes: [unread.clone(), starting("studio"), starting("home-pc")].into(),
            said: Vec::new(),
            changes_at: None,
            confirm_all: Vec::new(),
        };
        let now = Now {
            steady: 1_000,
            real: 1_000,
        };
        with_words(&Facts::default(), 1_000, |around| {
            let mut shown = PermissionsShown::Holder(page.clone());
            let (says, _) = words(&mut shown, None, None, around, now);
            let empty = says.holder.expect("a page of one").empty;
            let empty = empty.expect("nothing is there");
            assert_eq!(
                sentences::text(&empty),
                "studio is still starting, so some of its permissions may be missing here."
            );
            let shared = shared::holder_notes(&page, around.app);
            let shared: Vec<_> = shared.into_iter().map(lines).collect();
            assert_eq!(says.notes, shared);
            let PermissionsShown::Holder(left) = shown else {
                panic!("it stays the same page");
            };
            assert_eq!(left.notes[..], [unread, starting("home-pc")]);

            let mut full = page.clone();
            full.rows
                .push(row(vec![place("studio", PlaceState::Allowed)]));
            let mut shown = PermissionsShown::Holder(full);
            let (says, _) = words(&mut shown, None, None, around, now);
            assert_eq!(says.notes.len(), 3);
        });
    }
}
