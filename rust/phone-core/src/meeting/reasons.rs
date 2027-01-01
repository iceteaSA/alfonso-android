//! Why something on the page of the permissions is so, by the word of a computer: in the language of the person, and beside exactly that.
//!
//! The rules carry a reason unread, and nothing that the page offers or decides depends on it.

use std::sync::Arc;

use phone_feature::Facts;
use phone_feature::causes::{Leads, Reasons, Trouble, Wanted, say_instead_of};
use phone_permissions::{Asking, Note, Place, PlaceState, Row, Said, Why};
use phone_views::ComputerKey;
use phone_wire::services::CINGULATE;

use crate::permissions::{AboutPermission, PermissionTrouble, PermissionsShown};

/// Whom a reason is from: the computer that has answered, and the module that it's about, if it's not about the whole answer.
type Whose<'a> = (&'a ComputerKey, Option<&'a str>);

pub(super) fn of_warning(reason: &permission_words::Reason, facts: &Facts) -> Option<Trouble> {
    let from = (&reason.computer.key, reason.module.as_deref());
    in_words(&reason.why, from, Wanted::Reading, None, facts)
}

/// The reasons for everything on the page that has one. Mostly there's none, and then this only looks.
pub(super) fn troubles(
    shown: &PermissionsShown,
    asking: Option<&Asking>,
    facts: &Facts,
) -> Arc<[PermissionTrouble]> {
    let (notes, said, own, found) = match shown {
        PermissionsShown::Holders(page) => (&*page.notes, &*page.said, &[][..], &[][..]),
        PermissionsShown::Holder(page) => (&*page.notes, &*page.said, &*page.rows, &[][..]),
        PermissionsShown::Search(page) => (&*page.notes, &*page.said, &[][..], &*page.found),
        PermissionsShown::Question => (&[][..], &[][..], &[][..], &[][..]),
    };
    let rows = own.iter().chain(found.iter().flat_map(|found| &found.rows));
    let places = rows.flat_map(|row| row.places.iter().map(move |place| (row, place)));
    let notes = notes.iter().filter_map(|note| of_a_note(note, facts));
    let said_already = said;
    let places = places
        .filter(|(row, place)| !said_already.iter().any(|said| says_it(said, row, place)))
        .filter_map(|(row, place)| of_a_place(row, place, facts));
    let said = said.iter().filter_map(|said| of_a_sentence(said, facts));
    let asking = asking.and_then(|asking| of_the_question(asking, facts));
    notes.chain(said).chain(places).chain(asking).collect()
}

fn of_a_note(note: &Note, facts: &Facts) -> Option<PermissionTrouble> {
    let (computer, module, why) = match note {
        Note::Silent { computer, why, .. } | Note::NotAllowed { computer, why } => {
            (computer, None, why)
        }
        Note::ModuleOff {
            computer,
            module,
            why,
            ..
        }
        | Note::ModuleUnread {
            computer,
            module,
            why,
            ..
        } => (computer, Some(&module.id), why),
        Note::NotYetRead { .. }
        | Note::StillStarting { .. }
        | Note::NotKept { .. }
        | Note::ModuleIncomplete { .. }
        | Note::RowsUnreadable { .. } => return None,
    };
    let from = (&computer.key, module.map(|id| &**id));
    let trouble = in_words(why.as_ref()?, from, Wanted::Reading, None, facts)?;
    let computer = computer.key.clone();
    let about = match module {
        Some(module) => AboutPermission::Module {
            computer,
            module: module.clone(),
        },
        None => AboutPermission::List { computer },
    };
    Some(PermissionTrouble { about, trouble })
}

fn of_a_place(row: &Row, place: &Place, facts: &Facts) -> Option<PermissionTrouble> {
    let message = match &place.state {
        PlaceState::Pending { message, .. } => message.as_ref().map(|its| its.as_str()),
        _ => None,
    };
    let why = why_of(&place.state)?;
    let from = (&place.computer.key, Some(&*row.module.id));
    let trouble = in_words(why, from, Wanted::Change, message, facts)?;
    let about = AboutPermission::Place {
        row: row.key.clone(),
        computer: place.computer.key.clone(),
    };
    Some(PermissionTrouble { about, trouble })
}

/// What the computer gave beside the end of a revoke.
fn why_of(state: &PlaceState) -> Option<&Why> {
    match state {
        PlaceState::Revoked { why, .. }
        | PlaceState::Pending { why, .. }
        | PlaceState::NotRevoked(_, why) => why.as_ref(),
        PlaceState::Allowed
        | PlaceState::Revoking { .. }
        | PlaceState::NotKnown
        | PlaceState::NotReached
        | PlaceState::Kept(_)
        | PlaceState::Signed { .. } => None,
    }
}

/// Until the computer refreshes its permissions list, the revoked row and the notice share one reason. Show it only once.
fn says_it(said: &Said, row: &Row, place: &Place) -> bool {
    matches!(place.state, PlaceState::Revoked { .. })
        && said.why.as_ref() == why_of(&place.state)
        && said.computer.key == place.computer.key
        && said.module.id == row.module.id
        && said.subject == row.subject
}

fn of_a_sentence(said: &Said, facts: &Facts) -> Option<PermissionTrouble> {
    let from = (&said.computer.key, Some(&*said.module.id));
    let message = Some(said.message.as_str());
    let trouble = in_words(said.why.as_ref()?, from, Wanted::Change, message, facts)?;
    let about = AboutPermission::Said { id: said.id };
    Some(PermissionTrouble { about, trouble })
}

/// Only where the question has come to nothing. **Never beside something that the person can say yes to:** that page has only what was
/// checked.
fn of_the_question(asking: &Asking, facts: &Facts) -> Option<PermissionTrouble> {
    let (computer, module, why) = match asking {
        Asking::CantSign { computer, why }
        | Asking::NoAnswer { computer, why }
        | Asking::NotAllowed { computer, why } => (computer, None, why),
        Asking::CantRead {
            computer,
            module,
            why,
        } => (computer, Some(&*module.id), why),
        Asking::Reading
        | Asking::Ask(_)
        | Asking::Sign(_)
        | Asking::NothingLeft(_)
        | Asking::Over
        | Asking::NotHere => return None,
    };
    let from = (&computer.key, module);
    let trouble = in_words(why.as_ref()?, from, Wanted::Reading, None, facts)?;
    let about = AboutPermission::Question;
    Some(PermissionTrouble { about, trouble })
}

/// Approvals answers for other services. An unnamed reason can belong to Approvals itself
/// even beside another service's row. Prefer the row's service if both know the code.
fn in_words(
    why: &Why,
    (computer, module): Whose<'_>,
    wanted: Wanted,
    sentence: Option<&str>,
    facts: &Facts,
) -> Option<Trouble> {
    let reasons = Reasons::in_text(why.json())?;
    let its = module.filter(|its| reasons.has_words(its) || !reasons.has_words(CINGULATE));
    let service = its.unwrap_or(CINGULATE);
    let mut trouble = say_instead_of(facts, computer, service, wanted, &reasons, sentence)?;
    // The person is already on the Permissions page.
    trouble.step = trouble.step.filter(|step| *step != Leads::Permissions);
    Some(trouble)
}
