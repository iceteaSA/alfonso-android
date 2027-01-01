//! Voice messages: from the held button to the words in the field.
//!
//! A person holds a button, says what they want, and lets go. The words then stand in the message field, and the person looks at
//! them and sends them. [`Voice`] decides everything between the button and the words: what is uploaded, which engine turns it into
//! text, what is written down, what stands in place of the field meanwhile, and when the file goes.
//!
//! **What somebody has said isn't lost, one recording is paid for once, and it isn't kept longer than needed.**
//!
//! It's a state machine without a connection, a clock, a thread, a microphone or a file. It knows of a file its name, its length
//! and its SHA-256, and names a piece of it by its place. It has no sentence for the person, only what a sentence has to say.
//!
//! # How it's used
//!
//! At its start the app gives everything that it finds to [`Voice::start`]. From then on it calls [`Voice::handle`] with each
//! [`Event`] and the time, does the [`Action`]s in their order, and sends [`Event::Tick`] at [`Voice::wake_at`].
//!
//! ```
//! use chat_outbox::{ComputerId, FonsoId, Now, Outcome, Standing};
//! use phone_voice::{Action, Event, Field, Found, RecordingId, Spoken, Strip, Voice};
//!
//! let at = |millis| Now { steady: millis, real: 1_800_000_000_000 + millis };
//! let mut voice = Voice::start(Found::default(), at(0));
//! let (fonso, computer) = (FonsoId::new("mila"), ComputerId::new("studio"));
//! let (id, field) = (RecordingId::new("r1"), Field::new("fonso:mila"));
//! voice.handle(Event::Computer(computer.clone(), Standing::Here), at(0));
//!
//! let begin = Event::Begin { id: id.clone(), field: field.clone(), fonso, computer, hints: None };
//! let mut actions = voice.handle(begin, at(0));
//! assert!(actions.contains(&Action::Record(id.clone())));
//! actions.extend(voice.handle(Event::LetGo(id.clone()), at(3_000)));
//! assert_eq!(voice.strip(&field), Some(Strip::Working(id.clone())));
//!
//! // This computer answers each call at once, and so does the storage.
//! let mut draft = "Mila, please!".to_owned();
//! let mut spoken = Spoken::default();
//! let mut now = 3_000;
//! while !actions.is_empty() || voice.strip(&field).is_some() {
//!     let event = if actions.is_empty() {
//!         now = voice.wake_at().unwrap();
//!         Event::Tick
//!     } else {
//!         match actions.remove(0) {
//!             Action::Write(write) => Event::Stored(write.number),
//!             Action::Measure(id) => Event::Measured { id, bytes: 96_044, sha256: "c3".repeat(32) },
//!             Action::Insert { id, text, .. } => {
//!                 let place = spoken.insert(&id, &text, &draft, 5).unwrap();
//!                 draft.insert_str(place.at, &place.text);
//!                 Event::Placed(id)
//!             }
//!             Action::Call(call) => {
//!                 let answer = match call.operation {
//!                     "context.for_agent" => {
//!                         r#"{"version":"1","terms":[],"privacy":{"transcribe":{"media":"remote_allowed"}}}"#
//!                     }
//!                     "route.select" => r#"{"decision_id":"d1","engine":{"model":"m1"}}"#,
//!                     "media.upload_begin" => r#"{"upload_id":"u1"}"#,
//!                     "media.upload_append" => r#"{"received":96044}"#,
//!                     "media.upload_commit" => {
//!                         &format!(
//!                             r#"{{"state":"committed","mime":"audio/wav","bytes":96044,"sha256":"{}"}}"#,
//!                             "c3".repeat(32)
//!                         )
//!                     }
//!                     "media.submit" => r#"{"job_id":"j1"}"#,
//!                     "media.status" => r#"{"status":"done"}"#,
//!                     _ => r#"{"text":"open the example project"}"#,
//!                 };
//!                 Event::Ended(call.number, Outcome::Answered(answer.to_owned()))
//!             }
//!             _ => continue,
//!         }
//!     };
//!     actions.extend(voice.handle(event, at(now)));
//! }
//! assert_eq!(draft, "Mila, open the example project please!");
//! assert_eq!(voice.strip(&field), None);
//!
//! // The person sends it, and the file goes.
//! let actions = voice.handle(Event::Sent(field), at(now));
//! let Some(Action::Write(write)) = actions.first() else { panic!() };
//! let actions = voice.handle(Event::Stored(write.number), at(now));
//! assert!(matches!(&actions[0], Action::Delete { id, .. } if id.as_str() == "r1"));
//! ```
//!
//! # The life of a recording
//!
//! | Step | What is written down | In place of the field |
//! |---|---|---|
//! | It's being recorded | its field, its Fonso and when it began | [`Strip::Recording`] |
//! | The finger lets go | that the person wants the text, and where speech might go at that time | [`Strip::Working`] |
//! | Something comes in between, or it runs for longer than ten minutes | that it has stopped | [`Strip::Stopped`] |
//! | It's uploaded | the upload's id | [`Strip::Working`] |
//! | The job is asked for | **the whole request, before it goes** | [`Strip::Working`] |
//! | The computer has taken it | the job's id | [`Strip::Working`] |
//! | It fails | why | [`Strip::Failed`] |
//! | The words come | the words, until they stand in the field | [`Strip::Working`] |
//! | They stand in the field | that they do | nothing |
//! | Nobody needs it any more | that the job has to be ended, or nothing | nothing |
//!
//! Each step waits until the one before it is on the storage, with one exception: the recorder begins at once.
//!
//! **When the app starts again,** a recording that was let go goes on by itself if it's younger than an hour: the person has asked
//! for the text by letting go, and Android ends apps in the back all the time. With an older one they may have typed the words
//! meanwhile, so it's offered. So is one that was still being recorded, and one that had failed.
//!
//! **Leaving the chat changes nothing.** The words go into the draft of their field, whether it's on the screen or not.
//!
//! # From the file to the words
//!
//! 1. **The word list** of the Fonso, `context.for_agent`. It's read when a chat opens and kept by its version. It says where speech
//!    may go. Without one, a finished recording asks for it first. The microphone never waits for it.
//! 2. **The engine,** `route.select`, at the Fonso's computer. When speech has to stay on the person's devices or they prefer a
//!    local model, other connected computers can offer one too, and the choice comes before **the upload,** `media.upload_*`.
//!    Otherwise choice and upload go together. Only the Fonso's computer may offer an online engine for the job.
//! 3. **The job,** `media.submit`, at the computer that chose the engine, which also gets the file.
//! 4. **The words,** `media.status` once a second and `media.result`.
//!
//! **Where speech may go** is decided by the stricter of two: what was set when it was recorded, and what is set now. Whatever a
//! computer doesn't say about it counts as the strictest. The words of the list go along only when they may leave, too, or when the
//! engine runs on the computer.
//!
//! # One job for one recording
//!
//! A job costs money. Its `client_job_id` is made of the recording's id, and under the same id the computer never begins a second
//! one. So the same request goes out again after a lost answer, and the same id after a refusal, which proves that nothing runs. The
//! next id is used only when a job has ended without a text. There are two ends that nobody can see: the computer says for good that
//! it doesn't know the job, or it isn't paired any more and the person taps "Try again".
//!
//! **A decision that has expired** is made anew once, under the same id. Only the computer says that it has: its clock isn't the
//! phone's.
//!
//! **A local engine that couldn't do the job** can be replaced once without asking the person. The next choice leaves it out on
//! that computer. The recording keeps track of that choice and the first reason, so ending the app doesn't give it more tries.
//!
//! # What the caller has to do
//!
//! - **Send [`Event::Tick`] only when no other event waits.** An answer that is there already counts more than the time that is over.
//! - **Store in the order given,** and the drafts of the fields in the same order between the [`Write`]s. A message that is sent
//!   goes to the storage after the [`Event::Placed`] of its words was handled.
//! - **Store a draft together with its [`Spoken`],** and keep with a message which recordings its words came from for as long as the
//!   message itself. [`Found::in_fields`] and [`Found::sent`] are made of these.
//! - **Say [`Event::Holds`] when fewer recordings have words in a field than before,** and [`Event::Sent`] when the outbox has taken them.
//! - **Mention every computer after a start,** also one that isn't paired any more.
//! - **Send `route.select` as a change,** as [`phone_wire::operations`] says. When its answer gets lost, the client library looks at what
//!   it has done. If that stays unknown too, another choice is made, and nobody uses the first one.
//!
//! # The way through the crate
//!
//! `events` is what goes in and out. `spoken` is where words go in a field, and which parts of it are spoken. `failure` is why there is
//! no text. `recording` is one recording: what is kept of it, and what one try knows. `lists` are the word lists. `machine` is all of
//! them: what an answer means, and what comes next. `wire` makes the parameters and reads the answers. `limits` has every span and size,
//! and `clock` says when somebody has to wake us.

#[cfg(test)]
mod cause_tests;
mod clock;
mod events;
mod failure;
mod limits;
mod lists;
mod machine;
mod recording;
mod spoken;
mod wire;

pub use events::{
    Action, Call, CallId, Change, Event, Field, Found, Gone, NotBegun, Record, RecordingId,
    Stopped, Strip, Write, WriteId,
};
pub use failure::{Failure, Offers, Why};
pub use machine::{Recorded, Voice};
pub use speech_hints::Context as HintContext;
pub use spoken::{Insertion, Spoken};
pub use upload_pieces::{Piece, PieceForm};
pub use wire::NEEDED;
