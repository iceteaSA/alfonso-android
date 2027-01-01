//! What the computers of the world have of files, artifacts and pictures, and how their services give it out. Beside it stands
//! what the screen shows of an open document, and whether that is true.
//!
//! The computers answer as the recorded samples of their services do, see the tests of `phone-documents`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use phone_chat::Copied;
use phone_core::phone_changes::Answer;
use phone_core::phone_documents::{
    Chat, FileName, Kind as Is, Line, Opens, Picture, PictureKey, Rank, Row, Seen, Shows, Source,
    State, Stored, WebState, links,
};
use phone_core::phone_words::{Block, Styled, TableRow};
use phone_core::{
    Call, ChangeNumber, ComputerKey, CopyIs, DocumentNews, Filled, LinkIn, LookNumber, Millis,
    OnDocument, OpenDocument, OpenPage, PageInput, PageNumber, RowShows, RowsNews, SessionId,
    Signal, TextColors, TextNumber, TextRows, TextStands, View,
};
use serde_json::{Value, json};

use crate::asked::refused;
use crate::changing::Manner;
use crate::sites::{AskedFile, Served, Site};
use crate::truth::{At, key_of};
use crate::world::{Happening, World};

pub const KIB: usize = 1024;
pub const MIB: usize = 1024 * KIB;

/// The checksum as the computers write it.
pub fn sum_of(bytes: &[u8]) -> String {
    let Ok(seen) = Seen::read(&mut &*bytes);
    seen.sha256().to_owned()
}

/// The beginning of a PNG of this size, filled up to so many bytes. Its size is all that anybody here reads.
pub fn png(width: u32, bytes: usize) -> Vec<u8> {
    let mut png = b"\x89PNG\r\n\x1A\n\0\0\0\x0DIHDR".to_vec();
    png.extend(width.to_be_bytes());
    png.extend(100_u32.to_be_bytes());
    png.resize(bytes.max(33), 7);
    png
}

/// A film for whoever looks at its beginning. Each of its places has other bytes, so that one in the wrong place is noticed.
pub fn film(seed: usize, bytes: usize) -> Vec<u8> {
    let mut film = b"\0\0\0\x20ftypisom\0\0\x02\0".to_vec();
    film.extend((film.len()..bytes).map(|at| (at / 251 + at + seed) as u8));
    film
}

/// So many bytes of text, in lines of different lengths.
pub fn text(seed: usize, bytes: usize) -> Vec<u8> {
    let mut text = String::new();
    let mut number = seed;
    while text.len() < bytes {
        number += 1;
        let more = " and more".repeat(number % 5);
        text += &format!("line {number} of {seed}{more}\n");
    }
    text.truncate(bytes);
    text.into_bytes()
}

/// An app package as `zip` makes it without compressing.
pub fn package() -> Vec<u8> {
    let name = b"AndroidManifest.xml";
    let length = (name.len() as u16).to_le_bytes();
    let mut zip = [&b"PK\x03\x04\x14\0\0\0\0\0\0\0\0\0\0\0\0\0"[..], &[0; 8]].concat();
    zip.extend(length);
    zip.extend([0; 2]);
    zip.extend(name);
    let at = zip.len() as u32;
    zip.extend(b"PK\x01\x02\x14\0\x14\0\0\0\0\0\0\0\0\0\0\0\0\0");
    zip.extend([0; 8]);
    zip.extend(length);
    zip.extend([0; 16]);
    zip.extend(name);
    let list = zip.len() as u32 - at;
    zip.extend(b"PK\x05\x06\0\0\0\0\x01\0\x01\0");
    zip.extend(list.to_le_bytes());
    zip.extend(at.to_le_bytes());
    zip.extend([0; 2]);
    zip
}

fn base64(bytes: &[u8]) -> String {
    const SIGNS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let number = (0..3).fold(0, |all, at| {
            all << 8 | u32::from(three.get(at).copied().unwrap_or(0))
        });
        for place in 0..4 {
            let sign = SIGNS[(number >> (18 - 6 * place) & 63) as usize];
            text.push(if place > three.len() {
                '='
            } else {
                sign.into()
            });
        }
    }
    text
}

pub struct Artifact {
    pub bytes: Vec<u8>,
    pub sum: String,
    pub title: String,
    pub mime: Option<String>,
    /// Nobody writes to it any more.
    pub is_sealed: bool,
    /// The question that it hangs on, and its place there.
    pub hangs_on: Option<(String, u64)>,
}

/// Everything that has to do with files.
#[derive(Default)]
pub struct Library {
    /// The world has files, and whatever is shown of them is compared with the truth after each step.
    pub is_open: bool,
    pub files: BTreeMap<(At, String), Vec<u8>>,
    /// All bytes that were ever at a place.
    pub ever: BTreeMap<(At, String), Vec<Vec<u8>>>,
    pub artifacts: BTreeMap<(At, String), Artifact>,
    /// What lies beside each page of the web, by the path or the artifact of the page.
    pub sites: BTreeMap<(At, String), Site>,
    /// All bundles that were ever made.
    pub served: Vec<Served>,
    /// The computers that don't know the large pieces of a file.
    pub older: BTreeSet<At>,
    /// How the computers behave when they have to seal a page.
    pub seals: Option<Manner>,
    /// The page that each computer is just sealing, and those that wait behind it, each with the time at which it's over.
    pub sealing: BTreeMap<At, ChangeNumber>,
    pub behind: Vec<(ChangeNumber, At, Call, Millis)>,
    /// Files of pages, by their paths in the list, that the computer never gives out.
    pub withheld: BTreeSet<String>,
    /// The calls for files of pages that have no end yet, and how many have had theirs: with a file and without.
    pub asked: Vec<AskedFile>,
    pub ended: (u32, u32),
    /// What is in the chats, by its checksum.
    pub media: BTreeMap<String, Vec<u8>>,
    /// One in so many calls ends without an answer.
    pub loses: Option<usize>,
    /// One in so many pieces of a finished artifact comes with a wrong byte. One that is still being written has no checksum
    /// yet, so nobody could notice it there.
    pub damages: Option<usize>,
    /// The calls that have no end yet, with what they are for.
    pub flying: BTreeMap<LookNumber, (Rank, Call)>,
    /// How often each operation was asked for, and the bytes of all calls and answers.
    pub calls: BTreeMap<String, u32>,
    /// The computer that was asked last.
    pub last_asked: Option<At>,
    pub bytes: (usize, usize),
    /// The rows that are near in each chat, and how the phone says that they stand.
    pub near: BTreeMap<Chat, Vec<Row>>,
    pub rows: BTreeMap<(Chat, String), RowShows>,
    /// How many rows were given out.
    pub rows_given: usize,
    /// The files that Android has deleted. Whoever wants to show one finds out.
    pub lost: BTreeSet<String>,
    /// What the player has seen of the open video, if it does.
    pub seen_states: BTreeSet<&'static str>,
}

/// The page of a document, as the screen puts it together from what it gets.
#[derive(Debug)]
pub struct DocumentPage {
    pub number: PageNumber,
    /// So many batches it was put together from.
    pub batches: u32,
    pub news: DocumentNews,
    pub text: Option<TextNumber>,
    pub lines: BTreeMap<u64, Line>,
    pub blocks: BTreeMap<u64, Block>,
    pub table: BTreeMap<u64, TableRow>,
    /// The colors that have come, by the line or the block.
    pub colors: BTreeMap<(u64, Vec<u32>), Vec<Styled>>,
    pub copied: Option<Copied>,
}

impl DocumentPage {
    pub fn draw(page: &mut Option<Self>, mut news: DocumentNews) {
        let (mut rows, mut colors) = (Vec::new(), Vec::new());
        let text = news.text.as_mut().map(|text| {
            rows = std::mem::take(&mut text.rows);
            colors = std::mem::take(&mut text.colors);
            text.number
        });
        if news.is_whole {
            *page = None;
        }
        let page = page.get_or_insert_with(|| Self {
            number: news.number,
            batches: 0,
            news: news.clone(),
            text: None,
            lines: BTreeMap::new(),
            blocks: BTreeMap::new(),
            table: BTreeMap::new(),
            colors: BTreeMap::new(),
            copied: None,
        });
        assert_eq!(page.number, news.number, "another page begins as a whole");
        page.batches += 1;
        if page.text != text {
            page.lines.clear();
            page.blocks.clear();
            page.table.clear();
            page.colors.clear();
        }
        if let Some(copied) = news.copied.take() {
            page.copied = Some(copied);
        }
        for rows in rows {
            match rows {
                TextRows::Lines(window) => {
                    assert!(window.lines.len() <= 200);
                    let bytes: usize = window.lines.iter().map(|line| line.text.len()).sum();
                    assert!(bytes <= 64 * KIB || window.lines.len() == 1);
                    let lines = window.lines.into_iter();
                    page.lines.extend(lines.map(|line| (line.number, line)));
                }
                TextRows::Blocks { first, blocks } => {
                    let texts = blocks.iter().flat_map(|block| block.texts());
                    let bytes: usize = texts.map(|text| text.text.len()).sum();
                    assert!(blocks.len() <= 200 && bytes <= 64 * KIB);
                    page.blocks.extend((first..).zip(blocks));
                }
                TextRows::Table { first, rows } => {
                    assert!(rows.len() <= 200);
                    page.table.extend((first..).zip(rows));
                }
            }
        }
        for colors in colors {
            match colors {
                TextColors::Lines { first, lines } => {
                    for (number, inks) in (first..).zip(lines) {
                        assert!(page.lines.contains_key(&number), "words come first");
                        page.colors.insert((number, Vec::new()), inks);
                    }
                }
                TextColors::Code {
                    block,
                    within,
                    inks,
                } => {
                    let its = page.blocks[&block].inside(&within);
                    assert!(matches!(its, Some(Block::Code { .. })), "{its:?}");
                    page.colors.insert((block, within), inks);
                }
            }
        }
        page.text = text;
        page.news = news;
    }

    pub fn state(&self) -> &State {
        &self.news.page.state
    }
}

impl Library {
    pub fn has(&mut self, at: At, path: &str, bytes: Vec<u8>) {
        let place = (at, path.to_owned());
        self.ever
            .entry(place.clone())
            .or_default()
            .push(bytes.clone());
        self.files.insert(place, bytes);
    }

    pub fn has_artifact(&mut self, at: At, id: &str, mime: Option<&str>, bytes: Vec<u8>) {
        let artifact = Artifact {
            sum: sum_of(&bytes),
            bytes,
            title: format!("The {id}"),
            mime: mime.map(str::to_owned),
            is_sealed: true,
            hangs_on: None,
        };
        self.artifacts.insert((at, id.to_owned()), artifact);
    }

    pub fn has_media(&mut self, bytes: Vec<u8>) -> String {
        let sum = sum_of(&bytes);
        self.media.insert(sum.clone(), bytes);
        sum
    }

    /// The core doesn't need this answer any more.
    pub fn is_given_up(&mut self, look: LookNumber) {
        self.flying.remove(&look);
    }

    /// A fresh count of what is asked for.
    pub fn counts_anew(&mut self) {
        self.calls.clear();
        self.bytes = (0, 0);
        self.rows_given = 0;
    }

    pub fn serve(&mut self, at: At, call: &Call) -> Answer {
        let params: Value = serde_json::from_str(&call.params).expect("an object");
        let result = match (call.service, call.operation) {
            ("prefrontal", "operator.file_status") => Ok(self.file_status(at, &params)),
            ("prefrontal", "operator.file_read") => self.file_read(at, &params),
            ("prefrontal", "operator.file_read_range") => match self.file_read_range(at, &params) {
                Ok(bytes) => return Answer::Body(bytes),
                Err(code) => Err(code),
            },
            ("prefrontal", "page.bundle") => self.seal(at, &params),
            ("prefrontal", "artifact.stat") => self.stat(at, &params),
            ("prefrontal", "artifact.read_range") => match self.read_range(at, &params) {
                Ok(bytes) => return Answer::Body(bytes),
                Err(code) => Err(code),
            },
            ("occipital", "session.media") => self.session_media(at, &params),
            (service, operation) => panic!("{service} has no {operation}"),
        };
        match result {
            Ok(result) => Answer::Body(json!({ "result": result }).to_string().into_bytes()),
            Err(code) => refused(code),
        }
    }

    pub fn file(&self, at: At, path: &Value) -> Option<&Vec<u8>> {
        let path = path.as_str().expect("a text");
        self.files.get(&(at, path.to_owned()))
    }

    fn file_status(&self, at: At, params: &Value) -> Value {
        let paths = params["paths"].as_array().expect("a list");
        assert!((1..=32).contains(&paths.len()), "{} paths", paths.len());
        let one = |path: &Value| match self.file(at, path) {
            Some(bytes) => json!({ "status": "exists", "size": bytes.len(), "mtimeMs": 1 }),
            None => json!({ "status": "missing" }),
        };
        json!({ "entries": paths.iter().map(one).collect::<Vec<_>>() })
    }

    fn file_read(&self, at: At, params: &Value) -> Result<Value, &'static str> {
        let bytes = self.file(at, &params["path"]).ok_or("file_missing")?;
        let begin = params["offset"].as_u64().unwrap_or(0) as usize;
        let length = params["maxBytes"].as_u64().unwrap_or(32_768).min(32_768) as usize;
        let sum = sum_of(bytes);
        if params["ifUnchangedSha256"] == *sum {
            return Ok(json!({ "unchanged": true, "size": bytes.len(), "sha256": sum }));
        }
        let piece = bytes.get(begin..).ok_or("range_invalid")?;
        let piece = &piece[..piece.len().min(length)];
        Ok(json!({
            "bytesB64": base64(piece), "size": bytes.len(), "sha256": sum, "offset": begin,
            "nextOffset": begin + piece.len(), "eof": begin + piece.len() == bytes.len(),
        }))
    }

    fn artifact(&self, at: At, params: &Value) -> Result<&Artifact, &'static str> {
        let id = params["artifactId"]
            .as_str()
            .or(params["artifact"].as_str());
        let found = match id {
            Some(id) => self.artifacts.get(&(at, id.to_owned())),
            None => {
                let place = (params["requestID"].as_str(), params["index"].as_u64());
                let mut here = self.artifacts.iter().filter(|((its, _), _)| *its == at);
                here.find(|(_, its)| {
                    let on = its.hangs_on.as_ref();
                    on.map(|(question, index)| (Some(question.as_str()), Some(*index)))
                        == Some(place)
                })
                .map(|(_, its)| its)
            }
        };
        found.ok_or("artifact_unknown")
    }

    fn is_finished(&self, at: At, call: &Call) -> bool {
        let params = serde_json::from_str(&call.params).expect("an object");
        self.artifact(at, &params).is_ok_and(|its| its.is_sealed)
    }

    fn stat(&self, at: At, params: &Value) -> Result<Value, &'static str> {
        let artifact = self.artifact(at, params)?;
        let mut said = json!({
            "size": artifact.bytes.len(), "sealed": artifact.is_sealed, "title": artifact.title,
            "mime": artifact.mime,
        });
        if artifact.is_sealed {
            said["sha256"] = artifact.sum.clone().into();
        }
        Ok(said)
    }

    fn read_range(&self, at: At, params: &Value) -> Result<Vec<u8>, &'static str> {
        let artifact = self.artifact(at, params)?;
        let begin = params["offset"].as_u64().expect("a number") as usize;
        let length = params["length"].as_u64().expect("a number") as usize;
        assert!(length <= MIB, "the computer gives no more");
        let piece = artifact.bytes.get(begin..).ok_or("range_invalid")?;
        Ok(piece[..piece.len().min(length)].to_vec())
    }

    fn session_media(&self, at: At, params: &Value) -> Result<Value, &'static str> {
        let bytes = match params["sha256"].as_str() {
            Some(sum) => self.media.get(sum).ok_or("unknown_media")?,
            None => {
                &self
                    .artifact(at, params)
                    .map_err(|_| "unknown_media")?
                    .bytes
            }
        };
        if params["size"] == "full" {
            let begin = params["offset"].as_u64().expect("a number") as usize;
            let length = params["length"].as_u64().expect("a number") as usize;
            let piece = &bytes[begin.min(bytes.len())..];
            let piece = &piece[..piece.len().min(length)];
            return Ok(json!({
                "size": bytes.len(), "offset": begin, "data": base64(piece),
                "mime": "application/octet-stream",
            }));
        }
        if !bytes.starts_with(b"\x89PNG") {
            return Err("media_not_image");
        }
        let small = png(1_000, 40 * KIB);
        Ok(json!({ "mime": "image/png", "width": 1_000, "height": 100, "data": base64(&small) }))
    }

    /// All bytes that a document ever had, wherever it was.
    pub fn ever_of(&self, source: &Source) -> Vec<&Vec<u8>> {
        match source {
            Source::File { computer, path } => {
                let ever = self.ever.iter();
                let its = ever
                    .filter(|((at, its), _)| **its == **path && key_of(*at) == computer.as_str());
                its.flat_map(|(_, ever)| ever).collect()
            }
            Source::Artifact { id, .. } => (self.artifacts.iter())
                .filter(|((_, its), _)| **its == **id)
                .map(|(_, artifact)| &artifact.bytes)
                .collect(),
            Source::Attachment {
                question, index, ..
            } => (self.artifacts.values())
                .filter(|its| its.hangs_on == Some((question.to_string(), *index)))
                .map(|artifact| &artifact.bytes)
                .collect(),
            Source::Media { sha256, .. } => self.media.get(&**sha256).into_iter().collect(),
        }
    }
}

pub fn chat_at(at: At) -> Chat {
    Chat {
        computer: key_of(at).as_str().into(),
        harness: "opencode".into(),
        session: format!("ses_{at}").into(),
    }
}

pub fn file_at(at: At, path: &str, line: Option<u64>) -> OpenDocument {
    let source = Source::File {
        computer: key_of(at).as_str().into(),
        path: path.into(),
    };
    named(source, line)
}

pub fn artifact_at(at: At, id: &str) -> OpenDocument {
    let source = Source::Artifact {
        computer: key_of(at).as_str().into(),
        id: id.into(),
    };
    named(source, None)
}

/// A link in the chat of the computer where it lies.
pub fn named(source: Source, line: Option<u64>) -> OpenDocument {
    let computer = match &source {
        Source::File { computer, .. }
        | Source::Artifact { computer, .. }
        | Source::Attachment { computer, .. } => computer,
        Source::Media { chat, .. } => &chat.computer,
    };
    let at = (0..9).find(|at| key_of(*at) == computer.as_str());
    let from = LinkIn::Chat(chat_at(at.expect("there aren't more")));
    let link = Box::new(Opens::Document {
        source,
        line,
        size: None,
        name: None,
    });
    OpenDocument::Linked { from, link }
}

pub fn row(id: &str, words: &str, pictures: Vec<Picture>) -> Row {
    Row {
        id: id.into(),
        on_screen: true,
        links: links(words).into(),
        pictures: pictures.into(),
    }
}

pub fn photo(sha256: &str) -> Picture {
    Picture {
        key: PictureKey::Checksum(sha256.into()),
        size: Some((1_000, 100)),
        bytes: None,
        is_video: false,
    }
}

impl World {
    // The way of a call

    pub fn fetch_begins(
        &mut self,
        look: LookNumber,
        computer: &ComputerKey,
        call: Call,
        time: Millis,
        rank: Rank,
    ) {
        let at = self.membership.computers.iter();
        let at = at
            .clone()
            .find(|its| its.key == *computer)
            .and_then(|its| (0..self.computers.len()).find(|at| key_of(*at) == its.key.as_str()));
        let Some(at) = at else {
            // The core can ask in the moment in which the pairing ends. The real driver doesn't know the computer any more then, and never
            // answers.
            let all = 0..self.computers.len();
            let at = { all }.find(|at| key_of(*at) == computer.as_str());
            let left = at.and_then(|at| self.left_at.get(&at));
            assert_eq!(left, Some(&self.now()), "only a paired computer is asked");
            return;
        };
        assert_ne!(call.operation, "page.bundle", "it's listed as a change");
        *self.library.calls.entry(call.operation.into()).or_default() += 1;
        self.library.last_asked = Some(at);
        self.library.bytes.0 += call.params.len();
        self.library.flying.insert(look, (rank, call.clone()));
        let Some(session) = self.living_session(at) else {
            return self.put(self.now() + self.delay, Happening::Fetched(look, None));
        };
        self.put(self.now() + time, Happening::Fetched(look, None));
        let arrives = self.now() + self.delay;
        self.put(arrives, Happening::FetchArrives(look, session, call));
    }

    pub fn fetch_arrives(&mut self, look: LookNumber, session: SessionId, call: &Call) {
        let Some(at) = self.at_of(session) else {
            return;
        };
        if self.library.withholds(call) {
            return;
        }
        let mut back = self.now() + self.delay;
        if let Some(loses) = self.library.loses {
            match self.random.below(3 * loses) {
                0 => return,
                1 => return self.put(back, Happening::Fetched(look, None)),
                2 => {
                    let busy = refused("provider_unavailable");
                    return self.put(back, Happening::Fetched(look, Some(busy)));
                }
                // One answer overtakes another.
                _ => back += self.random.between(0, 400),
            }
        }
        let mut answer = match self.serves_commands(at, call) {
            None => self.library.serve(at, call),
            Some(Some(answer)) => answer,
            Some(None) => return,
        };
        if let (Some(damages), Answer::Body(body)) = (self.library.damages, &mut answer)
            && call.operation == "artifact.read_range"
            && !body.is_empty()
            && self.library.is_finished(at, call)
            && self.random.once_in(damages)
        {
            let place = self.random.below(body.len());
            body[place] ^= 1;
        }
        self.put(back, Happening::Fetched(look, Some(answer)));
    }

    pub fn was_fetched(&mut self, look: LookNumber, answer: Option<Answer>) {
        // The first word about it counts.
        if self.library.flying.remove(&look).is_some() {
            if let Some(Answer::Body(body)) = &answer {
                self.library.bytes.1 += body.len();
            }
            self.report(phone_core::Report::Looked(look, answer, None));
        }
    }

    // The rows of a chat

    pub fn rows_are_near(&mut self, chat: Chat, rows: Vec<Row>) {
        self.library.near.insert(chat.clone(), rows.clone());
        self.library
            .rows
            .retain(|(its, id), _| *its != chat || rows.iter().any(|row| *row.id == **id));
        self.core().rows_are_near(chat, Some(rows));
    }

    pub fn chat_is_closed(&mut self, chat: &Chat) {
        self.library.near.remove(chat);
        self.library.rows.retain(|(its, _), _| its != chat);
        self.core().rows_are_near(chat.clone(), None);
    }

    fn takes_the_rows(&mut self) -> bool {
        let news = self.core().take_rows();
        let did = !news.is_empty();
        for RowsNews { chat, rows } in news {
            for row in rows {
                self.library.rows_given += 1;
                let near = self.library.near.get(&chat);
                if near.is_some_and(|near| near.iter().any(|its| its.id == row.id)) {
                    let key = (chat.clone(), row.id.to_string());
                    self.library.rows.insert(key, row);
                }
            }
        }
        did
    }

    // The page

    pub fn open_document(&mut self, open: OpenDocument) {
        self.open_page(OpenPage::Document(open));
    }

    pub fn on_document(&mut self, input: OnDocument) {
        let number = self.screens.document.as_ref().map(|page| page.number);
        let number = number.expect("a document is open");
        self.command(phone_core::Kind::OnPage(number, PageInput::Document(input)));
    }

    pub fn document(&self) -> &DocumentPage {
        self.screens.document.as_ref().expect("a document is open")
    }

    /// Where the open document lies, if the core has got to it.
    pub fn source(&self) -> Option<&Source> {
        match self.person.open.as_ref()? {
            OpenPage::Document(OpenDocument::Named(opening)) => Some(&opening.source),
            OpenPage::Document(OpenDocument::Linked { link, .. }) => match &**link {
                Opens::Document { source, .. } => Some(source),
                _ => None,
            },
            _ => None,
        }
    }

    pub fn documents_folder(&self) -> PathBuf {
        self.cache.path().join("documents")
    }

    pub fn document_files(&self) -> BTreeMap<String, u64> {
        let Ok(files) = fs::read_dir(self.documents_folder()) else {
            return BTreeMap::new();
        };
        let files = files.map(|file| file.expect("it's there"));
        let names = files.map(|file| {
            let bytes = file.metadata().expect("it's there").len();
            (file.file_name().into_string().expect("a text"), bytes)
        });
        names.collect()
    }

    /// The bytes of the file that the page shows.
    pub fn shown_bytes(&self) -> Vec<u8> {
        match self.document().state() {
            State::Ready { file, .. } => fs::read(self.path_of(file)).expect("it's there"),
            state => panic!("it isn't ready: {state:?}"),
        }
    }

    pub fn path_of(&self, file: &Stored) -> PathBuf {
        match file {
            Stored::Folder(name) => self.documents_folder().join(&**name),
            Stored::Own(path) => PathBuf::from(&**path),
            Stored::Memory => panic!("it lies nowhere"),
        }
    }

    /// Android needs room, and deletes files that this app has kept for later.
    pub fn loses_documents(&mut self) {
        for name in self.document_files().into_keys() {
            if self.random.once_in(2) {
                fs::remove_file(self.documents_folder().join(&name)).expect("it was there");
                self.library.lost.insert(name);
            }
        }
    }

    /// Whatever the page and the rows name is a file that is there, as long as Android hasn't deleted it. Whoever finds one
    /// missing says so, once for each place.
    pub fn looks_at_the_files(&mut self) -> bool {
        let did = self.takes_the_rows() | self.hears_of_the_files();
        if !self.library.is_open {
            return did;
        }
        let shown = self.library.rows.values().flat_map(|row| &row.pictures);
        let mut named: Vec<FileName> = shown
            .filter_map(|picture| match &picture.small.shows {
                Shows::Picture(Stored::Folder(name)) => Some(name.clone()),
                _ => None,
            })
            .collect();
        let is_open = self.view == View::Document;
        let page = self.screens.document.as_ref().filter(|_| is_open);
        if let Some(State::Ready {
            file: Stored::Folder(name),
            ..
        }) = page.map(DocumentPage::state)
        {
            named.push(name.clone());
        }
        let files = self.document_files();
        let mut has_missed = false;
        for name in named {
            if files.contains_key(&*name) {
                self.library.lost.remove(&*name);
            } else {
                assert!(
                    self.library.lost.contains(&*name),
                    "{name} is named and isn't there"
                );
                has_missed = true;
                self.core().signal(Signal::DocumentGone(name));
            }
        }
        did || has_missed
    }

    /// Everything that is shown is what a computer had, and nothing is asked for that nobody wants.
    pub fn check_documents(&mut self) {
        if !self.library.is_open {
            return;
        }
        let work = self.core().work_of_the_documents();
        // Three pieces of a file can wait, or one of a megabyte for each document and two small pictures.
        assert!(work.most_held <= 4 * MIB as u64, "{work:?}");
        let is_open = self.view == View::Document || self.view == View::Notes;
        assert!(is_open || work.waiting == 0, "a closed page waits");
        if !is_open && self.library.near.is_empty() {
            assert_eq!(work.open_calls, 0, "something is loaded for nobody");
            assert!(self.library.flying.is_empty(), "{:?}", self.library.flying);
        }
        let mut looks = self.library.flying.values();
        let nobody_waits = |(rank, _): &(Rank, Call)| *rank == Rank::Opened && !is_open;
        let loaded = looks.find(|its| nobody_waits(its));
        assert!(
            loaded.is_none(),
            "a closed document is loaded: {loaded:?}, the view is {:?}, open is {:?}",
            self.view,
            self.person.open
        );
        if self.view == View::Document && self.screens.document.is_some() {
            self.check_the_page();
        }
    }

    fn check_the_page(&mut self) {
        self.check_the_web();
        let web = self.document().news.page.web.as_ref();
        if let Some(seen) = web.map(|web| match web.state {
            WebState::NotAsked => "a page that nobody wants",
            WebState::Preparing => "a page that is prepared",
            WebState::There(_) => "a page",
            WebState::Refused(_) => "a refused page",
            WebState::Failed(_) => "a failed page",
        }) {
            self.library.seen_states.insert(seen);
        }
        let page = self.document();
        let number = page.number;
        let state = page.state().clone();
        let Some(source) = self.source() else { return };
        let ever: Vec<Vec<u8>> = self.library.ever_of(source).into_iter().cloned().collect();
        let seen = match &state {
            State::Ready {
                kind: Is::Video, ..
            } => "video",
            State::Ready { growing: true, .. } => "growing",
            State::Ready {
                kind: Is::AppPackage,
                ..
            } => "package",
            State::Ready { .. } => "ready",
            State::Playing { .. } => "playing",
            State::BeingWritten => "being written",
            State::Loading => "loading",
            State::Large { .. } => "large",
            State::Leads { .. } => "leads",
            State::Failed { .. } => "failed",
        };
        self.library.seen_states.insert(seen);
        match &state {
            State::Ready {
                file,
                growing,
                kind,
                ..
            } => {
                let Ok(shown) = fs::read(self.path_of(file)) else {
                    // Nobody has missed it yet.
                    return;
                };
                let is_it = |had: &Vec<u8>| match growing {
                    true => had.starts_with(&shown),
                    false => *had == shown,
                };
                assert!(
                    ever.iter().any(is_it),
                    "no computer ever had these {} bytes: {:?} {:?}, damages {:?}, had {:?}",
                    shown.len(),
                    self.source(),
                    self.document().news.page,
                    self.library.damages,
                    ever.iter().map(Vec::len).collect::<Vec<_>>(),
                );
                let page = self.document();
                let offers = page.news.offers.as_ref().expect("it's ready");
                assert!(!offers.name.contains(['/', '\n']));
                if *kind == Is::AppPackage {
                    assert!(!offers.may_be_opened, "a package is offered to be opened");
                }
                if let CopyIs::There(copy) = &page.news.copy {
                    assert_eq!(fs::read(copy).expect("it's there"), shown);
                }
                if let Some(text) = &page.news.text {
                    let whole = String::from_utf8_lossy(&shown);
                    let lines: Vec<&str> = whole.lines().collect();
                    for (number, line) in &page.lines {
                        let its = lines[*number as usize - 1];
                        assert!(its.starts_with(&line.text), "line {number} is another one");
                        assert_eq!(its.len() as u64, line.text.len() as u64 + line.missing);
                    }
                    if let TextStands::Lines { count, .. } = text.is {
                        assert_eq!(count as usize, lines.len());
                        assert!(count == 0 || !page.lines.is_empty(), "no line has come");
                    }
                }
            }
            State::Playing { there, .. } => {
                assert!(self.document().news.offers.is_none());
                // Another computer can have another film under the same number.
                let size = self.document().news.page.size;
                let had = ever.iter().find(|had| Some(had.len() as u64) == size);
                let had = had.expect("a computer has it").clone();
                for part in there {
                    // Wherever the player may read, it gets what the computer has, unless a byte was wrong on the way.
                    let at =
                        part.start + self.random.below((part.end - part.start) as usize) as u64;
                    let mut into = [0; 300];
                    let filled = self.plays(number, at, &mut into);
                    if self.library.lost.is_empty() && self.library.damages.is_none() {
                        let Some(Filled::Bytes(count)) = filled else {
                            panic!("{filled:?} at {at} in {there:?}");
                        };
                        let at = at as usize;
                        assert_eq!(into[..count], had[at..at + count]);
                    }
                }
            }
            _ => assert!(self.document().news.offers.is_none()),
        }
    }

    /// The player asks for these bytes and doesn't wait. `None` when there's no video.
    pub fn plays(&mut self, page: PageNumber, at: u64, into: &mut [u8]) -> Option<Filled> {
        let video = self.core().video(page)?;
        video.fill(into, at, 0).ok()
    }

    /// The core gets only this far, and the rest stays undone.
    pub fn half_settle_with_documents(&mut self, steps: usize) {
        for _ in 0..steps {
            match self.random.below(3) {
                0 => drop(self.core().works_in_the_folder()),
                1 => drop(self.core().reads_a_document()),
                _ => self.half_settle(1),
            }
        }
    }
}
