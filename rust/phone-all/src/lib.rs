//! The features of the app: the pages that the core carries without knowing them.
//!
//! **The list below is the only place that names all of them.** Each has one file here, which joins its crate of rules to the trait of
//! `phone-feature`: it puts the crate's own events and orders into those of the trait and decides nothing. How to write one stands in
//! `phone-feature/README.md`.
//!
//! The core gets [`all`] in its `Outside`. Whoever stands between the core and the screens makes a command out of an [`Open`] or an
//! [`Input`], and a [`Page`] out of what the core gives.

#[macro_use]
mod list;
mod artifacts;
mod automations;
mod budgets;
mod catalog;
mod connections;
mod context;
mod faces;
mod folders;
mod hiring;
mod history;
mod journey;
mod makeup;
mod makeup_preview;
mod members;
mod models;
pub mod notices;
mod panel;
mod profile;
mod programs;
mod project;
mod quotas;
mod reach;
mod reasoned;
mod recovery;
mod restore;
mod run;
mod secrets;
mod setup;
pub mod shells;
mod signins;
#[cfg(feature = "small")]
mod small;
mod threads;
pub mod verify;
pub mod worker;

use phone_feature::{Boxed, Feature, Parcel, Random};

features! {
    Programs: programs::Programs;
    Run: run::Run;
    Budgets: budgets::Budgets;
    SignIns: signins::SignIns;
    Secrets: secrets::Secrets;
    Shells: shells::Shells;
    Verify: verify::Verify;
    Folders: folders::Folders;
    History: history::History;
    Profile: profile::Profile;
    Reach: reach::Reach;
    Hiring: hiring::Hiring;
    Setup: setup::Setup;
    Journey: journey::Journey;
    Automations: automations::Automations;
    Project: project::Projects;
    Makeup: makeup::Makeup;
    MakeupPreview: makeup_preview::MakeupPreview;
    Context: context::Context;
    Notices: notices::Notices;
    Quotas: quotas::Quotas;
    Panel: panel::Panel;
    Catalog: catalog::Catalog;
    Connections: connections::Connections;
    Recovery: recovery::Recovery;
    Threads: threads::Threads;
    Artifacts: artifacts::Artifacts;
    Members: members::Members;
    Worker: worker::Worker;
    Restore: restore::Restore;
    #[cfg(feature = "small")]
    Small: small::Small;
}

pub use artifacts::{ArtifactOpens, Artifacts, ArtifactsPage, OnArtifacts, OpenArtifacts};
pub use automations::{Automations, AutomationsPage, OnAutomations};
pub use budgets::{Budgets, BudgetsPage, OnBudgets};
pub use catalog::{
    Catalog, CatalogPage, Drawn, OnCatalog, OpenCatalog, PackagePage, Picture as PackagePicture,
};
pub use connections::{Connections, ConnectionsAt, ConnectionsPage, OnConnections, OpenConnection};
pub use context::{
    Context, ContextOf, ContextOn, ContextPage, ContextShown, ContextTab, ContextView, OnContext,
    OpenContext, StepsPiece,
};
pub use faces::FaceOf;
pub use folders::{Folders, FoldersPage, OnFolders};
pub use hiring::{
    ComputerOfPlaces, HireOf, Hiring, HiringAt, HiringPage, OnHiring, OpenHiring, PlacesPage,
    ProposalNow, ReadNow,
};
pub use history::{History, HistoryPage, OnHistory, OpenAnswer, OpenHistory};
pub use journey::{Journey, JourneyPage, OnJourney, OpenJourney};
pub use makeup::{MadeOn, Makeup, MakeupPage, MakeupRefused, OnMakeup, OpenMakeup, OpenTool, Whom};
pub use makeup_preview::{
    MakeupPreview, MakeupPreviewPage, OnMakeupPreview, OpenMakeupPreview, PreviewState,
};
pub use members::{Members, MembersComputer, MembersPage};
pub use models::NameOfModel;
pub use notices::{Notices, NoticesPage, OpenNotices};
pub use panel::{OpenPanel, Panel, PanelPage};
pub use phone_budgets::What as BudgetsRow;
pub use phone_context::{
    Fills as ContextFills, Older as ContextOlder, StepsStand as ContextStepsStand,
};
pub use phone_feature::Typed;
pub use phone_threads::{Phase as ThreadPhase, Side as ThreadSide, Urgency as ThreadUrgency};
pub use profile::{OnProfile, OpenProfile, Profile, ProfilePage};
pub use programs::{
    CardOfMessage, NeedsOfSignIn, OnPrograms, OpenPrograms, Programs, ProgramsPage, RefusedMessage,
};
pub use project::{OnProject, OpenProject, ProjectPage, Projects};
pub use quotas::{OnQuotas, OpenAccount, OpenQuotas, Quotas, QuotasComputer, QuotasPage};
pub use reach::{OnReach, OpenReach, Reach, ReachAt, ReachPage};
pub use recovery::{
    CardNow, CardPage, FilePage, MakingNow, OnRecovery, OpenRecovery, Recovery, RecoveryPage,
    UnfinishedFile,
};
pub use restore::{OnRestore, OpenRestore, Restore, RestorePage};
pub use run::{OnRun, OpenRun, Run, RunPage, RunsOn, StartedBy};
pub use secrets::{OnSecrets, OpenSecrets, Secrets, SecretsFonso, SecretsPage};
pub use setup::{OnSetup, OpenSetup, Setup, SetupPage, SetupRefused};
pub use signins::{LinkedServices, OnSignIns, SignIns, SignInsAt, SignInsPage};
pub use threads::{OnThread, OpenThread, Threads, ThreadsPage};

/// The example, for its tests.
#[cfg(feature = "small")]
#[doc(hidden)]
pub use small::{OnSmall, Small};
