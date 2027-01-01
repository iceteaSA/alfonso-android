//! What each command does. Each looks at the pages whenever something has changed, and does what a person with this wish would do
//! next. None of them asks a computer or the account for anything.

use std::time::{Duration, Instant};

use phone_core::chat_outbox::FileId;
use phone_core::phone_approval::{self, Line, State as CardState, Tap, TextId, TextIs};
use phone_core::phone_documents::{State as DocumentState, WebState};
use phone_core::phone_join::{
    ConfirmPhase, OfferStep, Page, Phase, Proof, Refusal as No, Secret, SignInWith, Stopping,
    Trouble,
};
use phone_core::phone_notes::Document;
use phone_core::phone_question;
use phone_core::phone_question::{
    Answering, Armed, Entry, Field, Notice, Photos, PhotosOf, Speaker, State, Way, What, Why,
};
use phone_core::{
    AppFacts, ApprovalKey, CommandId, End as Ended, FileField, Kind, LeavingStep, NeedsKey,
    OnApproval, OnChat, OnDocument, OnJoining, OnLeaving, OnQuestion, OpenDocument, OpenPage,
    PageInput, Stage, View,
};
use serde_json::{Value, json};

use crate::attached::Attaching;
use crate::lines::{
    self, Answer, AnswerOffer, AskBack, Compare, CompareConfirm, End, FileOfPage, InChat, Join,
    LookAgain, Message, Op, PageName, Pair, PairConfirm, Refusal, Scroll, ShowsLevel, Thing, Wait,
    WebPageOf,
};
use crate::made::{self, Listing};
use crate::models::Choosing;
use crate::moves::{self, Moving};
use crate::noticing::Noticing;
use crate::opened::Opened;
use crate::over::Over;
use crate::pass::Pass;
use crate::phone::{Came, Phone, chat_page, folder_failed, not_open};
use crate::roomy::Rooming;
use crate::running::Running;
use crate::shown::{
    self, approval_end, code, page, proof_code, question_end, trouble_code, web_page,
};
use crate::spending::Reading;
use crate::talking::Talking;
use crate::until::PhoneStands;

/// A person needs so long to see what has changed under their finger. The pages of questions and approvals ignore a tap that
/// comes sooner.
const SEEN: Duration = Duration::from_millis(900);

/// The pause between two tries to leave the account.
const LEAVE_AGAIN: Duration = Duration::from_secs(5);
/// The same for a step of it that is only on this phone, in case that one was missed.
const STEP_AGAIN: Duration = Duration::from_secs(1);

/// A command that hasn't ended.
pub struct Deed {
    pub id: u64,
    until: Instant,
    /// When something is to be done although nothing happens.
    at: Option<Instant>,
    does: Does,
}

enum Does {
    Open,
    Join(Joining),
    Pair(Pairing),
    PairConfirm(PairConfirm),
    Compare(Comparing),
    CompareConfirm(CompareConfirm),
    Offer(Offered),
    Show(Showing),
    Wait(Wait),
    Answer(Settling),
    AskBack(AskingBack),
    Talk(Box<Talking>),
    Command(Box<Running>),
    Model(Box<Choosing>),
    Room(Box<Rooming>),
    Document(Box<Opened>),
    Thread(Box<crate::threads::Reading>),
    Artifacts(Listing),
    Move(Moving),
    Over(Box<Over>),
    Notices(Box<Noticing>),
    Spending(Reading),
    WebPage(Drawing),
    PageFile(FileOfPage, bool),
    Leave(Leaving),
}

/// Joining the account.
enum Joining {
    New(Join),
    /// Waits for the new core, in which the sign-in ends with the pass. It has what was noted before about the account's list.
    Opens(bool),
    SignsIn {
        was_listed: bool,
        /// The code that the script has got.
        told: Option<String>,
    },
}

/// Pairing with a computer.
struct Pairing {
    code: Secret,
    addresses: Vec<String>,
    /// The page of an earlier pairing was closed.
    has_closed: bool,
    has_scanned: bool,
    has_told: bool,
}

/// Bringing a page to the screen.
pub struct Showing {
    pub name: PageName,
    command: Option<u64>,
    picked_level: bool,
}

/// Showing a document as the page of the web that it is.
struct Drawing {
    of: WebPageOf,
    command: Option<u64>,
    /// The person has changed to the page.
    is_wanted: bool,
}

/// Answering a question or an approval, or saying no to it.
struct Settling {
    shows: Showing,
    /// `None` for a no.
    answer: Option<Answer>,
    /// The photos on their way into the page.
    photos: Option<Attaching>,
    is_filled: bool,
    /// The text of an approval whose end this command has said.
    read: Option<TextId>,
    /// The version of the page that was tapped last, and what stood below it.
    tapped: Option<(u64, Option<Line>)>,
    /// The tap that sends it was made.
    is_sent: bool,
    seen: Seen,
}

/// Since when which version of a page is there.
type Seen = Option<(u64, Instant)>;

/// Asking back about a question.
struct AskingBack {
    shows: Showing,
    text: String,
    photos: Vec<String>,
    attaching: Option<Attaching>,
    is_filled: bool,
    seen: Seen,
    /// The tap was made on this version of the page, and so many questions of the person had reached the computer before.
    is_sent: Option<(u64, usize)>,
}

#[derive(Default)]
struct Leaving {
    /// Once pressed, no other review can authorize this invocation to remove the phone.
    press: Option<(u64, CommandId)>,
    /// The request to join was withdrawn.
    has_stopped: bool,
}

impl Deed {
    pub fn open(id: u64, time: Duration) -> Self {
        Self::of(id, time, Does::Open)
    }

    /// `op` is one that takes a while. The others end at once.
    pub fn new(id: u64, time: Duration, op: Op) -> Self {
        let shows = Showing::new;
        let answers = |thing: &Thing, answer| {
            Does::Answer(Settling {
                shows: shows(thing.page()),
                answer,
                photos: None,
                is_filled: false,
                read: None,
                tapped: None,
                is_sent: false,
                seen: None,
            })
        };
        let does = match op {
            Op::Join(join) => Does::Join(Joining::New(join)),
            Op::Pair(Pair { code, addresses }) => Does::Pair(Pairing {
                code,
                addresses,
                has_closed: false,
                has_scanned: false,
                has_told: false,
            }),
            Op::PairConfirm(confirm) => Does::PairConfirm(confirm),
            Op::Compare(Compare {
                computer,
                addresses,
            }) => Does::Compare(Comparing {
                computer,
                addresses,
                looks_again: false,
                has_closed: false,
                has_begun: false,
                has_told: false,
            }),
            Op::LookAgain(LookAgain { computer }) => Does::Compare(Comparing {
                computer,
                addresses: Vec::new(),
                looks_again: true,
                has_closed: false,
                has_begun: false,
                has_told: false,
            }),
            Op::CompareConfirm(confirm) => Does::CompareConfirm(confirm),
            Op::Offer(answer) => Does::Offer(Offered {
                answer,
                is_answered: false,
            }),
            Op::Show(name) => Does::Show(shows(name)),
            Op::Wait(wait) => Does::Wait(wait),
            Op::Answer(answer) => {
                let thing = answer.thing.clone();
                answers(&thing, Some(answer))
            }
            Op::Decline(thing) => answers(&thing, None),
            Op::AskBack(AskBack {
                question,
                text,
                photos,
            }) => Does::AskBack(AskingBack {
                shows: shows(PageName::Question { question }),
                text,
                photos,
                attaching: None,
                is_filled: false,
                seen: None,
                is_sent: None,
            }),
            Op::Write(write) => Does::Talk(Box::new(Talking::write(write))),
            Op::Speak(speak) => Does::Talk(Box::new(Talking::speak(speak))),
            Op::Speech(speech) => Does::Talk(Box::new(Talking::speech(speech))),
            Op::Call(call) => Does::Talk(Box::new(Talking::call(call))),
            Op::Stop(fonso) => Does::Talk(Box::new(Talking::stop(fonso))),
            Op::OnMessage(Message { fonso, message }, what) => {
                Does::Talk(Box::new(Talking::message(fonso, message, what)))
            }
            Op::OnRoom(on) => Does::Room(Box::new(Rooming::new(on))),
            Op::Scroll(Scroll { fonso, to }) => Does::Talk(Box::new(Talking::scroll(fonso, to))),
            Op::GoTo(InChat { fonso, what }) => Does::Talk(Box::new(Talking::go_to(fonso, what))),
            Op::Level(ShowsLevel { fonso, level }) => {
                Does::Talk(Box::new(Talking::level(fonso, level)))
            }
            Op::Commands(wanted) => Does::Command(Box::new(Running::lists(wanted))),
            Op::Preview(command) => Does::Command(Box::new(Running::previews(command))),
            Op::Run(command) => Does::Command(Box::new(Running::runs(command))),
            Op::Model(fonso) => Does::Model(Box::new(Choosing::looks(fonso))),
            Op::ChooseModel(wish) => Does::Model(Box::new(Choosing::chooses(wish))),
            Op::Step(of) => Does::Over(Box::new(Over::step(of))),
            Op::Search(of) => Does::Over(Box::new(Over::search(of))),
            Op::Document(of) => Does::Document(Box::new(Opened::new(of))),
            Op::Thread(of) => Does::Thread(Box::new(crate::threads::Reading::new(of))),
            Op::Artifacts(of) => Does::Artifacts(Listing::new(of)),
            Op::Move(of) => Does::Move(Moving::new(of)),
            Op::WebPage(of) => Does::WebPage(Drawing {
                of,
                command: None,
                is_wanted: false,
            }),
            Op::PageFile(file) => Does::PageFile(file, false),
            Op::Notices(what) => Does::Notices(Box::new(Noticing::new(what))),
            Op::Budgets(what) => Does::Spending(Reading::budgets(what)),
            Op::Context(what) => Does::Spending(Reading::context(what)),
            Op::Leave => Does::Leave(Leaving::default()),
            Op::Open(_)
            | Op::State(_)
            | Op::Front
            | Op::Back
            | Op::Network(_)
            | Op::Lock
            | Op::Unlock
            | Op::Presence
            | Op::Traffic => Does::Open,
        };
        Self::of(id, time, does)
    }

    fn of(id: u64, time: Duration, does: Does) -> Self {
        let now = Instant::now();
        Self {
            id,
            // No script waits for a day.
            until: now + time.min(Duration::from_secs(86_400)),
            at: None,
            does,
        }
    }

    pub fn wake_at(&self) -> Instant {
        self.at.map_or(self.until, |at| at.min(self.until))
    }

    pub fn leaves(&self) -> bool {
        matches!(self.does, Does::Leave(_))
    }

    /// Whether it wants something that a phone which leaves its account can't have any more.
    pub fn is_in_the_way(&self) -> bool {
        matches!(
            self.does,
            Does::Join(_)
                | Does::Pair(_)
                | Does::PairConfirm(_)
                | Does::Compare(_)
                | Does::CompareConfirm(_)
                | Does::Offer(_)
        )
    }

    /// Does what is next. Says how the command has ended, if it has.
    pub fn goes_on(&mut self, phone: &mut Phone, now: Instant) -> Option<End> {
        self.at = self.at.filter(|at| *at > now);
        let end = match &mut self.does {
            Does::Open => opens(phone),
            Does::Join(joining) => joining.goes_on(phone, self.id),
            Does::Pair(pairing) => pairing.goes_on(phone, self.id),
            Does::PairConfirm(confirm) => confirms(phone, confirm),
            Does::Compare(comparing) => comparing.goes_on(phone, self.id),
            Does::CompareConfirm(confirm) => compares(phone, confirm),
            Does::Offer(offered) => offered.goes_on(phone),
            Does::Show(showing) => showing.goes_on(phone),
            Does::Wait(wait) => waits(phone, wait),
            Does::Answer(answering) => answering.goes_on(phone, self.id, now, &mut self.at),
            Does::AskBack(asking) => asking.goes_on(phone, self.id, now, &mut self.at),
            Does::Talk(talking) => talking.goes_on(phone, self.id, now, &mut self.at),
            Does::Command(running) => running.goes_on(phone, self.id, now, &mut self.at),
            Does::Model(choosing) => choosing.goes_on(phone),
            Does::Room(rooming) => rooming.goes_on(phone),
            Does::Document(opened) => opened.goes_on(phone, self.id, now, &mut self.at),
            Does::Thread(thread) => thread.goes_on(phone),
            Does::Artifacts(listing) => listing.goes_on(phone),
            Does::Move(moving) => moving.goes_on(phone, self.id),
            Does::Over(over) => over.goes_on(phone),
            Does::Notices(noticing) => noticing.goes_on(phone),
            Does::Spending(reading) => reading.goes_on(phone),
            Does::WebPage(drawing) => drawing.goes_on(phone),
            Does::PageFile(file, is_asked) => gets(phone, self.id, file, is_asked),
            Does::Leave(leaving) => leaving.goes_on(phone, now, &mut self.at),
        };
        if end.is_none() && now < self.until {
            return None;
        }
        if let Does::Document(opened) = &self.does {
            opened.is_over(phone);
        }
        if let Does::Thread(thread) = &self.does {
            thread.close(phone);
        }
        if let Does::Model(choosing) = &self.does {
            choosing.is_over(phone);
        }
        if let Does::Notices(noticing) = &self.does {
            noticing.is_over(phone);
        }
        if end.is_some() {
            return end;
        }
        Some(Err(match &self.does {
            Does::Leave(_) => not_confirmed(phone),
            Does::Pair(pairing) => {
                if pairing.has_scanned {
                    phone.command(Kind::Joining(OnJoining::Close));
                }
                timeout()
            }
            Does::Compare(comparing) => {
                if comparing.has_begun {
                    phone.command(Kind::Joining(OnJoining::Close));
                }
                timeout()
            }
            Does::Wait(wait) => timeout().with("page", page(&phone.pages, &wait.page)),
            Does::Talk(talking) => talking.in_the_end(phone, timeout()),
            Does::Command(running) => running.in_the_end(timeout()),
            Does::Model(choosing) => choosing.in_the_end(phone, timeout()),
            Does::Notices(noticing) => timeout().with("page", noticing.shown(&phone.pages)),
            Does::Spending(reading) => timeout().with("page", reading.shown(&phone.pages)),
            Does::Over(over) => timeout().with("page", page(&phone.pages, &over.page())),
            Does::Artifacts(_) => timeout().with("page", made::open_page(phone)),
            Does::Move(_) => timeout().with("page", moves::open_page(phone)),
            _ => timeout().with("page", page(&phone.pages, &PageName::App)),
        }))
    }
}

fn timeout() -> Refusal {
    Refusal::new("timeout", "it hasn't happened in this time")
}

fn cant_open(stage: &Stage) -> Option<Refusal> {
    let Stage::CantOpen { why, .. } = stage else {
        return None;
    };
    let message = "the app can't open what it has kept in this folder";
    Some(Refusal::new(format!("cant_open_{}", code(why)), message))
}

fn app(phone: &Phone) -> Option<&AppFacts> {
    phone.pages.app.as_ref()
}

fn opens(phone: &Phone) -> Option<End> {
    if let Some(why) = app(phone).and_then(|app| cant_open(&app.stage)) {
        return Some(Err(why));
    }
    let stands = phone.stands()?;
    Some(Ok(json!({
        "standing": code(&stands),
        "computers": phone.computers,
        "public_key": phone.public_key(),
        "page": page(&phone.pages, &PageName::App),
    })))
}

fn waits(phone: &mut Phone, wait: &Wait) -> Option<End> {
    if let PageName::Chat { fonso, .. } = wait.until.page() {
        phone.goes_back_to_the_chat(&fonso);
        if !phone.is_in_a_chat() {
            return None;
        }
    }
    if !wait.until.holds(&phone.pages) {
        return None;
    }
    Some(Ok(json!({"page": page(&phone.pages, &wait.page)})))
}

impl Joining {
    fn goes_on(&mut self, phone: &mut Phone, id: u64) -> Option<End> {
        if let Some(why) = app(phone).and_then(|app| cant_open(&app.stage)) {
            return Some(Err(why));
        }
        let stands = phone.stands()?;
        match self {
            Self::New(join) => match stands {
                PhoneStands::Ready | PhoneStands::NoComputer => {
                    let message = "the phone belongs to an account already";
                    Some(Err(Refusal::new("already_joined", message)))
                }
                // The library has a request that waits, and never makes a second one.
                PhoneStands::Waiting => {
                    *self = Self::signs_in(true);
                    self.goes_on(phone, id)
                }
                PhoneStands::New => match begins(phone, join) {
                    Ok(was_listed) => {
                        *self = Self::Opens(was_listed);
                        None
                    }
                    Err(why) => Some(Err(why)),
                },
            },
            Self::Opens(was_listed) => {
                *self = Self::signs_in(*was_listed);
                // An interrupted joining may have been finished by the driver just now.
                if let PhoneStands::New = stands {
                    phone.command(Kind::Joining(OnJoining::SignIn(SignInWith::Google)));
                    return None;
                }
                self.goes_on(phone, id)
            }
            Self::SignsIn { was_listed, told } => {
                if let PhoneStands::Ready | PhoneStands::NoComputer = stands {
                    return Some(Ok(json!({"public_key": phone.public_key()})));
                }
                match app(phone)?.joining.as_ref()? {
                    Page::WaitingForApproval { code, .. } if told.as_ref() != Some(code) => {
                        lines::tell(id, json!({"code": code}));
                        *told = Some(code.clone());
                        None
                    }
                    Page::Joining { trouble: Some(trouble) } => {
                        let message = if matches!(trouble, Trouble::AccountKeyUnproven) {
                            "the account's signing key couldn't be proven"
                        } else {
                            "the account's service couldn't be reached"
                        };
                        Some(Err(Refusal::new(trouble_code(trouble), message)))
                    }
                    Page::SignIn {
                        under_way: None,
                        trouble: Some(trouble),
                        ..
                        // These are from before the sign-in, which takes them from the page.
                    } if !matches!(
                        trouble,
                        Trouble::Interrupted | Trouble::Refused(No::Unconfirmed)
                    ) =>
                    {
                        let code = match trouble {
                            // The account service isn't asked here, so the only answer without sense is a token without sense.
                            Trouble::NoConnection => "bad_token".to_owned(),
                            trouble => trouble_code(trouble),
                        };
                        // These two say by themselves that the phone isn't on the list, and `Phone` has noted it. After any other
                        // refusal it's as before.
                        let is_certain = matches!(
                            trouble,
                            Trouble::Refused(No::Declined | No::AccountDeleted | No::DeviceRemoved)
                        );
                        if let (Trouble::Refused(_), false) = (trouble, is_certain) {
                            let was_listed = *was_listed;
                            phone.is_listed(was_listed);
                        }
                        let message = "the account doesn't take this phone, or the token isn't one";
                        Some(Err(Refusal::new(code, message)))
                    }
                    _ => None,
                }
            }
        }
    }

    fn signs_in(was_listed: bool) -> Self {
        Self::SignsIn {
            was_listed,
            told: None,
        }
    }
}

/// Notes the phone's name and its service, and opens a new core with them and the pass. Says whether the phone may have been on the
/// account's list before.
fn begins(phone: &mut Phone, join: &Join) -> Result<bool, Refusal> {
    let kept = phone.kept.as_mut().ok_or_else(not_open)?;
    let was_listed = kept.maybe_listed;
    let before = (kept.control_url.clone(), kept.device_name.clone());
    if let Some(address) = &join.control_url {
        kept.control_url.clone_from(address);
    }
    kept.device_name.clone_from(&join.device_name);
    kept.maybe_listed = true;
    kept.save().map_err(|_| folder_failed())?;
    let pass = Pass {
        account_id: join.account_id.clone(),
        token: join.account_token.clone(),
        context: join.signin_context.clone(),
    };
    let opened = phone.opens(Some(pass));
    if opened.is_err()
        && let Some(kept) = &mut phone.kept
    {
        (kept.control_url, kept.device_name) = before;
        kept.maybe_listed = was_listed;
        kept.save().map_err(|_| folder_failed())?;
    }
    opened.map(|()| was_listed)
}

impl Pairing {
    fn goes_on(&mut self, phone: &mut Phone, id: u64) -> Option<End> {
        phone.stands()?;
        if let Some(why) = not_joined(phone) {
            return Some(Err(why));
        }
        let page = app(phone)?.joining.clone();
        if !self.has_scanned {
            return self.begins(phone, id, page.as_ref());
        }
        match page? {
            Page::Pairing {
                phase: Phase::Words(words),
                ..
            } if !self.has_told => {
                self.has_told = true;
                lines::tell(id, json!({"words": words}));
                None
            }
            Page::Paired { name, proof } => Some(Ok(paired(phone, &name, &proof))),
            Page::PairingEnded { name, why, .. } => {
                phone.command(Kind::Joining(OnJoining::Close));
                let why = Refusal::new(code(&why), "the pairing has ended with nothing");
                Some(Err(why.with("computer", name)))
            }
            _ => None,
        }
    }

    fn begins(&mut self, phone: &mut Phone, id: u64, page: Option<&Page>) -> Option<End> {
        match has_room(phone, id, page, &mut self.has_closed) {
            Ok(true) => {}
            Ok(false) => return None,
            Err(busy) => return Some(Err(busy)),
        }
        phone.tries(std::mem::take(&mut self.addresses));
        phone.command(Kind::Joining(OnJoining::Scanned(self.code.clone())));
        self.has_scanned = true;
        None
    }
}

/// Only one pairing runs at a time, whichever way it began. Closes the page of an earlier one, and says whether there is room now.
fn has_room(
    phone: &mut Phone,
    id: u64,
    page: Option<&Page>,
    has_closed: &mut bool,
) -> Result<bool, Refusal> {
    if phone.pairing.is_some_and(|other| other != id) {
        let message = "another command that pairs hasn't ended yet";
        return Err(Refusal::new("busy", message));
    }
    phone.pairing = Some(id);
    let is_left = matches!(
        page,
        Some(
            Page::Pairing { .. }
                | Page::Paired { .. }
                | Page::PairingEnded { .. }
                | Page::Confirming { .. }
                | Page::ConfirmingEnded { .. }
        )
    );
    // What is left of an earlier one, perhaps from before a start.
    if is_left && !std::mem::replace(has_closed, true) {
        phone.command(Kind::Joining(OnJoining::Close));
    }
    Ok(!is_left)
}

fn not_joined(phone: &Phone) -> Option<Refusal> {
    let is_new = matches!(phone.stands()?, PhoneStands::New | PhoneStands::Waiting);
    is_new.then(|| Refusal::new("not_joined", "the phone doesn't belong to an account"))
}

/// Pairing by comparing a code, or asking again about one whose answer is missing.
struct Comparing {
    computer: String,
    addresses: Vec<String>,
    looks_again: bool,
    has_closed: bool,
    has_begun: bool,
    /// The script has the code.
    has_told: bool,
}

impl Comparing {
    fn goes_on(&mut self, phone: &mut Phone, id: u64) -> Option<End> {
        phone.stands()?;
        if let Some(why) = not_joined(phone) {
            return Some(Err(why));
        }
        let page = app(phone)?.joining.clone();
        if !self.has_begun {
            return self.begins(phone, id, page.as_ref());
        }
        match page? {
            Page::Confirming {
                phase: ConfirmPhase::Compare { code, confirmer },
                ..
            } if !self.has_told => {
                self.has_told = true;
                lines::tell(id, json!({"code": code, "confirmer": confirmer}));
                None
            }
            Page::ConfirmingEnded {
                name,
                why,
                again,
                is_checking: false,
                ..
            } => {
                phone.command(Kind::Joining(OnJoining::Close));
                let refusal = Refusal::new(code(&why), "the pairing has ended without a yes");
                let refusal = refusal.with("computer", name);
                Some(Err(refusal.with("again", code(&again))))
            }
            Page::Paired { name, proof } => Some(Ok(paired(phone, &name, &proof))),
            _ => None,
        }
    }

    fn begins(&mut self, phone: &mut Phone, id: u64, page: Option<&Page>) -> Option<End> {
        let facts = app(phone)?;
        // The list of the account can still be on its way.
        let command = if self.looks_again {
            let mut its = facts.unfinished.iter();
            let its = its.rfind(|its| *its.name == *self.computer)?;
            OnJoining::LookAgain(its.computer.clone())
        } else {
            let mut its = facts.account_computers.as_ref()?.rows.iter();
            let its = its.find(|its| *its.name.name == *self.computer)?;
            OnJoining::Confirm(its.key.clone())
        };
        match has_room(phone, id, page, &mut self.has_closed) {
            Ok(true) => {}
            Ok(false) => return None,
            Err(busy) => return Some(Err(busy)),
        }
        phone.tries(std::mem::take(&mut self.addresses));
        phone.command(Kind::Joining(command));
        self.has_begun = true;
        None
    }
}

fn paired(phone: &mut Phone, name: &str, proof: &Proof) -> Value {
    phone.command(Kind::Joining(OnJoining::Close));
    json!({
        "computer": name,
        "proof_accepted": *proof == Proof::Accepted,
        "proof": proof_code(proof),
    })
}

/// What the person says about the codes. It counts only once the phone shows one, and only for the one that it shows.
fn compares(phone: &mut Phone, confirm: &CompareConfirm) -> Option<End> {
    if phone.pairing != Some(confirm.compare) {
        let message = "no pairing with this number runs";
        return Some(Err(Refusal::new("no_such_pairing", message)));
    }
    let Some(Page::Confirming {
        phase: ConfirmPhase::Compare { code, .. },
        ..
    }) = &app(phone)?.joining
    else {
        return None;
    };
    if confirm.same && *code != confirm.code {
        let message = "the phone shows another code, so a person wouldn't say yes";
        return Some(Err(Refusal::new("other_code", message)));
    }
    let said = OnJoining::Compared {
        code: code.clone(),
        same: confirm.same,
    };
    phone.command(Kind::Joining(said));
    Some(Ok(json!({})))
}

/// Answering the offer of a computer.
struct Offered {
    answer: AnswerOffer,
    is_answered: bool,
}

impl Offered {
    fn goes_on(&mut self, phone: &mut Phone) -> Option<End> {
        phone.stands()?;
        if let Some(why) = not_joined(phone) {
            return Some(Err(why));
        }
        let Some(sheet) = app(phone)?.offer.clone() else {
            // A no closes the sheet, and nothing more is said about it.
            let is_over = self.is_answered && !self.answer.accept;
            return is_over.then(|| Ok(json!({})));
        };
        let ends = |phone: &mut Phone| {
            phone.command(Kind::Joining(OnJoining::CloseOffer(sheet.id)));
            shown::offer(&sheet)
        };
        match sheet.step {
            OfferStep::Asks if !self.is_answered => {
                if let Some(wanted) = &self.answer.computers {
                    let mut wanted: Vec<_> = wanted.iter().map(String::as_str).collect();
                    let mut there: Vec<_> = sheet.computers.iter().map(|its| &*its.name).collect();
                    wanted.sort_unstable();
                    there.sort_unstable();
                    if wanted != there {
                        let message = "the sheet names other computers";
                        let why = Refusal::new("other_computers", message);
                        return Some(Err(why.with("offer", shown::offer(&sheet))));
                    }
                }
                let said = if self.answer.accept {
                    OnJoining::AcceptOffer {
                        offer: sheet.id,
                        computers: (sheet.computers.iter())
                            .map(|its| its.computer.clone())
                            .collect(),
                    }
                } else {
                    OnJoining::CloseOffer(sheet.id)
                };
                phone.command(Kind::Joining(said));
                self.is_answered = true;
                None
            }
            OfferStep::Asks | OfferStep::Pairs => None,
            OfferStep::Over { .. } => Some(Ok(ends(phone))),
            OfferStep::Ended | OfferStep::NothingToPair => {
                let message = "there is nothing on the sheet that could be paired";
                let why = Refusal::new(code(&sheet.step), message);
                Some(Err(why.with("offer", ends(phone))))
            }
        }
    }
}

/// The person's answer to whether their computer has accepted the words. It counts only once the phone asks, and a script that reads
/// the computer's own words can be faster.
fn confirms(phone: &mut Phone, confirm: &PairConfirm) -> Option<End> {
    if phone.pairing != Some(confirm.pair) {
        let message = "no pairing with this number runs";
        return Some(Err(Refusal::new("no_such_pairing", message)));
    }
    let Some(Page::Pairing {
        phase: Phase::DidItAccept,
        ..
    }) = app(phone)?.joining
    else {
        return None;
    };
    phone.command(Kind::Joining(OnJoining::Accepted(confirm.accepted)));
    Some(Ok(json!({})))
}

impl Showing {
    pub fn new(name: PageName) -> Self {
        Self {
            name,
            command: None,
            picked_level: false,
        }
    }

    /// What the core has to be told for this page. `None` while no page names the thing.
    fn finds(&self, phone: &Phone) -> Option<(View, Option<OpenPage>)> {
        Some(match &self.name {
            PageName::App => (View::App, None),
            PageName::Home => (View::Home, None),
            PageName::Bell => (View::Bell, None),
            PageName::Fonso { fonso } => {
                let row = phone.pages.fonso_named(fonso)?;
                (View::Fonso(row.fonso.clone()), None)
            }
            PageName::Question { question } => {
                let question = question.as_str().into();
                let sender = None;
                (
                    View::Question,
                    Some(OpenPage::Question { question, sender }),
                )
            }
            PageName::Approval { approval, computer } => {
                let key = finds_approval(phone, approval, computer.as_deref())?;
                (View::Approval, Some(OpenPage::Approval(key)))
            }
            PageName::Chat { fonso, .. } => {
                let row = phone.pages.fonso_named(fonso)?;
                let page = chat_page(row.fonso.clone());
                (View::Chat, Some(page))
            }
            // They have no page of their own to open, only a call or words in a chat.
            PageName::Step { .. } | PageName::Search { .. } => return None,
        })
    }

    fn goes_on(&mut self, phone: &mut Phone) -> Option<End> {
        if let Err(why) = self.is_there(phone)? {
            return Some(Err(why));
        }
        page(&phone.pages, &self.name).map(Ok)
    }

    /// Opens the page if it isn't shown yet. `Some` when something of it is there.
    pub fn is_there(&mut self, phone: &mut Phone) -> Option<Result<(), Refusal>> {
        if let Some(why) = self.command.and_then(|its| phone.was_refused(its)) {
            return Some(Err(Refusal::new(why, "the app doesn't open this page")));
        }
        match &self.name {
            PageName::Step { fonso, words } => {
                return Some(phone.shows_over(View::Step, fonso, *words));
            }
            PageName::Search { fonso, words } => {
                return Some(phone.shows_over(View::Search, fonso, *words));
            }
            PageName::Chat { fonso, .. } if self.command.is_none() => {
                phone.uncovers_the_chat(fonso);
            }
            _ => {}
        }
        if self.command.is_none() {
            let (view, open) = self.finds(phone)?;
            if phone.is_shown(&view, open.as_ref()) {
                self.command = Some(0);
            } else {
                // What was there of an earlier opening isn't this page.
                match view {
                    View::Fonso(_) => phone.pages.fonso = None,
                    View::Question => phone.pages.question = None,
                    View::Approval => phone.pages.approval = None,
                    _ => {}
                }
                self.command = Some(phone.looks_at(view, open));
            }
            if let (PageName::Chat { words, .. }, Some(chat)) = (&self.name, &mut phone.pages.chat)
            {
                chat.words = words.or(chat.words);
            }
        }
        let is_there = match &self.name {
            // A long chat isn't made into text only to see that it's there.
            PageName::Chat { fonso, level, .. } => {
                let chat = phone.pages.chat_of(fonso)?;
                if let Some(level) = *level {
                    if !self.picked_level {
                        let number = chat.number?;
                        self.picked_level = true;
                        phone.command(Kind::OnPage(number, PageInput::Chat(OnChat::Shows(level))));
                        return None;
                    }
                    chat.facts.level == level
                } else {
                    true
                }
            }
            name => page(&phone.pages, name).is_some(),
        };
        is_there.then_some(Ok(()))
    }
}

fn finds_approval(phone: &Phone, id: &str, computer: Option<&str>) -> Option<ApprovalKey> {
    let (rows, _) = phone.pages.bell.as_ref()?;
    rows.iter().find_map(|row| {
        let NeedsKey::Approval(key) = &row.key else {
            return None;
        };
        let name = row.computer_name.as_ref().map(|its| &*its.name);
        let is_it = key.id.as_str() == id && computer.is_none_or(|its| name == Some(its));
        is_it.then(|| key.clone())
    })
}

impl Drawing {
    /// The notes know a document by the Fonso or the question that it belongs to, and from that the core finds its computer.
    fn finds(&self, phone: &Phone) -> Option<Document> {
        Some(match self.of.clone() {
            WebPageOf::File { fonso, path } => Document::File {
                fonso: phone.pages.fonso_named(&fonso)?.fonso.clone(),
                path,
            },
            WebPageOf::Attachment { question, artifact } => Document::Attachment {
                question: question.into(),
                artifact,
            },
        })
    }

    fn goes_on(&mut self, phone: &mut Phone) -> Option<End> {
        if let Some(why) = self.command.and_then(|its| phone.was_refused(its)) {
            return Some(Err(Refusal::new(why, "the app doesn't open this document")));
        }
        if self.command.is_none() {
            let open = OpenPage::Document(OpenDocument::Noted(self.finds(phone)?));
            phone.pages.document = None;
            self.command = Some(phone.looks_at(View::Document, Some(open)));
        }
        let document = phone.pages.document.as_ref()?;
        let number = document.number;
        if let DocumentState::Failed { trouble, .. } = &document.page.state {
            let message = "the document isn't to be had";
            return Some(Err(Refusal::new(code(trouble), message)));
        }
        let Some(web) = &document.page.web else {
            let is_there = matches!(document.page.state, DocumentState::Ready { .. });
            let message = "this document is no page of the web";
            return is_there.then(|| Err(Refusal::new("no_page", message)));
        };
        if !self.is_wanted {
            self.is_wanted = true;
            let wants = PageInput::Document(OnDocument::ShowWeb);
            phone.command(Kind::OnPage(number, wants));
            return None;
        }
        match &web.state {
            WebState::NotAsked | WebState::Preparing => None,
            WebState::There(web) => Some(Ok(web_page(web))),
            WebState::Refused(why) => {
                let message = "this page can't be shown";
                Some(Err(Refusal::new(code(why), message)))
            }
            WebState::Failed(trouble) => {
                let message = "the page couldn't be prepared this time";
                Some(Err(Refusal::new(code(trouble), message)))
            }
        }
    }
}

/// Asks once for a file of the open page, by the path of its address.
fn gets(phone: &mut Phone, id: u64, file: &FileOfPage, is_asked: &mut bool) -> Option<End> {
    if !std::mem::replace(is_asked, true) {
        let document = phone.pages.document.as_ref();
        let shown = document.and_then(|document| match &document.page.web.as_ref()?.state {
            WebState::There(web) => Some((document.number, web.files.number_of(&file.path))),
            _ => None,
        });
        let Some((page, number)) = shown else {
            let message = "no page is there; \"web_page\" brings it";
            return Some(Err(Refusal::new("not_shown", message)));
        };
        let Some(number) = number else {
            let message = "the page has no such file";
            return Some(Err(Refusal::new("not_in_the_page", message)));
        };
        phone.asks_for_a_page_file(id, page, number);
    }
    Some(match phone.take_what_came(id)? {
        Came::PageFile(Some(path)) => Ok(json!({ "file": path.to_string_lossy() })),
        _ => Err(Refusal::new("not_to_be_had", "the file doesn't come")),
    })
}

fn did_not(why: String) -> Option<End> {
    Some(Err(Refusal::new(why, "it wasn't done")))
}

/// Whether this version of a page has been there long enough to be tapped. If not, the command wakes up when it has.
fn has_seen(seen: &mut Seen, version: u64, now: Instant, at: &mut Option<Instant>) -> bool {
    let since = match *seen {
        Some((its, since)) if its == version => since,
        _ => now,
    };
    *seen = Some((version, since));
    let is_long = now >= since + SEEN;
    if !is_long {
        *at = Some(since + SEEN);
    }
    is_long
}

/// Brings photos to a field of the open question. What stands there from an earlier run goes, because an answer takes along
/// everything that stands beside it.
fn brings_photos(
    attaching: &mut Option<Attaching>,
    phone: &mut Phone,
    id: u64,
    (card, of): (&phone_question::Page, PhotosOf),
    paths: &mut Vec<String>,
) -> Option<Result<(), Refusal>> {
    let attaching = attaching.get_or_insert_with(|| {
        let there = match of {
            PhotosOf::Answer => &card.answer_photos,
            PhotosOf::Back => &card.back_photos,
        };
        let there = there.iter().flat_map(|its: &Photos| &its.photos);
        let there = there.map(|photo| FileId::new(&*photo.id)).collect();
        let field = FileField::Question(card.question.clone(), of);
        Attaching::new(field, None, std::mem::take(paths), there)
    });
    attaching.goes_on(phone, id)
}

impl AskingBack {
    fn goes_on(
        &mut self,
        phone: &mut Phone,
        id: u64,
        now: Instant,
        at: &mut Option<Instant>,
    ) -> Option<End> {
        if let Err(why) = self.shows.is_there(phone)? {
            return Some(Err(why));
        }
        let (opening, card) = phone.pages.question.clone()?;
        let have_reached =
            |entry: &&Entry| entry.who == Speaker::Person && entry.way != Some(Way::OnItsWay);
        let reached = card.thread.iter().filter(have_reached).count();
        if let Some((version, before)) = self.is_sent {
            if reached > before {
                return Some(Ok(json!({})));
            }
            return match &card.notice {
                Some(Notice::NotDone(What::AskBack, why)) if card.number != version => {
                    did_not(why_code(why))
                }
                _ => None,
            };
        }
        match &card.state {
            State::Looking | State::Away { .. } | State::Sending | State::Unsure => return None,
            State::Gone { .. } => return did_not("gone".to_owned()),
            State::Settled(settled) => {
                let message = "it had ended before the question back";
                let why = Refusal::new("already_settled", message);
                return Some(Err(why.with("was", question_end(settled))));
            }
            State::Open => {}
        }
        let Some(back) = &card.back else {
            return did_not("not_offered".to_owned());
        };
        let photos = (&card, PhotosOf::Back);
        if let Err(why) = brings_photos(&mut self.attaching, phone, id, photos, &mut self.photos)? {
            return Some(Err(why));
        }
        if !self.is_filled {
            self.is_filled = true;
            let typed = OnQuestion::Typed {
                field: Field::Back,
                number: back.number,
                text: self.text.clone(),
            };
            phone.command(Kind::OnPage(opening, PageInput::Question(typed)));
            return None;
        }
        if has_seen(&mut self.seen, card.number, now, at)
            && *back.text == *self.text
            && card.can.ask_back.is_ok()
        {
            let tap = OnQuestion::AskBack { page: card.number };
            phone.command(Kind::OnPage(opening, PageInput::Question(tap)));
            self.is_sent = Some((card.number, reached));
        }
        None
    }
}

fn why_code(why: &Why) -> String {
    match why {
        Why::Refused(code) => code.clone(),
        why => code(why),
    }
}

impl Settling {
    fn goes_on(
        &mut self,
        phone: &mut Phone,
        id: u64,
        now: Instant,
        at: &mut Option<Instant>,
    ) -> Option<End> {
        if let Err(why) = self.shows.is_there(phone)? {
            return Some(Err(why));
        }
        match self.shows.name {
            PageName::Question { .. } => self.on_a_question(phone, id, now, at),
            _ => self.on_an_approval(phone, now, at),
        }
    }

    fn on_a_question(
        &mut self,
        phone: &mut Phone,
        id: u64,
        now: Instant,
        at: &mut Option<Instant>,
    ) -> Option<End> {
        let (opening, card) = phone.pages.question.clone()?;
        match &card.state {
            State::Looking | State::Away { .. } | State::Sending | State::Unsure => return None,
            State::Gone { .. } => return did_not("gone".to_owned()),
            State::Settled(settled) => {
                let end = question_end(settled);
                return Some(self.has_ended(end));
            }
            State::Open => {}
        }
        if self.is_sent {
            match &card.notice {
                Some(Notice::NotDone(_, why)) => return did_not(why_code(why)),
                Some(its @ (Notice::Updated | Notice::FormChanged)) => return did_not(code(its)),
                _ => return None,
            }
        }
        if let Some(answer) = &mut self.answer {
            let photos = (&card, PhotosOf::Answer);
            let paths = &mut answer.photos;
            if let Err(why) = brings_photos(&mut self.photos, phone, id, photos, paths)? {
                return Some(Err(why));
            }
        }
        let is_seen = has_seen(&mut self.seen, card.number, now, at);
        let mut does = |input| {
            phone.command(Kind::OnPage(opening, PageInput::Question(input)));
        };
        let Some(answer) = &self.answer else {
            let is_armed = card.armed == Some(Armed::Dismiss);
            if is_seen && self.taps_again(card.number) && (is_armed || card.can.dismiss.is_ok()) {
                does(OnQuestion::Dismiss { page: card.number });
                self.tapped = Some((card.number, None));
                self.is_sent = is_armed;
            }
            return None;
        };
        if !self.is_filled {
            match card.answering.as_ref()? {
                // A yes to a hire needs the names that only the app's own page asks for.
                Answering::Cannot(_) | Answering::Proposal { .. } => {
                    return did_not("cannot_answer".to_owned());
                }
                Answering::Plain { options, words } => match (&answer.option, &answer.text) {
                    (Some(option), None) => {
                        if !options.iter().any(|its| *its.label == **option) {
                            return did_not("no_such_option".to_owned());
                        }
                        does(OnQuestion::Chose {
                            question: None,
                            option: option.clone(),
                        });
                    }
                    (None, Some(text)) => does(OnQuestion::Typed {
                        field: Field::Words,
                        number: words.number,
                        text: text.clone(),
                    }),
                    _ => return did_not("bad_request".to_owned()),
                },
                // It goes as the Fonso recommends it.
                Answering::Form { .. } => {
                    if answer.option.is_some() || answer.text.is_some() {
                        return did_not("bad_request".to_owned());
                    }
                }
            }
            self.is_filled = true;
            return None;
        }
        let is_armed = card.armed == Some(Armed::Answer);
        if is_seen && self.taps_again(card.number) && (is_armed || card.can.send.is_ok()) {
            does(OnQuestion::Send { page: card.number });
            self.tapped = Some((card.number, None));
            self.is_sent = is_armed;
        }
        None
    }

    /// Whether this version wasn't tapped yet.
    fn taps_again(&self, version: u64) -> bool {
        self.tapped.as_ref().is_none_or(|(its, _)| *its != version)
    }

    fn has_ended(&self, end: Value) -> End {
        if self.is_sent {
            return Ok(end);
        }
        let why = Refusal::new("already_settled", "it had ended before the answer");
        Err(why.with("was", end))
    }

    fn on_an_approval(
        &mut self,
        phone: &mut Phone,
        now: Instant,
        at: &mut Option<Instant>,
    ) -> Option<End> {
        let (opening, card) = phone.pages.approval.clone()?;
        if self
            .answer
            .as_ref()
            .is_some_and(|its| !its.photos.is_empty())
        {
            return did_not("bad_request".to_owned());
        }
        match &card.state {
            // The computer doesn't let this phone read the card. On a card that is open, the same line is about an earlier yes,
            // and a no can still go: it needs no proof of the phone.
            CardState::Away if card.line == Some(Line::PhoneNotAccepted) => {
                return did_not("phone_not_accepted".to_owned());
            }
            CardState::Looking
            | CardState::Away
            | CardState::Checking { .. }
            | CardState::Sending { .. }
            | CardState::Signing { .. }
            | CardState::GivesWay
            | CardState::AtTheVault(_)
            | CardState::Unsure
            | CardState::Over => return None,
            CardState::Settled(settled) => return Some(self.has_ended(approval_end(settled))),
            CardState::NotKnown => return did_not("not_known".to_owned()),
            CardState::Unreadable => return did_not("unreadable".to_owned()),
            CardState::HasItsOwnPage => return did_not("has_its_own_page".to_owned()),
            CardState::Gone(why) => return did_not(code(why)),
            CardState::Open { without: Some(why) } => return did_not(code(why)),
            CardState::Open { without: None } => {}
        }
        if self.is_sent {
            // It's open again, and the line says why. The one from before the tap says nothing about it.
            let is_new = (self.tapped.as_ref())
                .is_some_and(|(version, line)| *version != card.version.0 || *line != card.line);
            return card
                .line
                .filter(|_| is_new)
                .and_then(|line| did_not(code(&line)));
        }
        let offer = match &self.answer {
            Some(answer) => {
                let named = answer.option.as_deref();
                let is_it = |its: &&phone_approval::Offer| {
                    named == Some(&*its.id) || named == Some(&*its.label.text)
                };
                card.options.iter().find(is_it)
            }
            None => card.options.iter().find(|its| !its.allows),
        };
        let Some(offer) = offer else {
            // Without its text a card offers no yes at all.
            let word = match card.text.as_ref().map(|text| text.is) {
                Some(TextIs::Failed | TextIs::NotOnThisPhone) => "text_not_opened",
                _ => "no_such_option",
            };
            return did_not(word.to_owned());
        };
        if offer.allows
            && let Some(text) = &card.text
        {
            match text.is {
                TextIs::Opening => return None,
                // It has come, and a person would have scrolled through it by now. Nothing of it is told.
                TextIs::Here {
                    text,
                    was_read: false,
                } => {
                    let has_come = phone.pages.text.as_ref();
                    if self.read != Some(text) && has_come.is_some_and(|its| its.number == text) {
                        self.read = Some(text);
                        let input = PageInput::Approval(OnApproval::TextWasRead(text));
                        phone.command(Kind::OnPage(opening, input));
                    }
                    return None;
                }
                _ => {}
            }
        }
        if !offer.is_ready {
            return did_not("not_ready".to_owned());
        }
        // The version names what can be tapped, and the first of two taps makes a new one.
        if has_seen(&mut self.seen, card.version.0, now, at) && self.taps_again(card.version.0) {
            let tap = Tap {
                version: card.version,
                choices: card.choices,
                option: offer.id.clone(),
            };
            let input = PageInput::Approval(OnApproval::Tap(tap));
            phone.command(Kind::OnPage(opening, input));
            self.tapped = Some((card.version.0, card.line.clone()));
            self.is_sent = !offer.takes_two_taps || offer.is_armed;
        }
        None
    }
}

/// The phone may still be on the account's list, and everything on it is as before.
fn not_confirmed(phone: &mut Phone) -> Refusal {
    let leaving = app(phone).and_then(|app| app.leaving.clone());
    let word = match leaving.as_ref().map(|its| &its.step) {
        Some(LeavingStep::Refused(word)) => Some(word.clone()),
        _ => None,
    };
    if leaving.is_some() {
        phone.command(Kind::Leave(OnLeaving::Keep));
    }
    unconfirmed(phone, word.as_deref(), None)
}

fn unconfirmed(phone: &Phone, word: Option<&str>, reason: Option<&str>) -> Refusal {
    let message = "nobody has confirmed that the phone is off the account's list; try again, or remove this key there";
    let why = Refusal::new("not_confirmed", message);
    why.with("public_key", phone.public_key())
        .with("service_says", word)
        .with("reason", reason)
}

impl Leaving {
    fn goes_on(
        &mut self,
        phone: &mut Phone,
        now: Instant,
        at: &mut Option<Instant>,
    ) -> Option<End> {
        let facts = app(phone)?.clone();
        if let Some(why) = cant_open(&facts.stage) {
            if self.press.is_some() {
                phone.command(Kind::Leave(OnLeaving::Keep));
            }
            return Some(Err(why));
        }
        phone.stands()?;
        phone.comes_to_the_front();
        let step = facts.leaving.as_ref().map(|its| &its.step);
        if matches!(facts.stage, Stage::NoComputer | Stage::Ready) {
            if let Some((review, command)) = self.press {
                let refused = phone
                    .take_end(command)
                    .is_some_and(|end| end != Ended::Done);
                if refused
                    || (!matches!(step, Some(LeavingStep::UnderWay))
                        && !matches!(step, Some(LeavingStep::Reviewed { review: n, .. }) if *n == review))
                {
                    phone.command(Kind::Leave(OnLeaving::Keep));
                    let word = match step {
                        Some(LeavingStep::Refused(word)) => Some(word.as_str()),
                        _ => None,
                    };
                    let reason = match step {
                        Some(LeavingStep::Checking | LeavingStep::Reviewed { .. }) => {
                            Some("review_changed")
                        }
                        None => Some("review_closed"),
                        _ => None,
                    };
                    return Some(Err(unconfirmed(phone, word, reason)));
                }
                return None;
            }
            if let Some(LeavingStep::Reviewed { review, warned }) = step {
                if *warned {
                    phone.command(Kind::Leave(OnLeaving::Keep));
                    let why = Refusal::new(
                        "last_approver",
                        "removing this phone would leave no device that can approve a new one",
                    );
                    return Some(Err(why.with("public_key", phone.public_key())));
                }
                self.press = Some((*review, phone.asks(None, Kind::RemovePhone(*review))));
                return None;
            }
        }
        // Opening and refreshing can be retried, but only before a removal press.
        let mut does = |kind: Kind, pause: Duration| {
            if at.is_none() {
                phone.command(kind);
                *at = Some(now + pause);
            }
        };
        match facts.stage {
            Stage::NoComputer | Stage::Ready => {
                match facts.leaving.map(|its| its.step) {
                    None => does(Kind::Leave(OnLeaving::Ask), STEP_AGAIN),
                    Some(LeavingStep::NotConfirmed | LeavingStep::Refused(_)) => {
                        does(Kind::Leave(OnLeaving::Yes), LEAVE_AGAIN);
                    }
                    _ => {}
                }
                return None;
            }
            Stage::Starting | Stage::CantOpen { .. } => return None,
            Stage::SignedOut => {}
        }
        match facts.joining? {
            Page::WaitingForApproval {
                stopping: Stopping::UnderWay,
                ..
            }
            | Page::Joining { trouble: None }
            | Page::SignIn {
                under_way: Some(_), ..
            } => None,
            Page::WaitingForApproval { stopping, .. } => {
                let pause = match stopping {
                    // The second one goes on by itself: once it has joined, it can leave.
                    Stopping::Failed | Stopping::AlreadyIn => LEAVE_AGAIN,
                    _ => STEP_AGAIN,
                };
                does(Kind::Joining(OnJoining::StopWaiting), pause);
                self.has_stopped = true;
                None
            }
            // It has the token still. If the phone joins now, it can leave.
            Page::Joining { trouble: Some(_) } => {
                does(Kind::Joining(OnJoining::TryAgain), STEP_AGAIN);
                None
            }
            Page::SignIn { trouble, .. } => {
                let is_withdrawn = self.has_stopped && trouble.is_none();
                if is_withdrawn || phone.has_never_asked() {
                    phone.is_listed(false);
                }
                let maybe_listed = phone.kept.as_ref().is_some_and(|its| its.maybe_listed);
                if !maybe_listed {
                    return Some(Ok(json!({})));
                }
                let message = "a \"join\" or its withdrawal got no answer, so this key may be on the account's list; join again with a new token and leave then, or remove the key there";
                let why = Refusal::new("maybe_listed", message);
                Some(Err(why.with("public_key", phone.public_key())))
            }
            _ => None,
        }
    }
}
