//! Operations that must be offered before the app shows the way to a page or control.

use crate::services::{
    AFT, ASTROCYTE, BASAL, CINGULATE, CLAUSTRUM, ENTORHINAL, INSULA, MAGIC_CONTEXT, PREFRONTAL,
};

/// A way into the app that depends on a computer's offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The person's rooms.
    Rooms,
    /// Automations.
    Flows,
    /// The catalog of things a computer can install.
    Catalog,
    /// The list of sign-ins and keys.
    SignIns,
    /// The Secrets tab in Sign-ins & keys.
    Secrets,
    /// Subscription limits.
    Quotas,
    /// The Spending Tracker's list and limits.
    Budgets,
    /// Granted permissions.
    Permissions,
    /// The history of answers and approvals.
    History,
    /// Hiring a Fonso.
    Hiring,
    /// What a Fonso is made of.
    MadeOf,
    /// What fills a Fonso's chat context.
    Context,
    /// A Fonso's shells.
    Shells,
    /// Searching a chat.
    Search,
    /// A computer's folders.
    Folders,
    /// The person's personalization settings.
    Personalization,
    /// The page of one project.
    Project,
    /// Moving a Fonso to another computer.
    Move,
}

/// An operation named by its service and its name on that service.
pub type Operation = (&'static str, &'static str);

/// Which operations must be in the computer's complete list for a part to be offered.
pub enum Needs {
    /// The page needs every operation in the list.
    All(&'static [Operation]),
    /// Each operation in the list can supply content on its own.
    Any(&'static [Operation]),
}

impl Needs {
    /// Whether a computer's offers meet this requirement.
    pub fn is_met_by(&self, offers: impl FnMut(Operation) -> bool) -> bool {
        match self {
            Self::All(operations) => operations.iter().copied().all(offers),
            Self::Any(operations) => operations.iter().copied().any(offers),
        }
    }
}

use Needs::{All, Any};

/// The way to Sign-ins & keys, including from another feature's page.
pub const SIGN_INS: Needs = All(&[(CLAUSTRUM, "connectors.list")]);

/// The reads that make each page useful, and the operations behind controls like hiring and moving.
pub const PARTS: &[(Part, Needs)] = &[
    (Part::Rooms, All(&[(PREFRONTAL, "rooms.list_for_user")])),
    (Part::Flows, All(&[(BASAL, "flow.overview")])),
    (
        Part::Catalog,
        All(&[(ENTORHINAL, "catalog.installed_watch")]),
    ),
    (Part::SignIns, SIGN_INS),
    (Part::Secrets, All(&[(CLAUSTRUM, "secret.list")])),
    (Part::Quotas, All(&[(INSULA, "usage.get")])),
    (Part::Budgets, All(&[(ASTROCYTE, "spend.limits.status")])),
    (
        Part::Permissions,
        All(&[(CINGULATE, "permissions.list_all")]),
    ),
    (Part::History, All(&[(CINGULATE, "consent.history")])),
    (Part::Hiring, All(&[(PREFRONTAL, "agent.hire")])),
    (Part::MadeOf, All(&[(PREFRONTAL, "agent.configuration")])),
    (
        Part::Context,
        Any(&[
            (MAGIC_CONTEXT, "context.watch"),
            (MAGIC_CONTEXT, "session_data.read"),
            (ASTROCYTE, "usage.steps.read"),
        ]),
    ),
    (Part::Shells, All(&[(AFT, "shells.list")])),
    (Part::Search, All(&[(MAGIC_CONTEXT, "context.search")])),
    (Part::Folders, All(&[(ENTORHINAL, "enumerate")])),
    (Part::Personalization, All(&[(ENTORHINAL, "user.get")])),
    (
        Part::Project,
        All(&[
            (ENTORHINAL, "project.get_domain"),
            (ENTORHINAL, "project.get_pack"),
        ]),
    ),
    (Part::Move, All(&[(ENTORHINAL, "agent.move")])),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::operations::kind_of;

    #[test]
    fn parts_only_need_registered_operations() {
        for (index, (part, needs)) in PARTS.iter().enumerate() {
            assert!(!PARTS[..index].iter().any(|(other, _)| part == other));
            let (All(operations) | Any(operations)) = needs;
            assert!(!operations.is_empty(), "{part:?} has no operations");
            for &(service, operation) in *operations {
                assert!(
                    kind_of(service, operation).is_some(),
                    "{part:?}: {service}/{operation}"
                );
            }
        }
    }
}
