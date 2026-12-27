//! The makers' stand-in for the account's service as a program, for a throwaway computer on which a real, released CortexKit runs.
//!
//! `stand_in 127.0.0.1:4700 FOLDER` listens there and writes `token` and `context` into the folder: a sign-in of somebody, with which
//! `ck callosum enroll` lets the computer join. Everything that happens is a line on the output. Everybody in the account is invented.
//!
//! With `fake` as a third word there's an invented computer, too. It writes its `code` and its `address`, and takes the four words
//! from `words`. That shows whether the phone's side works before a real computer is asked.

use std::fs::OpenOptions;
use std::io::Write as _;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;

use phone_net::fakes::{Device, FakeComputer, FakeService};
use tokio::runtime::Builder;

fn main() {
    let mut given = std::env::args().skip(1);
    let at = given.next().expect("an address");
    let folder = given.next().expect("a folder");
    let runtime = Builder::new_multi_thread().enable_all().build();
    let runtime = runtime.expect("a runtime");
    let service = FakeService::start_at(runtime.handle(), &at);
    let (token, context) = service.signs_somebody_in();
    for (name, text) in [("token", token), ("context", context)] {
        let mut file = OpenOptions::new();
        let file = file.write(true).create(true).truncate(true).mode(0o600);
        let mut file = file.open(Path::new(&folder).join(name)).expect("a file");
        file.write_all(text.as_bytes()).expect("it's written");
    }
    println!("listens at {}", service.url());
    if given.next().as_deref() == Some("fake") {
        let computer = FakeComputer::start(runtime.handle());
        service.lists(&[Device::new(computer.key(), "studio")]);
        let folder = Path::new(&folder).to_owned();
        std::fs::write(folder.join("address"), computer.address()).expect("a file");
        std::fs::write(folder.join("code"), computer.shows_code()).expect("a file");
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(std::time::Duration::from_millis(100));
                let words = std::fs::read_to_string(folder.join("words")).unwrap_or_default();
                let words: Vec<String> = words.split(' ').map(str::to_owned).collect();
                if let Ok(words) = <[String; 4]>::try_from(words) {
                    println!("the words are right: {}", computer.types(&words));
                    return computer;
                }
            }
        });
    }
    runtime.block_on(async {
        let mut told = 0;
        loop {
            service.until(|log| log.len() > told).await;
            for seen in &service.log()[told..] {
                println!("{seen:?}");
                told += 1;
            }
        }
    });
}
