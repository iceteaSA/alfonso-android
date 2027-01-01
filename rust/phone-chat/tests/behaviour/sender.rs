//! The outbox of the test's phone, with a storage that never fails.

use std::collections::{BTreeMap, BTreeSet};

use chat_outbox::{
    Action, Address, Answer, Change, ChatShows, Command, ComputerId, Event, Found, Kept, Line,
    MessageId, Now, Outbox, Outcome, Record, Request,
};
use phone_chat::{OwnMessage, Shown};

pub struct Sender {
    pub outbox: Outbox,
    pub disk: BTreeMap<MessageId, Record>,
    /// What wants to go out.
    pub requests: Vec<Request>,
    /// What the page hears of the files of a message.
    pub files: BTreeMap<MessageId, Vec<phone_chat::File>>,
    /// The words that "Edit" has put into the field.
    pub field: Vec<String>,
    /// The answers to the person's commands.
    pub replies: Vec<(MessageId, Command, Answer)>,
    /// What was sent since the start.
    pub new: BTreeSet<MessageId>,
}

pub fn name(id: phone_chat::ComputerId) -> ComputerId {
    ComputerId::new(id.0.to_string())
}

pub fn number(computer: &ComputerId) -> phone_chat::ComputerId {
    phone_chat::ComputerId(computer.as_str().parse().unwrap())
}

pub fn address(id: phone_chat::ComputerId, key: &(String, String)) -> Address {
    Address {
        computer: name(id),
        harness: key.0.clone(),
        session: key.1.clone(),
    }
}

pub fn shows(shown: Shown) -> ChatShows {
    let at = shown.at;
    ChatShows {
        chat: address(at.computer.unwrap(), &(at.harness, at.session)),
        messages: shown.messages,
    }
}

pub fn refused(failure: &phone_chat::Failure) -> Outcome {
    let phone_chat::Failure::Refused { code, detail, .. } = failure else {
        panic!("a computer refuses with a code");
    };
    Outcome::Refused {
        code: code.clone(),
        detail: detail.as_ref().map(ToString::to_string),
    }
}

impl Sender {
    /// Goes on with what is on the storage.
    pub fn new(disk: BTreeMap<MessageId, Record>, steady: i64, real: i64) -> Self {
        let kept = disk.iter().map(|(id, record)| Kept {
            id: id.clone(),
            record: record.clone(),
        });
        let found = Found {
            kept: kept.collect(),
            follow: true,
        };
        let (outbox, first) = Outbox::start(found, Now { steady, real });
        let mut sender = Self {
            outbox,
            disk,
            requests: Vec::new(),
            files: BTreeMap::new(),
            field: Vec::new(),
            replies: Vec::new(),
            new: BTreeSet::new(),
        };
        sender.does(first, Now { steady, real });
        sender
    }

    pub fn settled(&self) -> Vec<MessageId> {
        self.outbox.settled_ids()
    }

    /// Tells the outbox something, and says whether the page has to hear of it.
    pub fn tell(&mut self, event: Event, now: phone_chat::Now) -> bool {
        let now = Now {
            steady: now.steady,
            real: now.real,
        };
        if let Event::Send(letter) = &event {
            self.new.insert(letter.id.clone());
        }
        let actions = self.outbox.handle(event, now);
        self.does(actions, now)
    }

    fn does(&mut self, actions: Vec<Action>, now: Now) -> bool {
        let mut changed = false;
        for action in actions {
            match action {
                Action::Write(write) => {
                    for change in write.changes {
                        if let Change::HandBack { text, .. } = &change {
                            let text = text.to_string();
                            assert!(!self.field.contains(&text), "{text} is in the field twice");
                            self.field.push(text);
                        }
                        match change {
                            Change::Begin { id, record, .. }
                            | Change::TakeIn { id, record, .. }
                            | Change::Keep { id, record }
                            | Change::Bare { id, record }
                            | Change::HandBack { id, record, .. } => {
                                self.disk.insert(id, record);
                            }
                            Change::Forget { id } => {
                                self.disk.remove(&id);
                            }
                        }
                    }
                    let then = self.outbox.handle(Event::Stored(write.number), now);
                    changed |= self.does(then, now);
                }
                Action::Send(request) => self.requests.push(request),
                Action::Changed(_) => changed = true,
                Action::Reply {
                    id,
                    command,
                    answer,
                } => self.replies.push((id, command, answer)),
                _ => {}
            }
        }
        changed
    }

    pub fn messages(&self, fonso: &str) -> Vec<OwnMessage> {
        let line = Line::Fonso(chat_outbox::FonsoId::new(fonso));
        let messages = self.outbox.messages(&line).into_iter();
        let messages = messages.map(|message| OwnMessage {
            went_to: message.went_to.as_ref().map(|to| phone_chat::Address {
                computer: Some(number(&to.computer)),
                harness: to.harness.clone(),
                session: to.session.clone(),
            }),
            message: message.clone(),
            is_new: self.new.contains(&message.first_id),
            files: self.files.get(&message.id).cloned().unwrap_or_default(),
        });
        messages.collect()
    }

    /// The numbers of the words in them.
    pub fn words(&self, fonso: &str) -> BTreeSet<u64> {
        let messages = self.messages(fonso);
        let texts = messages.iter().map(|own| own.message.text.to_string());
        let texts: Vec<String> = texts.collect();
        let words = texts.iter().flat_map(|text| text.split_whitespace());
        words
            .filter_map(|word| word.strip_prefix('w')?.parse().ok())
            .collect()
    }
}
