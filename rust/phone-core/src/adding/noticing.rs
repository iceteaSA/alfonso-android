//! The additions of the account's other devices, and the removals that the person wants, joined to the work loop.
//!
//! `phone_add::Notices` decides. This carries out its orders, draws its card on the sheet of adding, and puts its rows into the bell and into
//! the list of the computers. Nothing of it depends on whether this phone can add computers itself.
//!
//! **A check opens only when its card was drawn.** As with the sheet of adding, Kotlin says so with [`OnAdding::Shown`].

use std::collections::BTreeMap;

use phone_add::{self as add, Heard, NoticeRow, Notices, Work as AddWork};
use phone_devices::account_removal::CameFrom;
use phone_devices::{AdditionRow, Event as DevicesEvent, Row};
use phone_views::{ComputerKey, Millis};
use sentences::{Piece, Sentence};

use super::adapter::{clock, page_of};
use super::said::PendingAddRemoval;
use super::{
    AddingOnce, AddingOrder, AddingPage, AddingScope, AddingTicket, AdditionWish, OnAdding,
    StoreOrder, StoreReport,
};
use crate::clock::Time;
use crate::driver::Order;
use crate::joining::AskedFor;
use crate::kotlin::{AddingDestination, Ask, Prompt, Refused};
use crate::storing::Job;
use crate::work::Work;

/// What stands on the screen of the card.
#[derive(Default)]
struct Drawn {
    /// Kotlin has drawn the card, so a check can open over it.
    is_drawn: bool,
    /// Something of Kotlin's lies over it, or it was never drawn because of that.
    is_covered: bool,
    /// Waits until it's drawn.
    check: Option<add::Order>,
    /// Android's check is open for this order.
    prompt: Option<u64>,
    controls: Vec<(add::ButtonKey, u64)>,
}

pub(super) struct Noticing {
    scope: Option<AddingScope>,
    rules: Option<Notices>,
    /// The number of each addition on the screens, for as long as the app lives.
    lives: BTreeMap<String, u64>,
    drawn: Drawn,
    /// An alert was tapped before the phone knew its account.
    is_tapped: bool,
    was_free: bool,
    /// What is kept couldn't be read.
    is_unread: bool,
    /// The wish that goes into the transaction which ends a pairing just now.
    wish: Option<(String, add::Bytes)>,
}

impl Noticing {
    pub(super) fn new() -> Self {
        Self {
            scope: None,
            rules: None,
            lives: BTreeMap::new(),
            drawn: Drawn::default(),
            is_tapped: false,
            was_free: false,
            is_unread: false,
            wish: None,
        }
    }

    fn is_current(&self, life: u64) -> bool {
        self.scope.as_ref().is_some_and(|scope| scope.life == life)
    }

    pub(super) fn has_a_card(&self) -> bool {
        self.rules
            .as_ref()
            .is_some_and(|rules| rules.shown().is_some())
    }

    fn request_of(&self, life: u64) -> Option<&str> {
        let mut lives = self.lives.iter();
        lives
            .find(|(_, its)| **its == life)
            .map(|(request, _)| request.as_str())
    }
}

impl Drop for Noticing {
    fn drop(&mut self) {
        if let Some(scope) = &self.scope {
            scope.end();
        }
    }
}

impl Work {
    /// After each message: follows the account, and goes on with what had to wait for a free screen.
    pub(super) fn look_at_notices(&mut self, now: Time) {
        let account = (self.membership.signed_in && self.entrance.has_joined())
            .then(|| self.approval_account().map(str::to_owned))
            .flatten()
            .filter(|_| self.has_driver() && !self.is_a_demo());
        let noticing = &self.adding.noticing;
        if noticing.scope.as_ref().map(|scope| &scope.account) != account.as_ref() {
            self.notices_end();
            if let Some(account) = account {
                let scope = AddingScope::new(account, self.adding.next_id());
                let noticing = &mut self.adding.noticing;
                noticing.scope = Some(scope.clone());
                let mut rules = Notices::new(self.adding_on(false));
                if std::mem::take(&mut self.adding.noticing.is_tapped) {
                    rules.handle(self.adding.time(now), false, Heard::AlertTapped);
                }
                self.adding.noticing.rules = Some(rules);
                self.order(Order::Adding(AddingOrder::Watch(scope.clone())));
                self.reads_what_is_kept(scope);
            }
        }
        let is_free = self.may_open_a_card();
        let was_free = std::mem::replace(&mut self.adding.noticing.was_free, is_free);
        if is_free && !was_free {
            self.notices_hear(Heard::Woke, now);
        }
    }

    fn reads_what_is_kept(&mut self, scope: AddingScope) {
        let ticket = AddingTicket {
            life: scope.life,
            number: 0,
        };
        self.job(Job::Adding(scope, ticket, StoreOrder::Noticed));
    }

    pub(crate) fn notices_end(&mut self) {
        let ended = std::mem::replace(&mut self.adding.noticing, Noticing::new());
        let Some(scope) = &ended.scope else {
            self.adding.noticing.is_tapped = ended.is_tapped;
            return;
        };
        scope.end();
        self.shared.adding_place(scope.life, None);
        self.take_back_all(
            |asked| matches!(asked, AskedFor::Adding(ticket) if ticket.life == scope.life),
        );
        self.order(Order::Adding(AddingOrder::End(scope.life)));
    }

    /// Nothing else stands over the pages. The card itself doesn't count.
    fn may_open_a_card(&self) -> bool {
        self.is_in_front()
            && !self.is_locked
            && !self.is_checking()
            && !self.is_leaving()
            && self.leaving.is_none()
            && !self.removing.has_a_sheet()
            && !self.has_a_call()
            && !self.adding.has_a_sheet()
            && !self.adding.noticing.drawn.is_covered
    }

    // What comes in

    pub(crate) fn notices_hear(&mut self, heard: Heard, now: Time) {
        let is_free = self.may_open_a_card();
        let time = self.adding.time(now);
        let noticing = &mut self.adding.noticing;
        let Some(rules) = &mut noticing.rules else {
            noticing.is_tapped |= matches!(heard, Heard::AlertTapped);
            return;
        };
        let before = rules.shown().map(|(request, _)| request.to_owned());
        let orders = rules.handle(time, is_free, heard);
        if before.as_deref() != rules.shown().map(|(request, _)| request) {
            self.card_has_changed(now);
        }
        for order in orders {
            self.does_for_notices(order, now);
        }
    }

    /// Another card stands there or none. What was to be checked for the one before isn't checked any more.
    fn card_has_changed(&mut self, now: Time) {
        let drawn = std::mem::take(&mut self.adding.noticing.drawn);
        let waited = drawn.check.map(|order| order.number);
        for number in waited.into_iter().chain(drawn.prompt) {
            self.notices_were_interrupted(number, now);
        }
    }

    fn notices_were_interrupted(&mut self, number: u64, now: Time) {
        let Some(scope) = &self.adding.noticing.scope else {
            return;
        };
        let ticket = AddingTicket {
            life: scope.life,
            number,
        };
        self.take_back_all(|asked| *asked == AskedFor::Adding(ticket));
        self.notices_answer(number, add::Answer::Checked(add::Checked::Interrupted), now);
    }

    fn notices_answer(&mut self, number: u64, answer: add::Answer, now: Time) {
        let drawn = &mut self.adding.noticing.drawn;
        drawn.prompt.take_if(|prompt| *prompt == number);
        self.notices_hear(Heard::Answer { number, answer }, now);
    }

    /// Whether this was an answer for the notices, which then have it.
    pub(super) fn answers_notices(
        &mut self,
        ticket: AddingTicket,
        answer: add::Answer,
        now: Time,
    ) -> Option<add::Answer> {
        if !self.adding.noticing.is_current(ticket.life) {
            return Some(answer);
        }
        self.notices_answer(ticket.number, answer, now);
        None
    }

    pub(super) fn notices_stored(
        &mut self,
        ticket: AddingTicket,
        report: StoreReport,
        now: Time,
    ) -> Option<StoreReport> {
        if !self.adding.noticing.is_current(ticket.life) {
            return Some(report);
        }
        match report {
            StoreReport::Noticed(Ok(remembered)) => {
                self.notices_hear(Heard::Remembered(remembered), now);
            }
            StoreReport::Noticed(Err(error)) => {
                // Without what the person has decided, a row that was put away would stand there again. So nothing is said until it was read.
                self.look_at(&error);
                self.adding.noticing.is_unread = true;
            }
            StoreReport::Answer(answer) => self.notices_answer(ticket.number, *answer, now),
            StoreReport::Record(..) | StoreReport::Finished => {}
        }
        None
    }

    pub(super) fn watching_as(&mut self, life: u64, own: add::Own, now: Time) {
        if self.adding.noticing.is_current(life) {
            self.notices_hear(Heard::Own(own), now);
        }
    }

    /// The app is in front again, or there's a way to the account again.
    pub(crate) fn notices_online(&mut self, now: Time) {
        if let Some(scope) = self.adding.noticing.scope.clone() {
            if std::mem::take(&mut self.adding.noticing.is_unread) {
                self.reads_what_is_kept(scope.clone());
            }
            // It may have its approval key by now.
            self.order(Order::Adding(AddingOrder::Watch(scope)));
        }
        self.notices_hear(Heard::Online, now);
    }

    pub(crate) fn notices_hear_of_devices(&mut self, event: &DevicesEvent, now: Time) {
        match event {
            DevicesEvent::Connected => self.notices_hear(Heard::Online, now),
            DevicesEvent::Names(devices) => {
                let all = devices.iter().map(|device| device.x25519_hex.clone());
                self.notices_hear(Heard::Devices(all.collect()), now);
            }
            _ => {}
        }
    }

    /// The app has left the front, or the phone was locked. A check that waits for its card comes with the next try.
    pub(super) fn notices_go_back(&mut self, is_locked: bool, now: Time) {
        let drawn = &mut self.adding.noticing.drawn;
        drawn.is_drawn = false;
        let waited = drawn.check.take().map(|order| order.number);
        let prompt = drawn.prompt.take_if(|_| is_locked);
        for number in waited.into_iter().chain(prompt) {
            self.notices_were_interrupted(number, now);
        }
    }

    pub(super) fn notices_wake_at(&self) -> Option<Millis> {
        let at = self.adding.noticing.rules.as_ref()?.wakes_at()?;
        Millis::try_from(at).ok()
    }

    /// What the person does on the card, or on a row that leads to it. `None` if it's about something else.
    pub(super) fn does_for_a_card(
        &mut self,
        life: u64,
        input: &OnAdding,
        now: Time,
    ) -> Option<Result<(), Refused>> {
        let request = self.adding.noticing.request_of(life)?.to_owned();
        let shown = self.adding.noticing.rules.as_ref()?.shown();
        let is_shown = shown.is_some_and(|(its, _)| its == request);
        if let OnAdding::OpenPending { .. } = input {
            if is_shown {
                return Some(Ok(()));
            }
            if !self.may_open_a_card() || self.adding.noticing.has_a_card() {
                return Some(Err(Refused::NotNow));
            }
            self.notices_hear(Heard::Open(request), now);
            let is_open = self.adding.noticing.has_a_card();
            return Some(is_open.then_some(()).ok_or(Refused::Changed));
        }
        if !is_shown {
            return Some(Err(Refused::Changed));
        }
        Some(match input {
            OnAdding::Close { .. } => {
                self.notices_hear(Heard::Closed, now);
                Ok(())
            }
            OnAdding::Press { button, .. } => {
                let mut controls = self.adding.noticing.drawn.controls.iter();
                match controls.find(|(_, number)| number == button) {
                    Some((key, _)) => {
                        let key = *key;
                        self.notices_hear(Heard::Pressed(key), now);
                        Ok(())
                    }
                    None => Err(Refused::Changed),
                }
            }
            OnAdding::Shown { removal_drawn, .. } => {
                self.card_was_drawn(*removal_drawn, now);
                Ok(())
            }
            _ => Err(Refused::Changed),
        })
    }

    fn card_was_drawn(&mut self, is_drawn: bool, now: Time) {
        let drawn = &mut self.adding.noticing.drawn;
        (drawn.is_drawn, drawn.is_covered) = (is_drawn, !is_drawn);
        let Some(order) = drawn.check.take() else {
            return;
        };
        if is_drawn {
            self.does_for_notices(order, now);
        } else {
            self.notices_were_interrupted(order.number, now);
        }
    }

    // What the rules want done

    fn does_for_notices(&mut self, order: add::Order, now: Time) {
        let Some(scope) = self.adding.noticing.scope.clone() else {
            return;
        };
        let add::Order { number, work } = order;
        let ticket = AddingTicket {
            life: scope.life,
            number,
        };
        match work {
            AddWork::Remember { request, content } => {
                let order = StoreOrder::Remember { request, content };
                self.job(Job::Adding(scope, ticket, order));
            }
            AddWork::KeepReading { since, marks } => {
                let order = StoreOrder::KeepReading { since, marks };
                self.job(Job::Adding(scope, ticket, order));
            }
            work @ AddWork::Sign { .. } => self.checks_for_a_card(ticket, work, now),
            AddWork::OpenRemoval { device_id, by } => {
                let is_open =
                    self.opens_removal_for_addition(&device_id, CameFrom::TheNotice { by }, now);
                self.notices_answer(number, add::Answer::Opened(is_open), now);
            }
            AddWork::OpenComputers => {
                let to = Some(AddingDestination::Computers);
                self.shared.adding_place(scope.life, to);
            }
            AddWork::ClearAlerts { before } => {
                let before = Millis::try_from(before).unwrap_or(Millis::MAX);
                self.job(Job::FindAlertsOfAdditions(before));
            }
            work => {
                if let AddWork::EndPairing { request, device_id } = &work {
                    // The sheet of adding may still repeat an approval that is over.
                    let event = add::Event::RemovedElsewhere {
                        request: request.clone(),
                        device_id: device_id.clone(),
                    };
                    self.tell_adding(event, now);
                }
                let order = AddingOnce::new(add::Order { number, work });
                self.order(Order::Adding(AddingOrder::Do(scope, order)));
            }
        }
    }

    fn checks_for_a_card(&mut self, ticket: AddingTicket, work: AddWork, now: Time) {
        let AddWork::Sign {
            key_id,
            text,
            prompt: add::SignFor::Cancel,
        } = work
        else {
            return;
        };
        let may = self.may_open_a_card() && self.adding.noticing.has_a_card();
        let Some(key) = self.approval_key().filter(|_| may) else {
            return self.notices_were_interrupted(ticket.number, now);
        };
        let drawn = &mut self.adding.noticing.drawn;
        if !drawn.is_drawn {
            let prompt = add::SignFor::Cancel;
            drawn.check = Some(add::Order {
                number: ticket.number,
                work: AddWork::Sign {
                    key_id,
                    text,
                    prompt,
                },
            });
            return;
        }
        drawn.prompt = Some(ticket.number);
        self.ask_for(
            AskedFor::Adding(ticket),
            Ask::SignApproval {
                key,
                what: Prompt::Account(phone_devices::PromptFor::RemoveComputer),
                words: None,
                message: text.expose().to_vec(),
            },
        );
    }

    // "Remove" on the page of a computer

    /// What has to be stored with the end of this pairing, if the computer can still be kept out of the account.
    pub(crate) fn wish_for(
        &mut self,
        computer: &ComputerKey,
        watched: Option<String>,
        now: Time,
    ) -> Option<AdditionWish> {
        let scope = self.adding.noticing.scope.as_ref()?;
        let name = self
            .membership
            .computers
            .iter()
            .find(|row| row.key == *computer)
            .map(|row| row.name.clone());
        let watched = watched.map(|request| add::Watched {
            request,
            name: name.unwrap_or_default(),
        });
        let time = self.adding.time(now);
        let rules = self.adding.noticing.rules.as_ref()?;
        let (request, content) = rules.wish(time, computer.as_str(), watched.as_ref())?;
        let wish = AdditionWish {
            account: scope.account.clone(),
            request: request.clone(),
            content: content.clone(),
        };
        self.adding.noticing.wish = Some((request, content));
        Some(wish)
    }

    /// The storage has both, or neither.
    pub(crate) fn wish_was_stored(&mut self, is_stored: bool, now: Time) {
        if let Some((request, content)) = self.adding.noticing.wish.take()
            && is_stored
        {
            self.notices_hear(Heard::Wished(request, content), now);
        }
    }

    // What the screens show

    /// The card on the sheet of adding.
    pub(super) fn card_page(&mut self, now: Time) -> Option<AddingPage> {
        let (request, page) = self.adding.noticing.rules.as_ref()?.shown()?;
        let request = request.to_owned();
        let life = self.life_of(&request);
        let mut controls = std::mem::take(&mut self.adding.noticing.drawn.controls);
        let language = self.app_language;
        let mut page = page_of(
            &mut self.adding,
            language,
            (life, &page),
            &mut controls,
            now,
        );
        page.waits_to_be_drawn = true;
        self.adding.noticing.drawn.controls = controls;
        Some(page)
    }

    fn life_of(&mut self, request: &str) -> u64 {
        if let Some(life) = self.adding.noticing.lives.get(request) {
            return *life;
        }
        let life = self.adding.next_id();
        let lives = &mut self.adding.noticing.lives;
        lives.insert(request.to_owned(), life);
        life
    }

    /// The additions that the person wants gone, for the list of the computers.
    pub(super) fn wanted_removals(&mut self, now: Time) -> Vec<PendingAddRemoval> {
        let rules = self.adding.noticing.rules.as_ref();
        let rows = rules.map(Notices::removals).unwrap_or_default();
        let rows = rows.into_iter().filter_map(|row| {
            let words = self.words_of(&row, now);
            Some(PendingAddRemoval {
                life: self.life_of(&row.request),
                computer: row.device_id.into(),
                // A stranger may have chosen it.
                name: sentences::text(&only_the_name(words.texts.first()?)?),
                words: words.note?,
                reopen_on_entry: false,
            })
        });
        rows.collect()
    }

    fn words_of(&self, row: &NoticeRow, now: Time) -> add::words::PageWords {
        add::words::page(self.app_language, &row.page, &clock(now, &chrono::Utc))
    }

    /// Brings the bell in line with the list of the additions. Says whether it has something new.
    pub(crate) fn notices_ring(&mut self, now: Time) -> bool {
        let rules = self.adding.noticing.rules.as_ref();
        let (rows, is_unread) =
            rules.map_or_else(Default::default, |rules| (rules.rows(), rules.is_unread()));
        let rows = rows.into_iter().filter_map(|row| {
            let words = self.words_of(&row, now);
            let text = words.texts.into_iter().next()?;
            Some(Row::Addition(AdditionRow {
                life: self.life_of(&row.request),
                title: words.title,
                name: only_the_name(&text)?,
                text,
            }))
        });
        let rows: Vec<Row> = rows.collect();
        self.devices.additions_are(rows, is_unread)
    }
}

/// The name with its marks, out of the sentence that begins with it. So it's cleaned and cut as the rules do it.
fn only_the_name(text: &Sentence) -> Option<Sentence> {
    let close = text.language.quotes().close;
    let at = text
        .pieces
        .iter()
        .position(|piece| matches!(piece, Piece::Quote { .. }))?;
    let mut pieces = text.pieces.get(..=at)?.to_vec();
    if let Some(Piece::Words(after)) = text.pieces.get(at + 1)
        && let Some(end) = after.find(close)
    {
        let end = end + close.len_utf8();
        pieces.push(Piece::Words(after.get(..end)?.to_owned()));
    }
    Some(Sentence {
        language: text.language,
        pieces,
    })
}
