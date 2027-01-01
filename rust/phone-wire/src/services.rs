//! A call names the service that it's for. One to any other name reaches nobody.

use std::collections::{BTreeMap, BTreeSet};

/// Agent Foundational Toolkit: the commands that the Fonsos run.
pub const AFT: &str = "aft";

/// The Spending Tracker: what was really spent, and the limits for it.
pub const ASTROCYTE: &str = "astrocyte";

/// Fonsos and Projects: who there is, where each one lives, and in which chat.
pub const ENTORHINAL: &str = "entorhinal";

/// It finds messages by their words.
pub const MAGIC_CONTEXT: &str = "magic-context";

/// Fonsos, their questions, rooms and notices.
pub const PREFRONTAL: &str = "prefrontal";

/// The chats, whichever program runs them.
pub const OCCIPITAL: &str = "occipital";

/// The abilities: what a Fonso may read or do on the computer itself, such as its calendars.
pub const CEREBELLUM: &str = "cerebellum";

/// Voice and Media: speech, dictation and calls.
pub const COLLICULUS: &str = "colliculus";

/// Model Routing: which model a job gets.
pub const STRIATUM: &str = "striatum";

/// The approvals.
pub const CINGULATE: &str = "cingulate";

/// The Credential Vault.
pub const CLAUSTRUM: &str = "claustrum";

/// Service Connections: the services that the plugins of a computer reach, and what the Fonsos may do there.
pub const PLEXUS: &str = "plexus";

/// The program that runs the plugins' own servers on the computer, each in its sandbox.
pub const MCP_STDIO_ADAPTER: &str = "mcp-stdio-adapter";

/// Connected Devices: the pairing, and the keys of the paired phones.
pub const CALLOSUM: &str = "callosum";

/// The Model Catalog: the providers, their models, plans and prices.
pub const FUSIFORM: &str = "fusiform";

/// Third-Party Harnesses: the programs that some models only work through, such as Claude Code.
pub const THALAMUS: &str = "thalamus-harness";

/// Automations: what runs by itself in the name of a person. On the wire each one is a flow.
pub const BASAL: &str = "basal";

/// Usage Limits: how much of each subscription is used, and its saved resets.
pub const INSULA: &str = "insula";

/// Words in `capabilities.provides`, by service, for one computer's session.
pub type ServiceWords = BTreeMap<String, BTreeSet<String>>;

macro_rules! words {
    ($($(#[$doc:meta])* $variant:ident : $service:ident, $name:ident = $text:literal;)+) => {
        $($(#[$doc])* pub const $name: &str = $text;)+

        /// A catalog capability that the phone uses, from the service that implements it.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Word {
            $($(#[$doc])* $variant,)+
        }

        impl Word {
            /// Every word the driver must pass on, declared together with its service.
            pub const ALL: &[Self] = &[$(Self::$variant,)+];

            /// The service and wire spelling of this word.
            pub const fn pair(self) -> (&'static str, &'static str) {
                match self { $(Self::$variant => ($service, $name),)+ }
            }
        }
    };
}

words! {
    /// Chat Views can wake a sleeping Fonso when a message arrives.
    WakesSleeping: OCCIPITAL, WAKES_SLEEPING = "wakes-sleeping/v1";
    /// Agent Coordination records when the person wrote the message.
    PersonWrote: PREFRONTAL, PERSON_WROTE = "person-wrote/v1";
    /// Agent Coordination offers controls for a worker's execution.
    WorkerControl: PREFRONTAL, WORKER_CONTROL = "worker-control/v1";
    /// The Spending Tracker answers the smaller questions that Budgets needs.
    BudgetScreen: ASTROCYTE, BUDGET_SCREEN = "budget-screen/v1";
    /// The Spending Tracker gives the newest steps together with their place in the live feed.
    UsageStepsSummary: ASTROCYTE, USAGE_STEPS_SUMMARY = "usage-steps-summary/v1";
    /// A vault can delete a synced password saved on a different computer. Only its own word counts for it.
    DeleteElsewhere: CLAUSTRUM, DELETE_ELSEWHERE = "secret-delete-elsewhere/v1";
    /// A vault can change the websites of a saved key, and replace the key without ending its permissions.
    EditsKeys: CLAUSTRUM, EDITS_KEYS = "secret-edit/v1";
    /// A vault can say which keys and passwords a computer had, if it was asked before that computer left the account.
    SecretCopies: CLAUSTRUM, SECRET_COPIES = "secret-copies/v1";
    /// Voice and Media accepts the person's language in a token request.
    RealtimeLanguages: COLLICULUS, REALTIME_LANGUAGES = "realtime-languages/v1";
    /// Automations delivers notices for assigned mail.
    MailDelivery: BASAL, MAIL_DELIVERY = "mail-delivery/v1";
    /// Agent Coordination can tell a Fonso about assigned mail.
    MailNotices: PREFRONTAL, MAIL_NOTICES = "mail-notices/v1";
    /// Service Connections can offer Gmail addresses for assignment.
    GmailAddresses: PLEXUS, GMAIL_ADDRESSES = "gmail-addresses/v1";
    /// Connected Devices can tell which versions of CortexKit's parts run on its computer. It says so also when the person has switched that
    /// off for this phone.
    ComputerRead: CALLOSUM, COMPUTER_READ = "computer-read/v1";
}

fn has(words: &ServiceWords, word: Word) -> bool {
    let (service, name) = word.pair();
    words.get(service).is_some_and(|known| known.contains(name))
}

/// Service words that a feature can use to choose how it talks to a computer in this session.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Extras {
    /// Agent Coordination offers worker control.
    pub worker_control: bool,
    /// The Spending Tracker offers the smaller questions for Budgets.
    pub budget_screen: bool,
    /// The Spending Tracker offers a snapshot of the steps and its live position.
    pub usage_steps_summary: bool,
    /// The vault can delete a password saved on another computer.
    pub deletes_elsewhere: bool,
    /// The vault can change a saved key.
    pub edits_keys: bool,
    /// The vault can name what a computer had.
    pub names_copies: bool,
    /// Voice and Media accepts languages when starting a call.
    pub realtime_languages: bool,
    /// Automations delivers notices for assigned mail.
    pub mail_delivery: bool,
    /// Agent Coordination can tell a Fonso about assigned mail.
    pub mail_notices: bool,
    /// Service Connections can offer Gmail addresses for assignment.
    pub gmail_addresses: bool,
    /// Connected Devices is new enough to tell which versions run on its computer. Whether it tells this phone, its operations say.
    pub computer_read: bool,
}

impl Extras {
    /// Reads the words for the services that offer them in this session.
    pub fn of(words: &ServiceWords) -> Self {
        Self {
            worker_control: has(words, Word::WorkerControl),
            budget_screen: has(words, Word::BudgetScreen),
            usage_steps_summary: has(words, Word::UsageStepsSummary),
            deletes_elsewhere: has(words, Word::DeleteElsewhere),
            edits_keys: has(words, Word::EditsKeys),
            names_copies: has(words, Word::SecretCopies),
            realtime_languages: has(words, Word::RealtimeLanguages),
            mail_delivery: has(words, Word::MailDelivery),
            mail_notices: has(words, Word::MailNotices),
            gmail_addresses: has(words, Word::GmailAddresses),
            computer_read: has(words, Word::ComputerRead),
        }
    }
}

/// Both services have to support waking from a message on this computer.
pub fn wakes_sleeping(words: &ServiceWords) -> bool {
    has(words, Word::WakesSleeping) && has(words, Word::PersonWrote)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waking_needs_both_words_from_their_own_services() {
        let mut words = ServiceWords::from([(
            PREFRONTAL.into(),
            [WAKES_SLEEPING.into(), PERSON_WROTE.into()].into(),
        )]);
        assert!(!wakes_sleeping(&words));
        words.insert(OCCIPITAL.into(), [WAKES_SLEEPING.into()].into());
        assert!(wakes_sleeping(&words));
        words.remove(PREFRONTAL);
        assert!(!wakes_sleeping(&words));
    }
}
