//! What stands in the place of the plain page of a step: the page that the maker of the tool has drawn, or the conversation of a voice call.
//!
//! A message of a module that has a view of its own, and a voice call that is over, are opened like a call. They are no calls: they stand
//! between no others, and there's nothing of them to be read from the computer.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use alfonso_chat::call_record::{Who, start_missing};
use alfonso_chat::clock::Zone;
use alfonso_chat::list::thing;
use alfonso_chat::rows::items::{CallCard, Item};
use alfonso_chat::rows::steps::Thing;
use phone_display::{
    CanOpen, ChatId, FileReader, Form, Media, Needs, Opens, Page, PageCall, PageCard, Rest,
    ToolCall, WordContext,
};
use serde_json::{Value, json};

use super::{Asks, PATIENCE, Shown, Source, Steps, Whole, first};
use crate::cards::{arguments_of, facts_of};
use crate::events::Millis;
use crate::facts::NamedFonso;
use crate::known::Known;
use crate::rows::{Call, CallState, Sign};

/// So many bytes of what a command prints go into the maker's page at most: as many as a maker may write for it itself.
const LIVE: usize = 64 * 1024;

/// What stands in the place of the plain page of a step.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum StepPage {
    /// Nothing. The plain page is shown.
    #[default]
    Plain,
    /// The app's own page of a thing is the page of the call.
    Goes(Opens),
    /// The tool has a page of its own, but what it's made from is still on its way. The screen shows a wheel below the head. It's only
    /// for the first showing: the page that comes stays.
    Comes,
    /// The page of the tool, drawn by its maker or as all our apps draw it. "Details" at its foot opens the plain one, which is everything
    /// else here.
    ///
    /// The place of what its command prints (`Shows::Printing`) shows [`Step::output`](super::Step::output) while that isn't
    /// [`Origin::Stored`](super::Origin::Stored), and the parts in it otherwise.
    Card(Arc<PageCard>),
    /// What was said on a voice call.
    VoiceCall(Box<Conversation>),
}

/// The whole conversation of a voice call that is over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conversation {
    /// The title of the page: "Call with Juniper".
    pub title: String,
    /// When it was, how long, and whether the camera was on: "Today, 14:06 · 6 min · Camera on".
    pub heading: String,
    /// Stands above the first line if the beginning of the call isn't here.
    pub missing: Option<String>,
    /// What was said, in its order.
    pub lines: Vec<SpokenLine>,
    /// The title of what the call has passed on, if it has passed on anything: "Passed on to Juniper".
    pub passed_on_title: Option<String>,
    /// The messages that it has passed on to the Fonso, in their order, of those that the chat holds.
    pub passed_on: Vec<PassedOn>,
}

/// Something that was said on a call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpokenLine {
    /// The person has said it, and not the Fonso.
    pub is_person: bool,
    /// The words.
    pub text: String,
}

/// A message that a voice call has passed on to the Fonso.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassedOn {
    /// The message. A tap leads to it in the chat, as from a hit of the search ([`Event::LookFor`](crate::Event::LookFor)).
    pub message: String,
    /// The person's words in it.
    pub text: String,
}

/// Something that is opened like a call and isn't one.
#[derive(Clone, Debug)]
pub(super) enum Other {
    /// A voice call, and how its page is headed today.
    VoiceCall(Arc<Item>, String),
    /// A message of a module, with the version of its entry.
    Message(u64),
}

/// From what the maker's page was made last. When it's the same, there is nothing to tell.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Told {
    chat: ChatId,
    rev: u64,
    is_whole: bool,
    fonsos: Arc<BTreeSet<String>>,
    shells: BTreeSet<String>,
    works: Arc<BTreeSet<String>>,
    files: FileReader,
    /// How what the page reads beside the call stands, and how often its command has printed something.
    beside: u64,
    rest: Rest,
    live: Option<u64>,
    /// What only a page counts that no maker has drawn: whether the whole call is still on its way, whether its whole arguments are
    /// here, and what the Fonsos are called.
    comes: bool,
    has_arguments: bool,
    names: Arc<HashMap<String, String>>,
    words: Option<WordContext>,
    speaker: String,
}

/// What a chat has to say around a step.
#[derive(Clone)]
pub(crate) struct Around<'a> {
    pub chat: &'a ChatId,
    /// All Fonsos whose page the app can open.
    pub fonsos: &'a Arc<BTreeSet<String>>,
    /// The pieces of work that the app can show of the chat's Fonso.
    pub works: &'a Arc<BTreeSet<String>>,
    /// Whether the computer of the chat gives files to this phone.
    pub files: FileReader,
    /// What the phone calls all Fonsos that it knows.
    pub names: &'a Arc<HashMap<String, String>>,
    pub words: Option<&'a WordContext>,
    pub zone: Zone,
}

fn conversation(
    card: &CallCard,
    heading: String,
    speaker: &str,
    language: sentences::Language,
) -> Conversation {
    let call = &card.call;
    let lines = call.lines.iter().map(|line| SpokenLine {
        is_person: line.who == Who::Person,
        text: line.text.clone(),
    });
    let passed_on = card.passed_on.iter().map(|its| PassedOn {
        message: its.message.clone(),
        text: its.words.clone(),
    });
    Conversation {
        title: format!("Call with {speaker}"),
        heading,
        missing: (call.omitted_lines > 0).then(|| start_missing(language)),
        lines: lines.collect(),
        passed_on_title: (!card.passed_on.is_empty()).then(|| format!("Passed on to {speaker}")),
        passed_on: passed_on.collect(),
    }
}

/// The line of something that isn't a call.
fn line(entry: &str, title: String, detail: String) -> Call {
    Call {
        sign: Sign::Messages,
        title,
        detail,
        code: false,
        cut_middle: false,
        state: CallState::Over,
        failed: false,
        unanswered: false,
        dropped: false,
        body: None,
        took: String::new(),
        began: 0,
        form: Form::default(),
        card: None,
        call: Some(entry.to_owned()),
    }
}

impl Source<'_> {
    /// The voice call or the message that a row names. `None` when the chat doesn't have it, or when there's nothing to open.
    pub(super) fn other(&self, id: &str) -> Option<(Other, Call)> {
        let entry = self.held.entry(id)?;
        let key = thing::key(&entry.id, entry.kind);
        let part = self.parts.and_then(|parts| parts.get(&key))?;
        let Thing::Item(item) = &part.what else {
            return None;
        };
        match &**item {
            Item::CallCard(card) if card.opens() => {
                let heading = card.call.heading(self.now, self.zone, self.language);
                let row = line(&entry.id, card.title.clone(), card.under.clone());
                Some((Other::VoiceCall(item.clone(), heading), row))
            }
            Item::Arrivals(arrivals) => {
                facts_of(entry, 0)?;
                let arrival = arrivals.rows.first()?;
                let title = arrival.subject.clone().unwrap_or_default();
                let row = line(&entry.id, title, arrival.text.clone());
                Some((Other::Message(entry.rev), row))
            }
            _ => None,
        }
    }
}

/// These Fonsos with what the phone calls them, or else with what the call does. Those that the phone doesn't know are asked for.
fn named(
    known: &Known,
    ids: impl IntoIterator<Item = String>,
    names: &BTreeMap<String, String>,
) -> Arc<[NamedFonso]> {
    let mut fonsos = known.named(ids);
    if fonsos
        .iter()
        .any(|its| its.name.is_none() && names.contains_key(&its.id))
    {
        let named = fonsos.iter().map(|its| NamedFonso {
            id: its.id.clone(),
            name: its.name.clone().or_else(|| names.get(&its.id).cloned()),
        });
        fonsos = named.collect();
    }
    fonsos
}

/// The end of what a command has printed, from the beginning of a line on.
fn end_of(text: &str) -> &str {
    let from = text.ceil_char_boundary(text.len().saturating_sub(LIVE));
    let end = &text[from..];
    match end.find('\n') {
        Some(line) if from > 0 => &end[line + 1..],
        _ => end,
    }
}

/// How many minutes the clock of this zone is ahead of UTC at this moment.
fn minutes_east(zone: Zone, at: i64) -> i32 {
    let ahead = zone.at(at).map(|at| {
        let shown = at.naive_local().and_utc().timestamp();
        (shown - at.timestamp()) / 60
    });
    ahead.and_then(|ahead| ahead.try_into().ok()).unwrap_or(0)
}

/// Whether a call that runs has only a part of its arguments, because the Fonso still writes them.
fn is_still_written(arguments: &str) -> bool {
    !serde_json::from_str::<Value>(arguments).is_ok_and(|its| its.is_object())
}

impl Shown {
    /// A call that has ended is stored a moment later. When it never is, nobody says so, and then it's waited for only a while. One that has
    /// ended long ago isn't waited for at all.
    pub(super) fn waits_for_the_store(&mut self, source: Source, now: Millis) {
        let is_awaited = self.other.is_none()
            && self.has_ended
            && self.copy.is_none()
            && self.whole == Whole::NotStored;
        if !is_awaited {
            self.stored_until = None;
            self.is_given_up = false;
            return;
        }
        if self.is_given_up {
            return;
        }
        let until = *self.stored_until.get_or_insert_with(|| {
            let entry = source.held.entry(&self.call);
            let ended = entry.and_then(|entry| entry.content.get("finishedAtMs")?.as_i64());
            let is_old = ended.is_some_and(|ended| source.now - ended > PATIENCE);
            if is_old { now } else { now + PATIENCE }
        });
        if now >= until {
            self.stored_until = None;
            self.is_given_up = true;
        }
    }

    /// Which drawing of what the command prints the maker's page shows, if it wants to have it by itself. It's the same output that the
    /// plain page shows, so nothing more is asked for.
    fn prints_for_the_page(&self) -> Option<u64> {
        (self.beside.needs_live() && self.shows_printed()).then_some(self.prints)
    }

    /// Takes over how a voice call or a message is now, and says whether anything of it is new.
    pub(super) fn take_other(&mut self, new: (Other, Call), source: Source) -> bool {
        let (new, row) = new;
        let is_same = match (&self.other, &new) {
            (Some(Other::VoiceCall(old, heading)), Other::VoiceCall(new, now)) => {
                Arc::ptr_eq(old, new) && heading == now && self.speaker == source.speaker
            }
            (Some(Other::Message(old)), Other::Message(new)) => old == new,
            _ => false,
        };
        self.is_held = true;
        if is_same && self.row == row && self.page != StepPage::Plain {
            return false;
        }
        let is_new = !is_same || self.row != row;
        self.row = row;
        match &new {
            Other::VoiceCall(item, heading) => {
                if let Item::CallCard(card) = &**item {
                    source.speaker.clone_into(&mut self.speaker);
                    let page = conversation(card, heading.clone(), source.speaker, source.language);
                    self.page = StepPage::VoiceCall(Box::new(page));
                }
            }
            Other::Message(_) if !is_same => {
                // Everything that the module has said with it, for the plain page.
                let entry = source.held.entry(&self.call);
                let known = entry.and_then(|entry| facts_of(entry, 0));
                let data = known.and_then(|known| known.call.input.clone());
                let data = data.map(|data| data.to_string());
                let arguments = first::Arguments {
                    json: data.as_deref(),
                    ..first::Arguments::default()
                };
                self.make_first("", arguments);
            }
            Other::Message(_) => {}
        }
        self.other = Some(new);
        is_new
    }
}

impl Steps {
    /// Whether the whole call is on its way. While a call runs whose message isn't stored, it isn't: that can take minutes.
    fn awaits_the_whole(&self) -> bool {
        let shown = &self.shown;
        match shown.whole {
            Whole::Reading => true,
            Whole::NotStored => {
                shown.stored_until.is_some()
                    || shown.copy.is_some()
                        && (shown.is_due
                            || shown.look_at.is_some()
                            || self.asking.has(|asks| *asks == Asks::Whole))
            }
            Whole::Here | Whole::Failed => false,
        }
    }

    /// Whether more is to come for the maker's page. Only what the computer has said makes an empty place one of which nothing was kept.
    fn rest(&self) -> Rest {
        let shown = &self.shown;
        let awaits = match shown.whole {
            Whole::Reading => true,
            // The message isn't stored yet, or its result wasn't there a moment ago and is looked for again.
            Whole::NotStored => {
                shown.copy.is_none()
                    || shown.is_due
                    || shown.look_at.is_some()
                    || self.asking.has(|asks| *asks == Asks::Whole)
            }
            Whole::Here | Whole::Failed => false,
        };
        match shown.beside.rest() {
            Rest::Comes => Rest::Comes,
            _ if awaits && !shown.beside.has_no_output() => Rest::Comes,
            Rest::Unread => Rest::Unread,
            Rest::Nothing if shown.whole == Whole::Failed => Rest::Unread,
            Rest::Nothing => Rest::Nothing,
        }
    }

    /// What the cards have to hear of the open page, if that's new. The page waits for the first answer, which comes at once unless something
    /// has to be read from the storage.
    pub fn tells_of_card(
        &mut self,
        around: Around,
        source: Source,
        zone: impl Fn(Zone) -> String,
    ) -> Option<PageCall> {
        let rest = self.rest();
        let comes = self.awaits_the_whole();
        let shown = &mut self.shown;
        if matches!(shown.other, Some(Other::VoiceCall(..))) {
            return None;
        }
        // One that is gone from the chat stays as it was.
        let entry = source.held.entry(&shown.call)?;
        let told = Told {
            chat: around.chat.clone(),
            rev: entry.rev,
            is_whole: shown.exact.is_some(),
            fonsos: around.fonsos.clone(),
            shells: self.shells.all().map(|shell| shell.task.clone()).collect(),
            works: around.works.clone(),
            files: around.files.clone(),
            beside: shown.beside.version,
            rest,
            live: shown.prints_for_the_page(),
            comes,
            has_arguments: shown.arguments.is_some(),
            names: around.names.clone(),
            words: around.words.cloned(),
            speaker: source.speaker.to_owned(),
        };
        if shown.told.as_ref() == Some(&told) {
            return None;
        }
        let known = facts_of(entry, 0)?;
        shown.works = shown.works.with(told.works.clone());
        let mut call = known.call;
        let is_a_call = shown.other.is_none();
        let tool = is_a_call.then(|| {
            let whole = shown.arguments.clone().map(|arguments| (arguments, false));
            let (arguments, is_cut) = whole.or_else(|| arguments_of(entry)).unzip();
            let is_cut = is_cut.unwrap_or(false);
            // There's no page for a half sentence. The rest comes in a moment.
            let is_half = call.runs && !is_cut && arguments.as_deref().is_none_or(is_still_written);
            Arc::new(ToolCall {
                tool: shown.tool.clone(),
                arguments,
                is_cut: is_cut || is_half,
                comes: comes || is_half,
                status: shown.exact.as_ref().and_then(|exact| exact.status.clone()),
                head: (shown.row.title.clone(), shown.row.detail.clone()),
                // Somebody who works for a Fonso has no id that anything leads to.
                fonso: match &self.work {
                    Some(_) => (String::new(), source.speaker.to_owned()),
                    None => (self.page.to_string(), source.speaker.to_owned()),
                },
                names: around.names.clone(),
                minutes_east: (
                    minutes_east(around.zone, source.now),
                    minutes_east(around.zone, call.began.unwrap_or(source.now)),
                ),
            })
        });
        let mut page = PageCall {
            name: shown.call.clone(),
            pin: known.pin,
            call: call.clone(),
            output: None,
            detail: shown.beside.kept.clone(),
            live: told.live.map(|seq| {
                let output = end_of(&shown.printed.body.text);
                Arc::new(json!({ "seq": seq, "output": output }))
            }),
            media: Vec::new(),
            reads: shown.beside.answers(),
            title: Some(shown.tool.clone()).filter(|tool| !tool.is_empty()),
            zone: zone(around.zone),
            can_open: Arc::new(CanOpen {
                fonsos: (*told.fonsos).clone(),
                shells: told.shells.clone(),
                works: shown.works.clone(),
                files: told.files.clone(),
            }),
            words: told.words.clone(),
            rest: told.rest,
            tool,
        };
        if let Some(exact) = &shown.exact {
            if let Some(input) = &exact.input {
                let whole = Arc::make_mut(&mut call);
                whole.input = Some(input.clone());
                whole.shortened.clear();
                page.call = call;
            }
            page.output.clone_from(&exact.output);
            let pictures = exact.media.iter();
            page.media = pictures.cloned().collect::<Vec<Media>>();
        }
        shown.waits |= shown.told.is_none();
        shown.told = Some(told);
        Some(page)
    }

    /// The page has a template, and it reads these beside the call.
    pub fn takes_needs(&mut self, needs: Needs) {
        self.shown.beside.takes(needs);
    }

    /// The page looks like this from now on.
    pub fn takes_a_card(&mut self, page: Page, names: BTreeMap<String, String>, known: &Known) {
        let shown = &mut self.shown;
        let fonsos = match &page {
            Page::Card(card) => phone_display::fonsos_in(&card.parts),
            Page::Goes(Opens::Fonso(id)) => [id.clone()].into(),
            _ => BTreeSet::new(),
        };
        shown.names = names;
        shown.fonsos = named(known, fonsos, &shown.names);
        shown.page = match page {
            Page::Plain => StepPage::Plain,
            Page::Comes => StepPage::Comes,
            Page::Goes(opens) => StepPage::Goes(opens),
            Page::Card(card) => StepPage::Card(card),
        };
        shown.waits = false;
        self.is_new = true;
    }

    /// The names of some Fonsos are others now.
    pub fn is_told_names(&mut self, known: &Known) {
        let ids = self.shown.fonsos.iter().map(|its| its.id.clone());
        let named = named(known, ids.collect::<Vec<_>>(), &self.shown.names);
        if named != self.shown.fonsos {
            self.shown.fonsos = named;
            self.is_new = true;
        }
    }

    /// Nobody draws a card just now, so the page comes without one.
    pub fn has_no_cards(&mut self) {
        self.shown.waits = false;
        self.shown.beside.lets_go();
    }

    /// The page shows another call than the one that the cards were told of last.
    pub fn is_untold(&self) -> bool {
        self.shown.told.is_none()
    }
}
