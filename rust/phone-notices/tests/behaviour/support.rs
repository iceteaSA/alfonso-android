//! A phone for the tests: it does what the rules order, and the test says what comes back.

use std::sync::Arc;

pub use phone_notices::{
    AllRead, AskId, Came, Computer, ComputerKey, ComputerName, Does, End, HowRead, Millis, MuteKey,
    MuteScope, MuteTime, NoticeKey, Notices, Opened, Order, Owed, OwedHere, Page, RefusedHere, Row,
    Saw, Told, UnmuteId, WatchId,
};
pub use serde_json::{Value, json};

pub const SECOND: Millis = 1_000;
/// The time of day at which the first notice was sent.
pub const SENT: Millis = 1_797_000_000_000;

pub fn key(at: usize) -> ComputerKey {
    ["studio", "attic"][at].into()
}

pub fn one(at: usize, id: i64) -> NoticeKey {
    NoticeKey {
        computer: key(at),
        id,
    }
}

pub fn computer(at: usize, session: Option<u64>) -> Computer {
    Computer {
        key: key(at),
        name: Arc::new(ComputerName {
            name: ["Studio", "Attic"][at].into(),
            mark: None,
        }),
        session,
        may_come: false,
        offers: session.map(|_| true),
    }
}

/// An unread notice of Moss. A later id has changed later.
pub fn notice(id: i64) -> Value {
    json!({
        "id": id, "senderKind": "agent", "senderId": "moss", "senderName": "Moss",
        "title": format!("notice {id}"), "severity": "normal", "state": "unread",
        "createdAt": SENT + id, "updatedAt": SENT + id,
    })
}

pub fn with(mut value: Value, more: Value) -> Value {
    let all = value.as_object_mut().unwrap();
    for (name, its) in more.as_object().unwrap() {
        all.insert(name.clone(), its.clone());
    }
    value
}

pub fn page(rows: &[Value], next: Option<&str>) -> Value {
    json!({"notices": rows, "mutes": [], "nextCursor": next})
}

/// Notices with these ids, and whether more follow behind this cursor.
pub fn page_of(ids: &[i64], next: Option<&str>) -> Value {
    page(&ids.iter().map(|id| notice(*id)).collect::<Vec<_>>(), next)
}

pub struct Phone {
    pub notices: Notices,
    pub now: Millis,
    computers: Vec<Computer>,
    asked: Vec<(AskId, ComputerKey, Value)>,
    watches: Vec<(WatchId, ComputerKey)>,
    pub owed: Vec<(ComputerKey, Owed)>,
    pub unmutes: Vec<(UnmuteId, ComputerKey, i64)>,
    pub saw: Vec<Saw>,
}

impl Phone {
    /// All computers are there, and the app is in front. The page is closed.
    pub fn new(computers: usize) -> Self {
        let mut phone = Self {
            notices: Notices::new(),
            now: 1_000_000,
            computers: (0..computers)
                .map(|at| computer(at, Some(at as u64)))
                .collect(),
            asked: Vec::new(),
            watches: Vec::new(),
            owed: Vec::new(),
            unmutes: Vec::new(),
            saw: Vec::new(),
        };
        phone.notices.set_computers(phone.computers.clone());
        phone.notices.set_seen(true);
        phone.goes_on();
        phone
    }

    /// The page is open, and every computer has these on its newest page. Nothing is asked any more.
    pub fn with_pages(pages: &[Value]) -> Self {
        let mut phone = Self::new(pages.len());
        phone.notices.open(None);
        phone.goes_on();
        for (at, page) in pages.iter().enumerate() {
            phone.reads(at, page);
        }
        phone
    }

    pub fn goes_on(&mut self) {
        for order in self.notices.orders(self.now) {
            match order {
                Order::Ask {
                    id,
                    computer,
                    params,
                } => self
                    .asked
                    .push((id, computer, serde_json::from_str(&params).unwrap())),
                Order::Watch { id, computer, .. } => self.watches.push((id, computer)),
                Order::Owe { computer, what } => self.owed.push((computer, what)),
                Order::Unmute { id, computer, mute } => self.unmutes.push((id, computer, mute)),
                Order::Saw(saw) => self.saw.push(saw),
            }
        }
        let notices = &self.notices;
        self.asked.retain(|(id, ..)| notices.waits_for(*id));
        self.watches.retain(|(id, _)| notices.watches(*id));
        let next = notices.wake_at();
        assert!(
            next.is_none_or(|at| at > self.now),
            "everything comes out at once"
        );
    }

    pub fn does(&mut self, what: Does) {
        self.notices.does(what);
        self.goes_on();
    }

    /// Time passes, and everything that is due in it is done.
    pub fn waits(&mut self, span: Millis) {
        let until = self.now + span;
        while let Some(at) = self.notices.wake_at().filter(|at| *at <= until) {
            assert!(at > self.now, "it wakes up for nothing");
            self.now = at;
            self.goes_on();
        }
        self.now = until;
    }

    /// The questions that are out at this computer.
    pub fn asks(&self, at: usize) -> Vec<Value> {
        let its = self.asked.iter().filter(|its| its.1 == key(at));
        its.map(|its| its.2.clone()).collect()
    }

    /// The question with these parameters. The test answers it later.
    pub fn takes(&mut self, at: usize, params: &Value) -> AskId {
        let is_it = |its: &(AskId, ComputerKey, Value)| its.1 == key(at) && its.2 == *params;
        let found = self.asked.iter().position(is_it);
        let found = found.unwrap_or_else(|| panic!("{params} isn't asked: {:?}", self.asks(at)));
        self.asked.remove(found).0
    }

    pub fn hears(&mut self, id: AskId, came: Came<'_>) {
        self.notices.heard(id, came, self.now);
        self.goes_on();
    }

    pub fn answers(&mut self, at: usize, params: &Value, answer: &Value) {
        let id = self.takes(at, params);
        self.hears(id, Came::Answer(answer.to_string().as_bytes()));
    }

    /// The question for the newest page gets this.
    pub fn reads(&mut self, at: usize, answer: &Value) {
        self.answers(at, &json!({}), answer);
    }

    pub fn refuses(&mut self, at: usize, params: &Value, code: &str) {
        let id = self.takes(at, params);
        self.hears(id, Came::Refused(code));
    }

    pub fn says(&mut self, at: usize, frame: &Value) {
        let its = self.watches.iter().find(|its| its.1 == key(at));
        let (id, _) = *its.expect("a watch stands");
        let frame = frame.to_string();
        assert_eq!(self.notices.told(id, frame.as_bytes(), self.now), None);
        self.goes_on();
    }

    /// The watch brings this newest page.
    pub fn is_told(&mut self, at: usize, page: &Value) {
        let changed = json!([{"row": page, "version": null}]);
        self.says(
            at,
            &json!({"kind": "changes", "ids": ["notices"], "changed": changed}),
        );
    }

    pub fn watches(&self, at: usize) -> usize {
        self.watches.iter().filter(|its| its.1 == key(at)).count()
    }

    pub fn watch_ends(&mut self, at: usize) {
        let place = self.watches.iter().position(|its| its.1 == key(at));
        let (id, _) = self.watches.remove(place.expect("a watch stands"));
        self.notices.watch_ended(id, self.now);
        self.goes_on();
    }

    pub fn changes(&mut self, at: usize, computer: Computer) {
        self.computers[at] = computer;
        self.notices.set_computers(self.computers.clone());
        self.goes_on();
    }

    pub fn is_owed(&mut self, owed: &[(usize, Owed, bool)]) {
        let owed = owed.iter().map(|(at, what, is_heard)| OwedHere {
            computer: key(*at),
            what: what.clone(),
            is_heard: *is_heard,
        });
        self.notices.are_owed(owed.collect());
        self.goes_on();
    }

    pub fn is_refused(&mut self, nth: u64, at: usize, what: Owed, code: &str) {
        self.notices.were_refused(&[RefusedHere {
            nth,
            computer: key(at),
            what,
            code: code.into(),
        }]);
        self.goes_on();
    }

    pub fn page(&self) -> Page {
        self.notices.page().expect("the page is open")
    }

    /// The rows by computer and id, from the top down.
    pub fn rows(&self) -> Vec<(usize, i64)> {
        let place = |row: &Arc<Row>| (usize::from(row.key.computer != key(0)), row.key.id);
        self.page().rows.iter().map(place).collect()
    }

    pub fn unread(&self) -> Vec<(usize, i64)> {
        let page = self.page();
        let unread = page.rows.iter().filter(|row| row.is_unread);
        let place = |row: &Arc<Row>| (usize::from(row.key.computer != key(0)), row.key.id);
        unread.map(place).collect()
    }

    /// The title of the notice that is open.
    pub fn open(&self) -> Option<String> {
        match self.page().open? {
            Opened::Here(full) => Some(full.row.title.as_deref().unwrap_or("").to_owned()),
            other => panic!("it isn't there: {other:?}"),
        }
    }
}
