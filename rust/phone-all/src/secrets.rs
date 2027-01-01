//! Joins [`phone_secrets`] to the core: the saved keys of all computers, saving a new one, deleting one, and the key that an automation
//! waits for.
//!
//! **What the person types into a sealed field is held here, and in no other place of the app:** from the moment at which the screen
//! hands it over until it's sealed, the form is closed, or the phone is locked. The rules hear only how long it is and what is wrong with
//! it. Out of here goes nothing but the sealed form.

use std::sync::Arc;

use key_edit::Kind;
use phone_feature::{
    Call, Change, ComputerId, ComputerKey, ComputerName, DepositSecret, Event, Face, Facts,
    Failure, Feature, FonsoId, GoTo, Key, Lane, Millis, NotHere, Now, Number, Numbers, Offer,
    Order, PageNumber, Portrait, PortraitSize, Random, Sentence, Session, SignEnd, SigningHere,
    Tap, TapEnd, Typed, Whose,
};
use phone_secrets::seal::{self, CantSeal, DepositKey, Sealed, ToSeal, Values};
use phone_secrets::{
    CallId, CardKey, Computer, Edit, End, Field, FormPage, Holder, NotSigned, OnEdit, Page,
    ReportKey, RowKey, Saving, SavingId, SealedField, SecretKind, Secrets as Rules, SeenEdit,
    Sheet, SheetId, Shown,
};
use phone_signed::{Clock, DeleteStatement, DeleteToSign, PublicKey, SignsAs};
use phone_wire::services::CLAUSTRUM;
use zeroize::{Zeroize as _, Zeroizing};

use crate::{VaultHold, vault_hold};

/// So long a vault may take for an answer, and so long a computer without a session is waited for.
const PATIENCE: Millis = 30_000;

/// The vault looks at a signed delete together with the other computers, and that can take as long as a question to its owner.
const DELETES: Millis = 300_000;

/// The vault asks who is there before it keeps a secret on one computer, shares it again or changes it, and gives them nearly five minutes.
const ASKS: Millis = 300_000;

const LIST: &str = "secret.list";
const DELETE: &str = "secret.delete";
const KEEPS: &str = "manage.secret_set_this_computer_only";
const EDITS: &str = "manage.secret_edit";
const SAVES_A_SECRET: &str = "secret.deposit";
const SAVES_FOR_A_SERVICE: &str = "key.deposit";

/// A new sign-in can take a moment to appear under the programs that need it.
const PROGRAM_WINDOW: Millis = 5_000;
const BETWEEN_PROGRAM_READS: Millis = 1_000;

/// Room for the choice of vault and the removals that the vault hasn't confirmed.
const ROOM: usize = 128 * 1_024;

type Orders = Vec<Order<OpenSecrets, SecretsPage>>;

/// What the page is opened for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpenSecrets {
    /// The saved keys of all computers.
    List,
    /// The key that an automation waits for. It's a page of its own, without the list.
    Service {
        /// The computer of the automation.
        computer: ComputerKey,
        /// The service, as the computer calls it.
        provider: String,
        /// The connection of the automation that waits, as the computer calls it.
        connection: String,
    },
}

/// What the person does on the page.
#[derive(Clone, Debug)]
pub enum OnSecrets {
    /// They pull the page down to read everything anew.
    Read,
    /// They have tried to allow vault use and want this computer to be asked again.
    RetryVault(ComputerKey),
    /// They want only the rows with these words. An empty text brings all of them back.
    Search(String),
    /// They put away a sentence about something that has ended.
    PutAway(u64),
    /// They tap "Revoke" on this row. Then the sheet has the question.
    Revoke(RowKey),
    /// They tap "Revoke" on a permission that another computer reports. Then the sheet has the question.
    RevokeReported(ReportKey),
    /// They tap "Delete" on this card. The sheet has the question as soon as the computer has said what it would delete.
    Delete(CardKey),
    /// They tap "Delete" on a password that only another computer can use.
    DeleteElsewhere(phone_secrets::ElsewhereKey),
    /// They tap "Keep on one computer" on this card. Then the sheet has the computers.
    Keep(CardKey),
    /// They tap the button with the name of this computer, the only one that could keep it.
    KeepOn(CardKey, ComputerKey),
    /// They pick this computer on the sheet.
    Pick(SheetId, ComputerKey),
    /// They tap the button of the sheet, and it had the name of this computer.
    KeepPicked(SheetId, ComputerKey),
    /// They want to share a secret again that is kept on one computer.
    Share(CardKey),
    /// They tap "Edit…" on this card. Then its page takes the place of the list.
    Edit(CardKey),
    /// They do this on that page, as they had it in front of them.
    OnEdit(SeenEdit, OnEdit),
    /// They want to save a new one.
    Add,
    /// They say yes to the question on this sheet.
    Confirm(SheetId),
    /// They close this sheet.
    Dismiss(SheetId),
    /// They write or choose something on this sheet, and the page says what is wrong with it. [`Edit::Sealed`] comes from no screen and does nothing here: what stands in a sealed
    /// field comes as [`Types`](Self::Types).
    Edits(SheetId, Edit),
    /// This stands in a sealed field now: the whole of it, after each change. Nothing empties the field.
    Types(SheetId, Field, Typed),
    /// They tap "Save".
    Save(SheetId),
    /// They want the same bytes to go once more.
    TryAgain(SavingId),
    /// They give up on what was sealed, and type it anew.
    StartOver(SavingId),
    /// The computer hasn't said what the service is, and they want it to be asked again.
    AskAgain(SheetId),
    /// They want to go to the page in the web where somebody gets such a key.
    GetKey(SheetId),
}

/// A Fonso that may use something on the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecretsFonso {
    /// Which one, as the rows name it.
    pub id: FonsoId,
    /// Its name. `None` when no paired computer knows it.
    pub name: Option<Arc<str>>,
    /// Its project, because two can have the same name.
    pub project: Option<Arc<str>>,
    /// Its face, in the size of a row.
    pub face: Face,
}

/// All that the page shows.
#[derive(Clone, Debug, PartialEq)]
pub struct SecretsPage {
    /// The list with everything around it. `None` on the page for the key of an automation.
    pub list: Option<Arc<Page>>,
    /// The paired computers that keep their vaults from this phone, on the list only.
    pub vault_holds: Arc<[VaultHold]>,
    /// The words that the list was searched for.
    pub search: Arc<str>,
    /// The sheet over it. On the page for the key of an automation it's all that there is, and `None` there means that the computer isn't
    /// paired any more.
    pub sheet: Option<Arc<Sheet>>,
    /// Every Fonso that a row or the sheet names, each once.
    pub fonsos: Arc<[SecretsFonso]>,
    /// What the paired computers are called everywhere in the app. The rows name one without its mark, and two can have the same name.
    pub computers: Arc<[(ComputerKey, Arc<ComputerName>)]>,
    /// Why this phone can't sign for the vault that the list comes from, or not yet. Then a "Delete" would come to nothing, and everything
    /// else works. `None` also while there's no list.
    pub cant_sign: Option<NotHere>,
    /// The same for the other computers from which a card comes, each that has a reason.
    pub cant_sign_beside: Arc<[(ComputerKey, NotHere)]>,
    /// What the newly saved sign-in needs on its computer, as on the sign-ins page.
    pub saved_programs: Arc<[phone_programs::Line]>,
}

/// What was ordered from the core under a [`Number`].
#[derive(Clone, Debug, PartialEq)]
enum Ordered {
    Question(CallId),
    Change(CallId),
    Register(ComputerKey),
    Sign(SheetId),
    SavedPrograms,
    /// The key for this seal.
    Seal(SavingId, Box<ToSeal>),
}

/// A question of the rules that hasn't come back to them yet.
struct Reading {
    call: phone_secrets::Call,
    /// The session in which it was asked. `None` while its computer has none.
    session: Option<Session>,
    /// Without a session it's given up at this moment.
    until: Millis,
}

/// The signature under a delete, while Android asks for it.
struct Signing {
    sheet: SheetId,
    to_sign: DeleteToSign,
    key: PublicKey,
    /// When the vault forgets that it was asked, on the steady clock.
    until: Millis,
}

struct SavedPrograms {
    sheet: SheetId,
    until: Millis,
    next: Millis,
    reading: Option<(Number, Session)>,
    status: Option<phone_programs::CatalogOfPrograms>,
}

/// The page: the rules of [`phone_secrets`], and what they don't know themselves, such as the typed values. It has no `Debug`, so that no
/// typed value can get into a record.
pub struct Secrets {
    rules: Rules,
    random: Random,
    numbers: Numbers<Ordered>,
    page: Option<(PageNumber, OpenSecrets)>,
    search: Arc<str>,
    shown: Option<SecretsPage>,
    portraits: Vec<Portrait>,
    /// The facts that the rules were told of last.
    facts: Option<Arc<Facts>>,
    /// The computers as the rules know them, each with its number.
    computers: Vec<(ComputerId, Computer)>,
    has_asked: bool,
    found: Option<Option<Vec<u8>>>,
    /// The rules have what was written down before the start. **Before that they hear of no computer:** they would write over it.
    is_restored: bool,
    typed: TypedFields,
    readings: Vec<Reading>,
    saved_programs: Option<SavedPrograms>,
    signing: Option<Signing>,
    /// The parameters of the delete that was signed just now, until it has left.
    signed: Option<String>,
    /// How far the time of day is ahead of the steady clock.
    ahead: Millis,
    /// On the time of day: when a permission runs out, or a computer hasn't confirmed a "Revoke" for too long. Then a row says something
    /// else, although nothing has come from outside.
    changes_at: Option<Millis>,
}

/// What stands in the sealed fields of the open sheet. It overwrites itself when it goes.
#[derive(Default)]
struct TypedFields(Vec<(Field, Zeroizing<Vec<u8>>)>);

impl TypedFields {
    fn set(&mut self, field: Field, value: Zeroizing<Vec<u8>>) {
        self.0.retain(|(its, _)| *its != field);
        if !value.is_empty() {
            self.0.push((field, value));
        }
    }

    /// A copy that overwrites itself. When it can't be sealed, the field still has its value.
    fn get(&self, field: &Field) -> seal::Typed {
        let its = self.0.iter().find(|(its, _)| its == field);
        seal::Typed::new(its.map(|(_, value)| value.to_vec()).unwrap_or_default())
    }

    /// What takes the place of a saved value.
    fn new_value(&self, kind: Kind) -> Values {
        let typed = self.get(&field_of(kind));
        let empty = || seal::Typed::new(Vec::new());
        match kind {
            Kind::ApiKey => Values::Key(typed),
            Kind::Login => Values::Login {
                user: empty(),
                password: typed,
                link: empty(),
            },
        }
    }

    /// The values of this sheet, in the form in which they are sealed.
    fn of(&self, sheet: &Sheet) -> Option<Values> {
        Some(match sheet {
            Sheet::Add(form) => match form.kind {
                SecretKind::Key => Values::Key(self.get(&Field::Key)),
                SecretKind::Login => Values::Login {
                    user: self.get(&Field::User),
                    password: self.get(&Field::Password),
                    link: self.get(&Field::Link),
                },
                SecretKind::Sudo => Values::Sudo(self.get(&Field::Sudo)),
                SecretKind::Other => return None,
            },
            Sheet::Service(service) => {
                let its = service.sealed.iter().filter_map(|one| match &one.field {
                    Field::Part(name) => Some((name.clone(), self.get(&one.field))),
                    _ => None,
                });
                Values::Fields(its.collect())
            }
            // Its value is sealed by the rules of its own page.
            Sheet::Edit(_)
            | Sheet::Revoke(_)
            | Sheet::RevokeReported(_)
            | Sheet::Delete(_)
            | Sheet::Keep(_) => {
                return None;
            }
        })
    }
}

/// The field for the new value of such a key.
fn field_of(kind: Kind) -> Field {
    match kind {
        Kind::ApiKey => Field::Key,
        Kind::Login => Field::Password,
    }
}

/// Which vault the page has lived from, and which "Revoke" no computer has confirmed yet.
fn memory() -> Key {
    Key::lasting("memory")
}

/// The sealed fields of a form or of the sheet for a service, and which saving it's in.
fn sealed_fields(sheet: &Sheet) -> Option<(SheetId, &[SealedField], &Saving, Option<&SavingId>)> {
    match sheet {
        Sheet::Add(form) => {
            let FormPage {
                id,
                sealed,
                saving,
                saving_id,
                ..
            } = &**form;
            Some((*id, sealed, saving, saving_id.as_ref()))
        }
        Sheet::Service(its) => Some((its.id, &its.sealed, &its.saving, its.saving_id.as_ref())),
        Sheet::Edit(_)
        | Sheet::Revoke(_)
        | Sheet::RevokeReported(_)
        | Sheet::Delete(_)
        | Sheet::Keep(_) => None,
    }
}

/// Every Fonso on the page, each once, in the order in which they stand there.
fn fonsos_on(list: Option<&Shown>, sheet: Option<&Sheet>) -> Vec<FonsoId> {
    let rows = list.iter().flat_map(|list| {
        let cards = list.cards.iter().flat_map(|card| {
            let others = card.others.iter().flat_map(|one| &one.rows);
            card.here.iter().chain(others)
        });
        let keys = list.ssh_keys.iter().flat_map(|key| &key.rows);
        let elsewhere = list.elsewhere.iter().flat_map(|one| &one.others);
        cards.chain(keys).chain(elsewhere.flat_map(|one| &one.rows))
    });
    let asked = match sheet {
        Some(Sheet::Revoke(question)) => Some(&question.holder),
        Some(Sheet::RevokeReported(question)) => Some(&question.holder),
        _ => None,
    };
    let reported = list.iter().flat_map(|list| &list.reported);
    let reported = reported.flat_map(|one| &one.secrets);
    let reported = reported.flat_map(|one| &one.rows).map(|row| &row.holder);
    let mut all: Vec<FonsoId> = Vec::new();
    for holder in rows.map(|row| &row.holder).chain(reported).chain(asked) {
        if let Holder::Fonso { id: Some(id), .. } | Holder::Worker { of: Some(id) } = holder
            && !all.contains(id)
        {
            all.push(id.clone());
        }
    }
    all
}

impl Secrets {
    /// Does what the rules want, in their order, until they want nothing more.
    fn does(&mut self, facts: &Facts, now: Time, orders: &mut Orders) {
        loop {
            let wanted = self.rules.orders();
            if wanted.is_empty() {
                break;
            }
            for order in wanted {
                self.does_one(order, facts, now, orders);
            }
        }
        self.closes_the_prompt(orders);
    }

    fn does_one(
        &mut self,
        wanted: phone_secrets::Order,
        facts: &Facts,
        now: Time,
        orders: &mut Orders,
    ) {
        use phone_secrets::Order as Wants;
        match wanted {
            Wants::Ask(call) => {
                if self.page.is_none() {
                    // Nobody looks. The next one who opens the page has it read anew.
                    return self.has_ended(call.id, End::NotSent, now, orders);
                }
                self.readings.push(Reading {
                    call,
                    session: None,
                    until: now.steady.saturating_add(PATIENCE),
                });
                self.asks_what_waits(facts, orders);
            }
            Wants::Change(call) => self.changes(&call, facts, now, orders),
            Wants::Register(computer) => match facts.computer_with_key(&computer) {
                Some(its) => orders.push(Order::Register {
                    number: self.numbers.give(Ordered::Register(computer)),
                    computer: its.id,
                }),
                None => self.rules.registered(&computer, Err(None), now.of_rules()),
            },
            Wants::Seal(id, to_seal) => {
                let number = self.numbers.give(Ordered::Seal(id, to_seal));
                orders.push(Order::DepositKey(number));
            }
            Wants::Wipe => self.typed = TypedFields::default(),
            Wants::Withdraw(call) => {
                orders.extend(
                    self.numbers
                        .number_of(&Ordered::Change(call))
                        .map(Order::TakeBack),
                );
            }
            Wants::Remember(bytes) => {
                let size = memory().name.len() + bytes.len();
                if size > ROOM {
                    return orders.push(Order::Note("too much to remember".to_owned()));
                }
                orders.push(Order::Keep {
                    key: memory(),
                    about: None,
                    value: Some(bytes),
                });
            }
            Wants::Sign(sheet, statement) => self.signs(sheet, &statement, facts, now, orders),
        }
    }

    fn changes(
        &mut self,
        call: &phone_secrets::Call,
        facts: &Facts,
        now: Time,
        orders: &mut Orders,
    ) {
        let signed = self
            .signed
            .take_if(|params| call.operation == DELETE && *params == call.params.as_str());
        let computer = facts.computer_with_key(&call.computer);
        // A tap can wait half a minute for its computer. Meanwhile the phone may be locked, and whoever opens it hasn't signed this.
        let computer = computer.filter(|its| signed.is_none() || its.session.is_some());
        let Some(computer) = computer else {
            return self.has_ended(call.id, End::NotSent, now, orders);
        };
        let signing = self.signing.take_if(|_| signed.is_some());
        let tap = Tap {
            number: self.numbers.give(Ordered::Change(call.id)),
            computer: computer.id,
            change: Change::Call {
                expects: &[],
                call: Call {
                    service: CLAUSTRUM,
                    operation: call.operation,
                    params: call.params.as_str().to_owned(),
                },
                // No two of them can be mixed up: the rules let one delete out at a time, one "Revoke" for each permission and one change
                // of where a secret is kept, and a saving has an id of its own.
                lane: Lane::Free,
                check: match call.asks_person {
                    true => Some(ASKS),
                    false => signed.map(|_| DELETES),
                },
            },
            until: signing.map(|its| its.until),
        };
        orders.push(
            if matches!(call.operation, SAVES_A_SECRET | SAVES_FOR_A_SERVICE | EDITS) {
                Order::TapOnce(tap)
            } else {
                Order::Tap(tap)
            },
        );
    }

    /// Asks everything that has waited for a session and has one now.
    fn asks_what_waits(&mut self, facts: &Facts, orders: &mut Orders) {
        for reading in self.readings.iter_mut().filter(|its| its.session.is_none()) {
            let its = facts.computer_with_key(&reading.call.computer);
            let Some(session) = its.and_then(|its| its.session) else {
                continue;
            };
            reading.session = Some(session);
            orders.push(Order::Ask {
                number: self.numbers.give(Ordered::Question(reading.call.id)),
                session,
                call: Call {
                    service: CLAUSTRUM,
                    operation: reading.call.operation,
                    params: reading.call.params.as_str().to_owned(),
                },
                patience: PATIENCE,
            });
        }
    }

    /// Tells the rules how a call has ended.
    fn has_ended(&mut self, call: CallId, end: End<'_>, now: Time, orders: &mut Orders) {
        let unexpected = self.rules.ended(call, end, now.of_rules());
        orders.extend(unexpected.map(|why| Order::Note(why.to_string())));
    }

    /// The rules take no list any more that was ordered before this one. An older question that is still out, or that waits for another
    /// session, would only take a place at the computer.
    fn gives_up_older_lists(&mut self, call: &phone_secrets::Call, now: Time, orders: &mut Orders) {
        let is_older = |its: &mut Reading| {
            its.call.operation == LIST
                && its.call.computer == call.computer
                && its.call.id < call.id
        };
        if call.operation != LIST {
            return;
        }
        let older: Vec<Reading> = self.readings.extract_if(.., is_older).collect();
        for reading in older {
            let id = reading.call.id;
            let number = self.numbers.take_its(&Ordered::Question(id));
            orders.extend(number.map(Order::Forget));
            self.has_ended(id, End::NotSent, now, orders);
        }
    }

    // The facts

    /// Tells the rules what is new in the facts. `false` when nothing is that the page could show.
    fn looks_at(&mut self, facts: &Arc<Facts>, now: Time, orders: &mut Orders) -> bool {
        if (self.facts.as_ref()).is_some_and(|known| Arc::ptr_eq(known, facts)) {
            return false;
        }
        self.rules.set_language(facts.language);
        self.rules
            .set_account_members(facts.account_members.clone());
        if (self.facts.as_ref()).is_none_or(|known| known.fonsos != facts.fonsos) {
            let names = facts.fonsos.iter();
            let names = names.filter_map(|its| Some((its.id.clone(), its.name.clone()?)));
            self.rules.set_fonso_names(names.collect());
        }
        if !self.is_restored {
            return true;
        }
        let before = self.facts.replace(facts.clone());
        self.readings.retain(|its| {
            let is_paired = facts.computer_with_key(&its.call.computer).is_some();
            if !is_paired {
                self.numbers.take_its(&Ordered::Question(its.call.id));
            }
            is_paired
        });
        for reading in &mut self.readings {
            let its = facts.computer_with_key(&reading.call.computer);
            // One whose session is over waits for the next one, like one that was never asked.
            if reading.session.is_some() && reading.session != its.and_then(|its| its.session) {
                reading.session = None;
                self.numbers.take_its(&Ordered::Question(reading.call.id));
            }
        }
        self.asks_what_waits(facts, orders);

        let computers = self.computers_of(facts);
        // Somebody has unpaired it and paired it again. Its vault can't open any more what was sealed before.
        let is_another = |(id, its): &(ComputerId, Computer)| {
            let mut known = self.computers.iter();
            known.any(|(old, known)| known.key == its.key && old != id)
        };
        let again: Vec<ComputerKey> = (computers.iter().filter(|its| is_another(its)))
            .map(|(_, its)| its.key.clone())
            .collect();
        if !again.is_empty() {
            let mut rest = self.computers.clone();
            rest.retain(|(_, its)| !again.contains(&its.key));
            // The rules forget with it what they have asked there.
            for old in self
                .readings
                .extract_if(.., |its| again.contains(&its.call.computer))
            {
                let number = self.numbers.take_its(&Ordered::Question(old.call.id));
                orders.extend(number.map(Order::Forget));
            }
            self.tells_the_computers(rest, facts, now, orders);
        }
        if computers != self.computers {
            self.tells_the_computers(computers, facts, now, orders);
        }
        for computer in facts.computers.iter() {
            let known = before.as_ref();
            let known = known.and_then(|before| before.computer(computer.id));
            let known = known.and_then(|known| known.session);
            if known == computer.session {
                continue;
            }
            // First the end of the old one, and then the beginning of the new one.
            let news = [known.map(|_| false), computer.session.map(|_| true)];
            for is_here in news.into_iter().flatten() {
                self.rules.session(&computer.key, is_here, now.lasting);
                self.does(facts, now, orders);
            }
        }
        let mut is_asked = false;
        for computer in facts.computers.iter() {
            let is_asking = facts.asks_the_person(&computer.key);
            let asked = |before: &Arc<Facts>| before.asks_the_person(&computer.key);
            if is_asking != before.as_ref().is_some_and(asked) {
                self.rules.asks_person(&computer.key, is_asking);
                is_asked = true;
            }
        }
        let was_behind = before.as_ref().is_some_and(|before| !before.in_front);
        let is_back = facts.in_front && was_behind;
        if is_back && matches!(self.page, Some((_, OpenSecrets::List))) {
            self.rules.open(now.lasting);
            self.does(facts, now, orders);
        }
        is_back
            || is_asked
            || before.is_none_or(|before| {
                before.language != facts.language
                    || before.computers != facts.computers
                    || before.own_device != facts.own_device
                    || before.account_members != facts.account_members
                    || before.fonsos != facts.fonsos
                    || before.portraits != facts.portraits
            })
    }

    fn computers_of(&self, facts: &Facts) -> Vec<(ComputerId, Computer)> {
        let computer = |its: &phone_feature::Computer| {
            let known = self.computers.iter();
            // In the first seconds of a session nobody knows it. What was true before is still the best that anybody can say.
            let known = known.map(|(_, one)| one).find(|one| one.key == its.key);
            let computer = Computer {
                key: its.key.clone(),
                name: its.name.name.clone(),
                // The name is made from the public key. A computer whose key can't be read has none, and no connection either.
                vault: its.vault.clone()?,
                keeps_secrets: match its.offers.of(CLAUSTRUM, "secret.home") {
                    Offer::Yes => Some(true),
                    Offer::No => Some(false),
                    Offer::NotKnownYet => known.and_then(|known| known.keeps_secrets),
                },
                keeps_alone: match its.offers.of(CLAUSTRUM, KEEPS) {
                    Offer::Yes => Some(true),
                    Offer::No => Some(false),
                    Offer::NotKnownYet => known.and_then(|known| known.keeps_alone),
                },
                deletes_elsewhere: its.extras.deletes_elsewhere,
                // Revocation requires an offer from the session in which the person confirms the report.
                // Until the computer has said what it offers, these words are missing, too.
                edits_keys: match its.offers.of(CLAUSTRUM, EDITS) {
                    Offer::NotKnownYet => known.and_then(|known| known.edits_keys),
                    Offer::Yes | Offer::No => Some(its.extras.edits_keys),
                },
                offers_revoke: its.offers.of(CLAUSTRUM, "secret.revoke_grant") == Offer::Yes,
            };
            Some((its.id, computer))
        };
        facts.computers.iter().filter_map(computer).collect()
    }

    fn tells_the_computers(
        &mut self,
        computers: Vec<(ComputerId, Computer)>,
        facts: &Facts,
        now: Time,
        orders: &mut Orders,
    ) {
        self.computers.clone_from(&computers);
        let computers = computers.into_iter().map(|(_, its)| its).collect();
        self.rules.set_computers(computers, now.lasting);
        self.does(facts, now, orders);
    }

    // The start

    /// The rules take over the remembered vault and removals once the first computer is known.
    fn restores(&mut self, facts: &Arc<Facts>, now: Time, orders: &mut Orders) {
        if self.is_restored || facts.computers.is_empty() {
            return;
        }
        let Some(memory) = self.found.take() else {
            return;
        };
        self.is_restored = true;
        let computers = self.computers_of(facts);
        self.computers.clone_from(&computers);
        let computers = computers.into_iter().map(|(_, its)| its).collect();
        self.rules.set_computers(computers, now.lasting);
        self.rules.restore(memory.as_deref());
        self.does(facts, now, orders);
        if let Some((_, what)) = self.page.clone() {
            self.opens(&what, facts, now, orders);
        }
    }

    // The page

    fn opens(&mut self, what: &OpenSecrets, facts: &Facts, now: Time, orders: &mut Orders) {
        match what {
            OpenSecrets::List => self.rules.open(now.lasting),
            OpenSecrets::Service {
                computer,
                provider,
                connection,
            } => {
                self.rules.open_service(computer, provider, connection);
            }
        }
        self.does(facts, now, orders);
    }

    fn closes(&mut self, facts: &Facts, now: Time, orders: &mut Orders) {
        (self.page, self.shown, self.changes_at) = (None, None, None);
        self.portraits.clear();
        // The rules forget it, too.
        self.search = "".into();
        self.rules.close();
        if let Some(Sheet::Service(sheet)) = self.rules.sheet() {
            self.rules.dismiss(sheet.id);
        }
        self.does(facts, now, orders);
        for reading in std::mem::take(&mut self.readings) {
            let id = reading.call.id;
            let number = self.numbers.take_its(&Ordered::Question(id));
            orders.extend(number.map(Order::Forget));
            self.has_ended(id, End::NotSent, now, orders);
            self.does(facts, now, orders);
        }
    }

    fn does_what_the_person_wants(&mut self, input: OnSecrets, now: Time, orders: &mut Orders) {
        let rules = &mut self.rules;
        match input {
            OnSecrets::Read => rules.open(now.lasting),
            OnSecrets::RetryVault(_) => {}
            OnSecrets::Search(text) => {
                rules.search(&text);
                self.search = text.into();
            }
            OnSecrets::PutAway(said) => rules.put_away(said),
            OnSecrets::Revoke(row) => {
                rules.press_revoke(&row, now.real);
            }
            OnSecrets::RevokeReported(row) => {
                rules.press_revoke_reported(&row);
            }
            OnSecrets::Delete(card) => {
                rules.press_delete(&card);
            }
            OnSecrets::DeleteElsewhere(key) => {
                rules.press_delete_elsewhere(&key);
            }
            OnSecrets::Keep(card) => {
                rules.press_keep(&card);
            }
            OnSecrets::KeepOn(card, computer) => rules.keep_on(&card, &computer),
            OnSecrets::Pick(sheet, computer) => rules.pick(sheet, &computer),
            OnSecrets::KeepPicked(sheet, computer) => rules.keep_picked(sheet, &computer),
            OnSecrets::Share(card) => rules.share(&card),
            OnSecrets::Edit(card) => {
                rules.press_edit(&card);
            }
            OnSecrets::OnEdit(seen, what) => {
                rules.on_edit(seen, what, self.random.bytes(), now.lasting);
            }
            OnSecrets::Add => {
                rules.open_form();
            }
            OnSecrets::Confirm(sheet) => rules.confirm(sheet),
            OnSecrets::Dismiss(sheet) => rules.dismiss(sheet),
            OnSecrets::Edits(_, Edit::Sealed(..)) => {}
            OnSecrets::Edits(sheet, edit) => rules.edit(sheet, edit),
            OnSecrets::Types(sheet, field, typed) => self.types(sheet, field, &typed),
            OnSecrets::Save(sheet) => rules.save(sheet, self.random.bytes(), now.lasting),
            OnSecrets::TryAgain(saving) => rules.try_again(&saving),
            OnSecrets::StartOver(saving) => rules.start_over(&saving),
            OnSecrets::AskAgain(sheet) => rules.ask_about(sheet),
            OnSecrets::GetKey(sheet) => {
                if let Some(Sheet::Service(its)) = rules.sheet()
                    && its.id == sheet
                    && let Some(page) = its.about.and_then(|about| about.key_page)
                {
                    orders.push(Order::GoTo(GoTo::Web(page.to_string())));
                }
            }
        }
    }

    /// Something else stands in a sealed field. Only what is found out about it goes on to the rules.
    fn types(&mut self, sheet: SheetId, field: Field, typed: &Typed) {
        let typed = typed.take();
        if let Some(kind) = self.rules.takes_new_value(sheet) {
            if field == field_of(kind) {
                self.typed.set(field.clone(), typed);
                let looked = seal::look_at_new(&self.typed.get(&field), kind);
                self.rules.new_value_looks(sheet, looked);
            }
            return;
        }
        let open = self.rules.sheet();
        let its = open.as_ref().and_then(sealed_fields);
        // What belongs to no field that can be changed now is overwritten at the end of this function.
        let Some((_, fields, Saving::Editing(_), _)) = its.filter(|its| its.0 == sheet) else {
            return;
        };
        if !fields.iter().any(|one| one.field == field) {
            return;
        }
        self.typed.set(field.clone(), typed);
        let looked = seal::look(&self.typed.get(&field), &field);
        self.rules.edit(sheet, Edit::Sealed(field, looked));
    }

    // The seal

    /// The phone's key is there, and everything else has waited for it.
    fn seals(
        &mut self,
        saving: &SavingId,
        to_seal: &ToSeal,
        key: Option<DepositSecret>,
    ) -> Result<Sealed, CantSeal> {
        let key = key.ok_or(CantSeal::NoKey)?;
        let key = DepositKey::take(&mut key.bytes());
        // If its sheet was closed meanwhile, another one may be open, with other values in it.
        let sheet = self.rules.sheet().filter(|sheet| {
            let its = sealed_fields(sheet);
            its.is_some_and(|(.., its)| its == Some(saving))
        });
        let values = match self.rules.seals_new_value(saving) {
            Some(kind) => Some(self.typed.new_value(kind)),
            None => sheet.and_then(|sheet| self.typed.of(&sheet)),
        };
        let values = values.ok_or(CantSeal::OtherForm)?;
        let mut random: [u8; 32] = self.random.bytes();
        let sealed = seal::seal(to_seal, values, &key, random);
        random.zeroize();
        sealed
    }

    // The signature

    fn signs(
        &mut self,
        sheet: SheetId,
        statement: &DeleteStatement,
        facts: &Facts,
        now: Time,
        orders: &mut Orders,
    ) {
        let mut computers = facts.computers.iter();
        let computer = computers.find(|its| its.vault.as_deref() == Some(statement.vault()));
        let ready = computer.and_then(|computer| match &computer.signs_at_vault {
            SigningHere::Ready(signer) => Some((computer, signer)),
            SigningHere::Not(_) => None,
        });
        let prepared = ready.and_then(|(computer, signer)| {
            let its = computer.clock_ahead.map(|ahead| now.steady + ahead);
            let time = phone_signed::Now {
                ms: its.unwrap_or(now.real),
                by: match its {
                    Some(_) => Clock::Computer,
                    None => Clock::Phone,
                },
            };
            let by = SignsAs {
                key: signer.key.fingerprint(),
                pairing: signer.pairing.as_ref(),
                session: None,
            };
            let to_sign = statement.prepare(by, time).ok()?;
            let left = statement.ends_at_ms().saturating_sub(time.ms);
            Some(Signing {
                sheet,
                to_sign,
                key: signer.key.clone(),
                until: now.steady.saturating_add(left),
            })
        });
        let Some(signing) = prepared else {
            return self.rules.signed(sheet, Err(NotSigned::CantSign));
        };
        orders.push(Order::Sign {
            number: self.numbers.give(Ordered::Sign(sheet)),
            bytes: signing.to_sign.bytes().to_vec(),
            sentence: Sentence::DeletesSavedKey,
        });
        self.signing = Some(signing);
    }

    /// The question isn't on the sheet any more: the list was another one, or the person has closed it. So nobody wants the signature.
    fn closes_the_prompt(&mut self, orders: &mut Orders) {
        let Some(signing) = &self.signing else {
            return;
        };
        let is_wanted = match self.rules.sheet() {
            Some(Sheet::Delete(its)) => its.id == signing.sheet && its.is_signing,
            _ => false,
        };
        if !is_wanted {
            let number = self.numbers.take_its(&Ordered::Sign(signing.sheet));
            orders.extend(number.map(Order::Forget));
            self.signing = None;
        }
    }

    fn was_signed(&mut self, sheet: SheetId, end: SignEnd) {
        let params = match (&self.signing, end) {
            (Some(signing), SignEnd::Signature(signature)) => {
                let params = signing.to_sign.params(&signature, &signing.key);
                params.map_err(|_| NotSigned::CantSign)
            }
            (_, SignEnd::Cancelled) => Err(NotSigned::NotVerified),
            _ => Err(NotSigned::CantSign),
        };
        self.signed = params.as_ref().ok().cloned();
        self.rules.signed(sheet, params);
    }

    /// Ask only on the computer that saved the key, and never keep polling after the window or after the sheet closes.
    fn reads_for_saved_service(&mut self, facts: &Facts, now: Time, orders: &mut Orders) {
        let saved = self.rules.saved_service();
        let sheet = saved.map(|(sheet, ..)| sheet);
        if self.saved_programs.as_ref().map(|read| read.sheet) != sheet {
            if let Some((number, _)) = self.saved_programs.take().and_then(|read| read.reading) {
                self.numbers.take(number);
                orders.push(Order::Forget(number));
            }
            self.saved_programs = sheet.map(|sheet| SavedPrograms {
                sheet,
                until: now.steady.saturating_add(PROGRAM_WINDOW),
                next: now.steady,
                reading: None,
                status: None,
            });
        }
        let Some(((_, computer, _), read)) = saved.zip(self.saved_programs.as_mut()) else {
            return;
        };
        let status = phone_programs::Call::status();
        let session = facts
            .computer_with_key(computer)
            .filter(|its| {
                facts.in_front && its.offers.of(status.service, status.operation) == Offer::Yes
            })
            .and_then(|its| its.session);
        if let Some((number, _)) = read
            .reading
            .take_if(|(_, asked)| Some(*asked) != session || now.steady >= read.until)
        {
            self.numbers.take(number);
            orders.push(Order::Forget(number));
        }
        if now.steady >= read.until {
            read.next = read.until;
            return;
        }
        if read.reading.is_none() && read.next <= now.steady && facts.in_front {
            read.next = now.steady.saturating_add(BETWEEN_PROGRAM_READS);
            if let Some(session) = session {
                let number = self.numbers.give(Ordered::SavedPrograms);
                read.reading = Some((number, session));
                orders.push(Order::Ask {
                    number,
                    session,
                    call: Call {
                        service: status.service,
                        operation: status.operation,
                        params: status.params,
                    },
                    patience: read.until - now.steady,
                });
            }
        }
    }

    fn heard_saved_programs(&mut self, number: Number, body: Option<&[u8]>, now: Time) {
        let Some(read) = self.saved_programs.as_mut() else {
            return;
        };
        let Some((_, session)) = read.reading.take_if(|(asked, _)| *asked == number) else {
            return;
        };
        if now.steady >= read.until {
            return;
        }
        let Some((sheet, computer, _)) = self.rules.saved_service() else {
            return;
        };
        let Some(its) = self
            .facts
            .as_ref()
            .and_then(|facts| facts.computer_with_key(computer))
        else {
            return;
        };
        if sheet == read.sheet
            && its.session == Some(session)
            && let Some(status) = body.and_then(|body| {
                phone_programs::CatalogOfPrograms::read(
                    computer.clone(),
                    body,
                    crate::programs::offers_on(its),
                )
            })
        {
            read.status = Some(status);
        }
    }

    // What the page shows

    fn shows(&mut self, facts: &Facts, now: Time, orders: &mut Orders) {
        let Some((number, what)) = &self.page else {
            return;
        };
        let number = *number;
        let list = matches!(what, OpenSecrets::List).then(|| self.rules.page(now.real));
        self.changes_at = list.as_ref().and_then(|list| list.changes_at);
        let sheet = self.rules.sheet();
        let shown = list.as_ref().and_then(|list| list.list.as_ref());
        let fonsos = fonsos_on(shown, sheet.as_ref());
        let portrait = |id: &FonsoId| Portrait {
            of: Whose::Fonso(id.clone()),
            size: PortraitSize::Row,
        };
        let portraits: Vec<Portrait> = fonsos.iter().map(portrait).collect();
        let fonso = |id: FonsoId| {
            let its = facts.fonso(&id);
            SecretsFonso {
                name: its.and_then(|its| its.name.clone()),
                project: its.and_then(|its| its.project.clone()),
                face: facts.face(&portrait(&id)),
                id,
            }
        };
        let vault = list.as_ref().and_then(|list| match &list.kept {
            phone_secrets::Kept::At { computer, .. } => facts.computer_with_key(&computer.key),
            _ => None,
        });
        let name = |its: &phone_feature::Computer| (its.key.clone(), its.name.clone());
        let has_a_card = |its: &phone_feature::Computer| {
            let is_the_page = vault.is_some_and(|vault| vault.key == its.key);
            let mut cards = shown.iter().flat_map(|list| &list.cards);
            !is_the_page && cards.any(|card| card.key.vault == its.key)
        };
        let cant_sign = |its: &phone_feature::Computer| match &its.signs_at_vault {
            SigningHere::Ready(_) => None,
            SigningHere::Not(why) => Some((its.key.clone(), why.clone())),
        };
        let beside = facts.computers.iter().filter(|its| has_a_card(its));
        let beside: Vec<_> = beside.filter_map(cant_sign).collect();
        let page = SecretsPage {
            vault_holds: if list.is_some() {
                vault_hold::cards(facts)
            } else {
                Arc::new([])
            },
            list: list.map(Arc::new),
            search: self.search.clone(),
            sheet: sheet.map(Arc::new),
            fonsos: fonsos.into_iter().map(fonso).collect(),
            computers: facts.computers.iter().map(name).collect(),
            cant_sign: vault.and_then(|vault| match &vault.signs_at_vault {
                SigningHere::Ready(_) => None,
                SigningHere::Not(why) => Some(why.clone()),
            }),
            cant_sign_beside: beside.into(),
            saved_programs: (|| {
                let (sheet, computer, sign_in) = self.rules.saved_service()?;
                let read = self
                    .saved_programs
                    .as_ref()
                    .filter(|read| read.sheet == sheet)?;
                let names = phone_feature::causes::KnownNames::new(facts, computer);
                let view = names.view(phone_wire::services::THALAMUS);
                Some(read.status.as_ref()?.needs(sign_in, &view).lines.into())
            })()
            .unwrap_or_default(),
        };
        if self.portraits != portraits {
            self.portraits.clone_from(&portraits);
            orders.push(Order::Portraits(number, portraits));
        }
        if self.shown.as_ref() != Some(&page) {
            self.shown = Some(page.clone());
            orders.push(Order::Shows(number, page));
        }
    }

    /// The moment on the steady clock at which it's this time of day.
    fn steady(&self, at: Millis) -> Millis {
        at.saturating_sub(self.ahead)
    }

    fn hears_an_end(&mut self, number: Number, event: Ended, now: Time, orders: &mut Orders) {
        let Some(ordered) = self.numbers.take(number) else {
            return;
        };
        match (ordered, event) {
            (Ordered::Question(id), Ended::Answered(result)) => {
                let its = self.readings.iter().position(|its| its.call.id == id);
                if let Some(its) = its {
                    let call = self.readings.remove(its).call;
                    self.gives_up_older_lists(&call, now, orders);
                }
                let end = match &result {
                    Ok(body) => End::Answer(body),
                    Err(Failure::Refused { code, .. }) => End::Refused(code),
                    Err(Failure::NotSent) => End::NotSent,
                    Err(Failure::TooSlow | Failure::Lost | Failure::NotThere(_)) => End::NotKnown,
                };
                self.has_ended(id, end, now, orders);
            }
            (Ordered::Change(id), Ended::Tapped(end)) => {
                let end = match &end {
                    TapEnd::Done(body) => End::Answer(body),
                    TapEnd::Refused { code, .. } => End::Refused(code),
                    TapEnd::NotSent => End::NotSent,
                    TapEnd::NotStored { .. } => End::NotStored,
                    TapEnd::MayHaveRun => End::NotKnown,
                };
                self.has_ended(id, end, now, orders);
            }
            (Ordered::Register(computer), Ended::Registered(end)) => {
                let end = end.as_ref().map_err(|code| code.as_deref());
                self.rules
                    .registered(&computer, end.copied(), now.of_rules());
            }
            (Ordered::Sign(sheet), Ended::Signed(end)) => self.was_signed(sheet, end),
            (Ordered::SavedPrograms, Ended::Answered(result)) => {
                self.heard_saved_programs(number, result.as_deref().ok(), now);
            }
            (Ordered::Seal(saving, to_seal), Ended::DepositKey(key)) => {
                let sealed = self.seals(&saving, &to_seal, key);
                self.rules.sealed(&saving, sealed);
            }
            _ => {}
        }
    }
}

/// The end of something that was ordered.
enum Ended {
    Answered(Result<Vec<u8>, Failure>),
    Tapped(TapEnd),
    Registered(Result<(), Option<String>>),
    Signed(SignEnd),
    DepositKey(Option<DepositSecret>),
}

impl Feature for Secrets {
    const NAME: &'static str = "secrets";
    const CHANGES: &'static [(&'static str, &'static str)] = &[
        (CLAUSTRUM, SAVES_FOR_A_SERVICE),
        (CLAUSTRUM, KEEPS),
        (CLAUSTRUM, EDITS),
        (CLAUSTRUM, DELETE),
        (CLAUSTRUM, SAVES_A_SECRET),
        (CLAUSTRUM, "secret.revoke_grant"),
    ];
    // The names of the keys and where they are used say a lot about a person, so no list goes to the disk.
    const KEEPS: usize = 0;
    // The chosen vault and which "Revoke" another computer hasn't confirmed yet.
    const LASTS: usize = ROOM;
    const SEALS: bool = true;
    type Open = OpenSecrets;
    type Input = OnSecrets;
    type Page = SecretsPage;

    fn new(random: Random) -> Self {
        Self {
            rules: Rules::new(),
            random,
            numbers: Numbers::default(),
            page: None,
            search: "".into(),
            shown: None,
            portraits: Vec::new(),
            facts: None,
            computers: Vec::new(),
            has_asked: false,
            found: None,
            is_restored: false,
            typed: TypedFields::default(),
            readings: Vec::new(),
            saved_programs: None,
            signing: None,
            signed: None,
            ahead: 0,
            changes_at: None,
        }
    }

    fn hears(
        &mut self,
        event: Event<OpenSecrets, OnSecrets>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Orders {
        let mut orders = Vec::new();
        let now = Time {
            steady: now.steady,
            real: now.real,
            lasting: facts.lasting(now),
        };
        self.ahead = now.real.saturating_sub(now.steady);
        if !std::mem::replace(&mut self.has_asked, true) {
            orders.push(Order::Find(memory()));
        }
        self.restores(facts, now, &mut orders);
        // The facts can be newer than the last word about them. So the rules always hear of them first.
        let is_new = self.looks_at(facts, now, &mut orders);
        match event {
            // The page that the screen has is still right.
            Event::Facts if !is_new => return orders,
            Event::Facts => {}
            Event::Opened(page, what) => {
                self.page = Some((page, what.clone()));
                // Without a computer there's nothing to restore, and the page says so. Else it waits for what was written down.
                if self.is_restored || facts.computers.is_empty() {
                    self.opens(&what, facts, now, &mut orders);
                }
            }
            Event::Closed(_) => self.closes(facts, now, &mut orders),
            Event::Input(number, OnSecrets::RetryVault(computer)) => {
                if matches!(self.page, Some((page, OpenSecrets::List)) if page == number)
                    && facts
                        .computer_with_key(&computer)
                        .is_some_and(|its| its.vault_held)
                {
                    orders.push(Order::ReadVaultHold(number, computer));
                }
            }
            Event::Input(_, input) => self.does_what_the_person_wants(input, now, &mut orders),
            Event::Answered(number, result) => {
                self.hears_an_end(number, Ended::Answered(result), now, &mut orders);
            }
            Event::Tapped(number, end) => {
                self.hears_an_end(number, Ended::Tapped(end), now, &mut orders);
            }
            Event::Registered(number, end) => {
                self.hears_an_end(number, Ended::Registered(end), now, &mut orders);
            }
            Event::Signed(number, end) => {
                self.hears_an_end(number, Ended::Signed(end), now, &mut orders);
            }
            Event::Expects(..) | Event::ExpectsNoMore(..) => {}
            Event::DepositKey(number, key) => {
                self.hears_an_end(number, Ended::DepositKey(key), now, &mut orders);
            }
            Event::Found(key, value) => {
                if key == memory() {
                    self.found = Some(value.value());
                }
                self.restores(facts, now, &mut orders);
                self.looks_at(facts, now, &mut orders);
            }
            Event::Locked => {
                self.typed = TypedFields::default();
                self.rules.wiped();
            }
            Event::Wakes => {
                self.does(facts, now, &mut orders);
                let is_over = |its: &mut Reading| its.session.is_none() && its.until <= now.steady;
                let over: Vec<Reading> = self.readings.extract_if(.., is_over).collect();
                for reading in over {
                    self.has_ended(reading.call.id, End::NotSent, now, &mut orders);
                    self.does(facts, now, &mut orders);
                }
            }
            // Nothing here is watched, nothing comes from the web, and no check is asked for without a signature.
            Event::WatchStands(_)
            | Event::Frame(..)
            | Event::WatchEnded(..)
            | Event::Said(..)
            | Event::Fetched(..)
            | Event::Checked(..)
            | Event::Android(..) => {}
        }
        self.does(facts, now, &mut orders);
        self.reads_for_saved_service(facts, now, &mut orders);
        self.shows(facts, now, &mut orders);
        orders
    }

    fn may_dispatch(&self, number: Number) -> bool {
        match self.numbers.get(number) {
            Some(Ordered::Change(call)) => self.rules.may_dispatch(*call),
            _ => true,
        }
    }

    fn wake_at(&self) -> Option<Millis> {
        let waiting = self.readings.iter().filter(|its| its.session.is_none());
        // While the app is in the back, nobody sees that a row is another one.
        let is_in_front = self.facts.as_ref().is_some_and(|facts| facts.in_front);
        let changes = self.changes_at.filter(|_| is_in_front);
        let times = changes.map(|at| self.steady(at));
        let saved = self
            .saved_programs
            .as_ref()
            .filter(|_| is_in_front)
            .and_then(|read| {
                if read.reading.is_some() {
                    Some(read.until)
                } else {
                    (read.next < read.until).then_some(read.next)
                }
            });
        waiting.map(|its| its.until).chain(times).chain(saved).min()
    }
}

#[derive(Clone, Copy)]
struct Time {
    steady: Millis,
    real: Millis,
    lasting: Millis,
}

impl Time {
    fn of_rules(self) -> phone_secrets::Now {
        phone_secrets::Now { real: self.real }
    }
}
