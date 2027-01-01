//! The one call that is being made or runs.
//!
//! This is the way that both kinds of calls have in common: Android, the permission, the engine, the line of the end, the token, the
//! sound, the camera and the end. What a call with Google's voices has beyond that is in [`Google`], from the answer to the token on.

use std::collections::BTreeSet;

use crate::camera::Camera;
use crate::errand::Errand;
use crate::events::{
    Action, Answer, AskId, CallNumber, CameraId, CameraTrouble, CloseId, ComputerId, EndLine, How,
    Kind, Message, Millis, Notice, Outcome, PostId, Request, SayId, Sdp, Side, WatchId,
};
use crate::gate::Gate;
use crate::google::{Attached, Google, News};
use crate::limits::{
    ANDROID, ATTACHING, HOLD, JOINING, LONGEST, PREPARING, SEND, SILENCE, SOON, STORING, TOKEN,
    TOKEN_TRIES, TOKEN_TRY,
};
use crate::owed::Owed;
use crate::page::{CameraPage, Doing, Failure, Page, State, Why};
use crate::permission::{GiveBack, Permission};
use crate::provider::{self, Heard};
use crate::turn::Turn;
use crate::watch::Watch;
use crate::wire::{self, Engine, Refusal, Watched};
use crate::words::Words;

/// How far it is. Each step has a moment at which it's given up.
#[derive(Clone, Copy, Debug)]
enum Phase {
    /// Only the route is asked for. Nothing else begins before it's known to whom the voice would go.
    Routing {
        until: Millis,
        /// The person hasn't agreed to any provider yet, so the notice comes in any case, and until then there's no call that could end.
        only_asks: bool,
    },
    /// The notice about this provider waits for the person.
    Consent,
    /// Android gets ready, and the person may have to allow the microphone.
    Android {
        until: Millis,
    },
    /// The permission, the engine and the phone's offer are on their way, all at once.
    Preparing {
        until: Millis,
    },
    /// The line of the end is being written.
    Storing {
        until: Millis,
    },
    /// The computer asks the provider.
    Asking {
        until: Millis,
    },
    /// The connection to the provider goes up.
    Joining {
        until: Millis,
    },
    /// Google is there, and the computer has to note it before the call counts.
    Attaching {
        until: Millis,
    },
    Running {
        since: Millis,
    },
}

/// Whether Android has given the sound to this call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sound {
    NotYet,
    Ours,
    OnHold { since: Millis },
}

#[derive(Debug)]
pub(crate) struct Call {
    pub number: CallNumber,
    pub computer: ComputerId,
    fonso: String,
    language: Option<crate::Language>,
    /// The number, as the computer gets it.
    id: String,
    phase: Phase,
    permission: Permission,
    selecting: Errand,
    route_retries: u8,
    select_at: Option<Millis>,
    engine: Option<Engine>,
    /// The choice can expire while Android asks about the microphone.
    route_until: Option<Millis>,
    /// To whom the person's voice may go, by the names that the notice has shown.
    agreed: BTreeSet<String>,
    /// The person has left the page, so a notice would come out of nowhere.
    may_not_ask: bool,
    /// Android has been asked to prepare it. From then on it can't go away without its end.
    was_prepared: bool,
    /// The provider of a choice that the computer itself has contradicted, while it chooses once more.
    contradicted: Option<String>,
    /// The kind of call that the token is asked for.
    kind: Kind,
    /// The computer has named the right kind after the token was asked for with the wrong one. That helps once.
    has_changed_kind: bool,
    /// Whether the computer has what Google's voices need. `None` until its list is known.
    carries_google: Option<bool>,
    /// How far the computer's clock is ahead of the phone's steady one.
    ahead: Option<Millis>,
    /// What only a call with Google's voices has, from the first pass on.
    google: Option<Google>,
    offer: Option<Sdp>,
    /// When its line was given to the storage, by the time of day.
    line: Option<Millis>,
    token: Errand,
    tries: u32,
    /// A request for the token may have reached the computer. No later try can take that back.
    may_have_begun: bool,
    watch: Watch,
    sound: Sound,
    is_muted: bool,
    camera: Camera,
    words: Words,
    doing: Option<Doing>,
    /// Set only when an answer from Voice and Media is ending this call.
    causes: Option<phone_causes::Reasons>,
    /// When the minute without a word began.
    quiet_since: Millis,
}

/// What a call leaves behind.
pub(crate) struct Rest {
    pub page: Page,
    pub owed: Option<Owed>,
    pub leaving: Option<Leaving>,
    pub give_back: Option<GiveBack>,
}

/// A call with Google's voices that is over, and only Google's last count is still awaited. Nothing is heard or seen any more.
#[derive(Debug)]
pub(crate) struct Leaving {
    pub number: CallNumber,
    pub computer: ComputerId,
    google: Google,
    /// When its line was written. `None` when nobody has to hear of its end any more.
    pub line: Option<Millis>,
    pub until: Millis,
}

impl Leaving {
    /// Says whether Google is done.
    pub fn hears(&mut self, message: &Message, turn: &mut Turn) -> bool {
        self.google.hears_last(message, turn)
    }

    /// The channel has still taken something that the voice was to speak.
    pub fn told(&mut self, say: SayId, turn: &Turn) {
        self.google.told(say, turn);
    }

    /// Closes the connection. What is left is the end that the computer has to hear.
    pub fn ends(self, turn: &mut Turn) -> Option<Owed> {
        turn.act(Action::HangUp(self.number));
        let since = self.line?;
        let last = self.google.into_reports(turn);
        let (number, computer) = (self.number, self.computer);
        Some(Owed::with_google(number, computer, last, since, turn))
    }
}

/// What the machine knows about the computer of a call.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Known {
    pub carries_google: Option<bool>,
    pub ahead: Option<Millis>,
}

impl Call {
    pub fn new(
        number: CallNumber,
        computer: ComputerId,
        fonso: String,
        language: Option<crate::Language>,
        agreed: BTreeSet<String>,
        known: Known,
        turn: &Turn,
    ) -> Self {
        let phase = Phase::Routing {
            until: turn.after(PREPARING),
            only_asks: agreed.is_empty(),
        };
        Self {
            number,
            computer,
            fonso,
            language,
            id: number.id(),
            phase,
            permission: Permission::default(),
            selecting: Errand::default(),
            route_retries: 0,
            select_at: None,
            engine: None,
            route_until: None,
            agreed,
            may_not_ask: false,
            was_prepared: false,
            contradicted: None,
            kind: Kind::OpenAi,
            has_changed_kind: false,
            carries_google: known.carries_google,
            ahead: known.ahead,
            google: None,
            offer: None,
            line: None,
            token: Errand::default(),
            tries: 0,
            may_have_begun: false,
            watch: Watch::default(),
            sound: Sound::NotYet,
            is_muted: false,
            camera: Camera::new(),
            words: Words::default(),
            doing: None,
            quiet_since: Millis::MIN,
            causes: None,
        }
    }

    /// Android doesn't have it, or not any more.
    pub fn is_routing(&self) -> bool {
        matches!(self.phase, Phase::Routing { .. } | Phase::Consent)
    }

    /// Whoever takes it back leaves nothing behind: no computer and no part of Android knows it.
    pub fn is_without_a_trace(&self) -> bool {
        !self.was_prepared
    }

    /// The person hasn't agreed to anything about it yet, or not to the choice of now. So it ends with whatever it stands on.
    pub fn is_selecting(&self) -> bool {
        let only_asks = matches!(
            self.phase,
            Phase::Routing {
                only_asks: true,
                ..
            }
        );
        only_asks || matches!(self.phase, Phase::Consent)
    }

    /// The notice that stands on the screen.
    pub fn notice(&self) -> Option<Notice> {
        let engine = self.engine.as_ref();
        let engine = engine.filter(|_| matches!(self.phase, Phase::Consent))?;
        Some(Notice {
            call: self.number,
            provider: engine.provider.clone(),
            gets_updates: engine.kinds.iter().any(|kind| kind.gets_updates()),
        })
    }

    /// The person has agreed to the notice. Meanwhile somebody may have set another voice on the computer, and no word of that comes by
    /// itself. So the computer chooses once more, and only a choice for the same provider goes on without a new notice.
    pub fn agrees(&mut self, turn: &Turn) {
        let Some(Notice { provider, .. }) = self.notice() else {
            return;
        };
        self.agreed.insert(provider);
        self.may_not_ask = false;
        self.chooses_again();
        self.phase = Phase::Routing {
            until: turn.after(PREPARING),
            only_asks: false,
        };
    }

    fn chooses_again(&mut self) {
        self.engine = None;
        self.route_retries = 0;
        self.tries = 0;
    }

    /// Everything that Android has for this call goes, because the person may take any time for the notice. Agreeing prepares it anew.
    fn goes_back_to_the_notice(&mut self, turn: &mut Turn) {
        turn.act(Action::HangUp(self.number));
        self.offer = None;
        self.sound = Sound::NotYet;
        self.route_until = None;
        self.phase = Phase::Consent;
    }

    pub fn asks_no_more(&mut self) {
        self.may_not_ask = true;
    }

    fn prepares_android(&mut self, turn: &mut Turn) {
        let now = turn.now.steady;
        let engine = self.engine.as_ref();
        // By the computer's own clock. When nobody knows how that stands, or by it the choice was over before it came, the choice
        // counts for no longer than an ordinary preparation. A new one costs only a question.
        let expires = engine.and_then(|it| it.expires_at).zip(self.ahead);
        let until = expires.map(|(expiry, ahead)| expiry.saturating_sub(ahead));
        let until = until.filter(|until| *until > now);
        self.route_until = Some(until.unwrap_or_else(|| turn.after(PREPARING)));
        self.was_prepared = true;
        self.phase = Phase::Android {
            until: turn.after(ANDROID),
        };
        turn.act(Action::Prepare(self.number));
    }

    pub fn forgets_selection(&mut self, turn: &mut Turn) {
        if let Some(ask) = self.selecting.give_up() {
            turn.act(Action::Forget(ask));
        }
    }

    fn is_running(&self) -> bool {
        matches!(self.phase, Phase::Running { .. })
    }

    pub fn awaits_route_retry(&self) -> bool {
        self.route_retries > 0 && self.engine.is_none()
    }

    fn is_on_hold(&self) -> bool {
        matches!(self.sound, Sound::OnHold { .. })
    }

    /// Whether the provider can be heard now. A call with Google's voices can be without a connection for a while.
    fn is_connected(&self) -> bool {
        self.google.as_ref().is_none_or(Google::stands)
    }

    /// The end of everything that allows sound and pictures.
    fn until(&self) -> Millis {
        let pass = self.google.as_ref().map(Google::until);
        self.permission.until().min(pass.unwrap_or(Millis::MAX))
    }

    // ---- Android ----

    pub fn ready(&mut self, turn: &mut Turn) {
        if let Phase::Android { .. } = self.phase {
            self.phase = Phase::Preparing {
                until: turn.after(PREPARING),
            };
            // The computer can still name another kind, so each call begins with an offer of this one.
            turn.act(Action::MakeOffer(self.number, Kind::OpenAi));
        }
    }

    pub fn offered(&mut self, offer: Option<Sdp>, turn: &mut Turn) -> Option<Why> {
        if let Some(google) = &mut self.google {
            return google.offered(offer, turn).err().map(|_| self.lost());
        }
        let is_early = matches!(
            self.phase,
            Phase::Preparing { .. } | Phase::Storing { .. } | Phase::Asking { .. }
        );
        if !is_early || self.offer.is_some() {
            return None;
        }
        // A phone that can't make this one can't make one for Google either. Android has ended the call by then.
        self.offer = offer.filter(wire::is_an_offer);
        self.offer.is_none().then_some(Why::CouldNotStart)
    }

    /// The old connection is really closed.
    pub fn closed(&mut self, number: CloseId) {
        if let Some(google) = &mut self.google {
            google.closed(number);
        }
    }

    /// Google has answered to an offer, or it hasn't.
    pub fn posted(&mut self, post: PostId, body: Option<&Message>, turn: &mut Turn) -> Option<Why> {
        match self.google.as_mut()?.posted(post, body, turn) {
            Ok(None) => None,
            Ok(Some(takes_a_picture)) => {
                self.camera.offer(takes_a_picture);
                None
            }
            Err(_) => Some(self.lost()),
        }
    }

    pub fn told(&mut self, say: SayId, turn: &Turn) {
        if let Some(google) = &mut self.google {
            google.told(say, turn);
        }
    }

    pub fn active(&mut self, turn: &Turn) {
        if self.is_on_hold() {
            // Whoever comes back from another call gets a whole minute again.
            self.quiet_since = turn.now.steady;
        }
        self.sound = Sound::Ours;
    }

    pub fn on_hold(&mut self, turn: &mut Turn) {
        if !self.is_on_hold() {
            self.sound = Sound::OnHold {
                since: turn.now.steady,
            };
            self.stop_camera(turn);
        }
    }

    /// The connection to the provider is lost. One to Google can be made again, but only for a call that runs.
    pub fn is_lost(&mut self, turn: &mut Turn) -> Option<Why> {
        let is_running = self.is_running();
        if let Some(google) = self.google.as_mut().filter(|_| is_running) {
            return google.is_lost(turn).err().map(|_| Why::ProviderLost);
        }
        let is_unused = self.kind == Kind::Google && self.google.is_none();
        let is_closing = self.google.as_ref().is_some_and(|google| !google.is_made());
        (!is_unused && !is_closing).then(|| self.lost())
    }

    fn lost(&self) -> Why {
        if self.is_running() {
            Why::ProviderLost
        } else {
            Why::CouldNotStart
        }
    }

    // ---- The person ----

    pub fn mute(&mut self, is_muted: bool) {
        self.is_muted = is_muted;
    }

    pub fn resume(&self, turn: &mut Turn) {
        if self.is_running() && self.is_on_hold() {
            turn.act(Action::Activate(self.number));
        }
    }

    pub fn start_camera(&mut self, turn: &mut Turn) {
        if self.is_running() && !self.is_on_hold() && self.is_connected() {
            self.camera.start(self.number, turn);
        }
    }

    pub fn turn_camera(&mut self, turn: &mut Turn) {
        self.camera.turn(self.number, turn);
    }

    pub fn stop_camera(&mut self, turn: &mut Turn) {
        self.camera.stop(self.number, self.permission.until(), turn);
    }

    pub fn camera_runs(&mut self, camera: CameraId, turn: &Turn) {
        self.camera.runs(camera, turn);
    }

    pub fn camera_failed(&mut self, camera: CameraId, trouble: CameraTrouble, turn: &mut Turn) {
        let until = self.permission.until();
        self.camera
            .failed(camera, trouble, self.number, until, turn);
    }

    // ---- The provider ----

    /// The call runs from now on.
    fn begins(&mut self, turn: &mut Turn) {
        let now = turn.now.steady;
        self.phase = Phase::Running { since: now };
        self.quiet_since = now;
        match &mut self.sound {
            // An ordinary phone call has the sound. Asking for it would interrupt that one.
            Sound::OnHold { since } => *since = now,
            _ => turn.act(Action::Activate(self.number)),
        }
    }

    pub fn provider_says(&mut self, message: Message, turn: &mut Turn) -> Option<Why> {
        if let Some(google) = &mut self.google {
            if let Phase::Running { .. } = self.phase {
                let news = google.hears(&message, turn);
                return self.has_news(news, turn);
            }
            if google.hears_early(message, turn) {
                self.phase = Phase::Attaching {
                    until: turn.after(ATTACHING),
                };
            }
            return None;
        }
        self.openai_says(&message, turn)
    }

    fn has_news(&mut self, news: News, turn: &Turn) -> Option<Why> {
        if news.is_word && !self.is_on_hold() {
            self.quiet_since = turn.now.steady;
        }
        news.why
    }

    fn openai_says(&mut self, message: &Message, turn: &mut Turn) -> Option<Why> {
        match (provider::read(message)?, self.phase) {
            (Heard::Started, Phase::Joining { .. }) => self.begins(turn),
            (Heard::Closed, Phase::Joining { .. } | Phase::Running { .. }) => {
                return Some(self.lost());
            }
            (Heard::Words(side, words), Phase::Running { .. }) => {
                self.words.add(side, &words);
                if !self.is_on_hold() {
                    self.quiet_since = turn.now.steady;
                }
            }
            _ => {}
        }
        None
    }

    /// Somebody's sound was loud enough.
    pub fn heard(&mut self, side: Side, turn: &Turn) {
        let counts = self.sound == Sound::Ours && !(side == Side::Person && self.is_muted);
        if self.is_running() && counts {
            self.quiet_since = turn.now.steady;
        }
    }

    // ---- The computer ----

    pub fn session_up(&mut self) {
        self.permission.try_again();
        self.selecting.needs_no_pause();
        self.token.needs_no_pause();
        self.watch.session_up();
        if let Some(google) = &mut self.google {
            google.session_up();
        }
    }

    pub fn clock(&mut self, ahead: Millis) {
        self.ahead = Some(ahead);
        if let Some(google) = &mut self.google {
            google.clock(ahead);
        }
    }

    pub fn carries_google(&mut self, carries: bool) {
        self.carries_google = Some(carries);
    }

    pub fn session_down(&mut self) {
        self.watch.session_down();
    }

    pub fn watched(&mut self, watch: WatchId, message: &Message, turn: &mut Turn) -> Option<Why> {
        if !self.watch.is(watch) {
            return None;
        }
        let said = wire::read_watched(message, &self.id)?;
        self.watch.works();
        match said {
            Watched::LookingUp => self.doing = Some(Doing::LookingUp),
            Watched::PassedOn => self.doing = Some(Doing::PassedOn),
            Watched::Ended(failure) => {
                let Some(failure) = failure else {
                    return Some(Why::ComputerEnded);
                };
                let why = failure.why_ended().unwrap_or(Why::ComputerEnded);
                return Some(self.fails(Failure {
                    why,
                    causes: failure.causes,
                }));
            }
            Watched::Say(id, text) => {
                if let Some(google) = &mut self.google {
                    google.say(id, &text, turn);
                }
            }
            // A watch that is opened again says "started" once more. What the page shows stays.
            Watched::Else => {}
        }
        None
    }

    pub fn watch_ended(&mut self, watch: WatchId, code: Option<&str>, turn: &Turn) -> Option<Why> {
        (self.watch.is(watch) && self.watch.ended(code, turn)).then_some(Why::ComputerForgot)
    }

    /// Takes the end of a question or a change. `None` if it isn't one of this call. Otherwise, why the call is over if it is.
    pub fn ended(&mut self, ask: AskId, outcome: &Outcome, turn: &mut Turn) -> Option<Option<Why>> {
        let granted = (self.permission).ended(ask, outcome, &self.id, &self.fonso, turn);
        if let Some(granted) = granted {
            return Some(granted.err().map(|refusal| self.why_not_granted(&refusal)));
        }
        if self.selecting.ended(ask).is_some() {
            return Some(self.selected(outcome, turn));
        }
        if let Some(sent) = self.token.ended(ask) {
            return Some(self.token_ended(outcome, sent, turn));
        }
        let attached = self.google.as_mut()?.ended(ask, outcome, turn)?;
        Some(self.attached(attached, turn))
    }

    fn attached(&mut self, attached: Attached, turn: &mut Turn) -> Option<Why> {
        match (attached, self.phase) {
            (Attached::Yes, Phase::Attaching { .. }) => {
                self.begins(turn);
                let news = self.google.as_mut()?.begins(turn);
                self.has_news(news, turn)
            }
            (Attached::Never(failure), _) => Some(self.fails(failure)),
            _ => None,
        }
    }

    fn fails(&mut self, failure: Failure) -> Why {
        self.causes = failure.causes;
        failure.why
    }

    fn why_not_granted(&self, refusal: &Refusal) -> Why {
        if self.is_running() {
            refusal.why_ended().unwrap_or(Why::PermissionOver)
        } else {
            refusal.why_not_started()
        }
    }

    fn selected(&mut self, outcome: &Outcome, turn: &mut Turn) -> Option<Why> {
        match outcome {
            Outcome::Ran(Answer::Body(bytes)) => {
                self.engine = wire::read_engine(bytes);
                let Some(engine) = &self.engine else {
                    return Some(Why::NotNow);
                };
                self.kind = *engine.kinds.first()?;
                let has_agreed = self.agreed.contains(&engine.provider);
                let is_the_same = self.contradicted.take().as_ref() == Some(&engine.provider);
                if self.lacks_google() {
                    return Some(Why::ComputerTooOld);
                }
                // The computer names one provider and wants to talk like another. Nobody can say then who would hear the person.
                if is_the_same || (!has_agreed && self.may_not_ask) {
                    return Some(Why::NotThisMoment);
                }
                match (self.phase, has_agreed) {
                    (Phase::Routing { .. }, true) => self.prepares_android(turn),
                    (Phase::Routing { .. }, false) => self.phase = Phase::Consent,
                    // This choice has replaced another one while Android has the call.
                    (_, true) => {}
                    (_, false) => self.goes_back_to_the_notice(turn),
                }
                None
            }
            Outcome::Ran(Answer::Refused { code, detail }) => {
                let routing = detail
                    .as_deref()
                    .and_then(|detail| serde_json::from_slice(detail).ok());
                if let Some(delay) = phone_wire::route_retry_delay(code, routing.as_ref())
                    && self.route_retries < phone_wire::ROUTE_RETRIES
                    && let Phase::Preparing { until } | Phase::Routing { until, .. } =
                        &mut self.phase
                {
                    self.route_retries += 1;
                    self.select_at = Some(turn.after(delay));
                    // The preparation deadline must leave room for the wait and the next answer.
                    *until = (*until).max(turn.after(delay + SEND));
                    return None;
                }
                Some(Refusal::read(code.clone(), detail.as_deref()).why_not_started())
            }
            // Choosing twice does no harm: the choice that nobody uses is forgotten there.
            Outcome::DidNotRun | Outcome::Unknown | Outcome::LeftOut => {
                self.selecting.rests_until(turn.after(SOON));
                None
            }
        }
    }

    fn token_ended(&mut self, outcome: &Outcome, sent: Millis, turn: &mut Turn) -> Option<Why> {
        self.may_have_begun |= *outcome != Outcome::DidNotRun;
        match outcome {
            Outcome::Ran(Answer::Body(bytes)) => {
                // One that can't be read isn't asked for again: the same request would bring the same.
                let is_read = match self.kind {
                    Kind::OpenAi => self.has_an_answer(bytes, turn),
                    Kind::Google => self.has_a_pass(bytes, sent, turn),
                };
                if is_read.is_none() {
                    return Some(Why::CouldNotStart);
                }
                self.offer = None;
                self.phase = Phase::Joining {
                    until: turn.after(JOINING),
                };
            }
            Outcome::Ran(Answer::Refused { code, detail }) => {
                let refusal = Refusal::read(code.clone(), detail.as_deref());
                let other = refusal.kind.filter(|kind| *kind != self.kind);
                if let Some(kind) = other
                    && code == "protocol_unsupported"
                    && !self.has_changed_kind
                {
                    // Nothing has begun there, and the computer has said how it would. So it's asked once more, for the same call.
                    self.has_changed_kind = true;
                    let engine = self.engine.as_ref()?;
                    if engine.kinds.contains(&kind) {
                        self.kind = kind;
                        self.tries = 0;
                        return None;
                    }
                    // This provider doesn't talk like that, so the voice would go to another one than the choice has named. The person
                    // has only agreed to the named one. A new choice says who it is, and it's looked at like the first one.
                    self.contradicted = Some(engine.provider.clone());
                    self.chooses_again();
                    self.phase = Phase::Preparing {
                        until: turn.after(PREPARING),
                    };
                    return None;
                }
                return Some(self.fails(Failure {
                    why: refusal.why_not_started(),
                    causes: refusal.causes,
                }));
            }
            Outcome::LeftOut => return Some(Why::CouldNotStart),
            Outcome::DidNotRun => {
                self.tries -= 1;
                self.token.rests_until(turn.after(SOON));
            }
            Outcome::Unknown => self.token.rests_until(turn.after(SOON)),
        }
        None
    }

    /// The provider's answer has come with the token.
    fn has_an_answer(&mut self, bytes: &[u8], turn: &mut Turn) -> Option<()> {
        let answer = wire::read_token(bytes, &self.engine.as_ref()?.model)?;
        self.camera.offer(wire::takes_a_picture(&answer));
        turn.act(Action::Connect(self.number, answer));
        Some(())
    }

    /// The computer has begun a call at Google, and the phone may connect with it.
    fn has_a_pass(&mut self, bytes: &[u8], sent: Millis, turn: &mut Turn) -> Option<()> {
        let request = self.token_request()?;
        let model = self.engine.as_ref()?.model.clone();
        let pass = wire::read_pass(bytes, &model).filter(|pass| pass.address.is_some())?;
        let call = (self.number, self.computer);
        let google = Google::new(call, model, pass, (request, sent), self.ahead, turn);
        self.google = Some(google);
        Some(())
    }

    // ---- The storage ----

    pub fn stored(&mut self, turn: &Turn) {
        if let Phase::Storing { .. } = self.phase {
            self.phase = Phase::Asking {
                until: turn.after(TOKEN),
            };
        }
    }

    pub fn not_stored(&self) -> Option<Why> {
        matches!(self.phase, Phase::Storing { .. }).then_some(Why::NotStored)
    }

    // ---- What is due ----

    /// Does what is due, and says why the call is over if it is.
    pub fn go_on(&mut self, is_here: bool, turn: &mut Turn) -> Option<Why> {
        let lost = [
            self.permission.is_lost(turn),
            self.selecting.is_lost(turn),
            self.token.is_lost(turn),
        ];
        for ask in lost.into_iter().flatten() {
            if let Some(Some(why)) = self.ended(ask, &Outcome::Unknown, turn) {
                return Some(why);
            }
        }
        if self.permission.is_over(turn) {
            return Some(Why::PermissionOver);
        }
        // Even a permission to read the chat discloses the Fonso and call. While choosing, nothing but the route can leave. Only one that
        // the computer has given already is kept alive, because it gives no second one for the same call.
        if self.is_routing() && self.permission.holds(turn) {
            self.permission
                .go_on(&self.id, &self.fonso, self.computer, is_here, turn);
        }
        match self.phase {
            Phase::Routing { until, .. } => {
                self.asks_for_route(is_here, turn);
                return turn
                    .is_overdue(until)
                    .then_some(Self::why_preparation_ended(is_here));
            }
            Phase::Consent => return self.lacks_google().then_some(Why::ComputerTooOld),
            _ => {}
        }
        let is_pass_over = (self.google.as_ref()).is_some_and(|google| google.is_over(turn));
        if is_pass_over {
            return Some(Why::PermissionOver);
        }
        if let Some(google) = &mut self.google
            && google.go_on(is_here, turn).is_err()
        {
            return Some(self.lost());
        }
        if !self.is_connected() {
            // The person taps it on again afterwards, as after every interruption.
            self.stop_camera(turn);
        }
        self.camera
            .go_on(self.number, self.permission.until(), turn);
        if matches!(self.phase, Phase::Preparing { .. })
            && let now = turn.now.steady
            && self.route_until.take_if(|until| *until <= now).is_some()
        {
            self.chooses_again();
        }
        // Without a choice nobody knows yet whether there will be a call.
        if !matches!(self.phase, Phase::Android { .. }) && self.engine.is_some() {
            self.permission
                .go_on(&self.id, &self.fonso, self.computer, is_here, turn);
        }
        match self.phase {
            Phase::Routing { .. } | Phase::Consent => unreachable!(),
            Phase::Android { until } => {
                return turn.is_overdue(until).then_some(Why::AndroidRefused);
            }
            Phase::Preparing { until } => {
                self.asks_for_route(is_here, turn);
                if self.engine.is_some() && self.lacks_google() {
                    return Some(Why::ComputerTooOld);
                }
                let is_whole = self.engine.is_some() && self.can_ask();
                if is_here && is_whole && self.permission.holds(turn) {
                    self.store_the_line(turn);
                } else if turn.is_overdue(until) {
                    return Some(Self::why_preparation_ended(is_here));
                }
            }
            Phase::Storing { until } => {
                return turn.is_overdue(until).then_some(Why::NotStored);
            }
            Phase::Asking { until } => return self.ask_for_the_token(until, is_here, turn),
            Phase::Joining { until } => {
                if turn.is_overdue(until) {
                    return Some(Why::CouldNotStart);
                }
                // Before a call with Google's voices has begun, the computer doesn't know it on a watch.
                if self.google.is_none() {
                    self.watch.go_on(&self.id, self.computer, is_here, turn);
                }
            }
            Phase::Attaching { until } => {
                if turn.is_overdue(until) {
                    return Some(Why::CouldNotStart);
                }
                let attached = self.google.as_mut()?.attach(is_here, turn);
                return self.attached(attached, turn);
            }
            Phase::Running { since } => {
                let (quiet, too_long) = match self.sound {
                    Sound::OnHold { since } => (since + HOLD, Why::OnHoldTooLong),
                    _ => (self.quiet_since + SILENCE, Why::Silence),
                };
                if turn.is_overdue(quiet) {
                    return Some(too_long);
                }
                if turn.is_overdue(since + LONGEST) {
                    return Some(Why::TooLong);
                }
                self.watch.go_on(&self.id, self.computer, is_here, turn);
            }
        }
        None
    }

    fn why_preparation_ended(is_here: bool) -> Why {
        if is_here {
            Why::CouldNotStart
        } else {
            Why::NoConnection
        }
    }

    fn asks_for_route(&mut self, is_here: bool, turn: &mut Turn) {
        if is_here
            && self.engine.is_none()
            && self.select_at.is_none_or(|at| turn.has_come(at))
            && self.selecting.is_due(turn)
        {
            self.select_at = None;
            self.selecting
                .send(self.computer, wire::select(), How::Change, SEND, turn);
        }
    }

    /// Google's voices need more from the computer than it has.
    fn lacks_google(&self) -> bool {
        self.kind == Kind::Google && self.carries_google == Some(false)
    }

    /// Whether everything is there that the token's request needs.
    fn can_ask(&self) -> bool {
        match self.kind {
            Kind::OpenAi => self.offer.is_some(),
            Kind::Google => self.carries_google == Some(true),
        }
    }

    /// Each time the same to the last byte. The computer then gives the same answer. Another offer would end the call.
    fn token_request(&self) -> Option<Request> {
        let engine = self.engine.as_ref()?;
        let offer = (self.offer.as_ref()).filter(|_| self.kind == Kind::OpenAi);
        let language = self.language.as_ref().map(|language| language.0.as_str());
        Some(wire::token(
            &self.id,
            &self.fonso,
            engine,
            self.kind,
            offer,
            language,
        ))
    }

    /// From here on an end of the app leaves a line behind, and the next start reports the end of a call that nobody has made.
    /// So it's written only when the token is the very next thing.
    fn store_the_line(&mut self, turn: &mut Turn) {
        self.line = Some(turn.now.real);
        self.phase = Phase::Storing {
            until: turn.after(STORING),
        };
        turn.act(Action::StoreLine(EndLine {
            call: self.number,
            computer: self.computer,
            content: wire::line_content(None),
            since: turn.now.real,
        }));
    }

    fn ask_for_the_token(&mut self, until: Millis, is_here: bool, turn: &mut Turn) -> Option<Why> {
        if turn.is_overdue(until) {
            return Some(Why::CouldNotStart);
        }
        if self.lacks_google() {
            return Some(Why::ComputerTooOld);
        }
        if !self.token.is_due(turn) {
            return None;
        }
        if self.tries >= TOKEN_TRIES {
            return Some(Why::CouldNotStart);
        }
        // Without a permission the computer would refuse it, and nothing begins that can't go on.
        let can_go = is_here && self.permission.holds(turn) && self.can_ask();
        if let Some(request) = self.token_request().filter(|_| can_go) {
            self.tries += 1;
            self.token
                .send(self.computer, request, How::Question, TOKEN_TRY, turn);
        }
        None
    }

    // ---- What comes out ----

    /// What may leave the phone now.
    pub fn gate(&self, turn: &Turn) -> Gate {
        let is_open = self.is_running()
            && self.sound == Sound::Ours
            && self.permission.holds(turn)
            && (self.google.as_ref()).is_none_or(|google| google.is_open(turn));
        let gate = Gate {
            call: Some(self.number),
            sound: is_open && !self.is_muted,
            picture: is_open && self.camera.is_on(),
            until: self.until(),
        };
        if gate.sound || gate.picture {
            gate
        } else {
            Gate::SHUT
        }
    }

    pub fn page(&self) -> Page {
        let state = match self.phase {
            Phase::Running { since } => State::Running { since },
            _ => State::Connecting,
        };
        Page {
            call: self.number,
            computer: self.computer,
            fonso: self.fonso.clone(),
            state,
            is_muted: self.is_muted,
            is_on_hold: self.is_running() && self.is_on_hold(),
            camera: self.camera.page(),
            said: match &self.google {
                Some(google) => google.said(),
                None => self.words.said(),
            },
            doing: self.doing,
            is_connecting_again: self.is_running() && !self.is_connected(),
            closes_by_itself: false,
            can_try_again: false,
            causes: None,
        }
    }

    /// Ends it. What the phone does itself comes first and waits for nobody.
    pub fn finish(mut self, why: Why, turn: &mut Turn) -> Rest {
        let was_running = self.is_running();
        self.stop_camera(turn);
        let mut google = self.google.take();
        // Google says at the end what the call has cost in all. It's worth a moment, but not when Google is gone already.
        let mut leaving = None;
        if was_running
            && why != Why::ProviderLost
            && let Some(mut google) = google.take_if(|google| google.can_say_farewell(turn))
        {
            turn.act(Action::Farewell(self.number));
            if let Some(ask) = google.close() {
                turn.act(Action::Forget(ask));
            }
            leaving = Some(Leaving {
                number: self.number,
                computer: self.computer,
                until: google.says_farewell(turn),
                line: self.line,
                google,
            });
        } else if self.is_routing() {
            self.forgets_selection(turn);
        } else {
            turn.act(Action::HangUp(self.number));
        }
        self.watch.close(turn);
        let is_asking = self.token.give_up();
        let last_pass = google.as_mut().and_then(Google::close);
        for ask in [is_asking, last_pass].into_iter().flatten() {
            turn.act(Action::Forget(ask));
        }
        let owed = self.line.filter(|_| leaving.is_none()).and_then(|since| {
            if self.may_have_begun || is_asking.is_some() {
                let (number, computer) = (self.number, self.computer);
                if self.kind == Kind::Google {
                    let last = google.and_then(|google| google.into_reports(turn));
                    return Some(Owed::with_google(number, computer, last, since, turn));
                }
                let video = self.camera.time();
                return Some(Owed::new(self.number, self.computer, video, since, turn));
            }
            turn.act(Action::DeleteLine(self.number));
            None
        });
        let can_try_again = why.can_try_again();
        let mut page = Page {
            state: State::Over { why, was_running },
            is_on_hold: false,
            camera: CameraPage::NotOffered,
            said: None,
            doing: None,
            is_connecting_again: false,
            can_try_again,
            causes: self.causes.take(),
            ..self.page()
        };
        page.closes_by_itself = page.goes_by_itself();
        let give_back = if was_running {
            None
        } else {
            let Self {
                permission, fonso, ..
            } = self;
            permission.give_back(self.number, fonso, self.computer, turn)
        };
        Rest {
            page,
            owed,
            leaving,
            give_back,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::events::Now;

    /// No provider has two kinds of calls yet, so only from in here one can have them.
    #[test]
    fn a_correction_between_two_kinds_of_the_same_provider_goes_on_with_the_same_choice() {
        let mut turn = Turn::new(Now { steady: 0, real: 0 });
        let agreed = BTreeSet::from(["Harbour".to_owned()]);
        let known = Known {
            carries_google: Some(true),
            ahead: None,
        };
        let mut call = Call::new(
            CallNumber(1),
            ComputerId(1),
            "fonso".to_owned(),
            None,
            agreed,
            known,
            &turn,
        );
        call.engine = Some(Engine {
            decision: "d1".to_owned(),
            model: "m".to_owned(),
            provider: "Harbour".to_owned(),
            kinds: &[Kind::Google, Kind::OpenAi],
            expires_at: None,
        });
        call.kind = Kind::Google;
        call.phase = Phase::Consent;
        let notice = call.notice().expect("it stands there");
        assert!(notice.gets_updates, "it holds for each kind it can become");

        call.phase = Phase::Asking { until: TOKEN };
        let refusal = Outcome::Ran(Answer::Refused {
            code: "protocol_unsupported".to_owned(),
            detail: Some(
                json!({ "class": "permanent", "protocol": "openai_live" })
                    .to_string()
                    .into(),
            ),
        });
        assert_eq!(call.token_ended(&refusal, 0, &mut turn), None);
        assert!(matches!(call.phase, Phase::Asking { .. }));
        assert_eq!(call.kind, Kind::OpenAi);
        let request = call.token_request().expect("the choice still counts");
        assert!(request.params.contains(r#""decision_id":"d1""#));
        assert!(request.params.contains("openai_live"));
        assert!(turn.actions.is_empty(), "{:?}", turn.actions);
    }
}
