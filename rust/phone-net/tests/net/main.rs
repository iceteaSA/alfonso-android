//! The driver against a real protocol on this machine.
//!
//! `scene` is the place to begin: it has the phone, the computers, the service and the clock. No test measures real time or
//! waits for a fixed one. Time stands still in most of them and passes only when the test says so.

mod account;
mod adding;
mod approver;
mod calls;
mod chats;
mod comparing;
mod deleting;
mod departing;
mod departing_for_real;
mod devices;
mod end;
mod features;
mod joining;
#[path = "../../../phone-core/tests/app/joining_promises.rs"]
mod joining_promises;
mod joining_promises_kept;
mod leaving;
mod networks;
mod notices;
#[path = "../../../phone-core/tests/app/numbers.rs"]
mod numbers;
mod offers;
mod removing;
// What every driver owes. The toy driver of the core's own tests runs the same suite.
mod pairing;
mod person;
mod pieces;
mod posts;
#[path = "../../../phone-core/tests/app/promises.rs"]
mod promises;
mod promises_kept;
mod proofs;
mod proxy;
mod record;
mod relay;
mod rest;
mod restarts;
mod retired;
mod routes;
mod scene;
mod secrets;
mod sessions;
mod watches;
mod whole_way;
