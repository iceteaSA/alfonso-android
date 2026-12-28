//! The names of the operations that aren't in the shared rules, and the words of this crate.
//!
//! The shared rules make every parameter of the reading of a chat.

/// Stands in the chat when its service doesn't answer.
pub const NOT_ANSWERING: &str = "Chat Views isn\u{2019}t answering. The app tries again.";

/// Takes back messages that were refused, or of which nobody can say whether they arrived.
pub(crate) const TAKE_BACK: &str = "session.chat_take_back";

/// Reads entries by their names, among other things. The shared rules read a chat by it, too.
pub(crate) const READ: &str = "session.chat_read";

/// One message of a chat, whole.
pub(crate) const PAGE: &str = "session.transcript_page";

/// What the maker of a tool has kept for the page of a call.
pub(crate) const DETAIL: &str = "session.tool_detail";

/// Something that the maker's page of a call shows as it is now, by the name that the view of the tool declares it with.
pub(crate) const VIEW_READ: &str = "session.view_read";

/// The runner that a session is recorded with, at Entorhinal.
pub(crate) const FIND_RUNNER: &str = "agent.session_for_harness";

/// The commands of a Fonso, at Agent Foundational Toolkit.
pub(crate) const SHELLS: &str = "shells.watch";

/// What one of them prints.
pub(crate) const SHELL_OUTPUT: &str = "shells.output";

/// One question, whole, at Prefrontal.
pub(crate) const QUESTION: &str = "ask.get";

/// Finds messages by their words, at Magic Context.
pub(crate) const SEARCH: &str = "context.search";
