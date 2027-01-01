//! What lies over an open chat: one step of the work, and the search. The pages as a screen has them, and the commands on them.
//!
//! The chat stays open under both. What stays open under what is decided in the core's `covering`, and [`Phone`] goes along with it.

use std::collections::BTreeMap;

use phone_core::phone_chat::{
    CallState, Finding, First, Printing, Search, Step, StepLine, Text, What, Whole,
};
use phone_core::{
    CommandId, Kind, OnSearch, OnStep, OpenPage, OpenStep, PageInput, PageNumber, SearchNews,
    StepNews, TextNumber, View,
};
use serde_json::{Value, json};

use crate::deeds::Showing;
use crate::lines::{Beside, End, PageName, Refusal, SearchFor, SearchOf, StepOf, StepTo};
use crate::phone::Phone;
use crate::rows::{cut, files};
use crate::shown::{age, code, page};
use crate::talking::Looks;

/// Which opening of a page is here.
#[derive(Default)]
struct Opening {
    is_open: bool,
    /// `None` until its first batch has come.
    number: Option<PageNumber>,
    /// The one before. A batch of it can still be on its way.
    former: Option<PageNumber>,
}

/// A batch goes on from something that isn't here, so the page has to come whole.
pub struct Lost;

impl Opening {
    fn begins(&mut self) {
        self.ends();
        self.is_open = true;
    }

    fn ends(&mut self) {
        self.former = self.number.take().or(self.former);
        self.is_open = false;
    }

    /// Whether a batch belongs to this opening.
    fn takes(&mut self, number: PageNumber, is_whole: bool) -> Result<bool, Lost> {
        let is_other = self.number.is_some_and(|its| its != number);
        if !self.is_open || is_other || self.former == Some(number) {
            return Ok(false);
        }
        if self.number.is_none() && !is_whole {
            return Err(Lost);
        }
        self.number = Some(number);
        Ok(true)
    }
}

/// The page of a step.
#[derive(Default)]
pub struct StepPage {
    opening: Opening,
    step: Option<Step>,
    /// The lines that have come of each text.
    lines: BTreeMap<TextNumber, BTreeMap<u64, StepLine>>,
    /// So many letters of each text are written. `None` when the script hasn't asked for any.
    words: Option<usize>,
}

impl StepPage {
    fn begins(&mut self, words: Option<usize>) {
        self.closes();
        self.opening.begins();
        self.words = words;
    }

    pub fn closes(&mut self) {
        self.opening.ends();
        (self.step, self.words) = (None, None);
        self.lines.clear();
    }

    /// Says whether the batch was one for this page.
    pub fn take(&mut self, news: StepNews) -> Result<bool, Lost> {
        if !self.opening.takes(news.number, news.is_whole)? {
            return Ok(false);
        }
        if news.is_whole {
            self.lines.clear();
        }
        for some in news.lines {
            let lines = some.lines.lines.into_iter();
            let held = self.lines.entry(some.text).or_default();
            held.extend(lines.map(|line| (line.number, line)));
        }
        let first: BTreeMap<TextNumber, u64> = (news.step.texts().iter())
            .map(|text| (text.number, text.first))
            .collect();
        self.lines.retain(|text, lines| {
            let first = first.get(text);
            // The oldest lines of an output go when there are too many.
            first.is_some_and(|first| {
                *lines = lines.split_off(first);
                true
            })
        });
        self.step = Some(news.step);
        Ok(true)
    }

    pub fn is_there(&self) -> bool {
        self.step.is_some()
    }

    /// The whole call is here, and it's over.
    pub fn is_complete(&self) -> bool {
        self.step.as_ref().is_some_and(|step| {
            let runs = matches!(step.row.state, CallState::Runs | CallState::RunsBehind);
            step.whole == Whole::Here && !runs
        })
    }

    /// The last lines of a text that are here without a hole between them, and the number of the first.
    fn held(&self, text: &Text) -> (u64, String) {
        if let Some(whole) = &text.whole {
            return (text.first, whole.clone());
        }
        let mut held: Vec<&StepLine> = Vec::new();
        let lines = self.lines.get(&text.number).into_iter().flatten().rev();
        for (number, line) in lines {
            if held.last().is_some_and(|below| below.number != number + 1) {
                break;
            }
            held.push(line);
        }
        held.reverse();
        let first = held.first().map_or(text.first, |line| line.number);
        let words: Vec<String> = held.into_iter().map(words_of).collect();
        (first, words.join("\n"))
    }

    fn text(&self, text: &Text, words: Option<usize>) -> Value {
        let mut its = json!({"lines": text.lines, "bytes": text.bytes});
        if let Some(most) = words {
            let (from, held) = self.held(text);
            its["words"] = cut(&held, most).into();
            if from > 1 {
                its["from_line"] = from.into();
            }
        }
        its
    }

    /// What the call was asked to do.
    fn asked(&self, first: &First, words: Option<usize>) -> Value {
        // Paths and names are words, too.
        let private = |text: &str| words.map(|_| text.to_owned());
        match first {
            First::Nothing => Value::Null,
            First::Command {
                command,
                folder,
                about,
            } => json!({
                "kind": "command",
                "command": self.text(command, words),
                "folder": folder.as_deref().and_then(private),
                "about": about.as_ref().map(|about| self.text(about, words)),
            }),
            First::Change(change) => json!({
                "kind": "change",
                "path": change.path.as_deref().and_then(private),
                "files": change.files,
                "changes": change.changes,
                "added": change.added,
                "removed": change.removed,
                "text": self.text(&change.lines, words),
            }),
            First::Read { path, lines } => {
                json!({"kind": "read", "path": private(path), "lines": lines})
            }
            First::Fields(fields) => {
                let fields = fields.iter().map(|field| {
                    json!({"name": private(&field.name), "value": self.text(&field.value, words)})
                });
                json!({"kind": "fields", "fields": fields.collect::<Vec<_>>()})
            }
            First::Arguments(text) => json!({"kind": "arguments", "text": self.text(text, words)}),
        }
    }

    fn output(&self, output: &Printing, words: Option<usize>) -> Value {
        let mut its = self.text(&output.text, words);
        its["is"] = code(&output.from).into();
        its["earlier_bytes"] = output.earlier.into();
        its
    }

    /// The page as JSON. Without a number of words, only how long everything is.
    pub fn json(&self, fonso: &str, words: Option<usize>) -> Option<Value> {
        let step = self.step.as_ref()?;
        let words = words.or(self.words);
        let place = step.place;
        let end = step.end.as_ref().map(|end| {
            json!({"code": end.code, "signal": end.signal, "why": end.why, "ended_ms": age(end.at)})
        });
        let began = Some(step.row.began).filter(|began| *began > 0);
        Some(json!({
            "page": "step",
            "fonso": fonso,
            "call": &*step.call,
            "place": place.map(|(number, of)| json!({"number": number, "of": of})),
            "has_before": step.has_before,
            "has_next": step.has_next,
            "tool": step.tool,
            "is": code(&step.row.state),
            "failed": step.row.failed,
            "whole": code(&step.whole),
            "complete": self.is_complete(),
            "began_ms": age(began),
            "took": Some(&step.row.took).filter(|took| !took.is_empty()),
            "in": self.asked(&step.first, words),
            "shortened": step.is_shortened,
            "out": step.output.as_ref().map(|output| self.output(output, words)),
            "out_bytes": step.size,
            "end": end,
            "pictures": step.pictures.len(),
            "files": files(&step.files, words.is_some()),
        }))
    }
}

/// A line as somebody reads it. Those of a change have their sign.
fn words_of(line: &StepLine) -> String {
    match &line.what {
        What::Head(head) => head.path.clone(),
        What::New(_) => format!("+ {}", line.text),
        What::Gone(_) => format!("- {}", line.text),
        What::Same { .. } => format!("  {}", line.text),
        _ => line.text.clone(),
    }
}

/// The search in a chat.
#[derive(Default)]
pub struct SearchPage {
    opening: Opening,
    search: Option<Search>,
    /// So many batches have come.
    batches: u64,
    words: Option<usize>,
}

impl SearchPage {
    fn begins(&mut self, words: Option<usize>) {
        self.closes();
        self.opening.begins();
        self.words = words;
    }

    pub fn closes(&mut self) {
        self.opening.ends();
        (self.search, self.words) = (None, None);
    }

    /// Says whether the batch was one for this page.
    pub fn take(&mut self, news: SearchNews) -> Result<bool, Lost> {
        if !self.opening.takes(news.number, news.is_whole)? {
            return Ok(false);
        }
        let before = self.search.take().filter(|_| !news.is_whole);
        let mut hits = before.map(|before| before.hits).unwrap_or_default();
        hits.extend(news.hits);
        self.search = Some(Search {
            state: news.state,
            hits,
            has_more: news.has_more,
            // The bridge has it as words, which no command of this program reads.
            gap: None,
        });
        self.batches += 1;
        Ok(true)
    }

    pub fn is_there(&self) -> bool {
        self.search.is_some()
    }

    /// The hits are here, and nothing is being looked for.
    pub fn is_complete(&self) -> bool {
        (self.search.as_ref()).is_some_and(|search| search.state == Finding::Found)
    }

    pub fn json(&self, fonso: &str, words: Option<usize>) -> Option<Value> {
        let search = self.search.as_ref()?;
        let words = words.or(self.words);
        let hits = search.hits.iter().enumerate().map(|(number, hit)| {
            let mut its = json!({
                "number": number,
                "message": hit.message,
                "from": code(&hit.from),
                "at_ms": age(hit.at),
                "length": hit.words.chars().count(),
                "marks": hit.marks.len(),
            });
            if let Some(most) = words {
                its["words"] = cut(&hit.words, most).into();
            }
            its
        });
        Some(json!({
            "page": "search",
            "fonso": fonso,
            "state": code(&search.state),
            "complete": self.is_complete(),
            "more": search.has_more,
            "hits": hits.collect::<Vec<_>>(),
        }))
    }
}

impl Phone {
    /// Closes what doesn't stay open under this page.
    fn closes_over(&mut self, shown: &View) {
        let is_search = *shown == View::Search;
        let is_at_a_hit = self.at_a_hit && matches!(shown, View::Chat | View::Step);
        if *shown != View::Step {
            self.pages.step.closes();
        }
        if !is_search && !is_at_a_hit {
            self.pages.search.closes();
        }
        self.at_a_hit = is_at_a_hit;
    }

    /// The person opens a step or the search over the open chat.
    fn opens_over(&mut self, view: View, open: OpenPage, words: Option<usize>) -> CommandId {
        self.closes_over(&view);
        match view {
            View::Step => self.pages.step.begins(words),
            _ => self.pages.search.begins(words),
        }
        self.covers(view);
        self.command(Kind::Open(open))
    }

    /// The person goes back to a page that has stayed open.
    fn shows_again(&mut self, view: View) {
        self.closes_over(&view);
        self.covers(view.clone());
        self.command(Kind::Show(view));
    }

    /// The person wants to see this chat, and a step or the search lies over it. It's still open, so it isn't opened anew.
    pub fn uncovers_the_chat(&mut self, named: &str) {
        let is_covered = matches!(self.view(), View::Step | View::Search);
        if is_covered && self.pages.chat_of(named).is_some() {
            self.shows_again(View::Chat);
        }
    }

    /// Brings a step or the search to the screen. It has to be open.
    pub fn shows_over(
        &mut self,
        view: View,
        named: &str,
        words: Option<usize>,
    ) -> Result<(), Refusal> {
        let is_open = match view {
            View::Step => self.pages.step_of(named).is_some(),
            _ => self.pages.search_of(named).is_some(),
        };
        if !is_open {
            return Err(not_shown());
        }
        if *self.view() != view {
            self.shows_again(view.clone());
        }
        let held = match view {
            View::Step => &mut self.pages.step.words,
            _ => &mut self.pages.search.words,
        };
        *held = words.or(*held);
        Ok(())
    }

    /// The person goes on from a hit to the newest messages, and then nobody goes back to the others.
    pub fn goes_on_from_the_hit(&mut self) {
        if std::mem::take(&mut self.at_a_hit) {
            self.pages.search.closes();
        }
    }

    fn goes_to_a_hit(&mut self, message: String) {
        let Some(number) = self.pages.search.opening.number else {
            return;
        };
        let input = PageInput::Search(OnSearch::GoTo(message));
        self.command(Kind::OnPage(number, input));
        // The core shows the chat by itself, with the search under it.
        self.at_a_hit = true;
        self.closes_over(&View::Chat);
        self.covers(View::Chat);
    }
}

fn not_shown() -> Refusal {
    let message = "this page isn't there; \"step\" and \"search\" open them";
    Refusal::new("not_shown", message)
}

fn closed() -> Option<End> {
    let message = "another page was opened before it was there";
    Some(Err(Refusal::new("closed", message)))
}

/// A command about a step or the search.
pub struct Over {
    fonso: String,
    words: Option<usize>,
    shows: Showing,
    does: Does,
}

enum Does {
    OpenStep(String, Option<CommandId>),
    /// To the step beside this one: which step the page had before.
    GoBeside(Beside, Option<std::sync::Arc<str>>),
    Search {
        text: String,
        command: Option<CommandId>,
        is_typed: bool,
    },
    /// How many batches the page had before.
    More(Option<u64>),
    Hit(usize, Option<Looks>),
}

impl Over {
    fn new(fonso: String, words: Option<usize>, does: Does) -> Self {
        let name = PageName::Chat {
            fonso: fonso.clone(),
            level: None,
            words: None,
        };
        Self {
            fonso,
            words,
            shows: Showing::new(name),
            does,
        }
    }

    pub fn step(of: StepOf) -> Self {
        let does = match of.to {
            StepTo::Call { call } => Does::OpenStep(call, None),
            StepTo::Beside { to } => Does::GoBeside(to, None),
        };
        Self::new(of.fonso, of.words, does)
    }

    pub fn search(of: SearchOf) -> Self {
        let does = match of.what {
            SearchFor::Text { text } => Does::Search {
                text,
                command: None,
                is_typed: false,
            },
            SearchFor::More { .. } => Does::More(None),
            SearchFor::Hit { hit } => Does::Hit(hit, None),
        };
        Self::new(of.fonso, of.words, does)
    }

    /// The page that the command is about.
    pub fn page(&self) -> PageName {
        let (fonso, words) = (self.fonso.clone(), self.words);
        match &self.does {
            Does::OpenStep(..) | Does::GoBeside(..) => PageName::Step { fonso, words },
            _ => PageName::Search { fonso, words },
        }
    }

    /// The number of the open chat, once its rows are here. A chat that isn't open yet is opened.
    fn chat(&mut self, phone: &mut Phone) -> Option<Result<PageNumber, Refusal>> {
        if phone.pages.chat_of(&self.fonso).is_none()
            && let Err(why) = self.shows.is_there(phone)?
        {
            return Some(Err(why));
        }
        let chat = phone.pages.chat_of(&self.fonso)?;
        chat.number.filter(|_| chat.is_settled()).map(Ok)
    }

    fn ends_with_its_page(&self, phone: &Phone) -> Option<End> {
        page(&phone.pages, &self.page()).map(Ok)
    }

    pub fn goes_on(&mut self, phone: &mut Phone) -> Option<End> {
        match &self.does {
            Does::OpenStep(call, None) => {
                let call = call.clone();
                let chat = match self.chat(phone)? {
                    Ok(chat) => chat,
                    Err(why) => return Some(Err(why)),
                };
                let open = OpenPage::Step(OpenStep {
                    chat,
                    call: call.clone(),
                });
                let command = phone.opens_over(View::Step, open, self.words);
                self.does = Does::OpenStep(call, Some(command));
                None
            }
            Does::OpenStep(_, Some(command)) => {
                if let Some(why) = phone.was_refused(*command) {
                    let message = "the page of the chat has no step with this name";
                    return Some(Err(Refusal::new(why, message)));
                }
                self.has_read_the_step(phone, None)
            }
            Does::GoBeside(to, from) => {
                if let Some(from) = from {
                    return self.has_read_the_step(phone, Some(from));
                }
                let Some(page) = phone.pages.step_of(&self.fonso) else {
                    return Some(Err(not_shown()));
                };
                let (step, number) = page.step.as_ref().zip(page.opening.number)?;
                let (is_there, input) = match to {
                    Beside::Next => (step.has_next, OnStep::Next),
                    Beside::Before => (step.has_before, OnStep::Before),
                };
                if !is_there {
                    let message = "there's no step on this side";
                    return Some(Err(Refusal::new("no_such_step", message)));
                }
                let from = step.call.clone();
                phone.command(Kind::OnPage(number, PageInput::Step(input)));
                phone.pages.step.words = self.words.or(phone.pages.step.words);
                self.does = Does::GoBeside(*to, Some(from));
                None
            }
            Does::Search { command: None, .. } => {
                let chat = match self.chat(phone)? {
                    Ok(chat) => chat,
                    Err(why) => return Some(Err(why)),
                };
                let opens = phone.opens_over(View::Search, OpenPage::Search(chat), self.words);
                if let Does::Search { command, .. } = &mut self.does {
                    *command = Some(opens);
                }
                None
            }
            Does::Search {
                command: Some(command),
                is_typed,
                text,
            } => {
                if let Some(why) = phone.was_refused(*command) {
                    let message = "the app doesn't open the search";
                    return Some(Err(Refusal::new(why, message)));
                }
                if !is_typed {
                    if *phone.view() != View::Search {
                        return closed();
                    }
                    let number = phone.pages.search.opening.number?;
                    let typed = PageInput::Search(OnSearch::Types(text.clone()));
                    phone.command(Kind::OnPage(number, typed));
                    if let Does::Search { is_typed, .. } = &mut self.does {
                        *is_typed = true;
                    }
                    return None;
                }
                self.has_found(phone)
            }
            Does::More(None) => {
                let page = phone.pages.search_of(&self.fonso);
                let Some(page) = page.filter(|_| *phone.view() == View::Search) else {
                    return Some(Err(not_shown()));
                };
                let (search, number) = page.search.as_ref().zip(page.opening.number)?;
                if !search.has_more {
                    return self.ends_with_its_page(phone);
                }
                self.does = Does::More(Some(page.batches));
                phone.command(Kind::OnPage(number, PageInput::Search(OnSearch::More)));
                None
            }
            Does::More(Some(before)) => {
                if phone.pages.search.batches == *before {
                    return None;
                }
                self.has_found(phone)
            }
            Does::Hit(..) => self.goes_to_the_hit(phone),
        }
    }

    /// Ends when the page has another step than `from` and has read it, or can't.
    fn has_read_the_step(&self, phone: &Phone, from: Option<&str>) -> Option<End> {
        if *phone.view() != View::Step {
            return closed();
        }
        let step = phone.pages.step_of(&self.fonso)?.step.as_ref()?;
        let is_read = step.whole != Whole::Reading && from != Some(&*step.call);
        is_read.then(|| self.ends_with_its_page(phone))?
    }

    fn has_found(&self, phone: &Phone) -> Option<End> {
        if *phone.view() != View::Search {
            return closed();
        }
        let search = phone.pages.search_of(&self.fonso)?.search.as_ref()?;
        let message = "the messages of this chat can't be searched now";
        match search.state {
            Finding::Nothing | Finding::Looking => None,
            Finding::Found => self.ends_with_its_page(phone),
            Finding::Failed | Finding::NotAvailable => {
                Some(Err(Refusal::new(code(&search.state), message)))
            }
        }
    }

    fn goes_to_the_hit(&mut self, phone: &mut Phone) -> Option<End> {
        let Does::Hit(number, looks) = &mut self.does else {
            return None;
        };
        if let Some(looks) = looks {
            return looks.arrives(phone.pages.chat_of(&self.fonso)?);
        }
        let Some(page) = phone.pages.search_of(&self.fonso) else {
            return Some(Err(not_shown()));
        };
        let search = page.search.as_ref()?;
        let Some(hit) = search.hits.get(*number) else {
            let message = "the search has no hit with this number";
            return Some(Err(Refusal::new("no_such_hit", message)));
        };
        let message = hit.message.clone();
        *looks = Some(Looks::begins(phone.pages.chat_of(&self.fonso)?));
        phone.goes_to_a_hit(message);
        None
    }
}
