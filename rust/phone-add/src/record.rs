use add_computer_page::Kept;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::{AddView, Bytes, Destination, Facts, Link, Now, Pairing, Phase, Record};

const VERSION: u32 = 1;

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct Row {
    version: u32,
    pub(crate) request: String,
    pub(crate) account: String,
    page: Bytes,
    pub(crate) decision: Option<Decision>,
    pub(crate) ready: Option<Ready>,
    pub(crate) approved: Option<AddView>,
    pub(crate) cancel: Option<Bytes>,
}

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct Decision {
    pub(crate) facts: Facts,
    pub(crate) pairing: Pairing,
    pub(crate) message: Bytes,
    pub(crate) approval: Option<Bytes>,
    pub(crate) statement: Option<UnsignedDelivery>,
    pub(crate) recipients: Vec<Recipient>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) prior_pairing: Option<i64>,
    pub(crate) sent_at: u64,
    pub(crate) boot: u64,
}

impl Decision {
    pub(crate) fn in_time(&self, now: Now) -> bool {
        self.boot == now.boot && now.steady.saturating_sub(self.sent_at) <= 60_000
    }
}

/// A signature must not be made into a delivery until the exchange accepts message 4.
#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct UnsignedDelivery {
    pub(crate) text: Bytes,
    pub(crate) der: Bytes,
    pub(crate) approval_hash: Option<[u8; 32]>,
}

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct Recipient {
    pub(crate) destination: Destination,
    pub(crate) reply: Option<Reply>,
    pub(crate) answered: bool,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
pub(crate) enum Reply {
    Waiting,
    LetsInAt(i64),
    AsksThere,
    Removed,
    PairedAlready,
    TooLate,
    Refused,
    NeedsUpdate,
    Connected,
}

impl From<Link> for Reply {
    fn from(link: Link) -> Self {
        use add_computer_page::NotTaken;
        match link {
            // This phone never hears whether another computer is on.
            Link::Connected | Link::ConnectedWhenOn => Self::Connected,
            Link::Waiting => Self::Waiting,
            Link::LetsInAt(at) => Self::LetsInAt(at),
            Link::AsksThere => Self::AsksThere,
            Link::NeedsUpdate => Self::NeedsUpdate,
            Link::NotTaken(NotTaken::RemovedThere) => Self::Removed,
            Link::NotTaken(NotTaken::PairedAlready) => Self::PairedAlready,
            Link::NotTaken(NotTaken::TooLate) => Self::TooLate,
            Link::NotTaken(NotTaken::Other) => Self::Refused,
        }
    }
}

impl From<Reply> for Link {
    fn from(reply: Reply) -> Self {
        use add_computer_page::NotTaken;
        match reply {
            Reply::Waiting => Self::Waiting,
            Reply::LetsInAt(at) => Self::LetsInAt(at),
            Reply::AsksThere => Self::AsksThere,
            Reply::NeedsUpdate => Self::NeedsUpdate,
            Reply::Removed => Self::NotTaken(NotTaken::RemovedThere),
            Reply::PairedAlready => Self::NotTaken(NotTaken::PairedAlready),
            Reply::TooLate => Self::NotTaken(NotTaken::TooLate),
            Reply::Refused => Self::NotTaken(NotTaken::Other),
            Reply::Connected => Self::Connected,
        }
    }
}

/// The presence of this field never authorizes release on its own. The store's phase must match.
#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct Ready {
    pub(crate) statement: Option<Delivery>,
}

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct Delivery {
    pub(crate) array: Bytes,
    pub(crate) body: Bytes,
}

impl Row {
    pub(crate) fn new(account: String, request: String, kept: &Kept) -> Self {
        Self {
            version: VERSION,
            request,
            account,
            page: page_bytes(kept),
            decision: None,
            ready: None,
            approved: None,
            cancel: None,
        }
    }

    pub(crate) fn with_page(&self, kept: &Kept) -> Self {
        Self {
            page: page_bytes(kept),
            ..self.clone()
        }
    }

    pub(crate) fn open(record: &Record) -> Option<(Self, Phase, Kept)> {
        let row: Self = serde_json::from_slice(record.content.expose()).ok()?;
        let kept = Kept::from_text(std::str::from_utf8(row.page.expose()).ok()?);
        let phase = phase(&kept)?;
        if row.version != VERSION
            || phase as u32 != record.phase
            || kept.request()? != row.request
            || !request_id(&row.request)
        {
            return None;
        }
        if phase != Phase::Deciding {
            let decision = row.decision.as_ref()?;
            let ready = row.ready.as_ref()?;
            if decision.facts.request != row.request
                || decision.pairing.request != row.request
                || decision.facts.account != row.account
                || decision.pairing.approval.account.id != row.account
                || ready.statement.is_some() == decision.recipients.is_empty()
                || decision.approval.is_some() == decision.pairing.computer.member.is_some()
            {
                return None;
            }
        }
        Some((row, phase, kept))
    }

    pub(crate) fn encode(&self) -> Option<Bytes> {
        json(self)
    }

    pub(crate) fn wiped(&mut self) {
        self.decision = None;
        self.ready = None;
        self.approved = None;
        self.cancel = None;
    }
}

pub(crate) fn read_request(record: &Record) -> Option<String> {
    #[derive(Deserialize)]
    struct Header {
        request: String,
    }
    let header: Header = serde_json::from_slice(record.content.expose()).ok()?;
    request_id(&header.request).then_some(header.request)
}

pub(crate) fn phase(kept: &Kept) -> Option<Phase> {
    use add_computer_page::Phase as PagePhase;
    Some(match kept.phase()? {
        PagePhase::Deciding => Phase::Deciding,
        PagePhase::Approving => Phase::Approving,
        PagePhase::Added => Phase::Added,
        PagePhase::Removing => Phase::Removing,
    })
}

pub(crate) fn request_id(text: &str) -> bool {
    text.len() == 26
        && text.starts_with(|first: char| matches!(first, '0'..='7'))
        && text.bytes().all(|c| matches!(c, b'0'..=b'9' | b'A'..=b'H' | b'J'..=b'K' | b'M'..=b'N' | b'P'..=b'T' | b'V'..=b'Z'))
}

fn page_bytes(kept: &Kept) -> Bytes {
    Bytes::new(kept.to_text().into_bytes())
}

pub(crate) fn json(value: &impl Serialize) -> Option<Bytes> {
    use std::io::{self, Write as _};
    struct Count(usize);
    impl io::Write for Count {
        fn write(&mut self, data: &[u8]) -> io::Result<usize> {
            self.0 = self
                .0
                .checked_add(data.len())
                .ok_or_else(|| io::Error::other("size overflow"))?;
            Ok(data.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    // Reserve the entire buffer up front so growth does not abandon a copy of a signature.
    let mut count = Count(0);
    serde_json::to_writer(&mut count, value).ok()?;
    let mut bytes = Zeroizing::new(Vec::new());
    bytes.try_reserve_exact(count.0).ok()?;
    serde_json::to_writer(bytes.by_ref(), value).ok()?;
    Some(Bytes::new(std::mem::take(&mut *bytes)))
}
