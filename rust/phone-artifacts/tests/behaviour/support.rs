//! A phone with the page of Juniper, whose computer says what the test wants.

use phone_artifacts::*;
pub use serde_json::{Value, json};

pub const JUNIPER: &str = "agent_juniper";

pub struct Phone {
    pub rules: Artifacts,
    pub now: Millis,
    /// What is asked and has no end yet, in its order.
    pub asked: Vec<Asked>,
    /// How often something was asked.
    pub count: usize,
    pub kept: Option<Vec<u8>>,
}

#[derive(Clone, Debug)]
pub struct Asked {
    pub number: Number,
    pub operation: &'static str,
    pub params: Value,
}

pub fn at(computer: &str, session: u64) -> Event {
    let offers = Some(true);
    is(computer, Standing::Here { session, offers })
}

pub fn is(computer: &str, standing: Standing) -> Event {
    let computer = computer.into();
    Event::Is(Whereabouts::At { computer, standing })
}

impl Phone {
    /// The app has started, and nothing is open.
    pub fn starts(kept: Option<Vec<u8>>) -> Self {
        let mut phone = Self {
            rules: Artifacts::default(),
            now: 1_000_000,
            asked: Vec::new(),
            count: 0,
            kept: kept.clone(),
        };
        phone.does(Event::Kept(kept));
        phone
    }

    /// The person sees the tab, and both lists are asked for.
    pub fn new() -> Self {
        let mut phone = Self::starts(None);
        phone.opens(JUNIPER);
        phone
    }

    pub fn opens(&mut self, fonso: &str) {
        self.does(Event::Opened(fonso.into()));
        self.does(at("studio", 1));
        self.does(Event::Shown(true));
    }

    pub fn does(&mut self, event: Event) {
        for order in self.rules.handle(event, self.now) {
            match order {
                Order::Ask {
                    number,
                    operation,
                    params,
                    patience,
                } => {
                    assert!(patience > 0);
                    self.count += 1;
                    self.asked.push(Asked {
                        number,
                        operation,
                        params: serde_json::from_str(&params).expect("JSON"),
                    });
                }
                Order::Forget(number) => {
                    let before = self.asked.len();
                    self.asked.retain(|asked| asked.number != number);
                    assert!(self.asked.len() < before, "nobody waits for {number:?}");
                }
                Order::Keep(kept) => self.kept = Some(kept),
                Order::KeepDocuments(_) => panic!("the list tests do not open documents"),
            }
        }
    }

    /// The oldest question for this list.
    pub fn asks(&self, operation: &str) -> Asked {
        let its = self.asked.iter().find(|its| its.operation == operation);
        its.unwrap_or_else(|| panic!("it doesn't ask {operation}: {:?}", self.asked))
            .clone()
    }

    pub fn ends(&mut self, asked: &Asked, came: Came) {
        self.asked.retain(|its| its.number != asked.number);
        self.does(Event::Answered(asked.number, came));
    }

    pub fn hears(&mut self, operation: &str, body: &Value) {
        let asked = self.asks(operation);
        self.ends(&asked, answer(body));
    }

    pub fn is_refused(&mut self, operation: &str, code: &str) {
        let asked = self.asks(operation);
        self.ends(&asked, Came::Refused(code.to_owned()));
    }

    /// Both lists come, whole.
    pub fn reads(&mut self, reviews: &[Value], artifacts: &[Value]) {
        self.hears(REVIEWS, &reviews_page(reviews, None));
        self.hears(ARTIFACTS, &artifacts_page(artifacts, None));
    }

    /// Time passes, and the clock rings when it has to.
    pub fn passes(&mut self, span: Millis) {
        let end = self.now + span;
        while let Some(at) = self.rules.wake_at().filter(|at| *at <= end) {
            self.now = self.now.max(at);
            self.does(Event::Tick);
            let next = self.rules.wake_at();
            assert!(next.is_none_or(|next| next > self.now), "it never rests");
        }
        self.now = end;
    }

    pub fn page(&self) -> &Page {
        self.rules.page().expect("it's open")
    }

    /// The keys of both parts.
    pub fn keys(&self) -> (Vec<&str>, Vec<&str>) {
        let page = self.page();
        (
            page.new_replies.iter().map(|row| &*row.key).collect(),
            page.recent.iter().map(|row| &*row.key).collect(),
        )
    }

    pub fn row(&self, key: &str) -> &Row {
        let page = self.page();
        let mut rows = page.new_replies.iter().chain(&*page.recent);
        rows.find(|row| *row.key == *key).expect("the row")
    }
}

pub fn answer(body: &Value) -> Came {
    Came::Body(body.to_string().into_bytes())
}

pub fn reviews_page(rows: &[Value], next: Option<&str>) -> Value {
    json!({ "reviews": rows, "nextCursor": next })
}

pub fn artifacts_page(rows: &[Value], next: Option<&str>) -> Value {
    json!({ "items": rows, "nextCursor": next })
}

/// A review of a file, with two notes of which one is open.
pub fn review(id: &str, made: Millis) -> Value {
    json!({
        "id": id, "agentId": JUNIPER, "askId": null, "title": format!("{id}.md"),
        "subject": {"kind": "file", "computer": "c", "path": format!("/garden/{id}.md")},
        "createdAtMs": made, "updatedAtMs": made, "notes": 2, "openNotes": 1,
        "agentReplies": 0, "lastAgentReplyAtMs": null,
    })
}

pub fn answered(mut review: Value, at: Millis) -> Value {
    review["agentReplies"] = 1.into();
    review["lastAgentReplyAtMs"] = at.into();
    review["updatedAtMs"] = at.into();
    review
}

/// A review of an artifact.
pub fn review_of(id: &str, made: Millis, artifact: &str) -> Value {
    let mut review = review(id, made);
    review["subject"] = json!({"kind": "artifact", "artifact": artifact, "ask": "ask_beds"});
    review
}

/// A finished picture.
pub fn artifact(id: &str, made: Millis) -> Value {
    json!({
        "artifact_id": id, "agentId": JUNIPER, "title": format!("{id}.png"), "kind": "file",
        "mime": "image/png", "byte_count": 412_000, "sealed": true, "created_at": made,
        "origin": "published", "copies": [{"artifactId": id}],
    })
}

pub fn sees(fonso: &str, review: &str, answered_at: Option<Millis>) -> Event {
    Event::Sees(OnTheScreen {
        fonso: fonso.into(),
        review: review.into(),
        answered_at,
    })
}
