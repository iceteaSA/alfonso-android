//! Only the appearance, words and available actions of an outbox message go to a screen.

use std::{collections::BTreeMap, sync::Arc};

use chat_outbox::{Command, Message, Room, State, To};
pub use chat_outbox::{ComputerId, FonsoId};
use outbox_words::{Around, Device, Names};
pub use outbox_words::{Help, Says};
use sentences::{Language, Sentence};

/// The names and device settings that can change a reason without changing the message.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Words {
    /// The phone's language.
    pub language: Language,
    /// Whether the phone itself is disconnected.
    pub is_offline: bool,
    /// How the app names its computers, including names used by services.
    pub computers: Arc<BTreeMap<ComputerId, Arc<str>>>,
    /// The Fonso's name, and where its chat is, if known.
    pub fonsos: Arc<BTreeMap<FonsoId, FonsoName>>,
    /// Display names keyed by `provider/model`.
    pub models: Arc<ModelNames>,
}

/// Display labels of the models named in the model picker.
pub type ModelNames = BTreeMap<Arc<str>, Arc<str>>;

/// The parts of a Fonso's listing that can appear in the words of a message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FonsoName {
    /// The Fonso's displayed name.
    pub name: Option<Arc<str>>,
    /// The computer a message for the Fonso would go to.
    pub on: Option<ComputerId>,
}

impl Words {
    /// Who can help with a message. A refusal belongs to the computer that gave it, even after a move.
    pub fn help_on<'a>(&'a self, message: &'a Message) -> Option<&'a ComputerId> {
        if let Some(at) = &message.refused_by {
            return Some(&at.computer);
        }
        match &message.to {
            To::Fonso { fonso, .. } => self.fonsos.get(fonso)?.on.as_ref(),
            To::Chat { chat, .. } => Some(&chat.computer),
            To::Room { room, .. } => Some(&room.computer),
        }
    }

    /// How this phone would show a message. The room's own page supplies its title.
    pub fn show(&self, message: &Message, room: Option<&str>) -> MessageStanding {
        let names = NamesOnPage { words: self, room };
        let fonso_is_on = match &message.to {
            To::Fonso { fonso, .. } => message
                .refused_by
                .as_ref()
                .map(|at| &at.computer)
                .or_else(|| self.fonsos.get(fonso).and_then(|it| it.on.as_ref())),
            _ => None,
        };
        MessageStanding::of(
            message,
            &Around {
                language: self.language,
                device: Device::AndroidPhone,
                is_offline: self.is_offline,
                names: &names,
                fonso_is_on,
            },
        )
    }
}

#[cfg(test)]
mod tests;

struct NamesOnPage<'a> {
    words: &'a Words,
    room: Option<&'a str>,
}

impl Names for NamesOnPage<'_> {
    fn fonso(&self, id: &FonsoId) -> Option<String> {
        self.words
            .fonsos
            .get(id)?
            .name
            .as_deref()
            .map(str::to_owned)
    }

    fn computer(&self, id: &ComputerId) -> Option<String> {
        self.words.computers.get(id).map(|it| it.to_string())
    }

    fn room(&self, _: &Room) -> Option<String> {
        self.room.map(str::to_owned)
    }

    fn model(&self, provider: &str, model: &str) -> Option<String> {
        self.words
            .models
            .get(format!("{provider}/{model}").as_str())
            .map(|it| it.to_string())
    }
}

/// How a message looks, independently of what it says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageLook {
    /// Still on its way.
    OnItsWay,
    /// Waiting on this device.
    Waiting,
    /// The computer has it, but it isn't in the list yet.
    Taken,
    /// It won't go any further by itself.
    Stopped,
}

/// The part of a message that explains its progress, or lack of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageStanding {
    /// The appearance of the status.
    pub stands: MessageLook,
    /// The reason, if there is anything to say.
    pub says: Option<Says>,
    /// The available commands, with their labels in display order.
    pub buttons: Vec<(Command, Sentence)>,
    /// The computer's code for a stopped message, for diagnostics only.
    pub code: Option<String>,
}

impl MessageStanding {
    /// The words depend on where they're read, but the available commands come from the outbox.
    pub fn of(message: &Message, around: &Around<'_>) -> Self {
        let (stands, code) = match &message.state {
            State::OnItsWay => (MessageLook::OnItsWay, None),
            State::Waiting { .. } => (MessageLook::Waiting, None),
            State::Taken { .. } => (MessageLook::Taken, None),
            State::Stopped { code, .. } => (MessageLook::Stopped, code.clone()),
        };
        Self {
            stands,
            says: outbox_words::message(&message.state, &message.to, around),
            buttons: outbox_words::buttons(&message.offers, around.language),
            code,
        }
    }
}
