//! The pages of the web that Fonsos have made: how a toy computer seals one, and whoever draws it on the phone and asks for its files.
//!
//! The computers answer as the recorded samples of `page.bundle` do, see the tests of `phone-documents`.

use std::fs;
use std::sync::mpsc::{Receiver, TryRecvError};

use phone_core::phone_documents::{Source, Stored, WebPage, WebState};
use phone_core::{Call, ChangeEnd, ChangeNumber, Millis, NotRun, PageNumber, Signal, View};
use serde_json::{Value, json};

use crate::library::{Library, MIB, sum_of};
use crate::truth::At;
use crate::world::World;

/// What lies beside a page, and how its computer seals it. The page itself is the document of the same name.
#[derive(Clone)]
pub struct Site {
    pub beside: Vec<(String, Vec<u8>)>,
    pub network: &'static str,
    pub omitted: Vec<(&'static str, &'static str)>,
    /// The computer refuses it with this code.
    pub refusal: Option<&'static str>,
    /// Its list has a path that leads out of the page.
    pub is_broken: bool,
}

/// A page with these files beside it.
pub fn site(beside: &[(&str, &[u8])]) -> Site {
    let beside = beside.iter();
    Site {
        beside: (beside.map(|(path, bytes)| ((*path).to_owned(), bytes.to_vec()))).collect(),
        network: "yes",
        omitted: Vec::new(),
        refusal: None,
        is_broken: false,
    }
}

/// A bundle that a computer has made.
pub struct Served {
    /// The path or the artifact that it was made of.
    pub named: String,
    /// The parameters of the question for it.
    pub params: Value,
    pub manifest: String,
    pub is_good: bool,
    /// The path, the type, the bytes and the artifact of each file. The types have the number of the bundle in them, so a file of
    /// a wrong bundle is noticed.
    pub files: Vec<(String, String, Vec<u8>, String)>,
}

/// A call from whoever draws a page. It waits for the end.
pub struct AskedFile {
    pub page: PageNumber,
    pub file: u64,
    /// The bytes that the list of the page has under this number, if it has any.
    is: Option<Vec<u8>>,
    end: Receiver<Option<Stored>>,
    began: Millis,
    /// It's the second call, after the file couldn't be opened.
    is_again: bool,
}

impl Library {
    pub fn file_read_range(&self, at: At, params: &Value) -> Result<Vec<u8>, &'static str> {
        if self.older.contains(&at) {
            return Err("unknown_method");
        }
        let bytes = self.file(at, &params["path"]).ok_or("file_missing")?;
        let begin = params["offset"].as_u64().expect("a number") as usize;
        let length = params["length"].as_u64().expect("a number") as usize;
        assert!((1..=MIB).contains(&length), "{length} bytes in one piece");
        if params["sha256"] != *sum_of(bytes) {
            return Err("file_changed");
        }
        let piece = bytes.get(begin..).ok_or("range_invalid")?;
        Ok(piece[..piece.len().min(length)].to_vec())
    }

    /// What is asked for, and its bytes.
    fn page_for(&self, at: At, params: &Value) -> Result<(String, Vec<u8>), &'static str> {
        if let Some(path) = params["path"].as_str() {
            let page = self.file(at, &params["path"]).ok_or("entry_unreadable")?;
            return Ok((path.to_owned(), page.clone()));
        }
        let artifact = params["artifact"].as_str().expect("a text");
        let ask = params["ask"].as_str();
        let mut here = self.artifacts.iter().filter(|((its, _), _)| *its == at);
        // What hangs on a question can be named by its place there.
        let place = artifact.parse::<u64>().ok();
        let is_it = |id: &str, hangs_on: Option<(&str, u64)>| match (ask, place) {
            (Some(ask), Some(place)) => hangs_on == Some((ask, place)),
            (Some(ask), None) => id == artifact && hangs_on.is_some_and(|(its, _)| its == ask),
            (None, _) => id == artifact,
        };
        let found = here.find(|((_, id), its)| {
            let on = its.hangs_on.as_ref();
            is_it(id, on.map(|(question, index)| (question.as_str(), *index)))
        });
        let ((_, id), its) = found.ok_or("artifact_not_found")?;
        Ok((id.clone(), its.bytes.clone()))
    }

    /// Seals a page. An unchanged one has the same bundle again.
    pub fn seal(&mut self, at: At, params: &Value) -> Result<Value, &'static str> {
        let (named, page) = self.page_for(at, params)?;
        let known = self.sites.get(&(at, named.clone())).cloned();
        let site = known.unwrap_or_else(|| site(&[]));
        if let Some(code) = site.refusal {
            return Err(code);
        }
        let mut files = vec![("index.html".to_owned(), page)];
        files.extend(site.beside);
        let omitted: Vec<Value> = (site.omitted.iter())
            .map(|(path, reason)| json!({ "path": path, "reason": reason }))
            .collect();
        let sums = files.iter().map(|(path, bytes)| (path, sum_of(bytes)));
        let sums: Vec<_> = sums.collect();
        let whole = json!([at, params, sums, site.network, omitted, site.is_broken]);
        let key = sum_of(whole.to_string().as_bytes());
        let manifest = format!("art_{}", &key[..32]);
        let is_old = self.artifacts.contains_key(&(at, manifest.clone()));
        let reply = json!({
            "bundle": manifest, "entry": "index.html", "files": files.len(),
            "bytes": files.iter().map(|(_, bytes)| bytes.len()).sum::<usize>(),
            "omitted": omitted, "reused": is_old,
        });
        if is_old {
            return Ok(reply);
        }
        let mut listed = serde_json::Map::new();
        let mut served = Vec::new();
        for (place, (path, bytes)) in files.into_iter().enumerate() {
            // One sign longer than the id of the list, so the two never meet.
            let id = format!("art_{}{place:05x}", &key[..28]);
            let mime = format!("text/x; bundle={}", self.served.len());
            let is = json!({
                "artifact": id, "sha256": sum_of(&bytes), "size": bytes.len(), "mime": mime,
            });
            listed.insert(path.clone(), is);
            self.has_artifact(at, &id, Some(&mime), bytes.clone());
            served.push((path, mime, bytes, id));
        }
        if site.is_broken {
            let one = listed["index.html"].clone();
            listed.insert("css/../../x.css".into(), one);
        }
        let list = json!({
            "version": 1, "entry": "index.html", "files": listed, "omitted": omitted,
            "network": site.network, "agent": "agent_1", "created_at_ms": 1_800_000_000_000_u64,
            "session": { "harness": "opencode", "session": "ses_1" },
        });
        let mime = "application/vnd.alfonso.page-bundle+json";
        self.has_artifact(at, &manifest, Some(mime), list.to_string().into_bytes());
        self.served.push(Served {
            named,
            params: params.clone(),
            manifest,
            is_good: !site.is_broken,
            files: served,
        });
        Ok(reply)
    }

    /// Whether this call is for a file that never comes.
    pub fn withholds(&self, call: &Call) -> bool {
        let params: Value = serde_json::from_str(&call.params).expect("an object");
        let artifact = params["artifactId"].as_str().unwrap_or_default();
        let served = self.served.iter().flat_map(|served| &served.files);
        let mut files = served.filter(|(.., id)| id == artifact);
        files.any(|(path, ..)| self.withheld.contains(path))
    }

    /// The bundle of which this artifact is a part.
    fn bundle_with(&self, artifact: &str) -> Option<&Served> {
        self.served
            .iter()
            .find(|its| its.manifest == artifact || its.files.iter().any(|(.., id)| id == artifact))
    }

    /// The bundle that this page is, found by the types of its files.
    pub fn bundle_of(&self, page: &WebPage) -> &Served {
        let all = page.files.all();
        let is_it = |served: &&Served| {
            let mut files = served.files.iter().zip(all);
            served.files.len() == all.len()
                && files.all(|((path, mime, bytes, _), file)| {
                    let same_name = *path == *file.path && *mime == *file.mime;
                    same_name && bytes.len() as u64 == file.size
                })
        };
        let served = self.served.iter().find(is_it);
        served.expect("no computer has made such a page")
    }
}

impl World {
    /// How far the open document is as a page.
    pub fn web_state(&self) -> &WebState {
        let web = self.document().news.page.web.as_ref();
        &web.expect("it can be a page").state
    }

    /// The page that is on the screen.
    pub fn web(&self) -> Option<&WebPage> {
        let page = self.screens.document.as_ref()?;
        match &page.news.page.web.as_ref()?.state {
            WebState::There(web) if self.view == View::Document => Some(web),
            _ => None,
        }
    }

    pub fn number_of(&self, request: &str) -> u64 {
        let web = self.web().expect("a page is there");
        web.files.number_of(request).expect("it's in the list")
    }

    /// The core has a page sealed. A computer does it one after the other, and **the time counts from the order.**
    pub fn seal_begins(&mut self, number: ChangeNumber, at: At, call: Call, time: Millis) {
        assert_eq!(time, 30_000, "a computer needs its time to seal a page");
        *self.library.calls.entry("page.bundle".into()).or_default() += 1;
        self.library.bytes.0 += call.params.len();
        if self.library.sealing.contains_key(&at) {
            let until = self.now() + time;
            self.library.behind.push((number, at, call, until));
            let late = ChangeEnd::DidNotRun(NotRun::NotReady);
            return self.change_ends(number, late, time);
        }
        self.library.sealing.insert(at, number);
        self.change_begins(number, at, (call, None), time, None);
    }

    /// This change has ended. If it was a page, the next one has its turn.
    pub fn the_next_page_is_sealed(&mut self, number: ChangeNumber) {
        let mut sealing = self.library.sealing.iter();
        let Some(at) = sealing.find(|(_, its)| **its == number).map(|(at, _)| *at) else {
            return;
        };
        self.library.sealing.remove(&at);
        let mut behind = self.library.behind.iter();
        if let Some(place) = behind.position(|its| its.1 == at) {
            let (number, at, call, until) = self.library.behind.remove(place);
            self.library.sealing.insert(at, number);
            self.change_begins(number, at, (call, None), until - self.now(), None);
        }
    }

    /// Whoever draws the page asks for this file and waits.
    pub fn asks_for(&mut self, page: PageNumber, file: u64) {
        self.asks_for_it(page, file, false);
    }

    fn asks_for_it(&mut self, page: PageNumber, file: u64, is_again: bool) {
        let web = self.web().filter(|_| self.document().number == page);
        let is = web.and_then(|web| {
            let place = web.files.all().iter().position(|its| its.number == file)?;
            Some(self.library.bundle_of(web).files[place].2.clone())
        });
        let end = self.core().asks_for_a_file(page, file);
        let began = self.now();
        self.library.asked.push(AskedFile {
            page,
            file,
            is,
            end,
            began,
            is_again,
        });
    }

    /// Looks which calls have had their end. **Each has exactly one,** and what it brings is the file of the list, byte for byte.
    pub fn hears_of_the_files(&mut self) -> bool {
        let mut did = false;
        for asked in std::mem::take(&mut self.library.asked) {
            let end = match asked.end.try_recv() {
                Err(TryRecvError::Empty) => {
                    self.library.asked.push(asked);
                    continue;
                }
                Err(TryRecvError::Disconnected) => None,
                Ok(end) => {
                    let second = asked.end.try_recv();
                    assert_eq!(second, Err(TryRecvError::Disconnected), "a second end");
                    end
                }
            };
            did = true;
            let Some(stored) = end else {
                self.library.ended.1 += 1;
                continue;
            };
            let is = asked.is.as_ref().expect("a file that no list has");
            match (fs::read(self.path_of(&stored)), &stored) {
                (Ok(bytes), _) => {
                    assert!(bytes == *is, "the page gets another file");
                    self.library.ended.0 += 1;
                    if let Stored::Folder(name) = &stored {
                        self.library.lost.remove(&**name);
                    }
                }
                (Err(_), Stored::Folder(name)) => {
                    assert!(self.library.lost.contains(&**name), "{name} isn't there");
                    self.library.ended.1 += 1;
                    if !asked.is_again && self.has_a_core() {
                        self.core().signal(Signal::DocumentGone(name.clone()));
                        self.asks_for_it(asked.page, asked.file, true);
                    }
                }
                (Err(error), Stored::Own(_) | Stored::Memory) => panic!("{error}"),
            }
        }
        did
    }

    /// What the page on the screen can have is what its computer has sealed, and nothing is loaded for another one.
    pub fn check_the_web(&self) {
        let named = match self.source() {
            Some(Source::File { path, .. }) => &**path,
            Some(Source::Artifact { id, .. }) => &**id,
            _ => return,
        };
        for (_, call) in self.library.flying.values() {
            let params: Value = serde_json::from_str(&call.params).expect("an object");
            let artifact = params["artifactId"].as_str().unwrap_or_default();
            if let Some(served) = self.library.bundle_with(artifact) {
                assert_eq!(served.named, named, "a closed page is loaded");
            }
        }
        for asked in &self.library.asked {
            assert_eq!(asked.page, self.document().number, "a closed page waits");
            let time = self.now() - asked.began;
            assert!(
                time <= 30_000 || self.is_stopped(),
                "it waits too long: {time}"
            );
        }
        let Some(web) = self.web() else { return };
        let served = self.library.bundle_of(web);
        assert!(served.is_good, "a broken list is shown");
        assert_eq!(served.named, named);
        assert!(web.files.all().iter().any(|file| file.number == web.entry));
        assert_eq!(web.files.number_of("/../index.html"), None);
        assert!(web.network || !web.runs_fully);
    }
}
