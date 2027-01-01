//! A call with a Fonso without a microphone and without a provider's voice: it goes as far as the provider's answer to an offer that is made
//! up, and then it's hung up. The permission, the token and the end are done by the app's own core.
//!
//! **A computer that is asked for a call asks its provider, and that costs money.** So nothing here calls by itself, and the command has to
//! say that it may.

use phone_core::phone_call::{Hindrance, Kind as Voices, Sdp, State};
use phone_core::{CallNumber, CallOrder, CallReport, CommandId, End as Ended, Kind, OnCall};
use serde_json::{Value, json};

use crate::kept::random;
use crate::lines::{End, Refusal};
use crate::phone::{Phone, refusal_code};
use crate::shown::code;

/// What a phone would offer. The address is one that nobody has.
const OFFER: &str = "v=0\r\no=- 1 2 IN IP4 192.0.2.1\r\ns=-\r\nt=0 0\r\na=group:BUNDLE 0 1 2\r\n\
m=audio 9 UDP/TLS/RTP/SAVPF 111\r\nc=IN IP4 192.0.2.1\r\na=mid:0\r\na=sendrecv\r\na=rtpmap:111 opus/48000/2\r\n\
m=video 9 UDP/TLS/RTP/SAVPF 96\r\nc=IN IP4 192.0.2.1\r\na=mid:1\r\na=sendonly\r\na=rtpmap:96 VP8/90000\r\n\
m=application 9 UDP/DTLS/SCTP webrtc-datachannel\r\nc=IN IP4 192.0.2.1\r\na=mid:2\r\na=sctp-port:5000\r\n";

/// What Android does for a call, as far as this program can.
#[derive(Default)]
pub struct Telephone {
    /// The call that a command has begun. Every other one is hung up before it asks anybody anything.
    calls: Option<CallNumber>,
    voices: Option<Voices>,
    /// A provider with these voices has answered.
    answered: Option<Voices>,
}

impl Telephone {
    /// Does what the core wants, and gives back what Android would say.
    pub fn does(&mut self, order: CallOrder) -> Option<CallReport> {
        match order {
            CallOrder::Prepare { call, .. } if self.calls == Some(call) => {
                Some(CallReport::Ready(call))
            }
            CallOrder::Prepare { call, .. } => Some(CallReport::NotReady(call, Hindrance::System)),
            CallOrder::MakeOffer(call, voices) => {
                self.voices = Some(voices);
                Some(CallReport::Offer(call, Some(Sdp(OFFER.to_owned()))))
            }
            CallOrder::Close(_, close) => Some(CallReport::Closed(close)),
            CallOrder::Connect(..) => {
                self.answered = self.voices;
                None
            }
            CallOrder::Say { say, .. } => Some(CallReport::Told(say)),
            // There's no sound and no picture that could go anywhere.
            CallOrder::HangUpAll
            | CallOrder::Gate { .. }
            | CallOrder::Activate(_)
            | CallOrder::StartCamera { .. }
            | CallOrder::StopCamera(_)
            | CallOrder::Farewell(_)
            | CallOrder::HangUp(_) => None,
        }
    }
}

/// One call.
pub struct Calling {
    may_cost: bool,
    step: Step,
}

enum Step {
    /// Until the Fonso can be called.
    Looks,
    Begins(CommandId, CallNumber),
    /// Until the provider has answered.
    Rings(CallNumber),
    /// It's hung up, and the core has to say that the call is over.
    Ends(CallNumber, Voices),
}

fn name_of(voices: Voices) -> &'static str {
    match voices {
        Voices::OpenAi => "openai",
        Voices::Google => "google",
    }
}

impl Calling {
    pub fn new(may_cost: bool) -> Self {
        Self {
            may_cost,
            step: Step::Looks,
        }
    }

    /// The time of the command is over. A call that has begun may not go on without anybody.
    pub fn is_given_up(&self, phone: &Phone) {
        if let Step::Begins(_, call) | Step::Rings(call) = self.step {
            phone.tells(Kind::Call(call, OnCall::HangUp));
        }
    }

    /// How far it was, for a command whose time is over.
    pub fn stands(&self) -> Value {
        json!(match self.step {
            Step::Looks => "not_begun",
            Step::Begins(..) | Step::Rings(_) => "calling",
            Step::Ends(..) => "ending",
        })
    }

    pub fn goes_on(&mut self, phone: &mut Phone, named: &str) -> Option<End> {
        if !self.may_cost {
            let message = "a call costs money, so the line has to have \"costs_money\": true";
            return Some(Err(Refusal::new("costs_money", message)));
        }
        let fonso = phone.pages.fonso_named(named)?.fonso.clone();
        loop {
            match self.step {
                Step::Looks => {
                    if !phone.pages.calls.can_be_called.contains(&fonso) {
                        return None;
                    }
                    let call = CallNumber {
                        high: random().unwrap_or_default(),
                        low: random().unwrap_or_default(),
                    };
                    phone.telephone = Telephone {
                        calls: Some(call),
                        ..Telephone::default()
                    };
                    let begins = Kind::Call(
                        call,
                        OnCall::Begin {
                            fonso: fonso.clone(),
                            language: None,
                        },
                    );
                    self.step = Step::Begins(phone.asks(None, begins), call);
                }
                Step::Begins(command, call) => match phone.take_end(command)? {
                    Ended::Done => self.step = Step::Rings(call),
                    end => {
                        let why = Refusal::new(refusal_code(&end), "there's no call");
                        return Some(Err(why));
                    }
                },
                Step::Rings(call) => {
                    if let Some(voices) = phone.telephone.answered {
                        phone.command(Kind::Call(call, OnCall::HangUp));
                        self.step = Step::Ends(call, voices);
                        continue;
                    }
                    let question = phone.pages.calls.asks.as_ref();
                    if let Some(its) = question.filter(|its| its.call == call) {
                        // The line of the command has said that this call may be made, and no voice goes anywhere from here.
                        let agrees = OnCall::Agree(its.provider.clone());
                        phone.command(Kind::Call(call, agrees));
                        return None;
                    }
                    let page = phone.pages.calls.call.as_ref();
                    let page = page.filter(|page| page.call == call)?;
                    let State::Over { why, .. } = &page.state else {
                        return None;
                    };
                    let why = Refusal::new(code(why), "the provider hasn't answered");
                    phone.command(Kind::Call(call, OnCall::Close));
                    return Some(Err(why));
                }
                Step::Ends(call, voices) => {
                    let page = phone.pages.calls.call.as_ref();
                    let page = page.filter(|page| page.call == call);
                    let is_over = page.is_none_or(|page| matches!(page.state, State::Over { .. }));
                    let voices = name_of(voices);
                    return is_over.then(|| Ok(json!({ "answered_by": voices })));
                }
            }
        }
    }
}
