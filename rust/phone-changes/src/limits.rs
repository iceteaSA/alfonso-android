//! Every span of time in this crate.
//!
//! There are two kinds of spans, and they mustn't be mixed up:
//!
//! - **A rule for the person** decides how the app feels. It may be changed for that.
//! - **A guard** only ends the wait for something that never comes. In a world that works it's never reached.

use crate::events::Millis;

pub(crate) const SECOND: Millis = 1_000;
pub(crate) const MINUTE: Millis = 60 * SECOND;
pub(crate) const DAY: Millis = 24 * 60 * MINUTE;

/// How long a tap may take, and how often it's sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Time {
    /// **Rule.** The person waits for so long, counted from the tap.
    pub whole: Millis,
    /// **Rule.** One send gets at most this much of it, with the wait for its turn in the library. The rest is for a second
    /// one, or for a look.
    pub send: Millis,
    /// **Rule.** It's sent at most so many times.
    pub sends: u32,
    /// **Rule.** The pause before it's sent again. `None` is a pause that grows.
    pub pause: Option<Millis>,
    /// **Rule.** Waiting for a session costs it nothing: when it's sent for the first time, the whole time begins anew.
    pub from_the_first_send: bool,
    /// **Rule.** What is out gets all of [`send`](Self::send), however little is left of the whole time. That one only says how
    /// long it may wait until it goes. In the library, waiting would take something from it. So a second one of the same order
    /// waits here until the first has ended.
    pub send_is_its_own: bool,
}

/// An ordinary tap.
pub(crate) const TAP: Time = Time {
    whole: 30 * SECOND,
    send: 20 * SECOND,
    sends: u32::MAX,
    pause: None,
    from_the_first_send: false,
    send_is_its_own: false,
};

/// Stopping a reply. It must get its three tries, also when the computer comes back in the last second of the half minute.
pub(crate) const STOP: Time = Time {
    whole: 30 * SECOND,
    send: 6 * SECOND,
    sends: 3,
    pause: Some(300),
    from_the_first_send: true,
    send_is_its_own: false,
};

/// Ending a permission. The computer can ask who is there before it answers, and gives the person 290 seconds for that.
pub(crate) const REVOKE: Time = Time {
    whole: 30 * SECOND,
    send: 300 * SECOND,
    sends: u32::MAX,
    pause: None,
    from_the_first_send: false,
    send_is_its_own: true,
};

/// Running a command. It has to leave within half a minute, because nobody expects one that begins minutes after the press. Once
/// it's out, the computer can ask the person to approve it, and waits five minutes for that.
pub(crate) const RUN: Time = Time {
    whole: 30 * SECOND,
    send: RUNNING,
    // Once, and three times more. That's for one that surely did nothing. A doubt has a rule of its own.
    sends: 4,
    pause: None,
    from_the_first_send: false,
    send_is_its_own: true,
};

/// A change of a feature. It waits half a minute for the computer, and then gets all of the time that the feature names for the
/// answer, see [`OfAFeature`](crate::OfAFeature).
pub(crate) const FEATURE: Time = Time {
    whole: 30 * SECOND,
    send: 20 * SECOND,
    sends: u32::MAX,
    pause: None,
    from_the_first_send: false,
    send_is_its_own: true,
};

/// Using a saved reset. Its computer asks the provider before it answers, and a doubt costs the person more than the wait. So what is out
/// gets the whole half minute.
pub(crate) const RESET: Time = Time {
    whole: 30 * SECOND,
    send: 30 * SECOND,
    sends: u32::MAX,
    pause: None,
    from_the_first_send: false,
    send_is_its_own: true,
};

/// **Rule.** What became of a command is known so long after its first send, or nobody finds out. A service waits up to five minutes
/// for an approval, and the rest is for its answer.
pub(crate) const RUNNING: Millis = 330 * SECOND;

/// **Rule.** The longest pause before a command in doubt is asked for once more. The first is [`FIRST_PAUSE`], and it doubles each
/// time.
pub(crate) const LONGEST_PAUSE_IN_DOUBT: Millis = 15 * SECOND;

/// **Rule.** When the service of a command says that it can know more in a moment, it's asked again so many times.
pub(crate) const ASKED_AGAIN: u32 = 3;

/// **Rule.** All of these begin so soon after the first such answer. Then the last answer counts.
pub(crate) const ASKING_AGAIN: Millis = 7 * SECOND;

/// **Rule.** A computer that asks its owner before it answers gets no more time than this for a change of a feature.
pub(crate) const LONGEST_CHECK: Millis = 5 * MINUTE;

/// **Rule.** A request for a saved reset is repeated for so long after the first hold. A computer with a restored backup doesn't know
/// the request any more, and would use a second reset. The longer it's repeated, the more likely that is.
pub(crate) const REPEATED: Millis = DAY;

/// **Rule.** So long after a saved reset may have been used, no other computer is asked for this account. A computer refuses a second
/// one for as long, but only one that it has sent itself.
pub(crate) const GUARD: Millis = 30 * MINUTE;

/// **Rule.** A tap may take so long, counted from the tap, when the computer is being updated.
pub(crate) const WHILE_UPDATING: Millis = 120 * SECOND;

/// **Rule.** A tap may take so long, counted from the tap, when its Fonso is moving to another computer.
pub(crate) const WHILE_MOVING: Millis = 3 * MINUTE;

/// **Rule.** The first pause after a computer has said that the Fonso is moving. Most moves take only seconds.
pub(crate) const FIRST_MOVING_PAUSE: Millis = 3 * SECOND;

/// **Rule.** Every later one, and the pause before it's asked again where the Fonso is.
pub(crate) const MOVING_PAUSE: Millis = 5 * SECOND;

/// **Rule.** Bringing the photos of a tap may take so long, on all computers together. The time of the tap itself begins
/// when they are there.
pub(crate) const BRINGING: Millis = 10 * MINUTE;

/// **Rule.** Photos that a computer doesn't have any more are brought there anew so many times.
pub(crate) const BROUGHT_ANEW: u32 = 2;

/// **Rule.** A send or a look that begins shortly before the end of a tap's time gets this much all the same. With less,
/// a doubt would be more likely than an answer.
pub(crate) const LEAST: Millis = 5 * SECOND;

/// **Rule.** A look gets at most so long.
pub(crate) const LOOK: Millis = 10 * SECOND;

/// **Rule.** The first pause before something is tried again, for a tap that has no pause of its own. It doubles each
/// time up to [`LONGEST_PAUSE`].
pub(crate) const FIRST_PAUSE: Millis = SECOND;

/// **Rule.** See [`FIRST_PAUSE`].
pub(crate) const LONGEST_PAUSE: Millis = 5 * SECOND;

/// **Guard.** A wait that a computer names is never shorter than this.
pub(crate) const LEAST_WAIT: Millis = 250;

/// **Rule.** An owed thing gets so long for one send.
pub(crate) const OWED_SEND: Millis = 30 * SECOND;

/// **Rule.** Where the person is gets so long for one send. In the back the app stays connected for half a minute, and in that time a lost
/// word has to end and the next one to arrive.
pub(crate) const HERE_SEND: Millis = 15 * SECOND;

/// **Rule.** After an owed thing whose answer was lost, the owed things of this computer rest for so long. It doubles
/// each time up to [`LONGEST_REST`], and a new session ends it.
pub(crate) const FIRST_REST: Millis = 5 * SECOND;

/// **Rule.** See [`FIRST_REST`].
pub(crate) const LONGEST_REST: Millis = 5 * MINUTE;

/// **Rule.** So many notices are read one after the other at a computer that doesn't know the moment up to which all are read. It's as
/// many as the longest page of a computer has.
pub(crate) const NOTICES_ONE_BY_ONE: usize = 200;

/// **Rule.** An owed thing that is older than this isn't sent any more.
pub(crate) const OWED_LIFE: Millis = 7 * DAY;

/// **Rule.** One send of a hire gets so long. Mostly it takes seconds, but the computer may wait up to 65 seconds for one of its
/// services, then 30 for another and 75 for the first chat.
pub(crate) const HIRE_SEND: Millis = 120 * SECOND;

/// **Rule.** The pauses before a hire goes out again by itself, when there was no answer. After the last one the person decides.
pub(crate) const HIRE_PAUSES: [Millis; 3] = [5 * SECOND, 15 * SECOND, 45 * SECOND];

/// **Rule.** A hire that surely didn't run is tried again after 5 seconds, then after twice as long each time up to this.
pub(crate) const LONGEST_HIRE_PAUSE: Millis = 45 * SECOND;

/// **Rule.** A hire that is older than this at a start isn't sent any more.
pub(crate) const HIRE_LIFE: Millis = 7 * DAY;

/// **Guard.** The storage has written or deleted the line of a yes after this time, or it never says so.
pub(crate) const STORING: Millis = MINUTE;

/// **Guard.** The lines of a last start are known after this time, or a yes doesn't wait for them any longer.
pub(crate) const FINDING: Millis = 30 * SECOND;

/// **Guard.** A change of this crate counts as lost when its end isn't reported so long after its time was over. The
/// library reports it at the end of its time, and later only while an answer is still arriving, for example over a weak network.
pub(crate) const REPORT: Millis = 30 * SECOND;

/// The wait after so many tries that led to nothing: `first`, then twice as long each time, up to `longest`.
pub(crate) fn growing(first: Millis, longest: Millis, tries: u32) -> Millis {
    (first << tries.saturating_sub(1).min(16)).min(longest)
}
