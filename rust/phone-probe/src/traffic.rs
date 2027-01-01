//! Keeps transport measurements apart from the pages, joining parameters only for the Spending Tracker.

use std::collections::VecDeque;
use std::sync::{Arc, mpsc};

use phone_core::{Call, ChatOrder, Driver, Order};
use phone_net::{Traffic, TrafficEnd, TrafficObserver, TrafficTicket};
use serde_json::{Value, json};

const TRACKER: &str = "astrocyte";
/// A forgotten order may never be answered. Keep only the newest unmatched orders, not a history of their parameters.
const MOST_UNMATCHED: usize = 1024;

type Ticket = (u32, TrafficTicket);

enum Note {
    Asked(Ticket, String),
    Finished(u32, Traffic),
}

pub struct TrafficLog {
    tx: mpsc::Sender<Note>,
    rx: mpsc::Receiver<Note>,
    pending: VecDeque<(Ticket, String)>,
}

impl TrafficLog {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            tx,
            rx,
            pending: VecDeque::new(),
        }
    }

    pub fn observer(&self, run: u32) -> TrafficObserver {
        let tx = self.tx.clone();
        Arc::new(move |sample| {
            let _ = tx.send(Note::Finished(run, sample));
        })
    }

    pub fn capture(&self, run: u32) -> Capture {
        Capture {
            run,
            tx: self.tx.clone(),
        }
    }

    pub fn take(&mut self) -> Value {
        let mut entries = Vec::new();
        for note in self.rx.try_iter() {
            match note {
                Note::Asked(ticket, params) => {
                    if self.pending.len() == MOST_UNMATCHED {
                        self.pending.pop_front();
                    }
                    self.pending.push_back((ticket, params));
                }
                Note::Finished(run, sample) => {
                    let params = self
                        .pending
                        .iter()
                        .position(|(ticket, _)| *ticket == (run, sample.ticket))
                        .and_then(|index| self.pending.remove(index))
                        .map(|(_, params)| params);
                    entries.push(entry(sample, params.as_deref()));
                }
            }
        }
        json!({"entries": entries})
    }
}

fn entry(sample: Traffic, params: Option<&str>) -> Value {
    let end = match sample.end {
        TrafficEnd::Answer => "answer".to_owned(),
        TrafficEnd::Refused(code) => format!("refused:{code}"),
        TrafficEnd::None => "none".to_owned(),
    };
    let mut entry = json!({
        "computer": sample.computer,
        "service": sample.service,
        "operation": sample.operation,
        "took_ms": sample.took_ms,
        "bytes": sample.bytes_back,
        "end": end,
    });
    if sample.service == TRACKER
        && let Some(params) = params
    {
        entry["params"] = serde_json::from_str(params).unwrap_or(Value::Null);
    }
    entry
}

#[derive(Clone)]
pub struct Capture {
    run: u32,
    tx: mpsc::Sender<Note>,
}

impl Capture {
    pub fn wraps(&self, driver: Box<dyn Driver>) -> Box<dyn Driver> {
        Box::new(Watching {
            driver,
            capture: self.clone(),
        })
    }

    fn takes(&self, order: &Order) {
        let remembers = |ticket, call: &Call| {
            if call.service == TRACKER {
                let _ = self
                    .tx
                    .send(Note::Asked((self.run, ticket), call.params.clone()));
            }
        };
        match order {
            Order::Chat(ChatOrder::Call { number, call, .. }) => {
                remembers(TrafficTicket::Chat(number.0), call)
            }
            Order::Chat(ChatOrder::Watch { number, call, .. }) => {
                remembers(TrafficTicket::ChatWatch(number.0), call)
            }
            Order::Feature(ChatOrder::Call { number, call, .. }) => {
                remembers(TrafficTicket::Feature(number.0), call)
            }
            Order::Feature(ChatOrder::Watch { number, call, .. }) => {
                remembers(TrafficTicket::FeatureWatch(number.0), call)
            }
            Order::OpenWatch { watch, call, .. } => remembers(TrafficTicket::Watch(*watch), call),
            Order::Look { look, call, .. }
            | Order::LookInSession { look, call, .. }
            | Order::Fetch { look, call, .. } => remembers(TrafficTicket::Look(look.0), call),
            Order::Read { reading, calls, .. } => {
                for (index, call) in calls.iter().enumerate() {
                    remembers(TrafficTicket::Read(*reading, index), call);
                }
            }
            _ => {}
        }
    }
}

struct Watching {
    driver: Box<dyn Driver>,
    capture: Capture,
}

impl Driver for Watching {
    fn take(&mut self, order: Order) {
        self.capture.takes(&order);
        self.driver.take(order);
    }
}

#[test]
fn session_bound_look_traffic_keeps_only_tracker_parameters() {
    let mut log = TrafficLog::new();
    let capture = log.capture(1);
    let observe = log.observer(1);
    for (number, service) in [(7, TRACKER), (8, "callosum")] {
        capture.takes(&Order::LookInSession {
            look: phone_core::LookNumber(number),
            computer: phone_core::ComputerKey::from("a computer"),
            session: phone_core::SessionId(1),
            call: Call {
                service,
                operation: "a question",
                params: r#"{"limit":5}"#.into(),
            },
            time: 100,
        });
        observe(Traffic {
            ticket: TrafficTicket::Look(number),
            computer: 1,
            service,
            operation: "a question",
            is_watch: false,
            bytes_out: 32,
            bytes_back: 17,
            took_ms: 4,
            end: TrafficEnd::Answer,
        });
    }
    let entries = log.take();
    assert_eq!(entries["entries"].as_array().unwrap().len(), 2);
    assert_eq!(entries["entries"][0]["params"], json!({"limit":5}));
    assert!(entries["entries"][1].get("params").is_none());
}

#[test]
fn traffic_matches_tracker_params_by_ticket_and_then_drains() {
    let mut log = TrafficLog::new();
    let capture = log.capture(1);
    let observe = log.observer(1);
    for (number, service, params) in [
        (1, TRACKER, "{\"limit\":500}"),
        (2, TRACKER, "{}"),
        (3, "prefrontal", "{\"note\":\"private\"}"),
    ] {
        capture.takes(&Order::Feature(ChatOrder::Call {
            number: phone_core::phone_chat::Number(number),
            computer: phone_core::ComputerKey::from("a computer"),
            session: phone_core::SessionId(1),
            call: Call {
                service,
                operation: "a question",
                params: params.to_owned(),
            },
            patience: 100,
        }));
    }
    for (number, service, end) in [
        (2, TRACKER, TrafficEnd::Answer),
        (3, "prefrontal", TrafficEnd::None),
        (1, TRACKER, TrafficEnd::Refused("not_permitted".into())),
    ] {
        observe(Traffic {
            ticket: TrafficTicket::Feature(number),
            computer: 1,
            service,
            operation: "a question",
            is_watch: false,
            bytes_out: 32,
            bytes_back: 17,
            took_ms: 4,
            end,
        });
    }
    let entries = log.take();
    assert_eq!(entries["entries"][0]["params"], json!({}));
    assert!(entries["entries"][1].get("params").is_none());
    assert_eq!(entries["entries"][1]["end"], "none");
    assert_eq!(entries["entries"][2]["params"], json!({"limit": 500}));
    assert_eq!(entries["entries"][2]["bytes"], 17);
    assert_eq!(entries["entries"][2]["end"], "refused:not_permitted");
    assert_eq!(log.take(), json!({"entries": []}));
}
