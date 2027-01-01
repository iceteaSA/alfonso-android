//! What a screen shows: codes and numbers. The sentences are the screen's own.

use std::{fmt, sync::Arc};

use phone_merge::ComputerKey;

use crate::{limits, names::Program};

/// Words of a computer, limited to a single line.
#[derive(Clone, PartialEq, Eq)]
pub struct TheirWords(Arc<str>);

impl TheirWords {
    /// `None` if there is nothing to read. A cut text says so with its last character.
    pub(crate) fn of(words: &str) -> Option<Self> {
        Self::limited(words, limits::REASON, false)
    }

    pub(crate) fn sentence(words: &str) -> Option<Self> {
        Self::limited(words, 600, true)
    }

    fn limited(words: &str, limit: usize, ellipsis_counts: bool) -> Option<Self> {
        let words = words.trim();
        // A line break or a mark that turns the direction around could make another sentence of it.
        let misleads = |one: char| {
            one.is_control()
                || matches!(one, '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        };
        let clean = |one| if misleads(one) { ' ' } else { one };
        let mut chars = words.chars();
        let mut clean: String = chars.by_ref().take(limit).map(clean).collect();
        if chars.next().is_some() {
            if ellipsis_counts {
                clean.pop();
            }
            clean.push('…');
        }
        (!clean.trim().is_empty()).then(|| Self(clean.into()))
    }

    /// Any text, for the tests of those who only carry it.
    #[doc(hidden)]
    pub fn for_tests(text: impl Into<Arc<str>>) -> Self {
        Self(text.into())
    }

    /// The words.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Without the words, which can have a path with somebody's name in them.
impl fmt::Debug for TheirWords {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "TheirWords({} bytes)", self.0.len())
    }
}

/// How far an install is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bar {
    /// There are no byte counts to show, before a download or during a step after it.
    Starting,
    /// So much has arrived.
    Loading {
        /// In bytes.
        received: u64,
        /// The whole length in bytes, if the computer knows it.
        total: Option<u64>,
    },
    /// Everything has arrived, and the computer checks it.
    Checking,
}

/// Why an install has failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FailedWhy {
    /// The computer couldn't download it.
    Download,
    /// What stopped the computer from connecting for the download.
    Connection(DownloadConnection),
    /// The program started and didn't answer in time.
    TookTooLong,
    /// The computer sent the sentence to show instead of a reason code.
    Message(TheirWords),
    /// What it downloaded isn't what the list of tested versions names.
    WrongFile,
    /// The computer's disk is full.
    DiskFull,
    /// What is recorded as installed there isn't an ordinary file. Trying again changes nothing.
    UnsafePath,
    /// Something in CortexKit went wrong.
    Internal,
    /// Another reason, or none.
    Other,
}

/// A connection problem reported by a failed download.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DownloadConnection {
    /// The proxy couldn't be reached or didn't answer.
    ProxyUnreachable,
    /// The proxy didn't let the download through.
    ProxyRefused,
    /// The proxy requires credentials.
    ProxyWantsSignIn,
    /// The computer doesn't trust the server's certificate.
    TlsUntrusted,
    /// The certificate is expired or isn't valid yet.
    TlsExpired,
    /// The certificate belongs to another address.
    TlsWrongHost,
}

/// Why the computer hasn't begun an install.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// It has no current list of tested versions.
    NoList,
    /// Its list doesn't name this program.
    NotListed,
    /// The program is in use, or something is just being done with it.
    Busy,
    /// The same install is already waiting for an answer on the computer.
    AlreadyAsking,
    /// Too many other questions are waiting for an answer.
    TooManyQuestions,
    /// Nobody answered the computer's question in time.
    NobodyAnswered,
    /// The computer sent the sentence to show for an expired list or a wrong clock.
    Message(TheirWords),
    /// The listed version needs a newer CortexKit on this computer.
    UpdateRequired,
    /// There is none for this kind of computer.
    UnsupportedPlatform,
    /// The computer's settings name a copy, and that one doesn't work.
    NamedInSettings {
        /// Why not.
        reason: Option<TheirWords>,
    },
    /// It can't read its record of the lists.
    ListDamaged,
    /// It can't read its record of what is installed.
    StateDamaged,
    /// What is recorded as installed isn't an ordinary file.
    UnsafePath,
    /// CortexKit doesn't install this program.
    NotManaged,
    /// There is no copy of the program to set up.
    NotInstalled,
    /// It can't take the request. That's a mistake of ours.
    Invalid,
    /// "Verify it's you" wasn't answered with a yes.
    NotVerified,
    /// It has refused with a code that this version doesn't know.
    Other,
}

impl Refusal {
    /// Whether trying again can bring something else.
    fn can_change(&self) -> bool {
        match self {
            Self::NoList
            | Self::NotListed
            | Self::Busy
            | Self::AlreadyAsking
            | Self::TooManyQuestions
            | Self::NobodyAnswered
            | Self::Message(_)
            | Self::NotManaged
            | Self::Invalid
            | Self::NotVerified
            | Self::Other => true,
            Self::UpdateRequired
            | Self::UnsupportedPlatform
            | Self::NotInstalled
            | Self::NamedInSettings { .. }
            | Self::ListDamaged
            | Self::StateDamaged
            | Self::UnsafePath => false,
        }
    }
}

/// Why nothing can be installed from the phone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoInstall {
    /// It has to be installed at the computer: that one doesn't let a phone do it, or CortexKit doesn't install this program.
    There,
    /// The computer has no list of tested versions yet, for any program.
    NoList,
    /// The computer has a list, and no version of this program in it that it can install.
    NoVersion,
    /// There is no copy of the Pi chat program on the computer for CortexKit to use.
    NoPi,
    /// A copy doesn't work, and CortexKit can't put a working one beside it.
    Broken(Broken),
    /// The computer gave its own reason why the operation is unavailable.
    Unavailable(TheirWords),
    /// The computer's settings name a copy, and that one doesn't work. Another one wouldn't be used.
    NamedInSettings {
        /// Why it doesn't work.
        reason: Option<TheirWords>,
    },
}

/// What a line about a program says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Says {
    /// The person switched the program off on the computer. An ongoing install can still be shown.
    SwitchedOff {
        /// Progress of an install already running.
        progress: Option<Bar>,
    },
    /// The computer doesn't have it.
    Missing,
    /// The person's own copy is there, but CortexKit doesn't use it yet.
    Found,
    /// The copy that is there doesn't work.
    Broken {
        /// Its version.
        version: Option<Arc<str>>,
        /// Why it doesn't work.
        reason: Option<TheirWords>,
    },
    /// The person has pressed "Install", and the computer hasn't said yet that it has begun. It may ask first who is there.
    Asked,
    /// It's being installed.
    Installing(Bar),
    /// It couldn't be installed.
    Failed(FailedWhy),
    /// It's there and works. The computer has said it.
    Ready,
}

/// The button of a line. Each opens the sheet, with [`Event::Open`](crate::Event::Open).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenWith {
    /// "Install…"
    Install,
    /// "Set up…"
    SetUp,
    /// "Try again…"
    TryAgain,
}

/// A program on a computer, as a line below a sign-in or on the card of a message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// The computer.
    pub computer: ComputerKey,
    /// The program.
    pub program: Program,
    /// How it stands.
    pub says: Says,
    /// What CortexKit would do, or is doing, with this program.
    pub kind: InstallKind,
    /// The button, if there is one.
    pub button: Option<OpenWith>,
    /// Why there is no button, if that has to be said.
    pub no_install: Option<NoInstall>,
    /// What the service's known cause explains.
    pub explanation: Option<Explanation>,
}

/// A known cause and the words it replaces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Explanation {
    /// Where the sentence belongs.
    pub place: ExplanationPlace,
    /// The shared words, and the original prose for copying if there was any.
    pub trouble: phone_causes::Trouble,
}

/// Which part of the existing program notice the explanation replaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExplanationPlace {
    /// The whole reason, in place of its original heading or a general refusal.
    Heading,
    /// The service's prose below a heading that stays.
    Reason,
    /// There's already a sentence for the cause. Only advice or copyable details may be shown.
    Advice,
}

/// What a status answer establishes about a program for a model picker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProgramStatus {
    /// There is a program line to show instead of the model routing reason.
    Needs(Box<Line>),
    /// The program is ready and needs no line.
    Ready,
}

/// Why a model picker has no choices, including the program's installation state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModelsWhy {
    /// The same program line as below a sign-in that needs it.
    Program(Box<Line>),
    /// The program hasn't said yet which models it has.
    Pending,
    /// No sign-in or key on the computer works with this program.
    NoLoginFits,
    /// The person's own settings leave no model for it.
    SwitchedOff,
    /// AI Model Routing isn't allowed to see some of the saved keys. That is allowed at the computer and never from the phone.
    KeysWithheld,
}

impl ModelsWhy {
    /// Whether a picker should look again while it is visible.
    pub fn looks_again(&self) -> bool {
        matches!(self, Self::Pending | Self::Program(_))
    }
    /// What an empty model reply can say when it supplies only a reason code, not a structured cause.
    /// A missing program needs a separate installation status before it can have a line of its own.
    pub fn from_reason(why: phone_wire::WhyEmpty) -> Option<Self> {
        match why {
            phone_wire::WhyEmpty::Pending => Some(Self::Pending),
            phone_wire::WhyEmpty::NoLoginFits => Some(Self::NoLoginFits),
            phone_wire::WhyEmpty::SwitchedOff | phone_wire::WhyEmpty::ProgramSwitchedOff => {
                Some(Self::SwitchedOff)
            }
            phone_wire::WhyEmpty::KeysWithheld => Some(Self::KeysWithheld),
            phone_wire::WhyEmpty::ProgramNotInstalled => None,
        }
    }
}

/// What a sign-in needs on one computer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Needs {
    /// Every program that it needs and that isn't ready there. Empty as long as the computer hasn't said anything.
    pub lines: Vec<Line>,
    /// The computer has answered since somebody began to look, so an empty list means that nothing is needed.
    pub is_known: bool,
}

/// The card of a message that was refused because the program is missing or broken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    /// The program.
    pub line: Line,
    /// The last reading has brought nothing, and none is under way, so [`line`](Self::line) can be old. **Then the card says that it
    /// couldn't be read and offers "Try again" in place of the line's button:** the program may be on its way already, and an
    /// install that runs must never look like an offer to install it once more. "Try again" only looks anew.
    pub could_not_be_read: bool,
    /// Offer "Send again". Nothing is ever sent again by itself.
    pub send_again: bool,
}

/// Which page of the sheet a press belongs to. A page that says something else, or has other buttons, has another number.
/// A screen only gives it back, and never makes one up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PageId(pub u64);

/// The sheet about one program on one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet {
    /// For [`Event::Press`](crate::Event::Press).
    pub id: PageId,
    /// The computer.
    pub computer: ComputerKey,
    /// The program.
    pub program: Program,
    /// What CortexKit would do, or is doing, with this program.
    pub kind: InstallKind,
    /// What it says.
    pub page: Page,
    /// Its buttons in their order. The first one is the quiet one if there are two.
    pub buttons: &'static [Button],
    /// There is a session with the computer. Without one, nothing here goes on until it's back.
    pub is_connected: bool,
    /// What the service's known cause explains.
    pub explanation: Option<Explanation>,
}

/// A page of the sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Page {
    /// The person switched the program off on the computer.
    SwitchedOff {
        /// Progress of an install already running.
        progress: Option<Bar>,
    },
    /// The computer hasn't said yet how the program stands.
    Looking,
    /// It couldn't be read. "Try again" reads once more, and installs nothing.
    NotReached,
    /// A question about the operation named by [`Sheet::kind`].
    Asks {
        /// What the computer downloads, in bytes, if that's known.
        size: Option<u64>,
    },
    /// The person has pressed, and the computer hasn't answered. It may ask first who is there.
    Asked,
    /// It's being installed. It goes on when the sheet closes.
    Runs(Bar),
    /// It's there and works.
    Ready,
    /// It couldn't be installed.
    Failed {
        /// Why.
        why: FailedWhy,
        /// The reason in the computer's words.
        reason: Option<TheirWords>,
    },
    /// The computer hasn't begun, and says why.
    Refused(Refusal),
    /// Surely nothing has reached the computer.
    NotSent,
    /// The answer was lost, and nobody can say whether the install has begun.
    NotConfirmed,
    /// Nothing can be installed from the phone.
    NoInstall(NoInstall),
}

/// What the computer would install, or what it says it is using.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum InstallKind {
    /// Install a program of CortexKit's own; there is no personal copy to mention.
    #[default]
    Install,
    /// Add what CortexKit needs to use the person's copy, without changing it.
    SetUp {
        /// The version of the person's copy.
        version: Option<Arc<str>>,
    },
    /// Install a working copy without changing the existing one.
    Beside(Broken),
    /// Install OpenCode 2 without changing OpenCode 1 or its chats.
    BesideOpenCode1(Broken),
}

/// A copy that doesn't work.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Broken {
    /// Its version.
    pub version: Option<Arc<str>>,
    /// Why it doesn't work.
    pub reason: Option<TheirWords>,
}

/// A button of the sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    /// "Not now"
    NotNow,
    /// "Install"
    Install,
    /// "Set up"
    SetUp,
    /// "Try again"
    TryAgain,
    /// "Close"
    Close,
    /// "Done"
    Done,
}

impl Page {
    /// Its buttons. `can_install` says whether the computer could install something now, as far as the phone knows.
    pub(crate) fn buttons(&self, kind: &InstallKind, can_install: bool) -> &'static [Button] {
        const CLOSE: &[Button] = &[Button::Close];
        const AGAIN: &[Button] = &[Button::Close, Button::TryAgain];
        match self {
            Self::Asks { .. } if matches!(kind, InstallKind::SetUp { .. }) => {
                &[Button::NotNow, Button::SetUp]
            }
            Self::Asks { .. } => &[Button::NotNow, Button::Install],
            Self::Ready => &[Button::Done],
            Self::NotReached => AGAIN,
            Self::NotConfirmed | Self::NotSent if can_install => AGAIN,
            Self::Refused(refusal) if can_install && refusal.can_change() => AGAIN,
            Self::Failed { why, .. } if can_install && why.can_change() => AGAIN,
            Self::Looking
            | Self::SwitchedOff { .. }
            | Self::Asked
            | Self::Runs(_)
            | Self::NotConfirmed
            | Self::NotSent
            | Self::Refused(_)
            | Self::Failed { .. }
            | Self::NoInstall(_) => CLOSE,
        }
    }
}

impl FailedWhy {
    /// Whether trying again can bring something else.
    pub(crate) fn can_change(&self) -> bool {
        *self != Self::UnsafePath
    }
}
