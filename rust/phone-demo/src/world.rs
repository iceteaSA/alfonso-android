//! A world as it was written: its index and its files, checked as a whole when it's loaded.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;
use std::io::Read as _;
use std::num::NonZeroU64;

use flate2::read::DeflateDecoder;
use phone_core::phone_feature::Offers;
use phone_core::{Call, Command, Kind, Membership, Millis, PairedComputer, Post};
use phone_wire::operations::OPERATIONS;
use serde::Deserialize;
use serde_json::Value;

use crate::body::{Body, Mark, Template};
use crate::moments::Moments;

#[cfg(feature = "test-world")]
include!(concat!(env!("OUT_DIR"), "/files.rs"));

const DEMO: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/demo.deflate"));

fn inflate_demo() -> Vec<u8> {
    let mut bytes = Vec::new();
    DeflateDecoder::new(DEMO)
        .read_to_end(&mut bytes)
        .expect("the embedded demo stream");
    bytes
}

/// Each entry is two length-prefixed byte slices: its path and its body (see `build.rs`).
fn unpack(mut bytes: &[u8]) -> Files<'_> {
    fn next<'a>(rest: &mut &'a [u8]) -> &'a [u8] {
        let (len, bytes) = rest.split_first_chunk().expect("a packed length");
        let (value, left) = bytes.split_at(u32::from_le_bytes(*len) as usize);
        *rest = left;
        value
    }
    let mut files = Files::new();
    while !bytes.is_empty() {
        let name = str::from_utf8(next(&mut bytes)).expect("a packed UTF-8 path");
        files.insert(name, next(&mut bytes));
    }
    files
}

#[cfg(test)]
mod packed {
    use std::fs;
    use std::hint::black_box;
    use std::path::Path;
    use std::time::{Duration, Instant};

    use super::{DEMO, World, inflate_demo, unpack};

    #[test]
    fn alfonso_archive_preserves_every_body() {
        fn count_files(root: &Path) -> usize {
            fs::read_dir(root)
                .expect("world directory")
                .map(|entry| {
                    let entry = entry.expect("world entry");
                    if entry.path().is_dir() {
                        count_files(&entry.path())
                    } else {
                        1
                    }
                })
                .sum()
        }

        let bytes = inflate_demo();
        let files = unpack(&bytes);
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("alfonso");
        // The provenance and the reader's guide are not replay packets.
        assert_eq!(files.len() + 2, count_files(&folder));
        for (path, body) in &files {
            assert_ne!(*path, "README.md");
            assert_ne!(*path, "SHA256SUMS");
            assert_eq!(
                *body,
                fs::read(folder.join(path)).expect("original body"),
                "{path}"
            );
        }

        if std::env::var_os("ALFONSO_DEMO_TRACE").is_some() {
            let median = |measure: &mut dyn FnMut()| -> Duration {
                measure();
                let mut samples = [Duration::ZERO; 31];
                for sample in &mut samples {
                    let before = Instant::now();
                    measure();
                    *sample = before.elapsed();
                }
                samples.sort_unstable();
                samples[samples.len() / 2]
            };
            let bodies: usize = files.values().map(|body| body.len()).sum();
            let unpacking = median(&mut || {
                let bytes = inflate_demo();
                black_box(unpack(&bytes));
            });
            let loading = median(&mut || {
                black_box(World::demo(1_900_000_000_000));
            });
            println!(
                "{} files, {bodies} body bytes, {} packed bytes, {} inflated bytes ({} reserved); median of 31: unpack {unpacking:?}, load {loading:?}",
                files.len(),
                DEMO.len(),
                bytes.len(),
                bytes.capacity()
            );
        }
    }
}

/// The format that this player plays, see `FORMAT.md`.
const FORMAT: u32 = 3;

/// The files of a world by their paths, with `/` between the parts.
pub type Files<'a> = BTreeMap<&'a str, &'a [u8]>;

/// What is wrong with a world. It can only be a mistake of whoever has written it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mistake(String);

impl fmt::Display for Mistake {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the world can't be played: {}", self.0)
    }
}

impl std::error::Error for Mistake {}

fn mistake<T>(what: impl Into<String>) -> Result<T, Mistake> {
    Err(Mistake(what.into()))
}

/// The index as it stands in its file.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Index {
    mark: String,
    format: u32,
    starts_at: Millis,
    still_at: Millis,
    delay: Millis,
    clock: Clock,
    moments: Vec<String>,
    names: HashMap<String, String>,
    computers: Vec<Computer>,
    #[serde(default)]
    lists: BTreeMap<String, BTreeMap<String, Vec<String>>>,
    steps: Vec<WrittenStep>,
    changes: Vec<WrittenChange>,
    instead: Instead,
    posts: Vec<Posted>,
}

/// Which file takes the place of another one once a fact holds. The facts are in the order of their names.
type Instead = BTreeMap<String, BTreeMap<String, String>>;

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Clock {
    Own,
    Now,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Computer {
    /// How the index calls it.
    pub id: String,
    pub key: String,
    pub name: String,
    #[serde(rename = "box")]
    pub box_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Posted {
    computer: String,
    room: String,
    text: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenStep {
    at: Millis,
    computer: String,
    reachable: Option<bool>,
    #[serde(default)]
    restarts: bool,
    #[serde(default)]
    answers: BTreeMap<String, String>,
    #[serde(default)]
    opens: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    notices: BTreeMap<String, Vec<String>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenChange {
    computer: String,
    call: String,
    #[serde(default)]
    when: BTreeMap<String, Value>,
    nth: Option<NonZeroU64>,
    /// Null stands for a service that isn't ready. So whoever forgets the member must hear of it, and it isn't taken for null.
    #[serde(deserialize_with = "Option::deserialize")]
    reply: Option<String>,
    #[serde(default)]
    ends: Vec<String>,
    #[serde(default)]
    makes: Vec<String>,
    #[serde(default)]
    adds: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    tells: Vec<String>,
    #[serde(default)]
    then: Vec<WrittenThen>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenThen {
    after: Millis,
    #[serde(default)]
    ends: Vec<String>,
    #[serde(default)]
    makes: Vec<String>,
    #[serde(default)]
    adds: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    answers: BTreeMap<String, String>,
    #[serde(default)]
    opens: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    notices: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    tells: Vec<String>,
}

/// What a step, a change or a part of what follows does to a computer, in the order in which it happens.
#[derive(Debug, Default)]
pub(crate) struct Effects {
    /// It can be reached from now on, or falls silent.
    pub reachable: Option<bool>,
    /// The facts that don't hold any more, and those that do.
    pub ends: Vec<String>,
    pub makes: Vec<String>,
    /// What is put at the end of which list.
    pub adds: BTreeMap<String, Vec<String>>,
    /// The body that a call gets from now on.
    pub answers: BTreeMap<String, String>,
    /// What a watch begins with from now on.
    pub opens: BTreeMap<String, Vec<String>>,
    /// What the open watches get now.
    pub notices: BTreeMap<String, Vec<String>>,
    /// The open watches of these calls get what a new one would begin with.
    pub tells: Vec<String>,
}

/// Something that happens at one computer at a moment of the story.
#[derive(Debug)]
pub(crate) struct Step {
    pub at: Millis,
    pub computer: usize,
    /// It falls silent because it restarts, and has said so. The phone then waits two minutes for it.
    pub restarts: bool,
    pub effects: Effects,
}

/// What comes of a call.
#[derive(Debug)]
pub(crate) struct Change {
    pub computer: usize,
    call: String,
    /// Only a call whose parameters have these values. One that isn't there isn't null.
    when: BTreeMap<String, Value>,
    /// Only the call with this number.
    nth: Option<NonZeroU64>,
    /// The answer. Without one, the service at the computer isn't ready.
    pub reply: Option<String>,
    pub effects: Effects,
    /// What follows, each part so long after the beginning.
    pub then: Vec<(Millis, Effects)>,
}

/// A world that can be played: every file that its index names is there and can be read.
#[derive(Debug)]
pub struct World {
    pub(crate) has_worker: bool,
    pub(crate) phone: Option<String>,
    /// The present moment at which the story begins, in Unix milliseconds.
    pub began: Millis,
    /// The moment of the story that a still picture shows.
    pub still_at: Millis,
    /// How long a reply needs to the phone.
    pub delay: Millis,
    /// Which parameter of an operation names one thing.
    names: HashMap<String, String>,
    pub(crate) computers: Vec<Computer>,
    /// What stands in the lists of each computer at the start.
    pub(crate) lists: Vec<BTreeMap<String, Vec<String>>>,
    pub(crate) steps: Vec<Step>,
    pub(crate) changes: Vec<Change>,
    pub(crate) instead: Instead,
    posts: Vec<Posted>,
    bodies: BTreeMap<String, Body>,
}

/// A call as the index writes it, with its parameters.
pub(crate) struct Asked {
    /// The operation and, where it names one thing, that thing: `ask.get ask_flood_line`.
    pub call: String,
    pub params: Value,
}

impl World {
    /// The world of the demo in the app, which begins at the present moment, in Unix milliseconds.
    ///
    /// A mistake in it is one of ours, and a test reads it, so it panics.
    pub fn demo(now: Millis) -> Self {
        let bytes = inflate_demo();
        let files = unpack(&bytes);
        let mut world =
            Self::read(&files, crate::DEMO_MARK, now).unwrap_or_else(|mistake| panic!("{mistake}"));
        world.has_worker = true;
        world
    }

    /// The test world, which has a time of its own.
    #[cfg(feature = "test-world")]
    pub fn test_world() -> Self {
        let files = TEST_WORLD.iter().copied().collect();
        Self::read(&files, crate::TEST_MARK, 0).unwrap_or_else(|mistake| panic!("{mistake}"))
    }

    /// Reads a world and checks all of it, so that a mistake shows here and never while somebody looks at it.
    ///
    /// `mark` is the mark that this world has to have. `now` is the present moment in Unix milliseconds, for a world that begins
    /// whenever it's played.
    pub fn read(files: &Files<'_>, mark: &str, now: Millis) -> Result<Self, Mistake> {
        let Some(index) = files.get("index.json") else {
            return mistake("there is no index.json");
        };
        let index: Index = serde_json::from_slice(index)
            .map_err(|error| Mistake(format!("index.json: {error}")))?;
        if index.mark != mark {
            return mistake(format!("its mark is \"{}\"", index.mark));
        }
        if index.format != FORMAT {
            return mistake(format!("its format is {}", index.format));
        }
        if index.delay < 0 || index.still_at < 0 {
            return mistake("a time before the beginning");
        }
        let began = match index.clock {
            Clock::Own => index.starts_at,
            Clock::Now => now,
        };
        let moments = Moments {
            names: &index.moments,
            distance: began - index.starts_at,
        };
        let place = |id: &str| {
            let place = index.computers.iter().position(|its| its.id == id);
            place.ok_or_else(|| Mistake(format!("there is no computer \"{id}\"")))
        };
        let mut lists = vec![BTreeMap::new(); index.computers.len()];
        for (computer, its) in &index.lists {
            lists[place(computer)?] = its.clone();
        }
        let steps = index.steps.into_iter().map(|step| step.at_its(&place));
        let steps: Vec<Step> = steps.collect::<Result<_, _>>()?;
        let changes = (index.changes.into_iter()).map(|change| change.at_its(&place));
        let changes: Vec<Change> = changes.collect::<Result<_, _>>()?;
        for post in &index.posts {
            place(&post.computer)?;
        }
        let mut world = Self {
            has_worker: false,
            phone: None,
            began,
            still_at: index.still_at,
            delay: index.delay,
            names: index.names,
            lists,
            steps,
            changes,
            instead: index.instead,
            posts: index.posts,
            bodies: BTreeMap::new(),
            computers: index.computers,
        };
        world.check_the_times()?;
        world.check_the_calls()?;
        world.read_the_files(files, &moments)?;
        world.check_the_stand_ins()?;
        world.check_the_lists()?;
        Ok(world)
    }

    /// The account and the computers, as a phone has them that is paired with all of this.
    pub fn membership(&self) -> Membership {
        let computers = self.computers.iter().map(|computer| PairedComputer {
            key: computer.key.as_str().into(),
            name: computer.name.clone(),
            box_id: Some(computer.box_id.as_str().into()),
        });
        Membership {
            signed_in: true,
            computers: computers.collect(),
            pairings: (1..).take(self.computers.len()).collect(),
        }
    }

    /// The posts of the person, as commands for the core.
    pub fn done_before(&self) -> Vec<Command> {
        let commands = (1..).zip(&self.posts).map(|(id, post)| Command {
            id,
            again: false,
            computer: (self.computers.iter())
                .find(|its| its.id == post.computer)
                .map(|its| its.key.as_str().into()),
            seen_revision: None,
            kind: Kind::Post(Post {
                room: post.room.as_str().into(),
                text: post.text.clone(),
                edition: 0,
                urgent: false,
                answers: None,
            }),
        });
        commands.collect()
    }

    /// The moments of the story at which something happens by itself.
    pub fn moments(&self) -> Vec<Millis> {
        let mut moments: Vec<Millis> = self.steps.iter().map(|step| step.at).collect();
        moments.dedup();
        moments
    }

    /// The calls of watches that a computer offers at some time, each with the place of the computer.
    pub fn watches(&self) -> BTreeSet<(usize, String)> {
        let steps = self.steps.iter().map(|step| (step.computer, &step.effects));
        let all = steps.chain(self.later_effects());
        all.flat_map(|(at, effects)| effects.opens.keys().map(move |call| (at, call.clone())))
            .collect()
    }

    /// The highest number that a line of `changes` names for this call, and whether there is any line for it.
    pub fn answered_times(&self, computer: usize, call: &str) -> Option<u64> {
        let lines = self.changes.iter();
        let lines = lines.filter(|line| line.computer == computer && line.call == call);
        lines.map(|line| line.nth.map_or(0, u64::from)).max()
    }

    /// The calls of a computer of which something comes, each once for every line.
    pub fn changed_by(&self, computer: usize) -> impl Iterator<Item = &str> {
        let lines = self.changes.iter();
        let lines = lines.filter(move |line| line.computer == computer);
        lines.map(|line| line.call.as_str())
    }

    /// The operations that a computer offers at some time in the world, of those that the app knows. A page asks for this before it offers
    /// something, so whatever isn't there never looks as if it worked.
    /// `more` are those that the world itself doesn't know.
    pub(crate) fn offers(
        &self,
        computer: usize,
        more: impl IntoIterator<Item = (&'static str, &'static str)>,
    ) -> Offers {
        let effects = self.all_effects().filter(|(at, _)| *at == computer);
        let calls = effects.flat_map(|(_, its)| its.answers.keys().chain(its.opens.keys()));
        let lines = self.changes.iter().filter(|its| its.computer == computer);
        // Also those whose reply is null: a service that isn't ready is still one that the computer has.
        let calls = calls.chain(lines.map(|line| &line.call));
        let names: BTreeSet<&str> = calls.filter_map(|call| call.split(' ').next()).collect();
        let known = OPERATIONS.iter();
        let known = known.filter(|(_, operation, _)| names.contains(operation));
        let worker = crate::worker::OPERATIONS
            .into_iter()
            .chain(crate::model_changes::OPERATIONS)
            .filter(|_| self.has_worker && computer == 0);
        Offers::new(
            known
                .map(|(service, operation, _)| (*service, *operation))
                .chain(worker)
                .chain(more),
            true,
        )
    }

    /// What this call is in the index.
    pub(crate) fn asked(&self, call: &Call) -> Asked {
        let params: Value = serde_json::from_str(&call.params).unwrap_or_default();
        let thing = (self.names.get(call.operation))
            .and_then(|name| match params.get(name)? {
                Value::String(thing) => Some(thing),
                // A list names one thing only when there's nothing else in it.
                Value::Array(things) => match things.as_slice() {
                    [Value::String(thing)] => Some(thing),
                    _ => None,
                },
                _ => None,
            })
            .map(|thing| format!("{} {thing}", call.operation));
        Asked {
            call: thing.unwrap_or_else(|| call.operation.to_owned()),
            params,
        }
    }

    /// The first line of `changes` that fits the nth call of this kind.
    pub(crate) fn change(&self, computer: usize, asked: &Asked, nth: u64) -> Option<usize> {
        self.changes.iter().position(|change| {
            change.computer == computer
                && change.call == asked.call
                && change.nth.is_none_or(|its| its.get() == nth)
                && (change.when.iter()).all(|(name, value)| asked.params.get(name) == Some(value))
        })
    }

    /// A file that was named in the index. That each of them is there was found when the world was loaded.
    pub(crate) fn body(&self, file: &str) -> &Body {
        &self.bodies[file]
    }

    fn check_the_times(&self) -> Result<(), Mistake> {
        let is_right = |times: &mut dyn Iterator<Item = Millis>| {
            let mut last = 0;
            for at in times {
                if at < last {
                    return false;
                }
                last = at;
            }
            true
        };
        if !is_right(&mut self.steps.iter().map(|step| step.at)) {
            return mistake("the steps aren't in the order of time");
        }
        for change in &self.changes {
            if !is_right(&mut change.then.iter().map(|(after, _)| *after)) {
                return mistake(format!(
                    "what follows \"{}\" isn't in the order of time",
                    change.call
                ));
            }
        }
        Ok(())
    }

    /// Everything that comes of the person's doing, with the place of its computer.
    fn later_effects(&self) -> impl Iterator<Item = (usize, &Effects)> {
        self.changes.iter().flat_map(|change| {
            let then = change.then.iter().map(|(_, effects)| effects);
            let all = std::iter::once(&change.effects).chain(then);
            all.map(|effects| (change.computer, effects))
        })
    }

    fn all_effects(&self) -> impl Iterator<Item = (usize, &Effects)> {
        let steps = self.steps.iter().map(|step| (step.computer, &step.effects));
        steps.chain(self.later_effects())
    }

    fn check_the_calls(&self) -> Result<(), Mistake> {
        let calls = self.all_effects().flat_map(|(_, effects)| {
            (effects.answers.keys())
                .chain(effects.opens.keys())
                .chain(effects.notices.keys())
                .chain(&effects.tells)
        });
        for call in calls.chain(self.changes.iter().map(|change| &change.call)) {
            if let Some((operation, _)) = call.split_once(' ')
                && !self.names.contains_key(operation)
            {
                return mistake(format!(
                    "\"{call}\" names a thing, and \"names\" doesn't say how"
                ));
            }
        }
        Ok(())
    }

    /// The files that are sent from each computer, without their stand-ins, and those that are added to its lists later.
    fn files_of_effects(&self) -> impl Iterator<Item = (usize, FileUse, &String)> {
        let effects = self.all_effects().flat_map(|(at, effects)| {
            let sent = effects.answers.values();
            let sent = sent.chain(effects.opens.values().flatten());
            let sent = sent.chain(effects.notices.values().flatten());
            let added = effects.adds.values().flatten();
            sent.map(move |file| (at, FileUse::Sent, file))
                .chain(added.map(move |file| (at, FileUse::Added, file)))
        });
        let replies = self.changes.iter().filter_map(|change| {
            let reply = change.reply.as_ref()?;
            Some((change.computer, FileUse::Sent, reply))
        });
        let lists = (self.lists.iter().enumerate()).flat_map(|(at, lists)| {
            let files = lists.values().flatten();
            files.map(move |file| (at, FileUse::AtTheStart, file))
        });
        effects.chain(replies).chain(lists)
    }

    fn read_the_files(&mut self, files: &Files<'_>, moments: &Moments<'_>) -> Result<(), Mistake> {
        let named = self.files_of_effects().map(|(_, _, file)| file);
        let named = named.chain(self.instead.keys());
        let named = named.chain(self.instead.values().flat_map(BTreeMap::values));
        let named: BTreeSet<&String> = named.collect();
        let mut seen = BTreeSet::new();
        let mut bodies = BTreeMap::new();
        for name in named {
            let Some(bytes) = files.get(name.as_str()) else {
                return mistake(format!("there is no file \"{name}\""));
            };
            let body = if name.ends_with(".json") {
                let mut value: Value = serde_json::from_slice(bytes)
                    .map_err(|error| Mistake(format!("{name}: {error}")))?;
                let is_mark = |text: &str| Mark::read(text).is_some();
                (moments.move_in(&mut value, &is_mark, &mut seen))
                    .map_err(|why| Mistake(format!("{name}: {why}")))?;
                Body::Filled(Template::new(&value))
            } else {
                Body::AsItIs(bytes.to_vec())
            };
            bodies.insert(name.clone(), body);
        }
        self.bodies = bodies;
        match moments.names.iter().find(|name| !seen.contains(*name)) {
            Some(name) => mistake(format!("no file has a member \"{name}\" with a moment")),
            None => Ok(()),
        }
    }

    /// A circle would make a player look for ever, whatever facts hold.
    fn check_the_stand_ins(&self) -> Result<(), Mistake> {
        let mut are_right = BTreeSet::new();
        for file in self.instead.keys() {
            self.leads_nowhere(file, &mut Vec::new(), &mut are_right)?;
        }
        Ok(())
    }

    fn leads_nowhere<'a>(
        &'a self,
        file: &'a str,
        above: &mut Vec<&'a str>,
        are_right: &mut BTreeSet<&'a str>,
    ) -> Result<(), Mistake> {
        if above.contains(&file) {
            return mistake(format!("\"{file}\" stands in for itself in a circle"));
        }
        if are_right.contains(file) {
            return Ok(());
        }
        above.push(file);
        for stand_in in self
            .instead
            .get(file)
            .into_iter()
            .flat_map(|its| its.values())
        {
            self.leads_nowhere(stand_in, above, are_right)?;
        }
        above.pop();
        are_right.insert(file);
        Ok(())
    }

    fn check_the_lists(&self) -> Result<(), Mistake> {
        let is_part = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-';
        for name in self.lists.iter().flat_map(BTreeMap::keys) {
            if name.is_empty() || !name.bytes().all(is_part) {
                return mistake(format!("a list can't be called \"{name}\""));
            }
        }
        let missing = |at: usize, name: &str| {
            let computer = &self.computers[at].id;
            mistake(format!("\"{computer}\" has no list \"{name}\""))
        };
        for (at, effects) in self.all_effects() {
            if let Some(name) = effects
                .adds
                .keys()
                .find(|name| !self.lists[at].contains_key(*name))
            {
                return missing(at, name);
            }
        }
        // The same file can be used by several computers, and with several of its stand-ins.
        let mut looked_at = BTreeSet::new();
        let mut left: Vec<(usize, FileUse, &String)> = self.files_of_effects().collect();
        while let Some((at, how, file)) = left.pop() {
            if !looked_at.insert((at, how, file)) {
                continue;
            }
            let template = match self.body(file) {
                Body::Filled(template) => template,
                Body::AsItIs(_) if how == FileUse::Sent => continue,
                Body::AsItIs(_) => {
                    return mistake(format!("\"{file}\" is a list's value and not JSON"));
                }
            };
            for mark in template.marks() {
                if let Mark::List(name) = mark {
                    if how == FileUse::AtTheStart {
                        return mistake(format!(
                            "\"{file}\" is there from the start, so it can't have \"@list.{name}\""
                        ));
                    }
                    if !self.lists[at].contains_key(name) {
                        return missing(at, name);
                    }
                }
            }
            if how == FileUse::Sent {
                let stand_ins = self.instead.get(file).into_iter();
                left.extend(
                    stand_ins
                        .flat_map(BTreeMap::values)
                        .map(|file| (at, how, file)),
                );
            }
        }
        Ok(())
    }
}

/// What a file is there for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum FileUse {
    /// It goes to the phone, or its stand-in does.
    Sent,
    /// It's put at the end of a list.
    Added,
    /// It stands in a list from the start.
    AtTheStart,
}

impl WrittenStep {
    fn at_its(self, place: &impl Fn(&str) -> Result<usize, Mistake>) -> Result<Step, Mistake> {
        if self.restarts && self.reachable != Some(false) {
            return mistake("only a computer that falls silent can say that it restarts");
        }
        Ok(Step {
            at: self.at,
            computer: place(&self.computer)?,
            restarts: self.restarts,
            effects: Effects {
                reachable: self.reachable,
                answers: self.answers,
                opens: self.opens,
                notices: self.notices,
                ..Effects::default()
            },
        })
    }
}

impl WrittenChange {
    fn at_its(self, place: &impl Fn(&str) -> Result<usize, Mistake>) -> Result<Change, Mistake> {
        let does_something = !self.ends.is_empty()
            || !self.makes.is_empty()
            || !self.adds.is_empty()
            || !self.tells.is_empty()
            || !self.then.is_empty();
        if self.reply.is_none() && does_something {
            return mistake(format!(
                "\"{}\" isn't ready, so nothing else can come of it",
                self.call
            ));
        }
        let then = self.then.into_iter().map(|then| {
            let effects = Effects {
                reachable: None,
                ends: then.ends,
                makes: then.makes,
                adds: then.adds,
                answers: then.answers,
                opens: then.opens,
                notices: then.notices,
                tells: then.tells,
            };
            (then.after, effects)
        });
        Ok(Change {
            computer: place(&self.computer)?,
            call: self.call,
            when: self.when,
            nth: self.nth,
            reply: self.reply,
            effects: Effects {
                ends: self.ends,
                makes: self.makes,
                adds: self.adds,
                tells: self.tells,
                ..Effects::default()
            },
            then: then.collect(),
        })
    }
}
