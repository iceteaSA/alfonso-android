//! The page on which the websites of a saved key are changed, or the key itself is replaced.
//!
//! What counts as a change, what may be pressed, what goes out and what an answer means is decided by the shared rules in
//! [`key_edit`], and so are all sentences. Here they get what they need: each reading of the list with the order in which the readings
//! began, the state of the vault, and how each send has ended. And their orders are done, with the calls of this crate.
//!
//! Nothing goes out here without a press. A press names what the person had in front of them, and one on an older state of the page does
//! nothing. The key itself stands with the caller, as for a new secret, and only [`Looked`] comes here.

use std::{fmt, sync::Arc};

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use key_edit::{
    Action, Answer, Attempt, Blocked, DEPOSIT_INFO, Event, IdInput, KeyEdit, Kind, Looked,
    Material, NoChanges, Page, Part, ReadId, Reading, Said, Seal,
};
use phone_merge::{ComputerKey, Millis};
use sentences::{Language, Sentence};
use serde::Deserialize;
use serde_json::{Value, json, value::RawValue};

use crate::{
    limits,
    list::{List, Secret},
    orders::{CallId, End, Order, Params},
    rows::{At, CardKey, EditButton, Ended, SavingId, SheetId},
    saving::read_key,
    seal::{CantSeal, Sealed, ToSeal, What},
    secrets::{For, Heard, Lane, NOT_PASSED_ON, Open, Out, Secrets, Sheet, empty},
    wire::Unexpected,
};

/// The page of one saved key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditPage {
    /// What the person has in front of them. It goes back with everything that they do.
    pub seen: SeenEdit,
    /// The computer whose vault keeps the key.
    pub computer: At,
    /// The websites of the [page](Self::page), each in its field.
    pub fields: Vec<WebsiteField>,
    /// Something stands in the field for the new value.
    pub is_filled: bool,
    /// Closing the page would throw away something that the person has typed.
    pub has_typed: bool,
    /// What the shared rules say.
    pub page: Page,
}

/// Which state of which page something is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SeenEdit {
    /// The page.
    pub sheet: SheetId,
    /// Counts what has changed on it without the person. A "Save" on an earlier state does nothing.
    pub state: u64,
}

/// One website of a key, as it can be changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebsiteField {
    /// For what the person does in it.
    pub id: FieldId,
    /// What stands in it, with the path if there's one.
    pub text: String,
    /// What is wrong with it.
    pub problem: Option<Sentence>,
}

/// One of the website fields of the open page. It keeps its number while others come and go, and one whose text became another without the
/// person is a new field. What's done in a field that isn't there any more goes nowhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FieldId(pub u64);

/// What the person does on the page. What stands in the sealed field comes in another way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnEdit {
    /// This stands in this website field now.
    Website(FieldId, String),
    /// They have left it.
    Left(FieldId),
    /// They want one more.
    Add,
    /// They remove this one.
    Remove(FieldId),
    /// They want the websites back as they are saved.
    CancelWebsites,
    /// They want to replace the key.
    Replace,
    /// They don't any more.
    CancelReplace,
    /// They tap "Save websites".
    SaveWebsites,
    /// They tap "Replace key".
    ReplaceKey,
}

/// What the shared rules say of a row while no page is open for it, as if its vault were connected.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Told {
    pub button: Option<EditButton>,
    pub on_the_way: Vec<Sentence>,
    /// The button's reason when the vault isn't connected.
    without_connection: Option<Sentence>,
}

pub(crate) struct EditSheet {
    name: Arc<str>,
    edit: KeyEdit,
    /// The readings of the list that began while the page was open and haven't ended.
    readings: Vec<(CallId, ReadId)>,
    state: u64,
    fields: Vec<FieldId>,
    /// The highest number that a field has had.
    last_field: u64,
    /// The fields as they were when the person began to change them. `None` while they haven't.
    began: Option<Vec<String>>,
    is_filled: bool,
    /// The typed value was overwritten while a send was out. The rules hear of it when that has ended.
    was_wiped: bool,
    way: Option<Way>,
    /// The parameters with the sealed value, and for which id. **The same id never gets another seal.**
    sealed: Option<(String, Params)>,
}

/// Without what stands in the fields, and without what is sealed.
impl fmt::Debug for EditSheet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EditSheet")
            .field("edit", &self.edit)
            .field("state", &self.state)
            .finish_non_exhaustive()
    }
}

/// The send that is out.
struct Way {
    attempt: Attempt,
    stage: Stage,
}

enum Stage {
    /// The vault is asked for its key. Nothing is sealed yet.
    Keys(NewValue),
    /// The caller seals.
    Sealing(NewValue),
    Out(CallId),
}

/// Everything of a replacement but the sealed value.
struct NewValue {
    id: String,
    method: &'static str,
    fields: Value,
    replaces: Value,
    aad: Vec<u8>,
    material: Material,
}

fn texts(page: &Page) -> Vec<String> {
    page.websites
        .iter()
        .map(|field| field.text.clone())
        .collect()
}

/// The body of an answer, bare or inside `{"result": …}`. `None` for what can't be one.
fn answer(bytes: &[u8]) -> Option<Value> {
    if bytes.len() > limits::ANSWER {
        return None;
    }
    let mut body: Value = serde_json::from_slice(bytes).ok()?;
    let body = body.get_mut("result").map(Value::take).unwrap_or(body);
    body.is_object().then_some(body)
}

impl EditSheet {
    fn has_one_more_field(&mut self) {
        self.last_field += 1;
        self.fields.push(FieldId(self.last_field));
    }

    fn has_new_fields(&mut self, count: usize) {
        self.fields.clear();
        (0..count).for_each(|_| self.has_one_more_field());
    }

    /// Whether the website fields say something else than when the person began. One that was added and is still empty says nothing.
    fn has_changed_websites(&self, page: &Page) -> bool {
        let Some(began) = &self.began else {
            return false;
        };
        let now = page.websites.iter().map(|field| &field.text);
        page.save_websites.blocked != Some(Blocked::NothingChanged)
            && !now.filter(|text| !text.is_empty()).eq(began)
    }
}

impl List {
    /// Has the shared rules look at every row that can be changed. They say the same until another list comes or another language is
    /// chosen, so nothing of this is done again for each picture of the page.
    pub fn tell(&mut self, language: Language, member: &str) {
        let takes_ports = self.takes_ports;
        for one in &mut self.secrets {
            let Some(row) = one.row.as_ref().and_then(|row| value(row)) else {
                continue;
            };
            let mut edit = KeyEdit::new(one.name.to_string(), member.to_owned(), None);
            read_once(&mut edit, &row, takes_ports);
            edit.apply(Event::Access {
                connected: true,
                changes: Ok(()),
            });
            let page = edit.page(language);
            edit.apply(Event::Access {
                connected: false,
                changes: Ok(()),
            });
            for grant in &mut one.grants.rows {
                let mut its = page.coverage.iter();
                let its = its.find(|coverage| *coverage.permission == *grant.id);
                grant.covers = its.and_then(|coverage| coverage.line(language));
            }
            let is_a_key = page.save_websites.blocked != Some(Blocked::NotEditable);
            one.told = Told {
                button: is_a_key.then(|| EditButton {
                    label: page.labels.edit,
                    can: page.offer_edit,
                    why: page.save_websites.why.filter(|_| !page.offer_edit),
                }),
                on_the_way: page.awaits.into_iter().chain(page.behind).collect(),
                without_connection: edit.page(language).save_websites.why,
            };
        }
    }
}

fn value(row: &str) -> Option<Value> {
    serde_json::from_str(row).ok()
}

fn read_once(edit: &mut KeyEdit, row: &Value, rule_ports: bool) {
    let id = edit.begin_read();
    edit.apply(Event::Read {
        id,
        reading: Reading::Row(Some(row)),
        rule_ports,
    });
}

/// What a list says about one name.
enum Found {
    Row(Value),
    Absent,
    /// Nobody can say it.
    Unclear,
}

fn find(raw: &RawValue, name: &str) -> (Found, bool) {
    #[derive(Deserialize)]
    struct Wire<'a> {
        #[serde(borrow)]
        secrets: Vec<&'a RawValue>,
        #[serde(borrow)]
        rule_ports: Option<&'a RawValue>,
    }
    #[derive(Deserialize)]
    struct Named {
        name: String,
    }
    let Ok(wire) = serde_json::from_str::<Wire<'_>>(raw.get()) else {
        return (Found::Unclear, false);
    };
    let ports = wire.rule_ports.is_some_and(|raw| raw.get() == "true");
    let mut found = Found::Absent;
    for row in wire.secrets {
        let Ok(named) = serde_json::from_str::<Named>(row.get()) else {
            // It could be this one.
            if matches!(found, Found::Absent) {
                found = Found::Unclear;
            }
            continue;
        };
        if named.name == name {
            let is_second = matches!(found, Found::Row(_));
            match value(row.get()) {
                Some(row) if !is_second => found = Found::Row(row),
                // Two rows with one name: nobody can say which one a change would be about.
                _ => return (Found::Unclear, ports),
            }
        }
    }
    (found, ports)
}

impl Secrets {
    // The card

    /// "Edit…" on a card, if this phone can change what it's about.
    pub(crate) fn edit_button(
        &self,
        lane: &Lane,
        secret: &Secret,
        card: &CardKey,
    ) -> Option<EditButton> {
        let is_the_page = self.vault.as_ref() == Some(&lane.computer.key);
        if !is_the_page || lane.computer.edits_keys != Some(true) || lane.no_changes.is_some() {
            return None;
        }
        let button = secret.told.button.clone()?;
        if !lane.is_here {
            let why = secret.told.without_connection.clone();
            return Some(EditButton {
                can: false,
                why,
                ..button
            });
        }
        // It's about to be another one, or none. The card says that itself.
        let is_deleted = |one: &crate::delete::Deletion| one.target.card() == Some(card);
        let is_changing =
            self.deletions.iter().any(is_deleted) || self.keeping_blocks_delete(card).is_some();
        Some(EditButton {
            can: button.can && !is_changing,
            ..button
        })
    }

    /// The person has tapped "Edit…" on a card. Then [`sheet`](Self::sheet) has its page. `None` if the card doesn't offer it any more.
    pub fn press_edit(&mut self, card: &CardKey) -> Option<SheetId> {
        let (lane, list) = self.list_of(&card.vault)?;
        let mut secrets = list.secrets.iter();
        let secret =
            secrets.find(|one| one.name == card.name && one.incarnation == card.incarnation)?;
        if !self.edit_button(lane, secret, card)?.can {
            return None;
        }
        let row = value(secret.row.as_ref()?)?;
        let mut edit = KeyEdit::new(
            secret.name.to_string(),
            lane.computer.vault.to_string(),
            Some(lane.at.name.to_string()),
        );
        read_once(&mut edit, &row, list.takes_ports);
        // These have begun before anything could be lost here, and what they say is still newer than the row above.
        let lists = self.out.iter();
        let lists = lists.filter(|(_, out)| out.what == For::List && out.computer == card.vault);
        let readings = lists.map(|(call, _)| (*call, edit.begin_read())).collect();
        let id = self.opens(
            card.vault.clone(),
            Sheet::Edit(Box::new(EditSheet {
                name: card.name.clone(),
                edit,
                readings,
                state: 0,
                fields: Vec::new(),
                last_field: 0,
                began: None,
                is_filled: false,
                was_wiped: false,
                way: None,
                sealed: None,
            })),
        );
        self.edit_hears_of_its_vault();
        Some(id)
    }

    // The page

    pub(crate) fn is_editing(&self) -> bool {
        self.edited().is_some()
    }

    fn edited(&self) -> Option<(&Open, &EditSheet)> {
        let open = self.sheet.as_ref()?;
        match &open.what {
            Sheet::Edit(sheet) => Some((open, sheet)),
            _ => None,
        }
    }

    fn edited_mut(&mut self) -> Option<&mut EditSheet> {
        match &mut self.sheet.as_mut()?.what {
            Sheet::Edit(sheet) => Some(sheet),
            _ => None,
        }
    }

    pub(crate) fn edit_page(&self, open: &Open, sheet: &EditSheet) -> Option<EditPage> {
        let page = sheet.edit.page(self.language);
        let is_under_way = page.save_websites.under_way || page.replace_key.under_way;
        Some(EditPage {
            seen: SeenEdit {
                sheet: open.id,
                state: sheet.state,
            },
            computer: self.lane(&open.vault)?.at.clone(),
            fields: (sheet.fields.iter().zip(&page.websites))
                .map(|(id, field)| WebsiteField {
                    id: *id,
                    text: field.text.clone(),
                    problem: field.problem(self.language),
                })
                .collect(),
            is_filled: sheet.is_filled,
            has_typed: !is_under_way && (sheet.is_filled || sheet.has_changed_websites(&page)),
            page,
        })
    }

    /// The person has done something on the page that they had in front of them.
    ///
    /// `random` are ten new bytes from Android's own source. The vault knows a new saving by them and by the time.
    pub fn on_edit(&mut self, seen: SeenEdit, what: OnEdit, random: [u8; 10], now: Millis) {
        let Some((open, sheet)) = self.edited() else {
            return;
        };
        let is_a_save = matches!(what, OnEdit::SaveWebsites | OnEdit::ReplaceKey);
        if open.id != seen.sheet || is_a_save && sheet.state != seen.state {
            return;
        }
        let place = |field: FieldId| sheet.fields.iter().position(|its| *its == field);
        let at = match &what {
            OnEdit::Website(field, _) | OnEdit::Left(field) | OnEdit::Remove(field) => {
                match place(*field) {
                    Some(at) => at,
                    None => return,
                }
            }
            _ => 0,
        };
        let input = || IdInput {
            unix_ms: u64::try_from(now).unwrap_or_default(),
            random,
        };
        self.edit_hears(
            match what {
                OnEdit::Website(_, text) => Event::WebsiteChanged(at, text),
                OnEdit::Left(_) => Event::WebsiteLeft(at),
                OnEdit::Add => Event::AddWebsite,
                OnEdit::Remove(_) => Event::RemoveWebsite(at),
                OnEdit::CancelWebsites => Event::CancelWebsites,
                OnEdit::Replace => Event::OpenReplace,
                OnEdit::CancelReplace => Event::CloseReplace,
                OnEdit::SaveWebsites => Event::Press(Part::Websites, input()),
                OnEdit::ReplaceKey => Event::Press(Part::Key, input()),
            },
            true,
        );
    }

    /// Whether the field for a new value on this page can be typed into now, and for what kind of key.
    pub fn takes_new_value(&self, sheet: SheetId) -> Option<Kind> {
        let (_, its) = self.edited().filter(|(open, _)| open.id == sheet)?;
        let page = its.edit.page(self.language);
        page.kind.filter(|_| page.replace_open && page.can_type)
    }

    /// Something else stands in that field, and this is what [`look_at_new`](crate::seal::look_at_new) has found.
    pub fn new_value_looks(&mut self, sheet: SheetId, looked: Looked) {
        if self.takes_new_value(sheet).is_none() {
            return;
        }
        if let Some(its) = self.edited_mut() {
            its.is_filled = looked != Looked::Empty;
        }
        self.edit_hears(Event::KeyChanged(looked), true);
    }

    /// For what kind of key the open page waits for this seal. `None` if none does.
    pub fn seals_new_value(&self, id: &SavingId) -> Option<Kind> {
        let (_, its) = self.edited()?;
        match &its.way.as_ref()?.stage {
            Stage::Sealing(new) if *new.id == *id.0 => its.edit.page(self.language).kind,
            _ => None,
        }
    }

    // What comes from outside

    /// Tells the rules whether their vault is there and takes changes.
    pub(crate) fn edit_hears_of_its_vault(&mut self) {
        let Some((open, _)) = self.edited() else {
            return;
        };
        let Some(lane) = self.lane(&open.vault) else {
            return;
        };
        let changes = match (lane.no_changes, lane.computer.edits_keys) {
            (Some(_), _) => Err(NoChanges::ReadOnly),
            (None, Some(true)) => Ok(()),
            (None, _) => Err(NoChanges::Unsupported),
        };
        let connected = lane.is_here;
        self.edit_hears(Event::Access { connected, changes }, false);
    }

    pub(crate) fn edit_begins_to_read(&mut self, vault: &ComputerKey, call: CallId) {
        if let Some(open) = self.sheet.as_mut().filter(|open| open.vault == *vault)
            && let Sheet::Edit(its) = &mut open.what
        {
            its.readings.push((call, its.edit.begin_read()));
        }
    }

    /// This reading was asked for once more, under another number.
    pub(crate) fn edit_reads_no_more(&mut self, call: CallId) {
        if let Some(its) = self.edited_mut() {
            its.readings.retain(|(old, _)| *old != call);
        }
    }

    /// A reading has ended. `raw` is what it has brought.
    pub(crate) fn edit_has_read(&mut self, call: CallId, raw: Option<&RawValue>) {
        let is_a_list = self.trouble.is_none();
        let Some(its) = self.edited_mut() else {
            return;
        };
        let Some(place) = its.readings.iter().position(|(old, _)| *old == call) else {
            return;
        };
        let (_, id) = its.readings.remove(place);
        let has_later = its.readings.iter().any(|(later, _)| *later > call);
        let name = its.name.clone();
        let (found, rule_ports) = match raw.filter(|_| is_a_list) {
            Some(raw) => find(raw, &name),
            None => (Found::Unclear, false),
        };
        let reading = match &found {
            Found::Row(row) => Reading::Row(Some(row)),
            Found::Absent => Reading::Row(None),
            // One that was asked for later will say it.
            Found::Unclear if has_later => return,
            Found::Unclear => Reading::Unavailable,
        };
        self.edit_hears(
            Event::Read {
                id,
                reading,
                rule_ports,
            },
            false,
        );
    }

    // The way of a change

    /// Everything that the rules hear goes through here, and everything that they want is done here, in its order.
    fn edit_hears(&mut self, event: Event<'_>, is_by_the_person: bool) {
        let language = self.language;
        let removed = match &event {
            Event::RemoveWebsite(at) => Some(*at),
            _ => None,
        };
        let is_in_a_field = matches!(event, Event::WebsiteChanged(..) | Event::WebsiteLeft(_));
        let is_added = matches!(event, Event::AddWebsite);
        let cancels = matches!(event, Event::CancelWebsites);
        let Some(its) = self.edited_mut() else {
            return;
        };
        let before = its.edit.page(language);
        let old = texts(&before);
        let actions = its.edit.apply(event);
        let after = its.edit.page(language);
        let new = texts(&after);
        let is_typed = is_in_a_field || is_added || removed.is_some();
        if !is_typed {
            // The rules leave alone what somebody has typed. Other fields than before are those of the saved key.
            if new != old || its.fields.len() != new.len() {
                its.has_new_fields(new.len());
            }
            if new != old || cancels || after.save_websites.last_try == Said::Done {
                its.began = None;
            }
        } else if new != old {
            match removed {
                Some(at) => _ = its.fields.remove(at),
                None if is_added => its.has_one_more_field(),
                None => {}
            }
            its.began.get_or_insert(old);
        }
        if !is_by_the_person {
            its.state += u64::from(before != after);
        }
        self.does_for_edit(actions);
    }

    fn does_for_edit(&mut self, actions: Vec<Action>) {
        for action in actions {
            let Some((open, _)) = self.edited() else {
                return;
            };
            let (sheet, vault) = (open.id, open.vault.clone());
            match action {
                Action::Websites {
                    attempt,
                    method,
                    body,
                    ..
                } => {
                    let params = Params(body.to_string().into());
                    self.edit_goes_out(&vault, sheet, attempt, method, params);
                }
                Action::Key {
                    attempt,
                    id,
                    method,
                    fields,
                    replaces,
                    aad,
                    material,
                    seal,
                } => {
                    let kept = self.edited().and_then(|(_, its)| its.sealed.as_ref());
                    let kept = kept.filter(|(old, _)| *old == id);
                    let kept = kept.map(|(_, params)| params.clone());
                    match (seal, kept) {
                        (Seal::TheSameBytes, Some(params)) => {
                            self.edit_goes_out(&vault, sheet, attempt, method, params);
                        }
                        (Seal::TheSameBytes, None) => {
                            self.edit_hears(Event::Ended(attempt, Answer::NotPrepared), false);
                        }
                        (Seal::Anew, _) => {
                            let new = NewValue {
                                id,
                                method,
                                fields,
                                replaces,
                                aad,
                                material,
                            };
                            self.edit_is_at(attempt, Stage::Keys(new));
                            self.call(
                                &vault,
                                "secret.deposit_keys",
                                empty(),
                                For::EditKeys(sheet, attempt),
                            );
                        }
                    }
                }
                Action::ForgetKey => {
                    if let Some(its) = self.edited_mut() {
                        (its.is_filled, its.was_wiped) = (false, false);
                    }
                    self.orders.push_back(Order::Wipe);
                }
                Action::ForgetSealed => {
                    if let Some(its) = self.edited_mut() {
                        its.sealed = None;
                    }
                }
                Action::ReadAgain => {
                    // The next one who opens the page has it read anyway.
                    if self.is_open {
                        self.ask_list();
                    }
                }
            }
        }
    }

    fn edit_is_at(&mut self, attempt: Attempt, stage: Stage) {
        if let Some(its) = self.edited_mut() {
            its.way = Some(Way { attempt, stage });
        }
    }

    fn edit_goes_out(
        &mut self,
        vault: &ComputerKey,
        sheet: SheetId,
        attempt: Attempt,
        method: &'static str,
        params: Params,
    ) {
        let call = self.call(vault, method, params, For::Edit(sheet, attempt));
        self.edit_is_at(attempt, Stage::Out(call));
    }

    /// The value of the way, if it's at this attempt.
    fn takes_new(&mut self, sheet: SheetId, attempt: Attempt) -> Option<NewValue> {
        let its = self.sheet.as_mut().filter(|open| open.id == sheet)?;
        let Sheet::Edit(its) = &mut its.what else {
            return None;
        };
        match its.way.take_if(|way| way.attempt == attempt)?.stage {
            Stage::Keys(new) | Stage::Sealing(new) => Some(new),
            Stage::Out(call) => {
                self.edit_is_at(attempt, Stage::Out(call));
                None
            }
        }
    }

    /// The vault's key to seal with.
    pub(crate) fn edit_has_keys(&mut self, sheet: SheetId, attempt: Attempt, heard: &Heard<'_>) {
        let Some(new) = self.takes_new(sheet, attempt) else {
            return;
        };
        let key = match heard {
            Heard::Done(raw) => read_key(raw),
            _ => None,
        };
        // The key of another vault would seal it for somebody whom the person hasn't chosen.
        let Some((_, recipient)) = key.filter(|(member, _)| new.fields["member_id"] == **member)
        else {
            self.edit_hears(Event::Ended(attempt, Answer::NotPrepared), false);
            return self.tells_of_a_wipe();
        };
        let to_seal = ToSeal {
            recipient,
            info: DEPOSIT_INFO,
            bound_to: new.aad.clone(),
            what: What::New(new.material),
        };
        let id = SavingId(new.id.as_str().into());
        self.edit_is_at(attempt, Stage::Sealing(new));
        self.orders.push_back(Order::Seal(id, Box::new(to_seal)));
    }

    /// What has become of a seal, if it was for this page. Otherwise it comes back.
    pub(crate) fn edit_was_sealed(
        &mut self,
        id: &SavingId,
        sealed: Result<Sealed, CantSeal>,
    ) -> Option<Result<Sealed, CantSeal>> {
        let Some((open, its)) = self.edited() else {
            return Some(sealed);
        };
        let (sheet, vault) = (open.id, open.vault.clone());
        let attempt = match &its.way {
            Some(Way {
                attempt,
                stage: Stage::Sealing(new),
            }) if *new.id == *id.0 => *attempt,
            _ => return Some(sealed),
        };
        let new = self.takes_new(sheet, attempt)?;
        let Ok(sealed) = sealed else {
            self.edit_hears(Event::Ended(attempt, Answer::NotPrepared), false);
            self.tells_of_a_wipe();
            return None;
        };
        let mut all = new.fields;
        all["replaces"] = new.replaces;
        all["enc_b64url"] = json!(URL_SAFE_NO_PAD.encode(&sealed.enc));
        all["ciphertext_b64url"] = json!(URL_SAFE_NO_PAD.encode(&sealed.ciphertext));
        let params = Params(all.to_string().into());
        let its = self.edited_mut()?;
        its.sealed = Some((new.id, params.clone()));
        if its.edit.may_dispatch(attempt) {
            self.edit_goes_out(&vault, sheet, attempt, new.method, params);
        } else {
            self.edit_hears(Event::Ended(attempt, Answer::NotSent), false);
        }
        None
    }

    pub(crate) fn may_dispatch_edit(&self, sheet: SheetId, attempt: Attempt, call: CallId) -> bool {
        self.edited().is_some_and(|(open, its)| {
            let is_out = |way: &Way| {
                way.attempt == attempt && matches!(way.stage, Stage::Out(out) if out == call)
            };
            open.id == sheet
                && its.way.as_ref().is_some_and(is_out)
                && its.edit.may_dispatch(attempt)
        })
    }

    /// A change has ended. Its whole answer goes to the rules, because a refusal can bring the row as it is now.
    pub(crate) fn edit_came_back(
        &mut self,
        call: CallId,
        out: &Out,
        sheet: SheetId,
        attempt: Attempt,
        end: End<'_>,
    ) -> Option<Unexpected> {
        let mut unexpected = None;
        let body = match end {
            End::Answer(bytes) => {
                let body = answer(bytes);
                if body.is_none() {
                    unexpected = Some(Unexpected("no answer to a change of a saved key"));
                }
                body
            }
            // The vault may have begun before the time was over.
            End::Refused("module_timeout") => None,
            End::Refused(code) if !NOT_PASSED_ON.contains(&code) => {
                Some(json!({"error": {"code": code}}))
            }
            _ => None,
        };
        let is_not_sent = match end {
            End::NotSent | End::NotStored => true,
            End::Refused(code) => code != "module_timeout" && NOT_PASSED_ON.contains(&code),
            End::Answer(_) | End::NotKnown => false,
        };
        match body
            .as_ref()
            .and_then(|body| body["error"]["code"].as_str())
        {
            // The vault learns the phone's keys again. Only the person can send the change once more.
            Some("phone_not_registered") if out.operation == "secret.deposit" => {
                self.orders.push_back(Order::Register(out.computer.clone()));
            }
            Some("secret_home_elsewhere") => self.looks_for_home = true,
            _ => {}
        }
        if self.sheet.as_ref().is_none_or(|open| open.id != sheet) {
            self.edit_ended_later(call, &out.computer, body.as_ref(), is_not_sent);
            return unexpected;
        }
        if let Some(its) = self.edited_mut() {
            its.way.take_if(|way| way.attempt == attempt);
        }
        let answer = match &body {
            Some(body) => Answer::Answered(body),
            None if is_not_sent => Answer::NotSent,
            None => Answer::Lost,
        };
        self.edit_hears(Event::Ended(attempt, answer), false);
        self.tells_of_a_wipe();
        self.look_where();
        unexpected
    }

    /// The typed value is overwritten: the phone was locked.
    pub(crate) fn edit_is_wiped(&mut self) {
        if let Some(its) = self.edited_mut() {
            its.was_wiped |= its.is_filled;
            its.is_filled = false;
        }
        self.tells_of_a_wipe();
    }

    /// The rules hear nothing about the field while a send is out.
    fn tells_of_a_wipe(&mut self) {
        let Some(its) = self
            .edited_mut()
            .filter(|its| its.was_wiped && its.way.is_none())
        else {
            return;
        };
        its.was_wiped = false;
        self.edit_hears(Event::KeyChanged(Looked::Empty), false);
    }

    // The end of the page

    /// The page is closed, or its computer isn't paired any more. Draft, value and sealed bytes are gone, and nothing goes out again.
    pub(crate) fn edit_is_left(&mut self, vault: &ComputerKey, mut its: EditSheet) {
        self.orders.push_back(Order::Wipe);
        let mut out = None;
        if let Some(Way { attempt, stage }) = its.way.take() {
            let was_queued =
                |order: &Order, call| matches!(order, Order::Change(its) if its.id == call);
            match stage {
                Stage::Out(call) if self.orders.iter().any(|order| was_queued(order, call)) => {
                    self.orders.retain(|order| !was_queued(order, call));
                    self.forget_call(call);
                    its.edit.apply(Event::Ended(attempt, Answer::NotSent));
                }
                Stage::Out(call) => {
                    self.orders.push_back(Order::Withdraw(call));
                    out = Some(call);
                }
                Stage::Keys(_) | Stage::Sealing(_) => {
                    its.edit.apply(Event::Ended(attempt, Answer::NotPrepared));
                }
            }
        }
        let is_paired = self.lane(vault).is_some();
        let actions = its.edit.apply(match is_paired {
            true => Event::Close,
            false => Event::PairingEnded,
        });
        if !is_paired {
            return;
        }
        let page = its.edit.page(self.language);
        let both = [page.save_websites, page.replace_key].into_iter();
        let mut unclear = both.filter(|button| button.last_try == Said::LeftUnclear);
        if let Some(sentence) = unclear
            .next()
            .and_then(|button| button.lines.into_iter().next())
        {
            self.says(&its.name, vault, Ended::LeftUnclear(sentence));
            let said = self.said.last().map(|said| said.id);
            self.left.extend(out.zip(said));
        }
        let reads = actions
            .iter()
            .any(|action| matches!(action, Action::ReadAgain));
        if reads && self.is_open {
            self.ask_list();
        }
    }

    /// A change has ended after its page was closed. What the person was told then may be settled now, and the row another one.
    fn edit_ended_later(
        &mut self,
        call: CallId,
        vault: &ComputerKey,
        body: Option<&Value>,
        is_not_sent: bool,
    ) {
        let is_saved = body.is_some_and(|body| {
            matches!(body["status"].as_str(), Some("edited" | "already_edited"))
        });
        for (_, said) in self.left.extract_if(.., |(its, _)| *its == call) {
            if is_not_sent || is_saved {
                self.said.retain(|one| one.id != said);
            }
        }
        if !is_not_sent && self.is_open {
            self.read_after_a_change(vault);
        }
    }

    pub(crate) fn edits_are_unpaired(&mut self) {
        let out = &self.out;
        self.left.retain(|(call, _)| out.contains_key(call));
    }
}
