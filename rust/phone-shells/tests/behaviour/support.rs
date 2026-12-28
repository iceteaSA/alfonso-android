//! A phone with one tab, and entries as Agent Foundational Toolkit sends them.

use phone_shells::{
    Choice, Commands, ComputerId, Event, Failure, How, ListState, Millis, News, Now, Number, Order,
    Pages, ShellPage, StopEnd,
};
pub use serde_json::{Value, json};

pub const STUDIO: ComputerId = ComputerId(1);
pub const LAPTOP: ComputerId = ComputerId(2);
pub const FONSO: &str = "agent-alf";
/// The time of day at which the recorded commands have begun.
pub const BEGAN: i64 = 1_800_000_000_000;
pub const SECOND: Millis = 1_000;

/// `value` with the members of `more` put over its own.
pub fn with(mut value: Value, more: Value) -> Value {
    let members = value.as_object_mut().expect("an object");
    for (name, member) in more.as_object().expect("an object") {
        members.insert(name.clone(), member.clone());
    }
    value
}

/// A command of the Fonso itself that began at [`BEGAN`].
pub fn runs(task: &str) -> Value {
    json!({"task_id": task, "revision": 1, "holder": {"kind": "agent", "agent_id": FONSO}, "session": "session-alf",
        "title": format!("About {task}"), "command": "make", "cwd": "/work", "kind": "background", "state": "running",
        "started_at_ms": BEGAN, "last_output_at_ms": BEGAN, "output_bytes": {"stdout": 0, "stderr": 0}})
}

/// The same command after it has ended with this code, ten seconds later.
pub fn ended(task: &str, code: i64) -> Value {
    with(
        runs(task),
        json!({"revision": 9, "state": "ended", "ended_at_ms": BEGAN + 10_000, "exit": {"code": code},
            "end_reason": "exited"}),
    )
}

pub fn whole(rows: &[Value]) -> Value {
    part(0, true, rows)
}

pub fn part(part: u64, is_last: bool, rows: &[Value]) -> Value {
    json!({"type": "resync", "reason": "initial", "part": part, "final": is_last, "rows": rows})
}

pub fn upsert(row: &Value) -> Value {
    json!({"type": "upsert", "row": row})
}

pub struct Phone {
    pub pages: Pages,
    pub now: Now,
    /// Everything that was ordered and that no test has taken yet.
    pub orders: Vec<Order>,
    /// The last list and the last page of a command that came out.
    pub list: Option<Commands>,
    pub shell: Option<ShellPage>,
}

impl Phone {
    /// A phone ten seconds after [`BEGAN`], with a session, that looks at the commands of the Fonso.
    pub fn new(choice: Choice) -> Self {
        let mut phone = Self::before(choice);
        phone.session(STUDIO, Some(1));
        phone.open();
        phone
    }

    pub fn before(choice: Choice) -> Self {
        Self {
            pages: Pages::new(choice),
            now: Now {
                steady: 0,
                real: BEGAN + 10_000,
            },
            orders: Vec::new(),
            list: None,
            shell: None,
        }
    }

    /// A phone whose list has come with these rows.
    pub fn with(rows: &[Value]) -> Self {
        let mut phone = Self::new(Choice::Own);
        let watch = phone.takes_watch("shells.watch").0;
        phone.notice(watch, &whole(rows));
        phone
    }

    pub fn open(&mut self) {
        let fonso = FONSO.into();
        let at = Some(STUDIO);
        self.give(Event::Opened { fonso, at });
    }

    pub fn session(&mut self, computer: ComputerId, session: Option<u64>) {
        self.give(Event::Session { computer, session });
    }

    pub fn moved(&mut self, at: Option<ComputerId>) {
        let fonso = FONSO.into();
        self.give(Event::Moved { fonso, at });
    }

    /// Hands an event in and fetches what is new. Says what that was.
    pub fn give(&mut self, event: Event) -> News {
        self.orders.extend(self.pages.handle(event, self.now));
        self.fetch()
    }

    fn fetch(&mut self) -> News {
        let has_news = self.pages.has_news();
        let news = self.pages.take_news();
        assert_eq!(has_news, news != News::default());
        if news.list.is_some() {
            self.list.clone_from(&news.list);
        }
        if news.shell.is_some() {
            self.shell.clone_from(&news.shell);
        }
        news
    }

    pub fn notice(&mut self, number: Number, body: &Value) -> News {
        let body = body.to_string().into_bytes();
        self.give(Event::Notice { number, body })
    }

    pub fn answer(&mut self, number: Number, body: &Value) -> News {
        let result = Ok(body.to_string().into_bytes());
        self.give(Event::Answer { number, result })
    }

    pub fn breaks(&mut self, number: Number, failure: Failure) -> News {
        let result = Err(failure);
        self.give(Event::WatchEnded { number, result })
    }

    /// Lets time pass, with each tick when it's due. Gives all news.
    pub fn wait(&mut self, time: Millis) -> Vec<News> {
        let until = self.now.steady + time;
        let mut news = Vec::new();
        let mut ticks = 0;
        while let Some(at) = self.pages.wake_at().filter(|at| *at <= until) {
            ticks += 1;
            assert!(ticks < 10_000, "it wakes without an end");
            self.pass((at - self.now.steady).max(0));
            news.push(self.give(Event::Tick));
        }
        self.pass(until - self.now.steady);
        news.retain(|news| *news != News::default());
        news
    }

    /// The same for a short time in which at most one thing happens.
    pub fn pages_wait(&mut self, time: Millis) -> News {
        let mut news = self.wait(time);
        assert!(news.len() < 2);
        news.pop().unwrap_or_default()
    }

    pub fn pass(&mut self, time: Millis) {
        self.now.steady += time;
        self.now.real += time;
    }

    /// Takes the only watch of this operation that was ordered since the last time.
    pub fn takes_watch(&mut self, wanted: &str) -> (Number, Value) {
        let is_it =
            |order: &Order| matches!(order, Order::Watch { operation, .. } if *operation == wanted);
        let mut found = self.takes(is_it);
        assert_eq!(found.len(), 1, "{found:?}, and besides {:?}", self.orders);
        match found.remove(0) {
            Order::Watch { number, params, .. } => (number, params),
            _ => unreachable!(),
        }
    }

    pub fn takes_ask(&mut self) -> (Number, Value) {
        let mut found = self.takes(|order| matches!(order, Order::Ask { .. }));
        assert_eq!(found.len(), 1, "{found:?}, and besides {:?}", self.orders);
        match found.remove(0) {
            Order::Ask {
                number,
                params,
                operation,
                ..
            } => {
                assert_eq!(operation, "shells.list");
                (number, params)
            }
            _ => unreachable!(),
        }
    }

    pub fn takes(&mut self, is_it: impl Fn(&Order) -> bool) -> Vec<Order> {
        self.orders.extract_if(.., |order| is_it(order)).collect()
    }

    /// Everything that was ordered since the last time but closing what was open.
    pub fn asked(&mut self) -> Vec<Order> {
        self.takes(|order| matches!(order, Order::Close(_) | Order::Forget(_)));
        self.takes(|_| true)
    }

    pub fn state(&self) -> ListState {
        self.list.as_ref().expect("a list").state
    }

    pub fn how(&self, task: &str) -> How {
        let list = self.list.as_ref().expect("a list");
        let mut rows = list.rows.iter();
        rows.find(|row| *row.task == *task).expect("the row").how
    }

    pub fn tasks(&self) -> Vec<&str> {
        let list = self.list.as_ref().expect("a list");
        list.rows.iter().map(|row| &*row.task).collect()
    }

    pub fn opens(&mut self, task: &str) -> Number {
        self.give(Event::OpenShell(task.into()));
        self.takes_watch("shells.output").0
    }

    pub fn page(&self) -> &ShellPage {
        self.shell.as_ref().expect("a page")
    }

    /// Presses "Stop", and gives the number of the order that comes out. None if there was none.
    pub fn stops(&mut self) -> Option<Number> {
        self.give(Event::Stop);
        let mut found = self.takes(|order| matches!(order, Order::Stop { .. }));
        assert!(found.len() < 2);
        match found.pop()? {
            Order::Stop {
                number,
                operation,
                params,
                ..
            } => {
                assert_eq!(operation, "shells.stop");
                assert_eq!(params, json!({"task_id": &*self.page().row.task}));
                Some(number)
            }
            _ => unreachable!(),
        }
    }

    pub fn stop_ended(&mut self, number: Number, end: StopEnd) -> News {
        self.give(Event::StopEnded { number, end })
    }

    pub fn stop_answered(&mut self, number: Number, reply: &Value) -> News {
        self.stop_ended(number, StopEnd::Answer(reply.to_string().into_bytes()))
    }

    /// The whole output that is on the page, line by line as the screen fetches it.
    pub fn output(&self) -> String {
        let text = &self.page().output.as_ref().expect("an output").text;
        let mut lines = Vec::new();
        let mut from = text.first;
        loop {
            let window = self.pages.lines_from(from).expect("the page is open");
            from += window.lines.len() as u64;
            lines.extend(window.lines.into_iter().map(|line| line.text));
            if !window.more_behind {
                return lines.join("\n");
            }
        }
    }
}
