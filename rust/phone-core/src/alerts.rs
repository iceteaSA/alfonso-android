//! What the core does for the alerts that computers send to this phone while the app doesn't run.
//!
//! `phone_alerts` turns an alert into what the person sees, without a core. For that it needs keys in a file of its own, and the
//! account's service has to know where Google finds this app. Both are brought in order here, and so are the alerts on the screen
//! that are over.
//!
//! **Nothing of it is ever done for good.** The file can be lost, a computer can be restored from a backup, Google gives a new
//! address. So nothing here remembers across a start that it was done. After each start and one session with a computer all of this
//! is true again, and whoever finds that it is true already writes nothing:
//!
//! | What has to be so | Looked at |
//! |---|---|
//! | `alerts.db` has a copy of the phone's own keys | at each start, after joining, and whenever keys of a computer were written |
//! | it knows only computers that are paired | at each start, and when the paired computers are others |
//! | it has the keys of each computer | in each session, by the keeper |
//! | each computer knows that the phone has them, and to which key of the phone it seals | in each session, after they were read back from the file, and in each open session when the phone's own key is another one |
//! | it has the secret that each computer shares with the phone for each of its keys | in each session that is safe from quantum computers, after the keys |
//! | each computer knows which of them the phone can use | in each session, after they were opened just then |
//! | the phone keeps each earlier key of its own as long as somebody may seal to it | at each start, and whenever a computer has named its keys or taken the phone's |
//! | the account's service has Google's address of this app | each time Kotlin says it, after joining, and with a new session if the last attempt has failed |
//!
//! # From a computer's keys to its first alert
//!
//! [`Meeting`](crate::meeting::Meeting) reads them and notes the number of the pairing in which it has asked. The storage writes them
//! and reads them back. What stands there is acknowledged, and only as long as the same session with the same pairing goes on:
//! otherwise the acknowledgement would be about something that the computer hasn't said there.
//!
//! The acknowledgement also names the phone's own key, if the computer takes it. The computer seals to that one from then on, and
//! believes the account's service no more. While the file waits for that key, the computer hears nothing. So each time that keys of
//! the phone were put in, every open session is looked at again, and a computer that would hear something else than before hears it.
//!
//! # The app's own alert
//!
//! A message to a Fonso can stop for good while nobody looks, and no computer can tell the person so. [`Work::look_at_the_stopped`] finds
//! those messages after each change of one, and the storage makes the alert with what `alerts.db` remembers: each stop is told once, also when
//! the app ends in between, and there's one notification for each chat. The chat that the person has in front needs none, and showing a
//! chat takes its alert away.
//!
//! # The secrets
//!
//! A computer seals an alert with a secret as well if the phone has said that it can use it. **It has said so in the same
//! acknowledgement as everything else,** and that one takes the place of the one before. So the acknowledgement waits until it's known
//! which secrets there are, for [`PATIENCE`] at most:
//!
//! 1. for the vault, if this session is safe from quantum computers and the vault offers its secrets in it;
//! 2. for Android, which has to open the key of the file. That's asked once in a run of the core, and only when there's a secret.
//!
//! When something of it comes later, or the vault offers its secrets later, it's still taken in this session, and the computer hears once
//! more. Without a secret it seals as before. So whatever fails here costs a protection and never an alert.
//!
//! The answer with the secrets goes from the driver to the storage as it is. It's read there, and nothing of it stays here.
//!
//! # Old alerts
//!
//! Somebody has answered on another device, and the message that takes the alert away was lost. Then the computer's list says so,
//! because it doesn't have the thing any more. **A list says that only about alerts that are older than itself,** and it's certain
//! only when nothing else waits to be handled. So each look happens in [`Work::tick`], which runs when no message is left.
//!
//! Each list is looked at once as soon as it's complete, with the moment that it has, and once more when it's newer than the return
//! to the front. The first look is needed because a watch that goes on where it was says nothing when nothing has changed. Then
//! no list ever comes.
//!
//! Google can also bring an alert late, when the list has long lost the thing. Then the alert is newer than the list, and for the
//! same reason no newer list may ever come. So when an alert on the screen would be over if only the list were newer, that list is
//! read once more, once for each return.
//!
//! **A post in a room** stands in no list. Its alert is over when the person has read the room up to there on this phone. That is
//! looked at as soon as they have, and at each return for all rooms that were read since the start, because Google can bring such
//! an alert late, too.
//!
//! **A notice** stands in a list that only its page reads, a feature. It says what it has read each time that the person has the list in
//! front ([`Order::SawNotices`](phone_feature::Order::SawNotices)), and the alerts of that computer are held against it at once. The rules
//! are those of `phone_alerts`: the list was asked for after the alert had come, and reaches back to it.
//!
//! **A change of settings that the person has on the screen** needs no alert. Each further change of them comes as a new card with an
//! alert of its own, and the page goes over to that card by itself. So whoever shows alerts asks [`Cores::card_in_front`](crate::Cores::card_in_front)
//! before, and what has come a moment earlier is taken away when the page is about that card.
//!
//! **A question that moves with its Fonso** isn't over. See [`Meeting::questions_may_be_missing`](crate::meeting::Meeting) for when
//! that is known, and [`QUIET`] for the moment before it is.

use std::collections::{BTreeMap, HashMap};

use phone_alerts::{Acknowledgement, Gone, KeysRefused, RoomRead, Show};
use phone_changes::KeysHeard;
use phone_devices::Private;
use phone_feature::Offer;
use phone_store::{Error, Zeroizing};
use phone_views::{ApprovalKey, ComputerKey, FonsoId, Millis, Part, RoomId, WholeList};
use phone_wire::{SenderKey, SenderKeyRefusal};

use crate::calls;
use crate::clock::Time;
use crate::doing::Number;
use crate::driver::{Order, RouteEnd, SessionId};
use crate::joining::AskedFor;
use crate::kotlin::{AlertsAre, Answer, Ask, Note, PushAddress};
use crate::storing::Job;
use crate::work::Work;

/// The lists that have the things of an alert.
const LISTS: [Part; 2] = [Part::Questions, Part::Approvals];

/// A question goes with its Fonso when that moves to another computer. The old computer can have the shorter list a moment before
/// anybody says that the Fonso has moved, and then the question looks as if it were over. So its list is believed only when the
/// computer has said nothing new about its questions for so long.
const QUIET: Millis = 5_000;

/// So long an acknowledgement waits for the secrets. The computer goes on sealing by the earlier one meanwhile.
const PATIENCE: Millis = 20_000;

/// So long the vault may take for its answer. One that comes after [`PATIENCE`] is still good.
const VAULT_TIME: Millis = 120_000;

/// Where keys come from. An acknowledgement is only for this session, and only as long as the pairing is the same.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct From {
    pub computer: ComputerKey,
    pub number: Number,
    pub session: SessionId,
    /// The number of the pairing in which the computer was asked.
    pub pairing: i64,
}

/// The keys that a computer has named, as they came.
pub(crate) struct KeysSaid {
    pub from: From,
    /// What the computer calls itself in an alert, if the phone knows it.
    pub machine: Option<String>,
    pub keys: Vec<SenderKey>,
    /// Whether it takes the phone's own key.
    pub takes_seal_key: bool,
    /// Whether it takes the ids of the secrets that the phone has.
    pub takes_secret_ids: bool,
}

/// The keys of a computer are in the file, and what it was told of that in this session.
struct Told {
    from: From,
    /// `None` as long as the file waits for the phone's own key.
    what: Option<Acknowledgement>,
    /// Whether the computer takes the ids of secrets. If not, it's never asked for one either.
    takes_secret_ids: bool,
    /// The vault was asked in this session, since the keys were read last.
    has_asked: bool,
    /// So many answers of the vault are still to come. There can be two when the keys were read twice.
    answers: u32,
    /// Until when the acknowledgement waits for the secrets. `None` when it doesn't.
    waits: Option<Millis>,
}

/// What the storage has found about the keys of the phone and that of their file.
pub(crate) enum KeysLooked {
    /// Everything is in the file, and its key is open if that was wanted.
    Good,
    /// They were put in just now.
    Put,
    /// Android has to open the file's key, which it has wrapped like this.
    ToOpen(Vec<u8>),
    /// The file has none. Android has to wrap this new one.
    ToWrap(Zeroizing<Vec<u8>>),
}

/// What a computer may hear.
pub(crate) enum ToSay {
    Now(Option<Acknowledgement>),
    /// There are secrets, and nobody has opened the file's key yet.
    NeedsKey,
}

/// What became of the secrets of a computer.
pub(crate) enum SecretsPut {
    Done,
    /// They wait in the storage until the file's key is open.
    NeedsKey,
    /// The vault has refused, with this code.
    Refused(String),
    /// Its answer can't be read, for this reason and without a word of it.
    Unreadable(String),
}

/// A list of a computer, for the alerts that may be over.
pub(crate) struct ListNow {
    pub computer: ComputerKey,
    /// See [`phone_alerts::List::right_at`].
    pub right_at: Millis,
    pub waiting: WholeList,
}

/// What a comparison of lists with the alerts on the screen has brought.
#[derive(Default)]
pub(crate) struct Found {
    pub over: Vec<Gone>,
    pub too_old: Vec<(Number, Part)>,
}

/// The messages to Fonsos that have stopped for good, for the alerts.
#[derive(Clone, Default, PartialEq, Eq)]
pub(crate) struct Stopped {
    /// The chats in which one has stopped that wasn't handed to the storage since the start.
    pub news: Vec<StoppedIn>,
    /// Those that the person has in front of them: the id of each and since when it has stopped.
    pub seen: Vec<(String, Millis)>,
    /// All chats whose alert is still right.
    pub still: Vec<FonsoId>,
}

/// The messages that have stopped in one chat.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct StoppedIn {
    pub fonso: FonsoId,
    pub name: String,
    pub messages: Vec<(String, Millis)>,
}

/// What the storage has made of them.
#[derive(Default)]
pub(crate) struct AboutStopped {
    /// Each with the number of its receipt.
    pub alerts: Vec<(Box<Show>, u64)>,
    pub over: Vec<Gone>,
}

/// What was looked at last, so that a change of something else costs nothing.
#[derive(Default)]
struct Looked {
    /// How often a message had changed, and whose chat was in front.
    at: Option<(u64, Option<FonsoId>)>,
    /// A Fonso's name wasn't known.
    waits_for_a_name: bool,
    /// Whether something was in the last one that the storage has got.
    had_some: bool,
    /// What the storage has got since the start.
    told: HashMap<String, Millis>,
}

#[derive(Default)]
pub(crate) struct Alerting {
    /// What Kotlin has said last.
    said: Option<AlertsAre>,
    /// The phone belongs to an account, and the driver knows it.
    has_joined: bool,
    route: Route,
    /// The phone's own keys are just being looked at or put in.
    is_busy_with_keys: bool,
    /// The file's own key has to be open, because there are secrets.
    needs_the_file_key: bool,
    /// What is under way ends with an open key.
    opens_the_file_key: bool,
    /// The computers whose keys were put into the file, with the session in which that was. Lines of earlier sessions go with the
    /// next change.
    told: Vec<Told>,
    /// The computers that the file was told of last.
    paired: Option<Vec<(ComputerKey, i64, String)>>,
    /// How far the person has read each room since the start.
    read: BTreeMap<RoomId, u64>,
    /// The change of settings that the person has on the screen.
    in_front: Option<ApprovalKey>,
    stopped: Looked,
    old: Old,
}

/// Google's address on its way to the account's service.
#[derive(Default)]
struct Route {
    /// What is on its way. `Some(None)` takes the address off the service.
    under_way: Option<Option<PushAddress>>,
    /// Another occasion has come meanwhile. Only the newest address counts then.
    has_waiting: bool,
    /// The last attempt has reached nobody.
    has_failed: bool,
    /// The service has said that it has no address of this phone. It isn't told again.
    is_off: bool,
    /// The phone has lost the key with which it has joined. The same would be refused each time, so no address is sent any more in this
    /// run of the core. The next start tries once more, and after joining again there is a new core.
    has_lost_the_key: bool,
}

/// The alerts on the screen, and which lists were asked about them.
#[derive(Default)]
struct Old {
    /// The tags on the screen at the last return to the front.
    on_screen: Vec<String>,
    returned_at: Millis,
    /// The storage was asked which of them belong to computers that aren't paired any more.
    has_asked_for_the_unpaired: bool,
    /// The same for those about posts that were read before the return.
    has_asked_for_the_read: bool,
    looked: HashMap<(Number, Part), Look>,
    /// The looks that are to come, each as soon as its moment is there and no message waits.
    due: Vec<(Number, Part, Millis)>,
}

/// The last look at a list since the return.
struct Look {
    /// The moment that the list had then.
    right_at: Millis,
    again: Again,
}

/// Whether a list is read once more, because it was older than an alert about something that it doesn't have.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Again {
    NotNeeded,
    /// The next list with a newer moment is the one.
    Asked,
    /// It was looked at, and that was the last look until the next return.
    Done,
}

impl Look {
    /// Whether the list has to be looked at again, now that it has this moment.
    fn is_due(&self, right_at: Millis, returned_at: Millis) -> bool {
        let is_from_before = self.right_at <= returned_at && right_at > returned_at;
        match self.again {
            Again::NotNeeded => is_from_before,
            Again::Asked => right_at > self.right_at,
            Again::Done => false,
        }
    }
}

impl Alerting {
    pub fn new(on_screen: Vec<String>, now: Time) -> Self {
        Self {
            old: Old {
                on_screen,
                returned_at: now.steady,
                ..Old::default()
            },
            ..Self::default()
        }
    }

    /// Whether an alert could be shown, as far as Kotlin has said it.
    pub fn may_come(&self) -> bool {
        matches!(self.said, Some(AlertsAre::Address(_)))
    }

    /// A look comes after everything else that waits, so it's a timer, also when it's due at once.
    pub fn wake_at(&self) -> Option<Millis> {
        let waits = self.told.iter().filter_map(|told| told.waits);
        let looks = self.old.due.iter().map(|(_, _, at)| *at);
        looks.chain(waits).min()
    }

    /// The person is back, and these alerts are on the screen.
    pub fn has_returned(&mut self, on_screen: Vec<String>, now: Time) {
        self.old = Old {
            on_screen,
            returned_at: now.steady,
            ..Old::default()
        };
    }
}

impl Route {
    /// What the service has to hear now. `None` when there's nothing to say to it.
    fn wanted(&self, said: Option<&AlertsAre>) -> Option<Option<PushAddress>> {
        match said? {
            AlertsAre::Address(address) => (!self.has_lost_the_key).then(|| Some(address.clone())),
            // Google lowers the rank of an app whose urgent messages show nothing.
            AlertsAre::NotAllowed => (!self.is_off).then_some(None),
            // Without Google there's no address, and none was ever given.
            AlertsAre::NotAvailable => None,
        }
    }
}

impl Work {
    // The start, and what everybody else says

    /// Kotlin has said how alerts stand. It says it at each start and at each return to the front, so this is the occasion for both.
    pub(crate) fn alerts_are(&mut self, said: AlertsAre, now: Time) {
        self.alerting.said = Some(said);
        let may_come = self.alerting.may_come();
        if let Some(meeting) = &mut self.meeting {
            meeting.alerts(may_come, now.now());
        }
        self.sends_the_address();
    }

    /// Brings everything here in line with what the other parts know. After each message.
    pub(crate) fn look_at_alerts(&mut self, has_joined: bool, now: Time) {
        if self.ending.is_some() {
            return;
        }
        self.tells_which_card_is_in_front();
        let was_joined = std::mem::replace(&mut self.alerting.has_joined, has_joined);
        if has_joined {
            self.tells_who_is_paired();
            self.look_for_the_unpaired();
            self.look_for_the_read();
            self.look_at_the_stopped();
        }
        if has_joined && !was_joined {
            self.look_at_the_phone_keys();
            self.sends_the_address();
        }
        self.hears_of_sender_keys();
        self.find_the_looks_that_are_due(now);
    }

    // The keys

    /// Membership comes from a successfully read roster, not from connections or the online status of a computer.
    /// Only that roster can say that the account removed a computer, or that it was paired again.
    fn tells_who_is_paired(&mut self) {
        let computers = &self.membership.computers;
        let pairings = &self.membership.pairings;
        if pairings.len() != computers.len() {
            // Without its number a computer would count as one that isn't paired.
            return;
        }
        let paired: Vec<_> = computers
            .iter()
            .zip(pairings)
            .map(|(computer, number)| (computer.key.clone(), *number, computer.name.clone()))
            .collect();
        if self.alerting.paired.as_ref() != Some(&paired) {
            let keys = paired
                .iter()
                .map(|(key, number, _)| (key.clone(), *number))
                .collect();
            self.alerting.paired = Some(paired);
            self.job(Job::OnlyThesePaired(keys));
        }
    }

    /// What a computer has sent goes with its pairing. The app may have ended just after the file had forgotten the computer, and before
    /// Kotlin had heard which alerts have to go. So they are named again at each start and each return.
    fn look_for_the_unpaired(&mut self) {
        let old = &mut self.alerting.old;
        if !old.on_screen.is_empty() && !old.has_asked_for_the_unpaired {
            old.has_asked_for_the_unpaired = true;
            let on_screen = old.on_screen.clone();
            self.job(Job::FindForgottenAlerts(on_screen));
        }
    }

    /// Has the storage look whether the file has the phone's own keys, and whether its key is open if somebody needs that.
    fn look_at_the_phone_keys(&mut self) {
        if self.alerting.has_joined
            && !std::mem::replace(&mut self.alerting.is_busy_with_keys, true)
        {
            self.alerting.opens_the_file_key = self.alerting.needs_the_file_key;
            self.job(Job::LookAtPhoneKeys(self.alerting.needs_the_file_key));
        }
    }

    /// The file has them, or its key has to go to Android first.
    pub(crate) fn phone_keys_were_looked_at(
        &mut self,
        looked: Result<KeysLooked, Error>,
        now: Time,
    ) {
        match looked {
            Ok(KeysLooked::Good) => self.is_done_with_keys(false, now),
            Ok(KeysLooked::Put) => self.phone_keys_were_put(Ok(()), now),
            Ok(KeysLooked::ToOpen(wrapped)) => {
                self.alerting.opens_the_file_key = true;
                self.ask_for(AskedFor::AlertsKeyToOpen, Ask::UnwrapKeys(wrapped));
            }
            Ok(KeysLooked::ToWrap(key)) => {
                self.alerting.opens_the_file_key = true;
                self.ask_for(AskedFor::AlertsKey, Ask::WrapKey(key));
            }
            Err(error) => {
                self.note(Note::Alerts(AlertsNote::File(error)));
                self.the_file_key_stays_shut(now);
            }
        }
    }

    pub(crate) fn alerts_key_was_opened(&mut self, answer: Answer, now: Time) {
        match answer {
            Answer::Key(key) => self.job(Job::OpenFileKey(key)),
            // Nobody can ever open what is sealed with it. The storage makes a new one, and the next session brings the secrets again.
            Answer::Gone => self.job(Job::FileKeyIsGone),
            _ => {
                self.note(Note::Alerts(AlertsNote::NotOpened));
                self.the_file_key_stays_shut(now);
            }
        }
    }

    pub(crate) fn alerts_key_was_wrapped(&mut self, answer: Answer, now: Time) {
        if let Answer::Key(wrapped) = answer {
            self.job(Job::PutPhoneKeys(wrapped));
        } else {
            self.note(Note::Alerts(AlertsNote::NotWrapped));
            self.the_file_key_stays_shut(now);
        }
    }

    pub(crate) fn phone_keys_were_put(&mut self, put: Result<(), Error>, now: Time) {
        match put {
            // The newest one may be another one now, or the first that the file has.
            Ok(()) => self.is_done_with_keys(true, now),
            Err(error) => {
                self.note(Note::Alerts(AlertsNote::File(error)));
                self.the_file_key_stays_shut(now);
            }
        }
    }

    /// The next start or session looks again. Until then the computers hear of no secret.
    fn the_file_key_stays_shut(&mut self, now: Time) {
        self.job(Job::FileKeyStaysShut);
        self.alerting.opens_the_file_key = true;
        self.is_done_with_keys(true, now);
    }

    /// Whoever has waited for this goes on. With `is_news`, every computer may have something else to hear.
    fn is_done_with_keys(&mut self, is_news: bool, now: Time) {
        self.alerting.is_busy_with_keys = false;
        let was_opened = std::mem::take(&mut self.alerting.opens_the_file_key);
        if self.alerting.needs_the_file_key && !was_opened {
            // Somebody has found a secret while this was under way.
            self.look_at_the_phone_keys();
        }
        if !was_opened && !is_news {
            return;
        }
        self.alerting.needs_the_file_key &= !was_opened;
        self.drops_who_is_gone();
        for told in &mut self.alerting.told {
            // Those that still wait for the vault hear when that has ended.
            if told.answers == 0 {
                told.waits = None;
            }
        }
        for at in 0..self.alerting.told.len() {
            self.looks_what_to_say(at, false, now);
        }
    }

    fn drops_who_is_gone(&mut self) {
        let told = std::mem::take(&mut self.alerting.told);
        let told = told.into_iter().filter(|told| self.is_still(&told.from));
        self.alerting.told = told.collect();
    }

    /// Has the storage read what this computer may hear, unless it still waits for its secrets. `may_wait` is whether it may begin to wait
    /// for the file's key.
    fn looks_what_to_say(&mut self, at: usize, may_wait: bool, now: Time) {
        let told = &self.alerting.told[at];
        if told.waits.is_none_or(|until| until <= now.steady) {
            self.job(Job::LookWhatToAcknowledge {
                from: told.from.clone(),
                takes_secret_ids: told.takes_secret_ids,
                may_wait,
            });
        }
    }

    // The secrets

    /// Asks the vault of this computer, if this session may carry the answer and the vault offers it. Says whether it did.
    fn asks_for_secrets(&mut self, at: usize) -> bool {
        let told = &self.alerting.told[at];
        let session = told.from.session;
        let announced = self.features.offered_in(Some(session.0));
        let call = calls::secrets();
        // **Never in another session.** Whoever records that one could read the secret later, and with it every alert.
        let offer = announced.offers.of(call.service, call.operation);
        let may_ask = announced.is_quantum_safe && offer == Offer::Yes;
        if !told.takes_secret_ids || told.has_asked || !may_ask {
            return false;
        }
        let told = &mut self.alerting.told[at];
        told.has_asked = true;
        told.answers += 1;
        self.order(Order::ReadSecrets {
            session,
            call,
            patience: VAULT_TIME,
        });
        true
    }

    /// The vault may only have started after the acknowledgement. That one doesn't wait for it, and the next one has the secrets.
    pub(crate) fn asks_late_for_secrets(&mut self, session: SessionId) {
        let its = |told: &Told| told.from.session == session;
        if let Some(at) = self.alerting.told.iter().position(its)
            && self.is_still(&self.alerting.told[at].from)
        {
            self.asks_for_secrets(at);
        }
    }

    /// The vault has answered, or never will. It counts for exactly this session.
    pub(crate) fn secrets_were_answered(
        &mut self,
        session: SessionId,
        answer: Option<Private<Zeroizing<Vec<u8>>>>,
        now: Time,
    ) {
        let its = |told: &Told| told.from.session == session && told.answers > 0;
        let Some(at) = self.alerting.told.iter().position(its) else {
            return;
        };
        self.alerting.told[at].answers -= 1;
        let from = self.alerting.told[at].from.clone();
        if !self.is_still(&from) {
            return;
        }
        match answer {
            Some(Private(answer)) => self.job(Job::PutSecrets(from, answer)),
            None => self.waits_no_more(&from, now),
        }
    }

    /// The file has the secrets of a computer, or won't get them.
    pub(crate) fn secrets_were_put(
        &mut self,
        from: &From,
        put: Result<SecretsPut, Error>,
        now: Time,
    ) {
        let computer = || from.computer.clone();
        match put {
            // The computer goes on waiting.
            Ok(SecretsPut::NeedsKey) => return self.needs_the_file_key(),
            Ok(SecretsPut::Done) => {}
            Ok(SecretsPut::Refused(code)) => {
                self.note(Note::Alerts(AlertsNote::SecretsRefused(computer(), code)));
            }
            Ok(SecretsPut::Unreadable(why)) => {
                self.note(Note::Alerts(AlertsNote::SecretsUnreadable(computer(), why)));
            }
            Err(error) => self.note(Note::Alerts(AlertsNote::File(error))),
        }
        self.waits_no_more(from, now);
    }

    /// Nothing more comes for this computer, so it hears what there is.
    fn waits_no_more(&mut self, from: &From, now: Time) {
        let its = |told: &Told| told.from == *from;
        if let Some(at) = self.alerting.told.iter().position(its) {
            self.alerting.told[at].waits = None;
            self.looks_what_to_say(at, true, now);
        }
    }

    /// The computers that have waited for long enough hear what there is. What comes later is still taken.
    pub(crate) fn waits_no_longer_for_secrets(&mut self, now: Time) {
        for at in 0..self.alerting.told.len() {
            let waits = &mut self.alerting.told[at].waits;
            if waits.is_some_and(|until| until <= now.steady) {
                *waits = None;
                self.looks_what_to_say(at, false, now);
            }
        }
    }

    fn needs_the_file_key(&mut self) {
        self.alerting.needs_the_file_key = true;
        self.look_at_the_phone_keys();
    }

    /// Computers have named their keys.
    fn hears_of_sender_keys(&mut self) {
        let Some(meeting) = &mut self.meeting else {
            return;
        };
        let said = meeting.take_sender_keys();
        for said in said {
            if self.is_still(&said.from) {
                self.job(Job::PutSenderKeys(said));
            }
        }
    }

    /// Whether the session in which these keys were read goes on, with the pairing in which they were asked for.
    fn is_still(&self, from: &From) -> bool {
        let meeting = self.meeting.as_ref();
        meeting.is_some_and(|meeting| meeting.is_still(from))
    }

    /// The file has taken the keys of a computer, or hasn't. What comes back was read from it.
    pub(crate) fn sender_keys_were_put(
        &mut self,
        from: &From,
        takes_secret_ids: bool,
        put: Result<Option<Acknowledgement>, KeysRefused>,
        now: Time,
    ) {
        match put {
            Ok(what) => {
                if self.is_still(from) {
                    let mut told = Told {
                        from: from.clone(),
                        what: None,
                        takes_secret_ids,
                        has_asked: false,
                        answers: 0,
                        waits: None,
                    };
                    let all = &mut self.alerting.told;
                    let its = all.iter().position(|told| told.from.number == from.number);
                    if let Some(before) = its.map(|at| all.swap_remove(at))
                        && before.from == *from
                    {
                        // The keys were read once more in the same session. An answer that is under way still counts.
                        told.answers = before.answers;
                    }
                    all.push(told);
                    let at = all.len() - 1;
                    if !takes_secret_ids {
                        // Nothing more is needed than what has come back.
                        self.says(from, what, now);
                    } else if self.asks_for_secrets(at) {
                        self.alerting.told[at].waits = Some(now.steady.saturating_add(PATIENCE));
                    } else {
                        self.looks_what_to_say(at, true, now);
                    }
                }
            }
            Err(why) => {
                let computer = from.computer.clone();
                self.note(Note::Alerts(AlertsNote::NotTaken(computer, why)));
            }
        }
        // The file may have been replaced on the way, and then it has lost the phone's own keys.
        self.look_at_the_phone_keys();
    }

    /// What a computer may hear by now.
    pub(crate) fn looked_what_to_acknowledge(
        &mut self,
        from: &From,
        found: Result<ToSay, Error>,
        now: Time,
    ) {
        match found {
            Ok(ToSay::Now(what)) => self.says(from, what, now),
            Ok(ToSay::NeedsKey) => {
                let its = |told: &&mut Told| told.from == *from;
                if let Some(told) = self.alerting.told.iter_mut().find(its) {
                    told.waits = Some(now.steady.saturating_add(PATIENCE));
                    self.needs_the_file_key();
                }
            }
            Err(error) => self.note(Note::Alerts(AlertsNote::File(error))),
        }
    }

    /// The computer is told only what is something else than it has heard in this session, and nothing while it waits for its secrets.
    fn says(&mut self, from: &From, what: Option<Acknowledgement>, now: Time) {
        let Some(what) = what.filter(|_| self.is_still(from)) else {
            return;
        };
        let mut told = self.alerting.told.iter_mut();
        let is_it = |told: &&mut Told| {
            told.from == *from
                && told.waits.is_none_or(|until| until <= now.steady)
                && told.what.as_ref() != Some(&what)
        };
        if let Some(told) = told.find(is_it) {
            told.what = Some(what.clone());
            self.doing(|doing| doing.acknowledges(from.number, what, now.now()));
        }
    }

    /// The computer has surely taken this key of the phone and these secrets, so it seals with no earlier ones any more. The session may
    /// just have ended: the pairing is what counts.
    fn acknowledgement_was_taken(
        &mut self,
        number: Number,
        seal_key: Option<String>,
        secret_ids: Vec<(String, String)>,
    ) {
        let told = self.alerting.told.iter();
        let Some(told) = told.rev().find(|its| its.from.number == number) else {
            return;
        };
        // Without a secret in it, nothing begins. It may have gone to an older version, which doesn't know what a newer one has noted there,
        // and the next one uses that again.
        let secret_ids = (!secret_ids.is_empty()).then_some(secret_ids);
        if seal_key.is_some() || secret_ids.is_some() {
            self.job(Job::WasTaken {
                computer: told.from.computer.clone(),
                pairing: told.from.pairing,
                seal_key,
                secret_ids,
            });
        }
    }

    /// What a computer makes of the acknowledgement.
    pub(crate) fn keys_were_heard(&mut self, number: Number, heard: KeysHeard, now: Time) {
        if let KeysHeard::Taken {
            seal_with: Some(_),
            seal_key,
            secret_ids,
        } = &heard
        {
            self.acknowledgement_was_taken(number, seal_key.clone(), secret_ids.clone());
        }
        let Some(meeting) = &mut self.meeting else {
            return;
        };
        let is_unknown = heard == KeysHeard::Refused(SenderKeyRefusal::UnknownKey);
        if is_unknown {
            // The keeper reads them once more in this session, and never a third time.
            meeting.reads_sender_keys_again(number, now.now());
        }
        if let Some(computer) = meeting.key_of(number) {
            self.note(Note::Alerts(match heard {
                KeysHeard::Taken { seal_with, .. } => AlertsNote::SealsWith(computer, seal_with),
                KeysHeard::Refused(why) => AlertsNote::Refused(computer, why.as_str().to_owned()),
            }));
        }
    }

    // Google's address

    /// Tells the account's service what holds now. Never two at a time.
    fn sends_the_address(&mut self) {
        if !self.alerting.has_joined {
            // It's said as soon as the phone has joined.
            return;
        }
        let route = &mut self.alerting.route;
        if route.under_way.is_some() {
            route.has_waiting = true;
            return;
        }
        let Some(wanted) = route.wanted(self.alerting.said.as_ref()) else {
            return;
        };
        route.under_way = Some(wanted.clone());
        route.has_failed = false;
        self.order(Order::Route(wanted));
    }

    pub(crate) fn was_routed(&mut self, end: RouteEnd) {
        let route = &mut self.alerting.route;
        let Some(sent) = route.under_way.take() else {
            return;
        };
        route.has_failed = end == RouteEnd::NoAnswer;
        route.is_off = sent.is_none() && end == RouteEnd::Done;
        route.has_lost_the_key |= end == RouteEnd::OtherKey;
        if sent.is_some() {
            match end {
                RouteEnd::Done => self.page.change().alerts_cant_reach = false,
                RouteEnd::OtherKey => self.page.change().alerts_cant_reach = true,
                RouteEnd::NotTaken(_) | RouteEnd::NoAnswer => {}
            }
        }
        if let RouteEnd::NotTaken(code) = &end {
            self.note(Note::Alerts(AlertsNote::AddressNotTaken(*code)));
        }
        let route = &mut self.alerting.route;
        let has_waiting = std::mem::take(&mut route.has_waiting);
        let is_news = route.wanted(self.alerting.said.as_ref()) != Some(sent);
        // The occasion that has waited is a new try, unless there's nothing left to try.
        if has_waiting && (is_news || end != RouteEnd::Done) {
            self.sends_the_address();
        }
    }

    /// There's a way to a computer, so there may be one to the account's service again.
    pub(crate) fn tries_the_address_again(&mut self) {
        if self.alerting.route.has_failed {
            self.sends_the_address();
        }
    }

    // The card in front

    fn tells_which_card_is_in_front(&mut self) {
        let open = self.doing.as_ref().and_then(|doing| doing.open_settings());
        let in_front = open.filter(|_| self.counts_as_front()).cloned();
        if in_front == self.alerting.in_front {
            return;
        }
        self.alerting.in_front.clone_from(&in_front);
        self.shared.has_in_front(in_front.clone());
        if let Some(card) = in_front {
            self.job(Job::FindAlertsOfTheApproval(card));
        }
    }

    // The app's own alert

    /// Tells the person of messages that have stopped for good.
    fn look_at_the_stopped(&mut self) {
        let (Some(meeting), Some(doing)) = (&self.meeting, &self.doing) else {
            return;
        };
        let in_front = self.seen_chat();
        let at = Some((doing.changes_of_messages(), in_front.cloned()));
        let looked = &self.alerting.stopped;
        if looked.at == at && !looked.waits_for_a_name {
            return;
        }
        let mut stopped = doing.stopped_messages();
        let mut now = Stopped {
            seen: in_front
                .and_then(|in_front| stopped.remove(in_front))
                .unwrap_or_default(),
            still: stopped.keys().cloned().collect(),
            news: Vec::new(),
        };
        let is_told = |looked: &Looked, (id, since): &(String, Millis)| {
            looked.told.get(id).is_some_and(|told| told == since)
        };
        now.seen.retain(|its| !is_told(looked, its));
        let mut waits_for_a_name = false;
        for (fonso, messages) in stopped {
            if messages.iter().all(|its| is_told(looked, its)) {
                continue;
            }
            // Without the name, the sentence would say nothing. The lists have it soon.
            let Some(name) = meeting.fonso_is_called(&fonso) else {
                waits_for_a_name = true;
                continue;
            };
            now.news.push(StoppedIn {
                fonso,
                name,
                messages,
            });
        }
        let looked = &mut self.alerting.stopped;
        let was_in_front = std::mem::replace(&mut looked.at, at);
        looked.waits_for_a_name = waits_for_a_name;
        let told = now.news.iter().flat_map(|chat| &chat.messages);
        (looked.told).extend(told.chain(&now.seen).cloned());
        // An alert of the process before can be on the screen, about a message that has gone since.
        let has_some = !now.still.is_empty() || !now.seen.is_empty();
        let is_first = was_in_front.is_none() && !self.alerting.old.on_screen.is_empty();
        let had_some = std::mem::replace(&mut looked.had_some, has_some);
        if has_some || had_some || is_first {
            self.job(Job::AlertOfStopped(now));
        }
    }

    pub(crate) fn stopped_were_told(&mut self, told: Result<AboutStopped, Error>) {
        match told {
            Ok(AboutStopped { alerts, over }) => {
                self.alerts_are_over(Ok(over));
                for (show, receipt) in alerts {
                    self.shared.alert(show, receipt);
                }
            }
            // The next start tries again.
            Err(error) => self.note(Note::Alerts(AlertsNote::File(error))),
        }
    }

    // Old alerts

    /// The person has read a room up to here. What has come about it goes, also what has come since the last return.
    pub(crate) fn room_was_read(&mut self, read: RoomRead) {
        self.rooms_were_read([read]);
    }

    pub(crate) fn rooms_were_read(&mut self, read: impl IntoIterator<Item = RoomRead>) {
        let read: Vec<_> = read
            .into_iter()
            .filter(|read| {
                let known = self.alerting.read.entry(read.room.clone()).or_default();
                if *known >= read.through {
                    return false;
                }
                *known = read.through;
                true
            })
            .collect();
        if !read.is_empty() {
            self.job(Job::FindAlertsOfReadRooms(read));
        }
    }

    /// An alert can arrive after its post was read.
    fn look_for_the_read(&mut self) {
        let old = &mut self.alerting.old;
        if old.on_screen.is_empty() || std::mem::replace(&mut old.has_asked_for_the_read, true) {
            return;
        }
        let read = self.alerting.read.iter();
        let read = read.map(|(room, through)| RoomRead {
            room: room.clone(),
            through: *through,
        });
        let read: Vec<RoomRead> = read.collect();
        if !read.is_empty() {
            self.job(Job::FindAlertsOfReadRooms(read));
        }
    }

    /// Which lists can say something new about the alerts on the screen.
    fn find_the_looks_that_are_due(&mut self, now: Time) {
        self.alerting.old.due.clear();
        if self.alerting.old.on_screen.is_empty() || !self.is_in_front() {
            return;
        }
        let Some(meeting) = &self.meeting else {
            return;
        };
        let old = &mut self.alerting.old;
        // It ends when the computer has been read to which a Fonso has moved. A look before that would find nothing, and would count.
        let is_uncertain = meeting.questions_may_be_missing();
        for (number, _) in meeting.paired() {
            for part in LISTS {
                if part == Part::Questions && is_uncertain {
                    continue;
                }
                let Some(right_at) = meeting.right_at(number, part) else {
                    continue;
                };
                let last = old.looked.get(&(number, part));
                if last.is_none_or(|last| last.is_due(right_at, old.returned_at)) {
                    let at = match part {
                        Part::Questions => meeting.questions_came(number).saturating_add(QUIET),
                        _ => now.steady,
                    };
                    old.due.push((number, part, at.max(now.steady)));
                }
            }
        }
    }

    /// No message waits any more, so whatever the lists don't have by now isn't on its way in this phone.
    pub(crate) fn look_at_old_alerts(&mut self, now: Time) {
        // Those that aren't due yet are found again right after this.
        let due = std::mem::take(&mut self.alerting.old.due);
        let due = due.into_iter().filter(|(_, _, at)| *at <= now.steady);
        let Some(meeting) = &self.meeting else {
            return;
        };
        let old = &mut self.alerting.old;
        let mut lists = Vec::new();
        for (number, part, _) in due {
            if let Some(list) = meeting.whole_list(number, part) {
                let right_at = list.right_at;
                let last = old.looked.entry((number, part)).or_insert(Look {
                    right_at,
                    again: Again::NotNeeded,
                });
                last.right_at = right_at;
                if last.again == Again::Asked {
                    last.again = Again::Done;
                }
                lists.push(((number, part), list));
            }
        }
        if !lists.is_empty() {
            let on_screen = old.on_screen.clone();
            self.job(Job::FindOldAlerts(lists, on_screen));
        }
    }

    /// The lists were compared with the alerts on the screen. Those that are `too_old` lack the thing of an alert that has come later.
    pub(crate) fn old_alerts_were_found(&mut self, found: Result<Found, Error>, now: Time) {
        let (over, too_old) = match found {
            Ok(Found { over, too_old }) => (Ok(over), too_old),
            Err(error) => (Err(error), Vec::new()),
        };
        self.alerts_are_over(over);
        for (number, part) in too_old {
            // Without an entry there was another return since, and that one looks by itself.
            let looked = &mut self.alerting.old.looked;
            if let Some(last) = looked.get_mut(&(number, part))
                && last.again == Again::NotNeeded
                && let Some(meeting) = &mut self.meeting
            {
                last.again = Again::Asked;
                meeting.reads_again(number, part, now.now());
            }
        }
    }

    /// These alerts are over. An error means that all of them stay.
    pub(crate) fn alerts_are_over(&mut self, over: Result<Vec<Gone>, Error>) {
        match over {
            Ok(gone) => {
                let old = &mut self.alerting.old;
                (old.on_screen).retain(|tag| gone.iter().all(|gone| gone.tag != *tag));
                self.shared.take_away(gone);
            }
            Err(error) => self.note(Note::Alerts(AlertsNote::File(error))),
        }
    }
}

/// Something about alerts for the app's record. The ids of keys are public, and nothing else of a key is in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AlertsNote {
    /// `alerts.db` has refused something.
    File(Error),
    /// Android hasn't wrapped the key for `alerts.db`.
    NotWrapped,
    /// Android hasn't opened that key just now, so no computer hears of a secret.
    NotOpened,
    /// The vault of a computer has refused to name its secrets, with this code.
    SecretsRefused(ComputerKey, String),
    /// Its answer can't be read, for this reason. **There's never a word of the answer in it.**
    SecretsUnreadable(ComputerKey, String),
    /// A computer has refused to name its keys.
    KeysNotNamed(ComputerKey, phone_link::Refusal),
    /// Its answer can't be read, for this reason and without a word of it.
    KeysUnreadable(ComputerKey, String),
    /// Its keys weren't taken, so nothing was acknowledged.
    NotTaken(ComputerKey, KeysRefused),
    /// The computer seals this phone's alerts with the key that has this id. **When the phone doesn't have it, this line is the only
    /// trace of that.** `None` when its answer couldn't be read.
    SealsWith(ComputerKey, Option<String>),
    /// The computer has refused the acknowledgement, with this code.
    Refused(ComputerKey, String),
    /// The account's service hasn't taken Google's address, for this reason.
    AddressNotTaken(crate::driver::NotTaken),
}
