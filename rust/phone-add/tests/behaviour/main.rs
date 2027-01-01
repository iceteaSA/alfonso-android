//! Tests the phone machine against its own clocks, service, peers, and a crashable store.

use add_computer_page as page;
use cortexkit_add_computer as exchange;
use phone_add::*;

mod fakes;
mod notices;
mod rules;
mod worlds;
