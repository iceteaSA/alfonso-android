//! Computers that write down answers, and a phone that reads them.

pub use phone_history::*;
pub use serde_json::{Value, json};

pub const NAMES: [&str; 3] = ["studio", "mbp", "attic"];
/// The moment by the computers' clocks at which most tests begin.
pub const NOON: Millis = 1_800_000_000_000;

pub fn key(computer: usize) -> ComputerKey {
    ComputerKey::from(format!("key-of-{}", NAMES[computer]))
}

pub fn computer(index: usize, keeps_history: Option<bool>) -> Computer {
    Computer {
        key: key(index),
        name: NAMES[index].into(),
        machine: None,
        keeps_history,
    }
}

pub fn fonso(id: &str, name: &str) -> Fonso {
    Fonso {
        id: id.into(),
        name: name.into(),
        on: None,
    }
}

/// `value` with the members of `more` put over its own. `null` takes one away.
pub fn with(mut value: Value, more: Value) -> Value {
    let members = value.as_object_mut().expect("an object");
    for (name, member) in more.as_object().expect("an object") {
        if member.is_null() {
            members.remove(name);
        } else {
            members.insert(name.clone(), member.clone());
        }
    }
    value
}

/// The person has allowed Cedar a command once, on this phone.
pub fn entry(id: &str, at: Millis) -> Value {
    json!({
        "id": id, "answeredAtMs": at, "kind": "sandbox_escape", "summary": format!("Run command {id}"),
        "subject": {"agentId": "cedar", "headAgentId": "cedar", "label": "Cedar"},
        "choice": {"id": "allow_once", "label": "Allow once", "answer": "Allowed once", "effect": "grant"},
        "answeredBy": {"kind": "person", "device": "phone-1", "deviceName": "Zoe’s phone"},
    })
}

/// Whether this Fonso has asked, or somebody has for it.
pub fn is_for(entry: &Value, fonso: &Value) -> bool {
    let about = entry["about"].as_array();
    entry["subject"]["agentId"] == *fonso || about.is_some_and(|about| about.contains(fonso))
}

/// What a computer has written down, in the order in which it happened.
#[derive(Default)]
pub struct Written {
    pub entries: Vec<Value>,
}

impl Written {
    /// A computer with an entry for each of these moments, from the oldest to the newest.
    pub fn at(computer: usize, moments: impl IntoIterator<Item = Millis>) -> Self {
        let entries = moments.into_iter().enumerate();
        let entries = entries.map(|(number, at)| entry(&format!("{computer}-{number}"), at));
        Self {
            entries: entries.collect(),
        }
    }

    fn fits(entry: &Value, params: &Value) -> bool {
        let is_one = |name: &str, value: &Value| params.get(name).is_none_or(|want| want == value);
        is_one("answered_by", &entry["answeredBy"]["kind"])
            && (params.get("agent_id")).is_none_or(|fonso| is_for(entry, fonso))
    }

    /// What the computer answers now. No part is longer than `most`, as if the entries were large.
    pub fn answer(&self, params: &str, most: usize, now: Millis) -> Value {
        let params: Value = serde_json::from_str(params).expect("JSON");
        // The cursor is a place in the whole list, which an entry keeps when it's deleted.
        let place = |entry: &Value| {
            let id = entry["id"].as_str().expect("an id");
            let number = id.rsplit('-').next().expect("a number");
            number.parse::<u64>().expect("a number")
        };
        let before = params.get("before").map_or(u64::MAX, |before| {
            let before = before.as_str().expect("a text");
            before["before ".len()..].parse().expect("a number")
        });
        let mut fits = (self.entries.iter().rev())
            .filter(|entry| place(entry) < before && Self::fits(entry, &params));
        let limit = params["limit"].as_u64().expect("a limit") as usize;
        let entries: Vec<&Value> = fits.by_ref().take(limit.min(most)).collect();
        let last = entries.last().map(|entry| place(entry));
        let next = fits.next().and(last);
        with(
            json!({"entries": entries, "names": {}, "servedAtMs": now}),
            json!({"next_before": next.map(|next| format!("before {next}"))}),
        )
    }
}

pub struct Phone {
    pub history: History,
    pub now: Millis,
}

/// An order to ask, taken apart.
#[derive(Clone, Debug)]
pub struct Ask {
    pub id: AskId,
    pub computer: usize,
    pub params: String,
}

impl Phone {
    /// With so many paired computers that keep a history.
    pub fn paired(computers: usize) -> Self {
        let mut history = History::new();
        history.set_computers(
            (0..computers)
                .map(|one| computer(one, Some(true)))
                .collect(),
            0,
        );
        history.set_fonsos(vec![fonso("cedar", "Cedar"), fonso("marble", "Marble")]);
        history.set_own_device(Some("phone-1".into()));
        Self { history, now: 0 }
    }

    pub fn opened(computers: usize) -> Self {
        let mut phone = Self::paired(computers);
        phone.history.open(None, 0);
        phone
    }

    /// The questions that go out now. A delete isn't expected.
    pub fn asks(&mut self) -> Vec<Ask> {
        let orders = self.history.orders().into_iter();
        let ask = |order| match order {
            Order::Ask {
                id,
                computer,
                params,
            } => Ask {
                id,
                computer: (0..3).find(|one| key(*one) == computer).expect("paired"),
                params,
            },
            other => panic!("nobody has asked for a delete: {other:?}"),
        };
        orders.map(ask).collect()
    }

    pub fn hears(&mut self, ask: &Ask, body: &Value) {
        let body = body.to_string();
        let came = Came::Answer(body.as_bytes());
        assert_eq!(self.history.heard(ask.id, came, self.now), None);
    }

    pub fn hears_nothing(&mut self, ask: &Ask) {
        assert_eq!(self.history.heard(ask.id, Came::NoAnswer, self.now), None);
    }

    /// Every question is answered until there are no more. Returns how many there were.
    pub fn is_answered(&mut self, written: &[Written]) -> usize {
        let mut count = 0;
        loop {
            let asks = self.asks();
            if asks.is_empty() {
                return count;
            }
            for ask in asks {
                count += 1;
                let body = written[ask.computer].answer(&ask.params, usize::MAX, NOON);
                self.hears(&ask, &body);
            }
        }
    }

    pub fn waits(&mut self, time: Millis) {
        self.now += time;
        self.history.tick(self.now);
    }

    pub fn page(&self) -> Page {
        self.history.page().expect("the page is open")
    }

    /// The ids of the rows, in their order.
    pub fn ids(&self) -> Vec<String> {
        self.page().rows.iter().map(|row| id_of(row)).collect()
    }

    /// Which computers are named, by their number, and why.
    pub fn named(&self) -> Vec<(usize, Missing)> {
        let notes = self.page().notes.into_iter();
        notes
            .map(|note| {
                let is_it = |one: &usize| key(*one) == note.computer.key;
                ((0..3).find(is_it).expect("paired"), note.why)
            })
            .collect()
    }
}

/// The part of a row's key that is the id at its computer.
pub fn id_of(row: &Row) -> String {
    let key = row.key.as_str();
    key.split('\n').next_back().expect("an id").to_owned()
}

/// The page with only this entry, on `studio`.
pub fn only(entry: Value) -> Phone {
    answered(json!({"entries": [entry], "names": {}, "servedAtMs": NOON}))
}

/// The page of one computer that has answered this.
pub fn answered(body: Value) -> Phone {
    let mut phone = Phone::opened(1);
    let ask = phone.asks().remove(0);
    phone.hears(&ask, &body);
    phone
}

pub fn text(paragraphs: &[Paragraph]) -> String {
    let lines = paragraphs.iter().map(|paragraph| {
        let parts = paragraph.parts.iter();
        parts
            .map(|part| match part {
                Part::Words(words) => words.clone(),
                Part::Code(code) => format!("<{code}>"),
                Part::Lookalike(text) => text.clone(),
            })
            .collect::<String>()
    });
    lines.collect::<Vec<_>>().join("\n")
}

/// Random numbers that are the same in every run (SplitMix64).
pub struct Random(pub u64);

impl Random {
    pub fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }

    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    pub fn one_of<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

/// Runs a test with many random cases. A failing one says which it was.
pub fn cases(count: u64, mut run: impl FnMut(&mut Random)) {
    struct Name(u64);
    impl Drop for Name {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!("this was case {}", self.0);
            }
        }
    }
    for case in 0..count {
        let _name = Name(case);
        run(&mut Random(case.wrapping_mul(0xD6E8_FEB8_6659_FD93)));
    }
}
