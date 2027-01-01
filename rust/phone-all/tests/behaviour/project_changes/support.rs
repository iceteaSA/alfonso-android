//! A page with its computer, which answers at once unless a test wants something else.

pub use phone_project::*;
pub use serde_json::json;

pub use super::computer::*;

pub const ALL: Offers = Offers {
    set_kind: true,
    preview: true,
    set_pack: true,
    clear_pack: true,
};

pub fn hears(page: &mut Project, ask: AskId, reply: &Reply) -> Todo {
    match reply {
        Ok(result) => page.heard(
            ask,
            Came::Answer(json!({ "result": result }).to_string().as_bytes()),
        ),
        Err(code) => page.heard(ask, Came::Refused(code)),
    }
}

/// A change as it reaches the computer.
pub fn request(change: &Change, key: &str) -> (&'static str, String) {
    let (operation, params) = match change {
        Change::Kind(kind) => (
            "project.set_domain",
            json!({"project_id": PROJECT, "domain": kind.as_deref(), "request_key": key}),
        ),
        Change::Pack(pack) => (
            "project.set_pack",
            json!({"project_id": PROJECT, "name": *pack.name, "version": *pack.version, "request_key": key}),
        ),
        Change::DefaultPack => (
            "project.clear_pack",
            json!({"project_id": PROJECT, "request_key": key}),
        ),
    };
    (operation, params.to_string())
}

pub struct Random(pub u64);

impl Random {
    pub fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }

    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    pub fn one_of<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

/// Runs a test with these random cases. A failing one says which it was.
pub fn cases(all: std::ops::Range<u64>, mut run: impl FnMut(&mut Random)) {
    struct Name(u64);
    impl Drop for Name {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!("this was case {}", self.0);
            }
        }
    }
    for case in all {
        let _name = Name(case);
        run(&mut Random(case.wrapping_mul(0xD6E8_FEB8_6659_FD93)));
    }
}
