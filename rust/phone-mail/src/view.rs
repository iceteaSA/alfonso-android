use std::{collections::BTreeMap, fmt, sync::Arc};

use mail_page::{Event, Page, Private, Row, facts, page, words};
use phone_feature::{ComputerKey, Millis};
use sentences::{Language, Sentence};

/// What the page tells the core. Text is private even before it becomes part of a rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnMail {
    /// Go back within Mail, or leave its list.
    Back,
    /// The button under the finger when it touched down.
    Pressed(u64),
    /// The address under the finger when it touched down.
    Picked(u64),
    /// The new text in the search field.
    Searched(Private),
    /// Whether a finger is down or the list is moving.
    Touching(bool),
    /// Add this field to a rule.
    AddRule(facts::Field),
    /// Take this field out of a rule.
    RemoveRule(facts::Field),
    /// The new text in the From field.
    TypedFrom(Private),
    /// Left the From field or pressed Enter.
    EndedFrom,
    /// Take a sender out of the rule.
    RemoveFrom(Private),
    /// The new text in the subject field.
    TypedSubject(Private),
    /// The end of these boxes was in sight.
    SawEnd(u64),
    /// The screen handled this navigation once.
    Handled(u64),
}

/// The latest row or page of Mail, always with its finished words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MailPage {
    /// Whether the row is shown, and its count if known.
    pub row: Row,
    /// The label and count as they appear on the row.
    pub row_words: words::RowWords,
    /// The open page; absent for a visit of the row alone.
    pub page: Option<Arc<Content>>,
    /// The sentences for the open page, in the same row and button order.
    pub words: Option<Arc<words::PageWords>>,
    /// An action to take on Android, kept until the screen handles it.
    pub effect: Option<(u64, SideEffect)>,
}

/// What the core cannot open itself.
#[derive(Clone, PartialEq, Eq)]
pub enum SideEffect {
    /// Show these paragraphs on the help sheet.
    Help(Arc<[Sentence]>),
    /// Open the intended account in Gmail, or this URL in the browser.
    Gmail {
        /// The account to select in the Gmail app.
        address: Private,
        /// The fixed-host browser fallback.
        url: Private,
    },
    /// Open Sign-ins & keys, at the sign-in or at the place to connect Google.
    SignIns {
        /// The paired computer on which the action belongs.
        computer: ComputerKey,
        /// The credential's id, or no id when connecting an account.
        credential: Option<Private>,
    },
}

impl fmt::Debug for SideEffect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Help(_) => "Help(..)",
            Self::Gmail { .. } => "Gmail(..)",
            Self::SignIns { .. } => "SignIns(..)",
        })
    }
}

impl SideEffect {
    /// Make the browser fallback without letting an address alter the host or add another parameter.
    pub fn gmail(address: Private) -> Self {
        use std::fmt::Write as _;
        let mut url = String::from("https://mail.google.com/mail/?authuser=");
        for byte in address.as_str().bytes() {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
                url.push(char::from(byte));
            } else {
                let _ = write!(url, "%{byte:02X}");
            }
        }
        Self::Gmail {
            address,
            url: url.into(),
        }
    }
}

/// The original page, with only its private keys replaced by Android handles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Content {
    /// The assigned addresses.
    List(List),
    /// Addresses that could be picked.
    Pick(Pick),
    /// An address's rule.
    Rule(Box<Rule>),
    /// The question before unassigning an address.
    Unassign(Unassign),
}

/// A control with the key that the screen can hand back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Button {
    /// The handle, valid only while the original key still stands.
    pub key: u64,
    /// The look and purpose of the button.
    pub press: page::Press,
    /// Whether the button can be pressed.
    pub works: bool,
    /// Whether a press is under way.
    pub waits: bool,
    /// Whether the button shows the sign of the check.
    pub checks: bool,
}

/// What the Fonso has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct List {
    /// Whose list it is.
    pub fonso: facts::Fonso,
    /// How current the assignments are.
    pub reading: page::Reading,
    /// Which computers have confirmed the limit on wider access.
    pub limit: facts::Limit,
    /// The assignments, or no rows before the first answer.
    pub rows: Option<Vec<AssignedRow>>,
    /// What became of the most recent change.
    pub note: Option<page::Note>,
    /// The maximum when there's no room for more addresses.
    pub full: Option<usize>,
    /// Ask again what became of a change.
    pub check_again: Option<Button>,
    /// Read the list again.
    pub try_again: Option<Button>,
    /// Open the picker.
    pub assign: Button,
}

/// One assigned address and its controls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssignedRow {
    /// The address and how it stands.
    pub assignment: facts::Assignment,
    /// Open its rule.
    pub open: Button,
    /// Respond to the address's current problems.
    pub actions: Vec<Button>,
}

/// The list of addresses to pick from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pick {
    /// Who will receive the chosen address.
    pub fonso: facts::Fonso,
    /// The search field's current text.
    pub query: Private,
    /// The rows that match that text.
    pub rows: Vec<PickRow>,
    /// Whether there are rows even without a match.
    pub has_any: bool,
    /// More computers can still answer.
    pub is_reading: bool,
    /// No computer has said where this Fonso lives.
    pub is_home_unknown: bool,
    /// The computers that don't answer now.
    pub not_answering: Vec<facts::Computer>,
    /// The computers where Mail has to open first.
    pub mail_closed: Vec<facts::Computer>,
    /// The computers that couldn't read their mailboxes without permission.
    pub not_allowed: Vec<facts::Computer>,
    /// The computers that could not give all their addresses.
    pub incomplete: Vec<facts::Computer>,
    /// Mail accounts that could not be told apart.
    pub twice: Vec<page::Twice>,
    /// Connect another account.
    pub connect: Button,
    /// Where another Apple Mail account can be added.
    pub add_there: Option<facts::Computer>,
}

/// One address in the picker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickRow {
    /// The handle to hand back when picking the address.
    pub key: u64,
    /// The source and address being offered.
    pub mailbox: facts::Mailbox,
    /// The account name, where needed to tell two mailboxes apart.
    pub account: Option<Private>,
    /// Who has the address now.
    pub owner: Option<facts::Fonso>,
    /// Why the address cannot be assigned here.
    pub why_not: Option<facts::WhyNot>,
}

/// The rule of an address, including the boxes and the person's current edits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    /// The Fonso receiving the mail.
    pub fonso: facts::Fonso,
    /// The address the rule is for.
    pub mailbox: facts::Mailbox,
    /// The revision of the assignment being edited.
    pub key: Option<facts::Revision>,
    /// The address is not yet assigned to this Fonso.
    pub is_new: bool,
    /// Why consent on this device would not count.
    pub not_counted: Option<page::NotCounted>,
    /// Who would lose the address.
    pub moves_from: Option<facts::Fonso>,
    /// What wider access would end.
    pub limit: Option<facts::AccessLimit>,
    /// What to hand back after the end of the boxes was in sight.
    pub boxes: Option<u64>,
    /// The current assignment when it is not being edited.
    pub assignment: Option<facts::Assignment>,
    /// Which computers are still confirming the limit.
    pub confirmation: facts::Limit,
    /// What can be done about the assignment's problems.
    pub actions: Vec<Button>,
    /// Whether the rule's fields can be edited now.
    pub edits: bool,
    /// The sender field and its chips.
    pub from: Option<page::FromField>,
    /// The subject field.
    pub subject: Option<page::SubjectField>,
    /// The fields that can be added.
    pub missing: Vec<facts::Field>,
    /// The rule as it stands.
    pub rule: facts::Rule,
    /// Where Mail needs to stay open.
    pub only_while_open: Option<facts::Computer>,
    /// Where else access would change.
    pub also_on: Vec<facts::Computer>,
    /// The new rule admits more mail.
    pub is_wider: bool,
    /// What is happening or has happened with the edit.
    pub note: Option<page::Note>,
    /// Ask again for the outcome of a change.
    pub check_again: Option<Button>,
    /// Open the explanation of which mail counts.
    pub what_counts: Button,
    /// Assign, move or save the rule.
    pub main: Option<Button>,
    /// Open the question that asks whether to unassign.
    pub unassign: Option<Button>,
}

/// The sheet that asks before unassigning an address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unassign {
    /// Who would lose the address.
    pub fonso: facts::Fonso,
    /// The address to unassign.
    pub mailbox: facts::Mailbox,
    /// Which computer would hear about the removal later.
    pub hears_later: Option<facts::Computer>,
    /// Why consent on this device would not count.
    pub not_counted: Option<page::NotCounted>,
    /// What is happening or has happened with the change.
    pub note: Option<page::Note>,
    /// Ask again for the outcome of the change.
    pub check_again: Option<Button>,
    /// Confirm removal.
    pub unassign: Option<Button>,
    /// Leave the question without removing the assignment.
    pub cancel: Button,
}

/// A control never leaves the core with its original key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Control {
    /// A button on the visible page.
    Button(page::ButtonKey),
    /// An address on the picker.
    Address(page::AddressKey),
    /// The boxes above the rule.
    Boxes(page::BoxesKey),
}

/// Handles for the controls on the current page; a new visit gets new handles.
#[derive(Debug, Default)]
pub struct Controls {
    last: u64,
    shown: BTreeMap<u64, Control>,
    addresses: BTreeMap<page::AddressKey, u64>,
}

impl Controls {
    /// Do not accept any presses from a visit that no longer stands.
    pub fn clear(&mut self) {
        self.shown.clear();
        self.addresses.clear();
    }

    /// Give an external action its own number in this life of the feature.
    pub fn next_number(&mut self) -> u64 {
        self.last += 1;
        self.last
    }

    /// The key must still be visible and the input must carry the right kind of handle.
    pub fn event(&self, input: OnMail) -> Option<Event> {
        Some(match input {
            OnMail::Back => Event::Back,
            OnMail::Pressed(number) => match self.shown.get(&number)? {
                Control::Button(key) => Event::Pressed(key.clone()),
                _ => return None,
            },
            OnMail::Picked(number) => match self.shown.get(&number)? {
                Control::Address(key) => Event::Picked(key.clone()),
                _ => return None,
            },
            OnMail::SawEnd(number) => match self.shown.get(&number)? {
                Control::Boxes(key) => Event::SawEnd(*key),
                _ => return None,
            },
            OnMail::Searched(text) => Event::Searched(text.as_str().into()),
            OnMail::Touching(touches) => Event::Touching(touches),
            OnMail::AddRule(field) => Event::AddRule(field),
            OnMail::RemoveRule(field) => Event::RemoveRule(field),
            OnMail::TypedFrom(text) => Event::TypedFrom(text.as_str().into()),
            OnMail::EndedFrom => Event::EndedFrom,
            OnMail::RemoveFrom(text) => Event::RemoveFrom(text.as_str().into()),
            OnMail::TypedSubject(text) => Event::TypedSubject(text.as_str().into()),
            OnMail::Handled(_) => return None,
        })
    }

    /// Give the screen the same facts, with words and handles that belong to those facts.
    pub fn draw(
        &mut self,
        row: Row,
        page: Option<Page>,
        effect: Option<(u64, SideEffect)>,
        language: Language,
        wall: Millis,
    ) -> MailPage {
        let clock = words::Clock {
            now: wall,
            zone: &chrono::Local,
        };
        let words = page
            .as_ref()
            .map(|page| Arc::new(words::page(language, page, &clock)));
        let mut drawing = Drawing {
            controls: self,
            shown: BTreeMap::new(),
            addresses: BTreeMap::new(),
        };
        let page = page.map(|page| Arc::new(drawing.page(page)));
        drawing.controls.shown = drawing.shown;
        drawing.controls.addresses = drawing.addresses;
        MailPage {
            row,
            row_words: words::row(language, row),
            page,
            words,
            effect,
        }
    }
}

struct Drawing<'a> {
    controls: &'a mut Controls,
    shown: BTreeMap<u64, Control>,
    addresses: BTreeMap<page::AddressKey, u64>,
}

impl Drawing<'_> {
    fn key(&mut self, key: Control) -> u64 {
        let old = self
            .controls
            .shown
            .iter()
            .find(|(_, value)| **value == key)
            .map(|(n, _)| *n);
        let number = old.unwrap_or_else(|| self.controls.next_number());
        self.shown.insert(number, key);
        number
    }

    fn address(&mut self, key: page::AddressKey) -> u64 {
        // The picker can combine many accounts. Look up each old handle without scanning all the other rows.
        let number = self
            .controls
            .addresses
            .get(&key)
            .copied()
            .unwrap_or_else(|| self.controls.next_number());
        self.addresses.insert(key.clone(), number);
        self.shown.insert(number, Control::Address(key));
        number
    }

    fn button(&mut self, button: page::Button) -> Button {
        let page::Button {
            key,
            press,
            works,
            waits,
            checks,
        } = button;
        Button {
            key: self.key(Control::Button(key)),
            press,
            works,
            waits,
            checks,
        }
    }

    fn buttons(&mut self, buttons: Vec<page::Button>) -> Vec<Button> {
        buttons
            .into_iter()
            .map(|button| self.button(button))
            .collect()
    }

    fn page(&mut self, page: Page) -> Content {
        match page {
            Page::List(page) => {
                let page::ListPage {
                    fonso,
                    reading,
                    limit,
                    rows,
                    note,
                    full,
                    check_again,
                    try_again,
                    assign,
                } = page;
                let rows = rows.map(|rows| {
                    rows.into_iter()
                        .map(|row| {
                            let page::AssignedRow {
                                assignment,
                                open,
                                actions,
                            } = row;
                            AssignedRow {
                                assignment,
                                open: self.button(open),
                                actions: self.buttons(actions),
                            }
                        })
                        .collect()
                });
                Content::List(List {
                    fonso,
                    reading,
                    limit,
                    rows,
                    note,
                    full,
                    check_again: check_again.map(|button| self.button(button)),
                    try_again: try_again.map(|button| self.button(button)),
                    assign: self.button(assign),
                })
            }
            Page::Pick(page) => {
                let page::PickPage {
                    fonso,
                    query,
                    rows,
                    has_any,
                    is_reading,
                    is_home_unknown,
                    not_answering,
                    mail_closed,
                    not_allowed,
                    incomplete,
                    twice,
                    connect,
                    add_there,
                } = page;
                let rows = rows
                    .into_iter()
                    .map(|row| {
                        let page::PickRow {
                            key,
                            mailbox,
                            account,
                            owner,
                            why_not,
                        } = row;
                        PickRow {
                            key: self.address(key),
                            mailbox,
                            account,
                            owner,
                            why_not,
                        }
                    })
                    .collect();
                Content::Pick(Pick {
                    fonso,
                    query,
                    rows,
                    has_any,
                    is_reading,
                    is_home_unknown,
                    not_answering,
                    mail_closed,
                    not_allowed,
                    incomplete,
                    twice,
                    connect: self.button(connect),
                    add_there,
                })
            }
            Page::Rule(page) => {
                let page::RulePage {
                    fonso,
                    mailbox,
                    key,
                    is_new,
                    not_counted,
                    moves_from,
                    limit,
                    boxes,
                    assignment,
                    confirmation,
                    actions,
                    edits,
                    from,
                    subject,
                    missing,
                    rule,
                    only_while_open,
                    also_on,
                    is_wider,
                    note,
                    check_again,
                    what_counts,
                    main,
                    unassign,
                } = *page;
                Content::Rule(Box::new(Rule {
                    fonso,
                    mailbox,
                    key,
                    is_new,
                    not_counted,
                    moves_from,
                    limit,
                    boxes: boxes.map(|key| self.key(Control::Boxes(key))),
                    assignment,
                    confirmation,
                    actions: self.buttons(actions),
                    edits,
                    from,
                    subject,
                    missing,
                    rule,
                    only_while_open,
                    also_on,
                    is_wider,
                    note,
                    check_again: check_again.map(|button| self.button(button)),
                    what_counts: self.button(what_counts),
                    main: main.map(|button| self.button(button)),
                    unassign: unassign.map(|button| self.button(button)),
                }))
            }
            Page::Unassign(page) => {
                let page::UnassignPage {
                    fonso,
                    mailbox,
                    hears_later,
                    not_counted,
                    note,
                    check_again,
                    unassign,
                    cancel,
                } = page;
                Content::Unassign(Unassign {
                    fonso,
                    mailbox,
                    hears_later,
                    not_counted,
                    note,
                    check_again: check_again.map(|button| self.button(button)),
                    unassign: unassign.map(|button| self.button(button)),
                    cancel: self.button(cancel),
                })
            }
        }
    }
}
