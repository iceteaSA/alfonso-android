//! A [`FakeComputer`] that shows a code and pairs with the phone that has scanned it.

use std::net::SocketAddrV4;
use std::time::{SystemTime, UNIX_EPOCH};

use fed_core::identity::PublicKey;
use fed_core::pairing::{
    PendingFrames, QrPayload, ReceivedProof, TrialOutcome, confirmation_words, declined_frame,
    derive_psk, expired_frame, granted_frame, responder_trial,
};
use fed_core::transport::{NoiseSession, RecordReader, read_handshake_record};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use super::computer::{FakeComputer, Inside, Seen};
use crate::computer::lock;

/// What stands in a code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Code {
    /// The name of the computer.
    pub name: String,
    /// So many seconds it's good for. With a number below zero it's too old already.
    pub good_for: i64,
    /// Where the computer can be reached. None of them may be on this machine.
    pub addresses: Vec<SocketAddrV4>,
}

impl Default for Code {
    fn default() -> Self {
        Self {
            name: "studio".to_owned(),
            good_for: 120,
            addresses: Vec::new(),
        }
    }
}

/// The code that is shown. The first phone that proves that it has scanned it uses it up.
pub(super) struct Window {
    psk: [u8; 32],
}

/// The phone that has scanned the code.
pub(super) struct Pairing {
    phone: PublicKey,
    words: [&'static str; 4],
    ends: UnboundedSender<End>,
}

enum End {
    Says(Vec<u8>),
    HangsUp,
}

impl FakeComputer {
    /// Shows a code. Returns its text, as a camera reads it.
    pub fn shows_code(&self) -> String {
        self.shows(Code::default())
    }

    /// Shows this code, in place of an earlier one.
    pub fn shows(&self, code: Code) -> String {
        let mut state = self.state();
        // Each code has a secret of its own.
        state.codes += 1;
        let secret = [state.codes; 32];
        state.window = Some(Window {
            psk: derive_psk(self.key(), &secret),
        });
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let now = now.expect("it's later than 1970").as_secs();
        let payload = QrPayload {
            computer_key: self.key(),
            secret,
            expiry_unix: u32::try_from(now.saturating_add_signed(code.good_for))
                .expect("it's before 2106"),
            name: code.name,
            hints: code.addresses,
        };
        payload.encode().expect("the code fits")
    }

    /// The person types these words. Only when they are those of the phone that has scanned the code, the computer grants the
    /// pairing. It says whether it did.
    pub fn types(&self, words: &[String; 4]) -> bool {
        let is_right = (self.state().pairing.as_ref()).is_some_and(|its| its.words == *words);
        if is_right {
            self.grants();
        } else {
            self.declines();
        }
        is_right
    }

    /// Grants the pairing whatever anybody types, as a stranger's computer would.
    pub fn grants(&self) {
        let mut state = self.state();
        if let Some(pairing) = state.pairing.take() {
            state.phones.insert(pairing.phone);
            let _ = pairing.ends.send(End::Says(granted_frame()));
        }
    }

    /// Somebody declines the pairing.
    pub fn declines(&self) {
        self.ends(End::Says(declined_frame()));
    }

    /// Nobody has typed the words in time.
    pub fn gives_up_waiting(&self) {
        self.ends(End::Says(expired_frame()));
    }

    /// The connection of the pairing dies without a result.
    pub fn hangs_up(&self) {
        self.ends(End::HangsUp);
    }

    fn ends(&self, end: End) {
        if let Some(pairing) = self.state().pairing.take() {
            let _ = pairing.ends.send(end);
        }
    }
}

impl Inside {
    /// The handshake. Returns the session of a phone that is paired. Whoever isn't is turned away without a word, unless they have
    /// scanned the code that is shown: then the whole pairing happens in here.
    pub(super) async fn shakes_hands<S: AsyncRead + AsyncWrite + Unpin>(
        &self,
        stream: &mut S,
        phones: &[PublicKey],
    ) -> Option<NoiseSession> {
        let message = read_handshake_record::<96>(stream).await.ok()?;
        let handshake = 'known: {
            let mut state = lock(&self.state);
            let psk = state.window.as_ref().map(|window| &window.psk);
            Some(
                match responder_trial(&message, self.keys.clone(), phones, psk).ok()? {
                    TrialOutcome::PlainIk(handshake) => Ok(handshake),
                    TrialOutcome::PairingCandidate(handshake) => {
                        state.window = None;
                        Err(handshake)
                    }
                    TrialOutcome::Refused => break 'known None,
                },
            )
        };
        let Some(handshake) = handshake else {
            self.is_new_to(&message, stream).await;
            return None;
        };
        match handshake {
            Ok(known) => known.finish().ok()?.send_message2(stream).await.ok(),
            Err(new) => {
                let phone = new.initiator_static;
                let done = new.finish().ok()?;
                // The answer lets the phone show its words, so by then this computer has to know them, too: a test types them at once.
                let (ends, end) = unbounded_channel();
                lock(&self.state).pairing = Some(Pairing {
                    phone,
                    words: confirmation_words(&done.handshake_hash),
                    ends,
                });
                let Ok(noise) = done.send_message2(stream).await else {
                    lock(&self.state).pairing = None;
                    return None;
                };
                self.log.push(Seen::Pairing(phone));
                self.pairs(noise, end, stream).await;
                self.log.push(Seen::PairingOver);
                None
            }
        }
    }

    async fn pairs<S: AsyncRead + AsyncWrite + Unpin>(
        &self,
        mut noise: NoiseSession,
        mut end: UnboundedReceiver<End>,
        stream: &mut S,
    ) {
        let (mut records, mut frames) = (RecordReader::new(), PendingFrames::default());
        let mut bytes = Vec::new();
        loop {
            tokio::select! {
                biased;
                end = end.recv() => {
                    if let Some(End::Says(frame)) = end {
                        let _ = noise.send_all(stream, &frame).await;
                    }
                    return;
                }
                read = records.recv_chunk(&mut noise, stream, &mut bytes) => {
                    if read.is_err() {
                        return;
                    }
                    if let Some(ReceivedProof::AndroidKey { chain }) = frames.feed_proof(&bytes) {
                        self.log.push(Seen::Certificates(chain));
                    }
                    bytes.clear();
                }
            }
        }
    }
}
