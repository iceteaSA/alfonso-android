//! Lays what the shared rules say about the computers on the four pages.

use all_computers::{
    Below, Brief, ComputerName, Group, Line, Offer, PartRow, Seen, Update, Which, Why, line, offer,
    parts, table, updates, with_updates,
    words::{self, Heading, Says},
};
use phone_views::Reach;
use sentences::Language;

use crate::events::Computer;
use crate::notes::served;
use crate::page::{
    ComputerParts, EndWord, InList, NewPart, Opened, PartLine, PartsGroup, UpdatesOf, UpdatesPage,
    UpdatesRow,
};

pub(crate) fn updates_row(language: Language, seen: &[Seen<'_>]) -> Option<UpdatesRow> {
    Some(UpdatesRow {
        title: words::heading(language, Heading::Updates),
        below: words::for_computers(language, &with_updates(seen))?,
    })
}

pub(crate) fn in_list(language: Language, computer: &Computer, seen: &Seen<'_>) -> Option<InList> {
    let brief = line(seen)?;
    Some(InList {
        computer: computer.key.clone(),
        end: EndWord {
            words: words::brief(language, &brief),
            needs_attention: matches!(brief, Brief::NeedAttention(_)),
        },
    })
}

pub(crate) fn parts_of(
    language: Language,
    computer: &Computer,
    seen: &[Seen<'_>],
    is_awaited: bool,
) -> ComputerParts {
    let id = computer.key.as_str();
    let its = parts(seen, id);
    let name = seen.iter().find(|one| one.id == id).map(|one| one.name);
    let mut groups: Vec<(Group, PartsGroup)> = Vec::new();
    for row in &its.rows {
        let group = row.group();
        // It stands at the top of the page with its version already. Only that it's older is something new.
        if row.which == Which::CortexKit && group == Group::Other {
            continue;
        }
        let line = part_line(language, row);
        match groups.last_mut() {
            Some((last, rows)) if *last == group => rows.rows.push(line),
            _ => groups.push((
                group,
                PartsGroup {
                    heading: words::heading(language, group.into()),
                    rows: vec![line],
                },
            )),
        }
    }
    let stands = match its.line {
        // The phone is still looking for it, so nobody knows yet whether it's off.
        Line::Off { .. } if matches!(computer.reach, Reach::Connecting { .. }) => None,
        Line::Off { .. } | Line::TooOld | Line::Refused => words::line(language, &its.line),
        Line::Healthy | Line::NeedAttention(_) | Line::Unclear | Line::Unread => None,
    };
    ComputerParts {
        computer: computer.key.clone(),
        name: words::part_name(&Which::CortexKit),
        version: its.version,
        below: its.below.map(|below| EndWord {
            needs_attention: matches!(below, Below::NeedAttention(_)),
            words: words::below(language, &below),
        }),
        on: words::on_computer(language, id, name.unwrap_or_default()),
        stands,
        groups: groups.into_iter().map(|(_, rows)| rows).collect(),
        is_awaited,
    }
}

fn part_line(language: Language, row: &PartRow) -> PartLine {
    let mut line = PartLine {
        // A computer can call one of its parts as it likes, also by the id of CortexKit, but never by nothing.
        part: match &row.which {
            Which::Part(id) => id.clone(),
            Which::CortexKit | Which::Alfonso => String::new(),
        },
        name: row.name.clone(),
        version: words::cell(language, &row.cell),
        is_older: row.newest.is_some(),
        newest_on: words::newest_on(language, row),
        wrong: Vec::new(),
        served: None,
    };
    // A part that is well says so, too, and nobody has to read that twenty times.
    if row.cell.attention {
        let not_running = row.cell.not_running.then(|| words::not_running(language));
        line.wrong.extend(not_running);
        match words::says(language, &row.cell) {
            Some(Says::Ours(sentence)) => line.wrong.push(sentence),
            Some(Says::Served(words)) => line.served = Some(served(&words)),
            None => {}
        }
    }
    line
}

/// `opens` says of a part whether its row can be opened, and what stands below it if it's open.
pub(crate) fn updates_page(
    language: Language,
    seen: &[Seen<'_>],
    computers: &[Computer],
    has_told: impl Fn(&Computer) -> bool,
    opens: impl Fn(&Update) -> (bool, Option<Opened>),
) -> UpdatesPage {
    let in_order = table(seen).columns;
    let of = |ComputerName { id, name }: ComputerName| {
        let computer = computers.iter().find(|one| one.key.as_str() == id)?;
        let seen = seen.iter().find(|one| one.id == id)?;
        let mut its = UpdatesOf {
            computer: computer.key.clone(),
            end: None,
            below: None,
            served: None,
            is_away: false,
        };
        let offer = offer(seen);
        let words = || words::offer(language, &offer, &id, &name);
        match &offer {
            Offer::Running(_) | Offer::UpToDate | Offer::Updates { .. } => its.end = Some(words()),
            // That it's off, its row says better: with the moment.
            Offer::Off { updates } => {
                its.is_away = true;
                let count = updates.filter(|count| *count > 0);
                its.end = count.map(|count| words::brief(language, &Brief::Updates(count)));
            }
            // It's being asked, and a moment later it says it.
            Offer::Unknown if !has_told(computer) => {}
            Offer::TooOld
            | Offer::Refused
            | Offer::SwitchedOff
            | Offer::DoesntCount
            | Offer::Not(_)
            | Offer::Unknown => its.below = Some(words()),
        }
        if let Offer::Not(Why::Other(Some(words))) = &offer {
            its.served = Some(served(words));
        }
        Some(its)
    };
    let new = updates(seen).into_iter().map(|update| {
        let (opens, opened) = opens(&update);
        NewPart {
            part: update.which.id().to_owned(),
            versions: words::versions(language, &update),
            comes_with: (update.notes_in.as_ref()).map(|which| words::notes_in(language, which)),
            name: update.name,
            opens,
            opened,
        }
    });
    UpdatesPage {
        title: words::heading(language, Heading::Updates),
        your_computers: words::heading(language, Heading::YourComputers),
        computers: in_order
            .into_iter()
            .map(|column| ComputerName {
                id: column.id,
                name: column.name,
            })
            .filter_map(of)
            .collect(),
        whats_new: words::heading(language, Heading::WhatsNew),
        new: new.collect(),
    }
}
