//! The whole app without its screens, against computers in memory.
//!
//! `world` is the place to begin: it has the computers, the network and the phone. `truth` is what is really so and `asked`
//! what the computers have really recorded, `computer` tells it as the real services do, `net` is the toy driver and
//! `entrance` what it does while the person signs in, pairs and signs out, `promises` what every driver owes, `paintings`
//! has the Fonsos' pictures, `guards` checks what is signed, and `screens` is what Kotlin does. `changing` is the way of a change to a computer. `person` does
//! things, remembers them, and looks after each step whether the pages say the truth about them. `writer` is the same person
//! as somebody who writes to Fonsos with photos and files, and has their chats, and `sharer` as somebody who shares from another
//! app, and `photographer` as somebody who answers questions with photos. `allowed` is what may be done without asking, and
//! `permitting` does the same for its page. `noting` has the documents and everybody who writes on them, and `reviews` the
//! service that keeps what they write. `library` has the files, artifacts and pictures of the computers, and looks whether what
//! is shown of them is true. `over` has what lies over a chat: a step of the work, and the search. `sites` has the pages of the web that Fonsos have made.
//! `caller` is somebody who calls a Fonso, with Android, the providers of voices, and what the computers note about each call.
//! `speaker` is somebody who speaks instead of typing, with the recorder and the services that make text of it.
//! `jobs` is Android, which starts the app for what still waits while nobody looks.
//! `removals` is the account's service for somebody who has lost a computer.
//! `slash` has the commands with "/": their service, and a person who runs them.

mod agree;
mod alerting;
mod allowed;
mod answers;
// How the client library measures the patience of a call is the same for both crates. This one doesn't need all of it.
#[allow(dead_code)]
#[path = "../../../phone-link/tests/behaviour/arrivals.rs"]
mod arrivals;
mod asked;
mod bar;
mod boards;
mod bridge;
mod changing;
mod chats;
mod commands;
mod comparing;
mod computer;
mod consent;
mod costs;
mod deleting;
mod departing;
mod desk;
mod devices;
mod dock;
mod documents;
mod doings;
mod drawn;
mod ended;
mod entrance;
mod features;
mod frozen;
mod guards;
mod histories;
mod in_calls;
mod jobs;
mod joining;
mod joining_promises;
mod leaving;
mod library;
mod measure;
mod moving;
mod naming;
mod net;
mod networks;
mod next_model;
mod noticing;
mod noting;
mod numbers;
mod over;
mod paintings;
mod patience;
mod permitting;
mod person;
mod photographer;
mod photographing;
mod pictures;
mod presence;
mod promises;
mod proposals;
mod providers;
mod rest;
mod sites;
mod slash;
mod slashing;
mod webs;
// The service with the reviews is the one that `phone-notes` is tested with.
mod adding;
mod caller;
mod calling;
mod removals;
mod removing;
#[allow(dead_code)]
#[path = "../../../phone-notes/tests/behaviour/computer.rs"]
mod reviews;
mod screens;
mod seen;
mod settings;
mod sharer;
mod sharing;
mod signed;
mod signers;
mod speaker;
mod speaking;
mod start;
mod support;
mod talking;
mod talks;
mod tapping;
mod texts;
mod toy;
mod transcripts;
mod truth;
mod unanswered;
mod unpaired;
mod whole;
mod world;
mod writer;
mod writing;

use phone_signed_fakes::computer as signing_computer;
