//! The history of answers, in the toy world.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock};

use permission_words::{CheckBy, Sentence};
use phone_all::{AboutHistory, History, HistoryPage, OnHistory, OpenHistory};
use phone_feature::causes::Language;
use phone_feature::world::{Dice, Said, Toy, run};
use phone_feature::{
    Call, Checked, ComputerKey, Event, Face, Facts, Failure, Feature, FonsoId, Millis, Now, Number,
    Order, Portrait, PortraitSize, Random, Reach, TapEnd, Whose as Of,
};
use phone_history::{
    By, CardText, Choices, DELETE, Deleting, Device, DeviceKind, Effect, Empty, EntryWording,
    Given, HISTORY, Kind, Missing, More, Named, Page, Row, RowKey, What, Who, Whose,
};
use serde_json::{Value, json};

use crate::by_hand::{PAGE, Phone, computer, differences, facts, key, later, not_there, words};

const PAGES: &str = include_str!("../../fixtures/answer-history-v1/pages.json");
const MEMBERS: &str = include_str!("../../fixtures/answer-history-v1/members.json");
const DELETED: &str = include_str!("../../fixtures/answer-history-v1/deleted.json");

#[test]
fn the_calls_are_a_question_and_a_change() {
    use phone_wire::{
        operations::{Kind, kind_of},
        services::CINGULATE,
    };
    assert_eq!(kind_of(CINGULATE, HISTORY), Some(Kind::Question));
    assert_eq!(kind_of(CINGULATE, DELETE), Some(Kind::Change));
}

/// The recorded entries that the toy computers write down, by their summary. `expected` says how each looks as a row.
const VAULT: usize = 0;
const QUICK_SESSION: usize = 1;
const AT_THE_COMPUTER: usize = 2;
const WORKER: usize = 3;
const NOT_KNOWN_HERE: usize = 4;
const FONSO_ALLOWED: usize = 5;
const FONSO_DIDNT: usize = 6;
const VAULT_FOR_TWO: usize = 7;
const OLD_PHONE: usize = 8;
const DELETE_ENTRY: usize = 9;
const SUMMARIES: [&str; 10] = [
    "Secret weather-key, sent only to api.weather.example/v1. For Cedar, on 2 computers.",
    "Run: rm -r old-plans",
    "Change /Users/zoe/garden/plan.md",
    "Run a command outside the sandbox",
    "Open the garden forum?",
    "Read /Users/zoe/garden/beds.csv",
    "Change /Users/zoe/taxes",
    "2 permissions for 2 Fonsos, on 2 computers.",
    "Open the weather page?",
    "History deleted",
];

type Wording<'a> = (&'static str, Vec<(&'a str, Option<String>)>);

fn shown_words(words: Option<&EntryWording>) -> Option<Wording<'_>> {
    words.map(|words| {
        (
            words.language,
            words
                .texts
                .iter()
                .map(|(path, paragraphs)| {
                    (
                        path.as_str(),
                        paragraphs.as_ref().map(card_words::filed::plain),
                    )
                })
                .collect(),
        )
    })
}

fn list_words(language: &'static str, summary: &str, answer: &str) -> Wording<'static> {
    (
        language,
        vec![
            ("summary", Some(summary.to_owned())),
            ("choice/answer", Some(answer.to_owned())),
        ],
    )
}

/// The recorded entries as texts, with places for what is another thing in each toy entry.
static SAMPLES: LazyLock<Vec<String>> = LazyLock::new(|| {
    let mut all = Vec::new();
    for file in [PAGES, MEMBERS, DELETED] {
        let file: Value = serde_json::from_str(file).expect("JSON");
        for step in file["steps"].as_array().expect("steps") {
            let entries = step["reply"]["result"]["entries"].as_array();
            all.extend(entries.into_iter().flatten().cloned());
        }
    }
    let sample = |summary: &&str| {
        let entry = all.iter().find(|entry| entry["summary"] == **summary);
        let mut entry = entry.expect("it's recorded").clone();
        (entry["id"], entry["answeredAtMs"]) = (json!("@id"), json!("@at"));
        entry.to_string()
    };
    SUMMARIES.iter().map(sample).collect()
});

/// Something that a computer has written down.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Written {
    /// Its place in all that the computer has ever written.
    number: u64,
    at: Millis,
    /// Which sample.
    what: usize,
    /// The Fonsos in the places of the sample's Cedar and Marble.
    cedar: usize,
    marble: usize,
}

fn fonso(number: usize) -> Named {
    Named {
        id: format!("fonso-{number}").into(),
        name: Some(format!("Fonso {number}").into()),
    }
}

impl Written {
    fn id(&self) -> String {
        format!("entry-{}", self.number)
    }

    fn json(&self) -> String {
        let fonso = |number: usize| format!("fonso-{number}");
        let sample = &SAMPLES[self.what];
        let sample = match self.what {
            // Given on this phone, which has this name in the toy world.
            QUICK_SESSION | DELETE_ENTRY => {
                sample.replace("11111111111111111111111111111111", "device-1")
            }
            _ => sample.clone(),
        };
        sample
            .replace("@id", &self.id())
            .replace("\"@at\"", &self.at.to_string())
            .replace("agent-cedar", &fonso(self.cedar))
            .replace("agent-marble", &fonso(self.marble))
    }

    /// How its row looks, without the name of its computer. Written by hand from the samples.
    fn expected(&self, computer: &ComputerKey) -> Row {
        let (cedar, marble) = (fonso(self.cedar), fonso(self.marble));
        let text = |text: &str| CardText {
            text: text.to_owned(),
            at: phone_approval::At::AsWritten,
        };
        let worker = || Who::Worker {
            of: cedar.clone(),
            title: Some(text("Water the beds")),
        };
        let vault = || Who::Other(text("Credential Vault"));
        let phone = || {
            By::You(Device::Other {
                name: "Zoe's phone".into(),
                kind: DeviceKind::Phone,
            })
        };
        let here = || By::You(Device::AlfonsoOn("studio".into()));
        let once = (Effect::Allowed, "Allowed once");
        let no = (Effect::NotAllowed, "Not allowed");
        let request = |kind: &str| What::Request(Kind::from(kind.to_owned()));
        let (what, who, for_whom, by, (effect, answer)) = match self.what {
            VAULT => (request("grant"), vault(), vec![cedar.clone()], phone(), no),
            QUICK_SESSION => {
                let who = Who::Other(text("Quick session"));
                (
                    request("tool_permission"),
                    who,
                    vec![],
                    By::You(Device::ThisPhone),
                    no,
                )
            }
            AT_THE_COMPUTER => {
                let answer = (Effect::Allowed, "Always allowed");
                let who = Who::Fonso(marble);
                (request("tool_permission"), who, vec![], here(), answer)
            }
            WORKER => (request("sandbox_escape"), worker(), vec![], phone(), once),
            NOT_KNOWN_HERE => {
                let birch = Named {
                    id: "agent-birch".into(),
                    name: Some("Birch".into()),
                };
                let who = Who::Fonso(birch);
                (request("consent"), who, vec![], here(), no)
            }
            FONSO_ALLOWED | FONSO_DIDNT => {
                let answer = if self.what == FONSO_ALLOWED { once } else { no };
                let by = By::Fonso(cedar.clone());
                (request("tool_permission"), worker(), vec![], by, answer)
            }
            VAULT_FOR_TWO => {
                let both = vec![cedar.clone(), marble];
                (request("grant"), vault(), both, phone(), no)
            }
            OLD_PHONE => {
                let by = By::You(Device::NoLongerPaired {
                    name: Some("Zoe's old phone".into()),
                    kind: DeviceKind::Phone,
                });
                let who = Who::Fonso(cedar.clone());
                (request("consent"), who, vec![], by, once)
            }
            _ => {
                let answer = (Effect::Deleted, "Deleted");
                let by = By::You(Device::ThisPhone);
                (What::HistoryDeleted, Who::NotNamed, vec![], by, answer)
            }
        };
        Row {
            key: RowKey::from(&*format!("{computer}\n{}", self.id())),
            at: self.at,
            who,
            for_whom,
            what,
            asked: Some(text(SUMMARIES[self.what])),
            given: Given {
                effect,
                answer: Some(text(answer)),
            },
            by,
            computer: None,
            wording: None,
        }
    }

    fn is_by_a_fonso(&self) -> bool {
        matches!(self.what, FONSO_ALLOWED | FONSO_DIDNT)
    }

    fn is_for(&self, agent: &str) -> bool {
        let (cedar, marble) = (fonso(self.cedar).id, fonso(self.marble).id);
        let is = |fonso: &FonsoId| fonso.as_str() == agent;
        match self.what {
            QUICK_SESSION | DELETE_ENTRY => false,
            NOT_KNOWN_HERE => agent == "agent-birch",
            AT_THE_COMPUTER => is(&marble),
            VAULT_FOR_TWO => is(&cedar) || is(&marble),
            _ => is(&cedar),
        }
    }

    fn fits(&self, params: &Value) -> bool {
        let by = match self.is_by_a_fonso() {
            true => "fonso",
            false => "person",
        };
        let agent = params["agent_id"].as_str();
        params.get("answered_by").is_none_or(|its| its == by)
            && agent.is_none_or(|agent| self.is_for(agent))
    }
}

/// What a computer is asked for the first part with these choices.
fn params(choices: &Choices) -> Value {
    let mut params = json!({"limit": 50});
    match choices.by {
        Whose::You => params["answered_by"] = "person".into(),
        Whose::YourFonsos => params["answered_by"] = "fonso".into(),
        Whose::Everybody => {}
    }
    if let Some(fonso) = &choices.fonso {
        params["agent_id"] = fonso.as_str().into();
    }
    params
}

/// How often the lives of this test have got to what matters. A page that shows nothing would keep every promise, too.
#[derive(Default)]
struct Reached {
    /// Every computer has been read down to the end of the list, and it had rows.
    whole_lists: AtomicUsize,
    /// A list of several computers.
    joined_lists: AtomicUsize,
    /// A computer is named at the end, because nobody has read it again.
    named: AtomicUsize,
    empty: AtomicUsize,
    more_below: AtomicUsize,
    /// Two rows of two computers read the same.
    same_words: AtomicUsize,
    right_answers: AtomicUsize,
    faces: AtomicUsize,
    /// Deletes that have arrived, and after how many steps the page says what became of one.
    deletes: AtomicUsize,
    done: AtomicUsize,
    still_there: AtomicUsize,
    not_known: AtomicUsize,
    not_verified: AtomicUsize,
    no_check: AtomicUsize,
    not_reached: AtomicUsize,
    refused: AtomicUsize,
}

fn counts(what: &AtomicUsize) {
    what.fetch_add(1, Ordering::Relaxed);
}

/// Three computers that write down answers.
struct Computers {
    now: Millis,
    /// From the oldest to the newest.
    written: BTreeMap<ComputerKey, Vec<Written>>,
    /// How many entries each has ever written, and how often its history was deleted.
    last: BTreeMap<ComputerKey, u64>,
    deleted: BTreeMap<ComputerKey, usize>,
    /// What each has said to a question for a first part since the page was opened, by the words of the question. Newest first, and
    /// all of it, also what stands in later parts.
    said: BTreeMap<(ComputerKey, String), Vec<Vec<Written>>>,
    /// What somebody holds who has asked for an older part after everything was deleted elsewhere: the entries above it as they were said
    /// before, and below them only what is still there. The phone hears of the delete when it reads the first part again.
    left: BTreeMap<(ComputerKey, String), Vec<Vec<Written>>>,
    /// The computers for which a yes was given. `true` while no delete has arrived for it.
    yes: BTreeMap<ComputerKey, bool>,
    wrong: Option<String>,
    reached: Arc<Reached>,
}

fn any_computer(dice: &mut Dice) -> ComputerKey {
    key(u32::try_from(dice.below(3)).expect("small") + 1)
}

impl Computers {
    fn new(dice: &mut Dice, reached: Arc<Reached>) -> Self {
        let mut computers = Self {
            now: 1_800_000_000_000,
            written: BTreeMap::new(),
            last: BTreeMap::new(),
            deleted: BTreeMap::new(),
            said: BTreeMap::new(),
            left: BTreeMap::new(),
            yes: BTreeMap::new(),
            wrong: None,
            reached,
        };
        let now = computers.now;
        for number in 1..=3 {
            // On two computers often in the same millisecond.
            let count = dice.below(14);
            for at in (1..=count).rev() {
                computers.now = now - 60_000 * i64::try_from(at).expect("small");
                computers.writes(&key(number), dice);
            }
        }
        computers.now = now;
        computers
    }

    fn write(&mut self, computer: &ComputerKey, what: usize, cedar: usize, marble: usize) {
        let number = self.last.entry(computer.clone()).or_default();
        *number += 1;
        let entry = Written {
            number: *number,
            at: self.now,
            what,
            cedar,
            marble,
        };
        self.written
            .entry(computer.clone())
            .or_default()
            .push(entry);
    }

    fn writes(&mut self, computer: &ComputerKey, dice: &mut Dice) {
        let (cedar, more) = (dice.below(4), 1 + dice.below(3));
        let what = dice.below(DELETE_ENTRY);
        self.write(computer, what, cedar, (cedar + more) % 4);
    }

    /// Everything goes, and one entry says so. Says how many have gone.
    fn deletes(&mut self, computer: &ComputerKey) -> usize {
        let its = self.written.entry(computer.clone()).or_default();
        let count = std::mem::take(its).len();
        *self.deleted.entry(computer.clone()).or_default() += 1;
        self.write(computer, DELETE_ENTRY, 0, 0);
        count
    }

    /// This computer's part of the list, if what is shown of it is what it has said.
    fn part_of(
        &self,
        computer: &ComputerKey,
        page: &Page,
        note: Option<&Missing>,
    ) -> Result<(Vec<Written>, bool), String> {
        let start = format!("{computer}\n");
        let its = |row: &&Arc<Row>| row.key.as_str().starts_with(&start);
        let shown: Vec<&str> = (page.rows.iter().filter(its))
            .map(|row| &row.key.as_str()[start.len()..])
            .collect();
        let asked = (computer.clone(), params(&page.choices).to_string());
        let said = self.said.get(&asked).map(Vec::as_slice).unwrap_or_default();
        let left = self.left.get(&asked).map(Vec::as_slice).unwrap_or_default();
        // A computer that isn't named was read as it was asked last. Only the reading that finds out what became of a delete asks in the
        // same words, and doesn't change the list.
        let is_exact = note.is_none() && !self.yes.contains_key(computer);
        let said = match is_exact {
            true => &said[said.len().saturating_sub(1)..],
            false => said,
        };
        let last = page.rows.last();
        let is_below = |entry: &Written| {
            let row = last.map(|row| (Reverse(row.at), row.key.as_str().split('\n').next()));
            row.is_some_and(|row| (Reverse(entry.at), Some(computer.as_str())) >= row)
        };
        let fits = |all: &&Vec<Written>| {
            let ids = all.iter().map(Written::id);
            let starts = ids.take(shown.len()).eq(shown.iter().copied());
            let next = all.get(shown.len());
            let is_whole =
                next.is_none_or(|next| note.is_some() || page.more == More::Can && is_below(next));
            starts && is_whole
        };
        match said.iter().rev().chain(left.iter().rev()).find(fits) {
            Some(all) => Ok((all[..shown.len()].to_vec(), all.len() == shown.len())),
            None if note.is_some() && shown.is_empty() => Ok((Vec::new(), false)),
            None => {
                let said: Vec<Vec<String>> = (said.iter())
                    .map(|all| all.iter().map(Written::id).collect())
                    .collect();
                Err(format!(
                    "{computer} has said {said:?}, and {shown:?} are shown"
                ))
            }
        }
    }

    fn deletions_are_right(&self, page: &Page) -> Result<(), String> {
        for deletion in &page.deletions {
            let computer = &deletion.computer.key;
            let reached = &self.reached;
            let has_arrived = self.yes.get(computer) == Some(&false);
            let (is_right, count) = match &deletion.state {
                Deleting::Verifying | Deleting::Sending | Deleting::Checking => {
                    match deletion.is_over {
                        true => return Err(format!("{:?} is over", deletion.state)),
                        false => continue,
                    }
                }
                Deleting::Done => (self.deleted.contains_key(computer), &reached.done),
                Deleting::StillThere => (!has_arrived, &reached.still_there),
                Deleting::NotKnown => (true, &reached.not_known),
                Deleting::NotVerified => (!has_arrived, &reached.not_verified),
                Deleting::NoCheck(_) => (!has_arrived, &reached.no_check),
                Deleting::NotReached => (!has_arrived, &reached.not_reached),
                Deleting::Refused { .. } => (!has_arrived, &reached.refused),
            };
            if !is_right || !deletion.is_over {
                return Err(format!("{computer} isn't {:?}", deletion.state));
            }
            counts(count);
        }
        Ok(())
    }

    fn answer_is_right(&self, page: &HistoryPage, facts: &Facts) -> Result<(), String> {
        let Some(open) = &page.answer else {
            return Ok(());
        };
        let its = &open.its;
        let computer = &its.computer.key;
        let mut said = self.said.iter().filter(|((of, _), _)| of == computer);
        let said = said.find_map(|(_, said)| {
            let mut all = said.iter().flatten();
            all.find(|its_entry| its_entry.expected(computer).key == its.key)
        });
        let entry = said.ok_or("nobody has said the open answer")?;
        let row = entry.expected(computer);
        let shown = (&its.who, &its.for_whom, &its.given, &its.by, its.at);
        if shown != (&row.who, &row.for_whom, &row.given, &row.by, row.at) {
            return Err(format!("{shown:?} isn't {row:?}"));
        }
        let lasts = match entry.what {
            AT_THE_COMPUTER => vec![fonso(entry.marble)],
            _ => Vec::new(),
        };
        if its.permissions_of != lasts || its.summary != row.asked {
            return Err(format!("{its:?} isn't {row:?}"));
        }
        let head = match &its.who {
            Who::Fonso(fonso) | Who::Worker { of: fonso, .. } => Some(Portrait {
                of: Of::Fonso(fonso.id.clone()),
                size: PortraitSize::Head,
            }),
            Who::Part(_) | Who::Other(_) | Who::NotNamed => None,
        };
        if open.face != head.map(|head| facts.face(&head)) {
            return Err("the answer has another face".to_owned());
        }
        counts(&self.reached.right_answers);
        Ok(())
    }

    /// Everybody that the page names has the face that the facts have.
    fn faces_are_right(&self, page: &HistoryPage, facts: &Facts) -> Result<(), String> {
        let mut named: BTreeSet<&FonsoId> = BTreeSet::new();
        let answer = page.answer.iter().map(|open| &open.its);
        let answer = answer.map(|its| (&its.who, &its.for_whom, &its.by));
        let rows = page.its.rows.iter();
        let rows = rows.map(|row| (&row.who, &row.for_whom, &row.by));
        for (who, for_whom, by) in rows.chain(answer) {
            if let Who::Fonso(its) | Who::Worker { of: its, .. } = who {
                named.insert(&its.id);
            }
            if let By::Fonso(its) = by {
                named.insert(&its.id);
            }
            named.extend(for_whom.iter().map(|its| &its.id));
        }
        if !page.its.is_about_one {
            named.extend(page.its.fonsos.iter().map(|its| &its.id));
        }
        let face = |fonso: &FonsoId| {
            let (of, size) = (Of::Fonso(fonso.clone()), PortraitSize::Row);
            (fonso.clone(), facts.face(&Portrait { of, size }))
        };
        let faces: BTreeMap<FonsoId, Face> = named.into_iter().map(face).collect();
        let shown = page.faces.iter();
        let shown: BTreeMap<_, _> = shown
            .map(|its| (its.fonso.clone(), its.face.clone()))
            .collect();
        if shown != faces || page.faces.len() != faces.len() {
            return Err(differences(&shown, &faces));
        }
        if faces.values().any(|face| face.file.is_some()) {
            counts(&self.reached.faces);
        }
        Ok(())
    }
}

/// Every row that reads like one of another computer names its own.
fn with_names(mut rows: Vec<(ComputerKey, Row)>) -> Vec<(Row, Option<ComputerKey>)> {
    let mut on: BTreeMap<String, BTreeSet<ComputerKey>> = BTreeMap::new();
    let reads = |row: &Row| {
        format!(
            "{:?}",
            (&row.who, &row.for_whom, &row.asked, &row.given, &row.by)
        )
    };
    for (computer, row) in &rows {
        on.entry(reads(row)).or_default().insert(computer.clone());
    }
    rows.sort_by(|(one, a), (other, b)| (Reverse(a.at), one).cmp(&(Reverse(b.at), other)));
    let named = |(computer, row): (ComputerKey, Row)| {
        let is_on_two = on.get(&reads(&row)).is_some_and(|on| on.len() > 1);
        (row, is_on_two.then_some(computer))
    };
    rows.into_iter().map(named).collect()
}

impl Toy for Computers {
    type Feature = History;

    fn is_now(&mut self, now: Now) {
        self.now = now.real;
    }

    fn opens(&mut self, facts: &Facts, dice: &mut Dice) -> Option<OpenHistory> {
        self.said.clear();
        self.left.clear();
        let fonso = match dice.once_in(4) {
            true => Some(dice.one_of(&facts.fonsos)?.id.clone()),
            false => None,
        };
        Some(OpenHistory { fonso })
    }

    fn does(&mut self, page: &HistoryPage, dice: &mut Dice) -> Option<OnHistory> {
        if let Some(question) = &page.question {
            if dice.once_in(5) {
                return Some(OnHistory::Dismiss);
            }
            self.yes.insert(question.computer.key.clone(), true);
            return Some(OnHistory::Delete(question.id));
        }
        let its = &page.its;
        Some(match dice.below(14) {
            0 => OnHistory::Refresh,
            1 | 2 => {
                let whose = [Whose::You, Whose::YourFonsos, Whose::Everybody];
                OnHistory::ChooseBy(*dice.one_of(&whose)?)
            }
            3 => match dice.once_in(3) {
                true => OnHistory::ChooseFonso(None),
                false => OnHistory::ChooseFonso(Some(dice.one_of(&its.fonsos)?.id.clone())),
            },
            4 => OnHistory::ShowAll,
            5 if page.answer.is_some() => OnHistory::Close,
            5..=7 => OnHistory::Open(dice.one_of(&its.rows)?.key.clone()),
            8..=10 => OnHistory::PressDelete(dice.one_of(&its.can_delete)?.key.clone()),
            11 => OnHistory::PutAway(dice.one_of(&its.deletions)?.computer.key.clone()),
            _ => OnHistory::More,
        })
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let mut params: Value = serde_json::from_str(&call.params).expect("JSON");
        if call.operation != HISTORY || params["limit"] != 50 {
            self.wrong = Some(format!("{} with {params}", call.operation));
        }
        let before = params.as_object_mut().and_then(|its| its.remove("before"));
        let all = self.written.get(computer).into_iter().flatten().rev();
        let all: Vec<Written> = all.filter(|its| its.fits(&params)).copied().collect();
        // The cursor means "older than this entry", also when that one is gone.
        let before = before.as_ref().and_then(Value::as_str);
        let before = before.and_then(|its| its.strip_prefix("before ")?.parse::<u64>().ok());
        let asked = (computer.clone(), params.to_string());
        match before {
            None => {
                self.left.remove(&asked);
                self.said.entry(asked).or_default().push(all.clone());
            }
            Some(before) => {
                let is_above = |its: &&Written| its.number >= before;
                let said = self.said.get(&asked).and_then(|said| said.last());
                let above = said.into_iter().flatten().filter(is_above);
                let below = all.iter().filter(|its| its.number < before);
                let holds: Vec<Written> = above.chain(below).copied().collect();
                if said.is_some_and(|said| *said != holds) {
                    self.left.entry(asked).or_default().push(holds);
                }
            }
        }
        let mut older = all
            .iter()
            .filter(|its| before.is_none_or(|before| its.number < before));
        // An answer is cut where it gets too large, and one computer has larger entries.
        let most = if *computer == key(2) { 3 } else { 50 };
        let part: Vec<&Written> = older.by_ref().take(most).collect();
        let next = older.next().and(part.last());
        let next = next.map(|last| format!(r#","next_before":"before {}""#, last.number));
        let entries: Vec<String> = part.iter().map(|its| its.json()).collect();
        let names =
            r#"{"fonso-0":"Fonso 0","fonso-1":"Fonso 1","fonso-2":"Fonso 2","fonso-3":"Fonso 3"}"#;
        let body = format!(
            r#"{{"entries":[{}],"names":{names},"servedAtMs":{}{}}}"#,
            entries.join(","),
            self.now,
            next.unwrap_or_default()
        );
        Said::Body(body.into())
    }

    fn frame(&mut self, _: &ComputerKey, call: &Call) -> Option<Vec<u8>> {
        self.wrong = Some(format!("{} is watched", call.operation));
        None
    }

    fn changes(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        if (call.operation, &*call.params) != (DELETE, r#"{"userPresence":"verified"}"#) {
            self.wrong = Some(format!("{} with {}", call.operation, call.params));
        }
        if self.yes.insert(computer.clone(), false) != Some(true) {
            self.wrong = Some("nobody has said yes to this delete".to_owned());
        }
        counts(&self.reached.deletes);
        let count = self.deletes(computer);
        Said::Body(json!({ "deleted": count }).to_string().into())
    }

    fn moves(&mut self, dice: &mut Dice) {
        let computer = any_computer(dice);
        match dice.once_in(25) {
            // Somebody deletes it on another device.
            true => drop(self.deletes(&computer)),
            false => self.writes(&computer, dice),
        }
    }

    fn holds(&self, page: Option<&HistoryPage>, facts: &Facts) -> Result<(), String> {
        if let Some(wrong) = &self.wrong {
            return Err(wrong.clone());
        }
        let Some(page) = page else { return Ok(()) };
        self.deletions_are_right(&page.its)?;
        let is_paired = |computer: &ComputerKey| facts.computer_with_key(computer).is_some();
        let rows = page.its.rows.iter();
        let mut on = rows.filter_map(|row| row.key.as_str().split('\n').next());
        if !on.all(|computer| is_paired(&computer.into())) {
            return Err("a row is from a computer that isn't paired".to_owned());
        }
        let deletes = page.question.as_ref().map(|its| &its.computer.key);
        match deletes.is_none_or(is_paired) {
            true => Ok(()),
            false => Err("the question is about a computer that isn't paired".to_owned()),
        }
    }

    fn is_right(
        &self,
        what: &OpenHistory,
        page: &HistoryPage,
        facts: &Facts,
    ) -> Result<(), String> {
        let its = &page.its;
        if its.is_reading || its.is_refreshing || its.more == More::Loading {
            return Err("it's still reading".to_owned());
        }
        let is_about = its.choices.fonso == what.fonso;
        if its.is_about_one != what.fonso.is_some() || its.is_about_one && !is_about {
            return Err("it's the page of somebody else".to_owned());
        }
        let everybody: Vec<Named> = (0..facts.fonsos.len()).map(fonso).collect();
        if its.fonsos[..] != everybody[..] {
            return Err(format!("{:?} are to be chosen from", its.fonsos));
        }
        let mut rows = Vec::new();
        let mut filed = BTreeSet::new();
        let mut can_delete = Vec::new();
        let mut is_whole = true;
        for computer in facts.computers.iter() {
            let key = &computer.key;
            let notes = its.notes.iter().filter(|note| note.computer.key == *key);
            let notes: Vec<&Missing> = notes.map(|note| &note.why).collect();
            // Every computer offers everything by now and has a new session if it has said something wrong in the old one. Only an answer
            // that was lost in a session that goes on isn't read again by itself, and then the page says so.
            let note = match notes[..] {
                [] => None,
                [why @ (Missing::Unreached | Missing::Reading)] => Some(why),
                _ => return Err(format!("{key}: {notes:?}")),
            };
            if note != Some(&Missing::Unreached) {
                can_delete.push(key);
            }
            let (part, is_all) = self.part_of(key, its, note)?;
            is_whole &= is_all && note.is_none();
            rows.extend(part.iter().map(|one| {
                let row = one.expected(key);
                if matches!(one.what, VAULT | WORKER | VAULT_FOR_TWO | DELETE_ENTRY) {
                    filed.insert(row.key.clone());
                }
                (key.clone(), row)
            }));
        }
        let rows = with_names(rows);
        let shown = its.rows.iter().map(|row| {
            let computer = row.computer.as_ref().map(|its| its.key.clone());
            let row = Row {
                computer: None,
                wording: None,
                ..(**row).clone()
            };
            (row, computer)
        });
        let shown: Vec<_> = shown.collect();
        if shown != rows {
            return Err(differences(&shown, &rows));
        }
        for ((expected, _), actual) in rows.iter().zip(its.rows.iter()) {
            let words = filed.contains(&expected.key).then(|| {
                let summary = &expected.asked.as_ref().expect("a filed summary").text;
                let answer = &expected.given.answer.as_ref().expect("a filed answer").text;
                list_words("en", summary, answer)
            });
            let shown = shown_words(actual.wording.as_ref());
            if shown != words {
                return Err(format!(
                    "{:?}: {shown:?} instead of {words:?}",
                    expected.key
                ));
            }
        }
        if is_whole && its.more != More::None {
            return Err("there's more, and nobody has any".to_owned());
        }
        let is_empty = rows.is_empty() && is_whole && !facts.computers.is_empty();
        let is_the_start = is_about && its.choices.by != Whose::YourFonsos;
        let empty = is_empty.then_some(match is_the_start {
            true => Empty::NothingYet,
            false => Empty::NoneOfThese,
        });
        if its.empty != empty {
            return Err(format!("it says {:?}, and not {empty:?}", its.empty));
        }
        if !(its.can_delete.iter().map(|its| &its.key)).eq(can_delete) {
            return Err(format!("{:?} can be deleted", its.can_delete));
        }
        if its.deletions.iter().any(|one| !one.is_over) {
            return Err(format!("{:?} are still under way", its.deletions));
        }
        self.answer_is_right(page, facts)?;
        self.faces_are_right(page, facts)?;

        let reached = &self.reached;
        let on: BTreeSet<_> = shown
            .iter()
            .map(|(row, _)| row.key.as_str().split('\n').next())
            .collect();
        let happened = [
            (&reached.whole_lists, is_whole && !rows.is_empty()),
            (&reached.joined_lists, on.len() > 1),
            (&reached.named, !its.notes.is_empty()),
            (&reached.empty, is_empty),
            (&reached.more_below, its.more == More::Can),
            (
                &reached.same_words,
                shown.iter().any(|(_, computer)| computer.is_some()),
            ),
        ];
        for (what, _) in happened.iter().filter(|(_, has)| *has) {
            counts(what);
        }
        Ok(())
    }
}

fn lives(count: u64) {
    let reached = Arc::new(Reached::default());
    run(|dice| Computers::new(dice, reached.clone()), 0..count);
    let many = [
        ("whole lists", &reached.whole_lists),
        ("lists of several computers", &reached.joined_lists),
        ("lists that name a computer", &reached.named),
        ("lists with more below", &reached.more_below),
        ("rows that read the same", &reached.same_words),
        ("open answers", &reached.right_answers),
        ("faces", &reached.faces),
        ("deletes that arrived", &reached.deletes),
        ("deleted", &reached.done),
    ];
    let some = [
        ("empty lists", &reached.empty),
        ("still there", &reached.still_there),
        ("not known", &reached.not_known),
        ("not verified", &reached.not_verified),
        ("no check here", &reached.no_check),
        ("not reached", &reached.not_reached),
        ("refused", &reached.refused),
    ];
    let count = |(what, count): (&'static str, &AtomicUsize)| (what, count.load(Ordering::Relaxed));
    let (many, some) = (many.map(count), some.map(count));
    println!("{many:?}\n{some:?}");
    assert!(many.iter().all(|(_, count)| *count >= 50), "{many:?}");
    assert!(some.iter().all(|(_, count)| *count >= 10), "{some:?}");
}

#[test]
fn the_history_keeps_every_promise() {
    lives(1_000);
}

#[test]
#[ignore = "it takes minutes"]
fn the_history_does_so_in_many_lives() {
    lives(20_000);
}

// By hand, for what the toy world never says or can't tell apart.

type Orders = Vec<Order<OpenHistory, HistoryPage>>;

fn opened(facts: Facts) -> (Phone<History>, Orders) {
    let mut phone = Phone::new(History::new(Random::system()), facts);
    let orders = phone.hears(Event::Opened(PAGE, OpenHistory { fonso: None }));
    (phone, orders)
}

fn asks(orders: &Orders) -> Vec<(Number, u64)> {
    let ask = |order: &Order<_, _>| match order {
        Order::Ask {
            number, session, ..
        } => Some((*number, *session)),
        _ => None,
    };
    orders.iter().filter_map(ask).collect()
}

fn whys(phone: &Phone<History>) -> Vec<Missing> {
    let notes = phone.page().its.notes.iter();
    notes.map(|note| note.why.clone()).collect()
}

fn nothing_written() -> Vec<u8> {
    br#"{"entries":[],"names":{},"servedAtMs":1800000000000}"#.to_vec()
}

/// The new facts have the new session already when the old one's question ends. Whoever hears both in this order believes that the new
/// session can't help, and names the computer as missing until somebody pulls the page down.
#[test]
fn a_new_session_is_read_when_the_old_one_has_lost_the_answer() {
    let (mut phone, orders) = opened(facts(&[computer(1, "studio", Some(1))]));
    let [(old, 1)] = asks(&orders)[..] else {
        panic!("{orders:?}");
    };
    let orders = phone.learns(facts(&[computer(1, "studio", Some(2))]));
    let [(new, 2)] = asks(&orders)[..] else {
        panic!("{orders:?}");
    };
    assert_eq!(
        phone.hears(Event::Answered(old, Err(Failure::Lost))),
        [],
        "it's over already"
    );
    phone.hears(Event::Answered(new, Ok(nothing_written())));
    assert_eq!(phone.page().its.empty, Some(Empty::NothingYet));
}

/// The computer is there, and the part that keeps the history isn't. The note says only that something is missing.
#[test]
fn a_history_that_isnt_there_says_why_until_it_comes() {
    let (mut phone, orders) = opened(facts(&[computer(1, "studio", Some(1))]));
    let not_there = Failure::NotThere(not_there("cingulate"));
    phone.hears(Event::Answered(asks(&orders)[0].0, Err(not_there)));
    assert_eq!(whys(&phone), [Missing::Unreached]);
    let said: Vec<_> = (phone.page().troubles.iter())
        .map(|its| words(&its.trouble))
        .collect();
    assert_eq!(said, ["Approvals doesn’t answer on studio."]);
    // The computer goes away. Then that's what is wrong, and the page has a sentence for it.
    phone.learns(facts(&[computer(1, "studio", None)]));
    assert!(phone.page().troubles.is_empty());
    let orders = phone.learns(facts(&[computer(1, "studio", Some(2))]));
    phone.hears(Event::Answered(asks(&orders)[0].0, Ok(nothing_written())));
    assert_eq!((whys(&phone).len(), phone.page().troubles.len()), (0, 0));
}

fn one_written() -> Vec<u8> {
    let pages: Value = serde_json::from_str(PAGES).expect("JSON");
    let entry = &pages["steps"][0]["reply"]["result"]["entries"][0];
    json!({"entries": [entry], "names": {}, "servedAtMs": 1_800_028_800_000_i64})
        .to_string()
        .into_bytes()
}

#[test]
fn filed_history_words_do_not_replace_the_facts_of_an_answer() {
    let cases = [
        (
            VAULT,
            "Geheimnis „weather-key“: geht nur an api.weather.example/v1. Für Cedar, auf 2 Computern.",
            "Nicht erlaubt",
        ),
        (
            WORKER,
            "Einen Befehl außerhalb der Sandbox ausführen",
            "Einmal erlaubt",
        ),
        (
            VAULT_FOR_TWO,
            "2 Berechtigungen für 2 Fonsos, auf 2 Computern",
            "Nicht erlaubt",
        ),
        (DELETE_ENTRY, "Verlauf gelöscht", "Gelöscht"),
        (QUICK_SESSION, "", ""),
    ];
    for (what, summary, outcome) in cases {
        let one = Written {
            number: 1,
            at: 1_800_028_800_000,
            what,
            cedar: 0,
            marble: 1,
        };
        let entry: Value = serde_json::from_str(&one.json()).expect("entry JSON");
        let body = json!({"entries": [entry], "names": {}, "servedAtMs": 1800028800000_i64})
            .to_string()
            .into_bytes();
        let mut configured = facts(&[computer(1, "studio", Some(1))]);
        configured.language = Language::German;
        configured.own_device = Some("device-1".into());
        let (mut phone, orders) = opened(configured);
        phone.hears(Event::Answered(asks(&orders)[0].0, Ok(body)));
        let row = &phone.page().its.rows[0];
        let expected = one.expected(&key(1));
        assert_eq!(
            (&row.asked, &row.given, &row.by),
            (&expected.asked, &expected.given, &expected.by)
        );
        let words = (what != QUICK_SESSION).then(|| list_words("de", summary, outcome));
        assert_eq!(shown_words(row.wording.as_ref()), words);

        let row_key = row.key.clone();
        phone.hears(Event::Input(PAGE, OnHistory::Open(row_key)));
        let answer = &phone.page().answer.as_ref().expect("open answer").its;
        if what == WORKER {
            let detail = [
                ("summary", Some(summary)),
                ("details/0/label", Some("Befehl")),
                ("details/0/value", None),
                ("details/1/label", Some("Ordner")),
                ("details/1/value", None),
                ("details/2/label", Some("Wofür")),
                ("details/2/value", None),
                ("choice/answer", Some(outcome)),
            ]
            .into_iter()
            .map(|(path, text)| (path, text.map(str::to_owned)))
            .collect();
            assert_eq!(shown_words(answer.wording.as_ref()), Some(("de", detail)));
            assert!(answer.details[0].is_command);
            let command: String = answer.details[0]
                .text
                .iter()
                .flat_map(|p| &p.parts)
                .map(|part| -> &str {
                    match part {
                        phone_approval::Part::Words(text)
                        | phone_approval::Part::Code(text)
                        | phone_approval::Part::Lookalike(text) => text,
                    }
                })
                .collect();
            assert_eq!(command, "water-beds --bed 4");
        } else if what == QUICK_SESSION {
            assert!(answer.wording.is_none());
            assert!(answer.facts[1].is_command);
        }
    }
}

/// Approvals can't use its database. Without a name of a module the reason is its own.
fn damaged() -> Vec<u8> {
    let causes = json!([
        {"code": "approvals_unavailable", "group": "disk"},
        {"code": "database_damaged", "group": "disk", "module": "cortexkit-store", "values": {"module": {"id": "cingulate"}}},
    ]);
    json!({"causes": causes}).to_string().into_bytes()
}

fn refuses(detail: Option<&[u8]>) -> Failure {
    Failure::Refused {
        code: "consent_unavailable".into(),
        detail: detail.map(<[u8]>::to_vec),
        message: Some("consent store is not open".into()),
    }
}

/// What the page says about whom.
fn said(phone: &Phone<History>) -> Vec<(AboutHistory, ComputerKey, String)> {
    let all = phone.page().troubles.iter();
    all.map(|its| (its.about, its.computer.clone(), words(&its.trouble)))
        .collect()
}

#[test]
fn each_computer_that_refuses_has_its_own_reason_until_its_next_answer() {
    let both = facts(&[
        computer(1, "studio", Some(1)),
        computer(2, "attic", Some(2)),
    ]);
    let (mut phone, orders) = opened(both.clone());
    let [(studio, 1), (attic, 2)] = asks(&orders)[..] else {
        panic!("{orders:?}");
    };
    let unknown = br#"{"causes":[{"code":"modules_unknown","group":"wait"}]}"#;
    phone.hears(Event::Answered(studio, Err(refuses(Some(&damaged())))));
    phone.hears(Event::Answered(attic, Err(refuses(Some(unknown)))));
    let on_studio =
        "Nothing can be approved on studio at the moment. Your permissions stay as they are.";
    let on_attic = "Approvals couldn’t find out which parts of CortexKit are there.";
    assert_eq!(
        said(&phone),
        [
            (AboutHistory::Note, key(1), on_studio.to_owned()),
            (AboutHistory::Note, key(2), on_attic.to_owned()),
        ]
    );
    assert!(!format!("{:?}", phone.page().its).contains("approvals_unavailable"));

    // The words are made for the moment. The next page has them in another language, and no computer is asked again.
    let mut german = both;
    german.language = Language::German;
    let orders = phone.learns(german.clone());
    assert_eq!(asks(&orders), []);
    assert_eq!(said(&phone).len(), 2);
    assert_ne!(said(&phone)[1].2, on_attic);

    // The next refusal has none, and the other one works again.
    let orders = phone.hears(Event::Input(PAGE, OnHistory::Refresh));
    let [(studio, _), (attic, _)] = asks(&orders)[..] else {
        panic!("{orders:?}");
    };
    phone.hears(Event::Answered(attic, Ok(nothing_written())));
    phone.hears(Event::Answered(studio, Err(refuses(None))));
    assert!(matches!(
        whys(&phone)[..],
        [Missing::Refused { why: None, .. }]
    ));
    assert_eq!(said(&phone), []);
}

#[test]
fn a_reason_that_cannot_be_read_leaves_the_history_as_it_was() {
    let shown = |detail: Option<&[u8]>| {
        let (mut phone, orders) = opened(facts(&[computer(1, "studio", Some(1))]));
        phone.hears(Event::Answered(asks(&orders)[0].0, Err(refuses(detail))));
        phone.page().clone()
    };
    let plain = shown(None);
    assert_eq!(*plain.troubles, []);
    for detail in ["", "{}", r#"{"causes":[]}"#, r#"{"causes":["disk_full"]}"#] {
        assert_eq!(shown(Some(detail.as_bytes())), plain, "{detail}");
    }
}

/// The way to the service says why it can't be asked, and the service why it doesn't show anything. One takes the place of the other.
#[test]
fn a_refusal_and_a_service_that_isnt_there_never_give_two_reasons() {
    let (mut phone, orders) = opened(facts(&[computer(1, "studio", Some(1))]));
    let gone = || Failure::NotThere(not_there("cingulate"));
    let mut number = asks(&orders)[0].0;
    for (end, begins) in [
        (gone(), "Approvals doesn’t answer"),
        (refuses(Some(&damaged())), "Nothing can be approved"),
        (gone(), "Approvals doesn’t answer"),
    ] {
        phone.hears(Event::Answered(number, Err(end)));
        let said = said(&phone);
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(said[0].2.starts_with(begins), "{said:?}");
        let orders = phone.hears(Event::Input(PAGE, OnHistory::Refresh));
        number = asks(&orders)[0].0;
    }
    // The next session isn't the one that it was about.
    phone.learns(facts(&[computer(1, "studio", Some(2))]));
    assert_eq!(said(&phone), []);
}

#[test]
fn a_refused_delete_says_why_until_the_person_has_read_it() {
    for (detail, expected) in [(Some(damaged()), 1), (None, 0)] {
        let (mut phone, orders) = opened(facts(&[computer(1, "studio", Some(1))]));
        let entry = phone.hears(Event::Answered(asks(&orders)[0].0, Ok(one_written())));
        assert_eq!(asks(&entry), []);
        phone.hears(Event::Input(PAGE, OnHistory::PressDelete(key(1))));
        let question = phone.page().question.clone().expect("a question");
        assert_eq!(said(&phone), []);
        let orders = phone.hears(Event::Input(PAGE, OnHistory::Delete(question.id)));
        let check = orders.iter().find_map(|order| match order {
            Order::Check { number, .. } => Some(*number),
            _ => None,
        });
        let orders = phone.hears(Event::Checked(check.expect("a check"), Checked::Verified));
        let tap = orders.iter().find_map(|order| match order {
            Order::Tap(tap) => Some(tap.number),
            _ => None,
        });
        let refused = TapEnd::Refused {
            code: "consent_unavailable".into(),
            detail,
            message: None,
        };
        phone.hears(Event::Tapped(tap.expect("a delete"), refused));
        let states: Vec<_> = (phone.page().its.deletions.iter())
            .map(|its| &its.state)
            .collect();
        assert!(matches!(states[..], [Deleting::Refused { .. }]));
        let about: Vec<_> = said(&phone).into_iter().map(|its| (its.0, its.1)).collect();
        assert_eq!(about, vec![(AboutHistory::Deletion, key(1)); expected]);
        phone.hears(Event::Input(PAGE, OnHistory::PutAway(key(1))));
        assert_eq!(said(&phone), []);
    }
}

/// The first seconds after a start: nobody can say yet whether the computer answers.
#[test]
fn a_computer_that_may_come_is_waited_for_and_one_that_is_silent_is_not() {
    let connecting = |session| {
        let mut computer = computer(1, "studio", session);
        computer.reach = Reach::Connecting { last_answer: None };
        facts(&[computer])
    };
    let (mut phone, orders) = opened(connecting(None));
    assert_eq!(asks(&orders), []);
    assert!(phone.page().its.is_reading);
    // The others wouldn't be kept waiting for longer than this. It's named then, and still no word is said against it.
    phone.now = later(5_000);
    phone.hears(Event::Wakes);
    assert_eq!(whys(&phone), [Missing::Reading]);
    assert_eq!(asks(&phone.learns(connecting(Some(4)))).len(), 1);

    let (mut phone, _) = opened(connecting(None));
    phone.now = later(20_000);
    phone.hears(Event::Wakes);
    assert_eq!(whys(&phone), [Missing::Unreached]);
    assert_eq!(phone.feature.wake_at(), None);

    let (phone, orders) = opened(facts(&[computer(1, "studio", None)]));
    assert_eq!(asks(&orders), []);
    assert_eq!(whys(&phone), [Missing::Unreached]);
}

/// A computer answers three questions at a time. Those that nobody needs any more would keep the new list waiting.
#[test]
fn another_choice_forgets_the_question_for_the_old_one() {
    let (mut phone, orders) = opened(facts(&[computer(1, "studio", Some(1))]));
    let [(old, _)] = asks(&orders)[..] else {
        panic!("{orders:?}");
    };
    let orders = phone.hears(Event::Input(PAGE, OnHistory::ChooseBy(Whose::Everybody)));
    assert_eq!(asks(&orders).len(), 1);
    assert!(orders.contains(&Order::Forget(old)), "{orders:?}");
}

fn text(sentence: &Sentence) -> String {
    sentences::text(sentence)
}

/// The rows keep their words while nothing about them changes, and still never stand in another language than the page.
#[test]
fn the_words_are_those_of_the_language_and_the_check_of_the_moment() {
    let (mut phone, orders) = opened(facts(&[computer(1, "studio", Some(1))]));
    phone.hears(Event::Answered(asks(&orders)[0].0, Ok(one_written())));
    let row = phone.page().its.rows[0].key.clone();
    phone.hears(Event::Input(PAGE, OnHistory::Open(row)));
    phone.hears(Event::Input(
        PAGE,
        OnHistory::PressDelete(computer(1, "studio", None).key),
    ));
    let said = |phone: &Phone<History>| {
        let page = phone.page();
        let answer = page.answer.as_ref().expect("it's open");
        let question = page.words.question.as_ref().expect("it's asked");
        assert_eq!(page.words.rows.len(), page.its.rows.len());
        assert_eq!(page.words.delete.len(), page.its.can_delete.len());
        [
            text(&page.words.delete[0]),
            text(&page.words.rows[0].by),
            text(&answer.words.page),
            text(&question.button),
        ]
    };
    let english = said(&phone);
    assert_eq!(english[0], "Delete history on studio…");
    assert_eq!(english[2], "Answered request");
    assert_eq!(english[3], "Delete, then verify it’s you");

    let mut its = Facts::clone(&phone.facts);
    its.check_by = CheckBy::Icon;
    phone.learns(its.clone());
    let with_a_sign = said(&phone);
    assert_eq!(with_a_sign[3], "Delete");
    assert_eq!(with_a_sign[..3], english[..3]);

    its.language = Language::German;
    let orders = phone.learns(its);
    assert!(asks(&orders).is_empty(), "nothing is read for that");
    let german = said(&phone);
    for at in [0, 2, 3] {
        assert_ne!(german[at], with_a_sign[at]);
    }
    // It only names a device, so its words are the same.
    let row = &phone.page().words.rows[0];
    assert_eq!(row.by.language, Language::German);
}
