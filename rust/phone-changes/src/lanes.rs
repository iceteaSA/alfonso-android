//! Which changes for one computer wait for each other. The client library keeps the order, and the names are ours.
//!
//! **Nothing waits behind something that it has nothing to do with.** So two changes share a lane only when the second one can
//! mean something else, or fail, if it overtakes the first one. Every name stands here, and each says why it's one.

use std::borrow::Cow;

/// When a change goes out, compared with the other changes for the same computer.
///
/// The library has up to four of them out at once, and fewer when the computer takes fewer. Those in turn leave one place
/// free for a [`Now`](Self::Now).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Order {
    /// After every earlier change with the same name has really ended, also over a new connection. One whose end was told as unknown
    /// can still be running, and then the next one waits for it as long as its own time allows. Only a new start of the app doesn't
    /// wait for what still runs from before. The name never leaves the phone.
    InTurn(Cow<'static, str>),
    /// At once, beside everything else. For what a Fonso or the person waits for, and what stays right whenever it arrives:
    /// it names one reply, one approval, or one version of a question.
    Now,
}

impl Order {
    /// Pieces of files. One of them keeps the line busy for a second, so there's never more than one, whatever it's for.
    pub const UPLOADS: Self = Self::named("uploads");

    /// Everything about what the person has said: its pieces, the choice of an engine, and the text. They have one name together, so that
    /// with [`UPLOADS`](Self::UPLOADS) two places are taken at most, and a message finds the third one. And what was said never waits for a
    /// long video.
    pub const VOICE: Self = Self::named("voice");

    /// Publishing and revoking permissions must stay in order, even while the computer confirms who is there.
    pub const PERMISSIONS: Self = Self::named("permissions");

    /// Do not disturb. "On" and "off" one after the other must not change places, and one for all Fonsos includes each of them.
    pub const DO_NOT_DISTURB: Self = Self::named("do not disturb");

    /// Making a room. It has no name yet that it could be known by, and two of them stand in the list as they were made.
    pub const NEW_ROOMS: Self = Self::named("new rooms");

    /// Pages of the web that a Fonso made, which their computer seals before the phone gets them. It takes seconds, and the person
    /// looks at one page at a time. So all of them together take one place at most, and a message never waits for them.
    pub const PAGES: Self = Self::named("pages");

    /// Telling a computer and its vault which key signs for this phone. A key that was thrown away may not arrive after the one
    /// that has taken its place.
    pub const APPROVAL_KEY: Self = Self::named("approval key");

    /// Small things that are only owed. Nobody waits for them, so all of them together take one place at most.
    pub const SMALL_THINGS: Self = Self::named("small things");

    /// Where the person is. An older word that arrives after a newer one would leave the computer with something that isn't true any more,
    /// so it has to have ended before the next one goes. It waits for no other small thing, because it's only true now.
    pub const WHERE_THE_PERSON_IS: Self = Self::named("where the person is");

    const fn named(name: &'static str) -> Self {
        Self::InTurn(Cow::Borrowed(name))
    }

    /// What goes into one chat: messages, and the commands that the person runs there. The chat has to show them in the order in
    /// which they were sent, and a command can change what the next message meets.
    pub fn chat(session: &str) -> Self {
        Self::InTurn(format!("chat {session}").into())
    }

    /// One room: posts, who is in it, leaving it and ending it. After any of the others, a post may not be taken any more.
    pub fn room(room: &str) -> Self {
        Self::InTurn(format!("room {room}").into())
    }

    /// Notes of one document. The second one can answer the first.
    pub fn document(document: &str) -> Self {
        Self::InTurn(format!("document {document}").into())
    }

    /// Asking back about one question and putting it aside. The thread shows what was asked in its order, and "later" can be
    /// taken back. The answer itself goes [`Now`](Self::Now).
    pub fn question(question: &str) -> Self {
        Self::InTurn(format!("question {question}").into())
    }

    /// One hire. A second send of it waits for the first one, and never for anything else: a computer can take minutes for it.
    pub fn hire(key: &str) -> Self {
        Self::InTurn(format!("hire {key}").into())
    }

    /// One mute. Taking it back twice waits for the first time.
    pub fn mute(mute: i64) -> Self {
        Self::InTurn(format!("mute {mute}").into())
    }

    /// The saved resets of one account. A repeat waits until the first try has really ended.
    pub fn saved_reset(reset: &phone_wire::SavedReset) -> Self {
        let person = reset.person.as_deref().unwrap_or_default();
        Self::InTurn(format!("saved reset {} {} {person}", reset.provider, reset.account).into())
    }

    /// The waiting plan of one Fonso. "Now" after "when its history is shortened next" has to stay the last word.
    pub fn plan(fonso: &str) -> Self {
        Self::InTurn(format!("plan {fonso}").into())
    }

    /// Moving one Fonso to another harness. The computer lets only one move run, so a second start waits for what becomes of
    /// the first. Stopping a move goes [`Now`](Self::Now): it names the one move that it's about.
    pub fn harness(fonso: &str) -> Self {
        Self::InTurn(format!("harness {fonso}").into())
    }

    /// The changes of one feature that it wants in their order. Two features never wait for each other: each has its own name in it.
    pub fn feature(feature: &str, lane: &str) -> Self {
        Self::InTurn(format!("feature {feature} {lane}").into())
    }

    /// The permission to speak for one Fonso in a call. A computer has one for each Fonso, and the newest call takes it. If an old request
    /// arrived after a newer one, the old call would take it back. `name` comes from `phone-call`.
    pub fn call_permission(name: &str) -> Self {
        Self::InTurn(name.to_owned().into())
    }

    /// Commands about the same thing, when that's no chat.
    pub(crate) fn command(subject: &str) -> Self {
        Self::InTurn(format!("command {subject}").into())
    }
}
