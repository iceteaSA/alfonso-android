//! One room that is open: which computer it's read from, what the page shows, and what is kept of it.
//!
//! [`phone_rooms::Room`] holds the events and knows what is missing. Around it stands here what needs the rest of the phone:
//! the computer that has the copy, the posts that are still on their way, and the agreements that were just tapped.
//!
//! **A post stands on the page once.** While it's on its way it's the outbox's message, and once the room has it, it's the
//! room's. Both have the same key, so the row stays where it is.

use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    mem,
    sync::Arc,
};

use chat_outbox::{Message, MessageId, RoomShows, State, To, WaitingPosts};
use phone_causes::outbox::{MessageStanding, Words as OutboxWords};
use phone_merge::{ComputerKey, FonsoId, Keyed, Millis, RoomId};
use phone_rooms::{
    Addresses, Answers, Ask, Fault, HubTrouble, InList, Mentionable, OpenRoom as WholeRoom,
    PostRow, ReadTo, Room, RoomFacts, RoomKind, RoomState, RowKey, Shown, Ticket, Way, Who,
    WrittenIn,
};
use phone_words::{Alone, Growing, Named, Tags, Written};

use crate::{
    computers::ComputerName,
    faces::{Face, FaceIn, Faces},
    fonso::BoardTrouble,
    input::{Now, Reach, StoreAction},
    page::{ListChange, Page, Row},
};

/// So many rooms are kept on the disk, those that were opened last.
const KEPT: usize = 10;

/// A room that the person has left stays as it is for so long, with its watch. Going back and forth costs nothing.
const STAYS: Millis = 15_000;

/// A computer counts as silent ten seconds after its last word. When this has passed, too, another one that has the room takes
/// over: forty seconds in all.
const TAKEN_OVER_AFTER: Millis = 30_000;

/// While posts pour in, the page changes once in this time.
const BETWEEN_BATCHES: Millis = 1_000;

/// As with a board: a reading that fails is news for the person only when nothing has come for so long.
const FAILS_FOR: Millis = 10_000;

/// With fewer posts than these at its end, a room that is opened reads on by itself.
const ENOUGH: usize = 10;

/// What is new in a room.
#[derive(Clone, Debug, PartialEq)]
pub struct RoomNews {
    /// The rows, the oldest first. The person's posts that aren't in the room yet are below all others.
    pub rows: ListChange<RoomPageRow>,
    /// What stands beside them.
    pub facts: RoomPageFacts,
}

/// One row of a room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RoomPageRow {
    /// Something that the room has.
    There {
        /// The row.
        row: phone_rooms::Row,
        /// For a post, whether the person agrees to it.
        agreement: OwnAgreement,
    },
    /// A post of the person that the room doesn't show yet.
    Waits {
        /// Its key in the room.
        key: RowKey,
        /// The post.
        post: Box<RoomPost>,
        /// Its words as they are drawn, the same as when the room has it.
        written: Arc<Written>,
        /// The post that it answers, by the same rule as when the room has it.
        answers: Option<Answers>,
    },
}

/// A pending post as it appears in its room and below its room in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoomPost {
    /// The post, for its buttons and links.
    pub id: MessageId,
    /// The room that the post is for.
    pub room: RoomId,
    /// The words, which can still be copied.
    pub text: Arc<str>,
    /// When it was written.
    pub written: Millis,
    /// What it says and the actions that it offers now.
    pub standing: MessageStanding,
    /// The computer where the reason's action would be taken.
    pub help_on: Option<chat_outbox::ComputerId>,
}

impl RoomPost {
    /// A waiting post shows its room's own title, if known.
    pub fn of(
        message: &Message,
        words: &OutboxWords,
        title: impl FnOnce(&RoomId) -> Option<Arc<str>>,
    ) -> Option<Self> {
        let To::Room { room, .. } = &message.to else {
            return None;
        };
        let room = RoomId::from(room.room.as_str());
        let standing = words.show(message, title(&room).as_deref());
        let help_on = standing
            .says
            .as_ref()
            .and_then(|it| it.helps.as_ref())
            .and_then(|_| words.help_on(message))
            .cloned();
        Some(Self {
            id: message.id.clone(),
            room,
            text: message.text.clone(),
            written: message.written,
            standing,
            help_on,
        })
    }
}

/// Whether the person agrees to a post.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OwnAgreement {
    /// They haven't said so.
    #[default]
    None,
    /// They have tapped it, and the room doesn't show it yet. After a refusal it's [`None`](Self::None) again.
    UnderWay,
    /// The room has it.
    Stands,
}

impl Keyed for RoomPageRow {
    type Key = RowKey;
    fn key(&self) -> &RowKey {
        match self {
            Self::There { row, .. } => &row.key,
            Self::Waits { key, .. } => key,
        }
    }
}

impl Row for RoomPageRow {
    fn for_a_tap(&self) -> Self {
        self.clone()
    }
}

/// Somebody whom a post in the room can call with an `@`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NameInRoom {
    /// The name that is offered, and that stands behind the `@` in the post. The computer finds them by it.
    pub name: Arc<str>,
    /// The Fonso, if the room says which one it is.
    pub fonso: Option<FonsoId>,
    /// How they look in the row of a list. Without a file it's the quiet circle.
    pub face: Face,
}

/// What stands beside the rows of a room.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RoomPageFacts {
    /// Its title.
    pub title: Option<Arc<str>>,
    /// What kind of room it is.
    pub kind: RoomKind,
    /// How it stands.
    pub state: RoomState,
    /// Why it doesn't come together with its copies on the other computers.
    pub fault: Option<Fault>,
    /// Why the hub can't be reached for the moment.
    pub hub: Option<HubTrouble>,
    /// The name that the room has for the person.
    pub person: Option<Arc<str>>,
    /// Whether the person may post now, and agree to a post. `None` while no computer has said it.
    pub can_post: Option<bool>,
    /// A reading has said that there is nothing to show. Without rows and without this, the room is still being read.
    pub is_empty: bool,
    /// The computer has newer events than the last row, and they are on their way.
    pub is_behind: bool,
    /// The computer that the room is read from. **Posts and agreements from this page name it.** `None` while no paired
    /// computer is known to have the room.
    pub computer: Option<ComputerKey>,
    /// Its name.
    pub computer_name: Option<Arc<ComputerName>>,
    /// Whether it answers. While it doesn't, the rows are as old as its last answer.
    pub reach: Option<Reach>,
    /// Why nothing newer comes although it answers.
    pub trouble: Option<BoardTrouble>,
    /// Where the last tap on a post that another one names leads.
    pub goal: Option<Goal>,
    /// What stands above the field: the post that the person answers there. It belongs to the draft of the room, so it's there after a
    /// start as soon as the draft was read, and it goes with the post.
    pub answers: Option<Answers>,
    /// Whom an `@` in the field offers, in the order of the alphabet, without the person. As long as the room wasn't read, only those of
    /// whom the phone knows.
    pub names: Arc<[NameInRoom]>,
    /// `@all` is offered, too: somebody else is in the room.
    pub offers_all: bool,
}

/// Where a tap leads. See [`OnRoom::GoTo`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Goal {
    /// Which tap it was since the room was opened. A second one on the same post has another number, so the screen goes there
    /// once for each number.
    pub number: u32,
    /// The post's number.
    pub seq: u64,
    /// The way.
    pub way: Way,
}

/// What the person does in a room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnRoom {
    /// They come close to the row [`RowKey::Gap`] with this number, or tap it.
    Older(u64),
    /// They tap a post that another one names, by its number. The answer is [`RoomPageFacts::goal`].
    GoTo(u64),
    /// The person has moved the page themselves since it was opened or sent somewhere. A pending goal goes away.
    Moved,
    /// The newest row on the screen has been there for a second, with the app in front and no finger moving. This is its
    /// [`seq`](phone_rooms::Row::seq).
    Read(u64),
    /// These rows are near, for the links in them: always both lists whole. To be said when the page comes to rest and once for each
    /// screen that is scrolled, and again when the screen has got other rows. Nobody is asked whether a file is there that a post
    /// further away names. It changes nothing about the room itself.
    Near {
        /// The rows of which some is on the screen, from the top to the bottom.
        on_screen: Vec<RowKey>,
        /// Those up to a screen away, the nearest first.
        beside: Vec<RowKey>,
    },
}

/// A post that is near the screen, for whoever looks after the links in it.
#[derive(Clone, Copy, Debug)]
pub struct PostNear<'a> {
    /// Its row.
    pub row: &'a RowKey,
    /// The Fonso that has written it, if it's one that is known.
    pub author: Option<&'a FonsoId>,
    /// Where it was written, if the post says so.
    pub written_in: Option<WrittenIn<'a>>,
    /// Its words.
    pub words: &'a Written,
}

/// What has come of a watch or a question of a room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RoomHears {
    /// A notice of the watch.
    Notice(Vec<u8>),
    /// The watch has ended, was closed, or couldn't be opened.
    WatchOver,
    /// The answer to a question.
    Answer(Vec<u8>),
    /// It would have been too large. The next question is a smaller one.
    TooLarge,
    /// The computer doesn't offer it, or not to this phone.
    NotOffered,
    /// It has brought nothing for another reason.
    Failed,
    /// Nobody waits for it any more.
    GaveUp,
}

/// What that was worth.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RoomSaid {
    /// It was taken, or nobody waits for it any more.
    Taken,
    /// It couldn't be read. The text is one line for the record and never quotes what was sent.
    Unreadable(String),
}

/// A room on the disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptRoom {
    /// The room.
    pub room: RoomId,
    /// The computer that it was read from.
    pub computer: ComputerKey,
    /// Its newest events, in the words of [`phone_rooms`].
    pub body: Arc<[u8]>,
    /// The higher, the later it was opened. The lowest goes first when there are too many.
    pub used: i64,
}

/// What the rest of the phone knows of one room at the moment.
pub(crate) struct Around<'a> {
    /// The computer that serves the room by the list of all computers, how far it goes there, and whether that computer
    /// answers. `None` if no list has it.
    pub listed: Option<(&'a ComputerKey, u64, bool)>,
    /// How many posts are unread, as the list shows it.
    pub unread: Option<u64>,
    /// How the computer from which the room is read stands. `None` if it isn't paired any more.
    pub reach: Option<Reach>,
    /// The list of that computer was read, and doesn't have the room.
    pub has_lost_it: bool,
    /// How far the room goes by the list of that computer, and how many times something had come of all rooms when it said so.
    pub its_head: Option<(u64, u64)>,
    /// The whole row of the room there.
    pub its_row: Option<&'a RoomFacts>,
}

/// A room that is open, or was a moment ago.
struct OpenRoom {
    id: RoomId,
    /// `None` until some computer is known to have it.
    room: Option<Room>,
    /// When the person has left it.
    left: Option<Millis>,
    /// Since when its computer counts as silent, on the clock that only runs forward, and whether that is long enough by now
    /// for another one to take over.
    silent: Option<(Millis, bool)>,
    /// How many times something had come of all rooms when it last said something itself.
    heard: u64,
    watch: Option<Ticket>,
    goal: Option<Goal>,
    goal_number: u32,
    failing: Option<(Millis, bool)>,
    refused: bool,
    /// The person has asked for something that an answer will bring.
    awaits_answer: bool,
    /// The person has just come, and what the watch says first shows at once.
    awaits_watch: bool,
    /// Something has come since it was last written.
    is_unwritten: bool,
    used: i64,
}

/// What a page of the shown room is made of beside the room itself.
pub(crate) struct Beside<'a> {
    pub name: &'a dyn Fn(&FonsoId) -> Option<Arc<str>>,
    /// The words of the list, until the room was read.
    pub listed: Option<&'a phone_rooms::ListedRoom>,
    pub computer_name: Option<Arc<ComputerName>>,
    pub reach: Option<Reach>,
    pub faces: &'a Faces,
}

struct Shows {
    id: RoomId,
    page: Page<RoomPageRow, RoomPageFacts>,
    /// The same room for whoever changes it. `None` while nobody has said anything of it.
    whole: Option<Arc<WholeRoom>>,
    /// The next change shows at once: the person waits for it.
    is_waited_for: bool,
    is_stale: bool,
    /// When it was made last.
    made: Option<Millis>,
    look_again_at: Option<Millis>,
}

/// All rooms that are open or kept.
#[derive(Default)]
pub(crate) struct OpenRooms {
    all: Vec<OpenRoom>,
    shown: Option<Shows>,
    /// Those on the disk.
    kept: BTreeMap<RoomId, KeptRoom>,
    last_opening: u64,
    last_used: i64,
    /// All posts that the outbox has, for whichever room.
    posts: Vec<Message>,
    words: OutboxWords,
    agreeing: BTreeSet<(RoomId, u64)>,
    /// The post that the draft of a room answers.
    answering: BTreeMap<RoomId, u64>,
    /// Those that have to go from the disk.
    gone: Vec<RoomId>,
}

impl OpenRooms {
    pub(crate) fn use_outbox_words(&mut self, words: OutboxWords) {
        if self.words != words {
            self.words = words;
            if self
                .shown()
                .is_some_and(|room| self.posts.iter().any(|post| is_for(post, room)))
            {
                self.is_stale(true);
            }
        }
    }
    pub(crate) fn restore(&mut self, kept: KeptRoom) {
        self.last_used = self.last_used.max(kept.used);
        self.kept.entry(kept.room.clone()).or_insert(kept);
    }

    fn find(&mut self, id: &RoomId) -> Option<&mut OpenRoom> {
        self.all.iter_mut().find(|its| its.id == *id)
    }

    pub(crate) fn shown(&self) -> Option<&RoomId> {
        self.shown.as_ref().map(|shown| &shown.id)
    }

    /// The shown room for whoever changes it. It's the same piece as long as nothing in it has changed.
    pub(crate) fn whole(&self) -> Option<&Arc<WholeRoom>> {
        self.shown.as_ref()?.whole.as_ref()
    }

    /// Why nothing newer comes of the shown room although its computer answers, as its page says it.
    pub(crate) fn trouble(&self) -> Option<BoardTrouble> {
        self.shown.as_ref()?.page.facts().trouble
    }

    /// Has the shown room read once more, see [`Room::look_again`].
    pub(crate) fn look_again(&mut self, id: &RoomId, mark: u64) {
        if self.shown() == Some(id)
            && let Some(open) = self.find(id)
            && let Some(room) = &mut open.room
        {
            room.look_again(mark);
            open.awaits_answer = true;
        }
    }

    /// All rooms that are read and watched.
    pub(crate) fn open(&self) -> impl Iterator<Item = &RoomId> {
        self.all.iter().map(|its| &its.id)
    }

    /// The person looks at this room now, or at none.
    pub(crate) fn show(&mut self, id: Option<RoomId>, now: Now) {
        if self.shown() == id.as_ref() {
            return;
        }
        if let Some(left) = self.shown.take()
            && let Some(open) = self.find(&left.id)
        {
            open.left = Some(now.steady);
            open.goal = None;
        }
        let Some(id) = id else {
            return;
        };
        self.last_used += 1;
        let used = self.last_used;
        match self.find(&id) {
            Some(open) => {
                open.left = None;
                open.goal = None;
                open.goal_number = 0;
                open.failing = None;
                open.awaits_answer = true;
                open.used = used;
            }
            None => self.all.push(OpenRoom {
                id: id.clone(),
                room: None,
                left: None,
                silent: None,
                heard: 0,
                watch: None,
                goal: None,
                goal_number: 0,
                failing: None,
                refused: false,
                awaits_answer: true,
                awaits_watch: true,
                is_unwritten: false,
                used,
            }),
        }
        self.shown = Some(Shows {
            id,
            page: Page::new(RoomPageFacts::default()),
            whole: None,
            is_waited_for: true,
            is_stale: true,
            made: None,
            look_again_at: None,
        });
    }

    /// Something that the page shows is another one now.
    pub(crate) fn is_stale(&mut self, is_waited_for: bool) {
        if let Some(shown) = &mut self.shown {
            shown.is_stale = true;
            shown.is_waited_for |= is_waited_for;
        }
    }

    /// Opens what can be opened now, and gives each room to another computer if it's time for that.
    pub(crate) fn follow<'a>(
        &mut self,
        around: impl Fn(&RoomId, Option<&ComputerKey>) -> Around<'a>,
        now: Now,
    ) {
        let mut has_changed = false;
        for open in &mut self.all {
            let kept = self.kept.get(&open.id);
            let its = (open.room.as_ref().map(Room::computer)).or(kept.map(|kept| &kept.computer));
            let around = around(&open.id, its);
            let Some(room) = &mut open.room else {
                // Before any list was read, what is on the disk says where the room is.
                let kept_on = (kept.map(|kept| (&kept.computer, 0, false)))
                    .filter(|_| around.reach.is_some() && !around.has_lost_it);
                if let Some((computer, head, _)) = around.listed.or(kept_on) {
                    self.last_opening += 1;
                    let kept = kept.map(|kept| &*kept.body);
                    let list = InList {
                        head,
                        unread: around.unread,
                    };
                    let id = open.id.clone();
                    let mut room = Room::open(self.last_opening, id, computer.clone(), kept, list);
                    fill(&mut room);
                    open.room = Some(room);
                    has_changed = true;
                }
                continue;
            };
            let is_silent = matches!(
                around.reach,
                Some(Reach::Silent { .. } | Reach::Refused { .. } | Reach::NotPaired { .. })
            );
            open.silent = is_silent.then(|| {
                let since = open.silent.map_or(now.steady, |(since, _)| since);
                (since, since.saturating_add(TAKEN_OVER_AFTER) <= now.steady)
            });
            let is_over = open.silent.is_some_and(|(_, is_over)| is_over);
            if around.reach.is_none() && around.listed.is_none() {
                // Its computer isn't paired any more, and nobody else has it. So nothing of it may stay.
                open.room = None;
                open.watch = None;
                open.silent = None;
                open.goal = None;
                open.is_unwritten = false;
                has_changed = true;
                continue;
            }
            let must_go = around.reach.is_none() || around.has_lost_it;
            if let Some((computer, head, answers)) = around.listed
                && (must_go || is_over && answers)
                && computer != room.computer()
            {
                room.taken_over(computer.clone(), head);
                open.watch = None;
                open.silent = None;
                open.failing = None;
                open.refused = false;
                // Each computer counts its own words.
                open.heard = 0;
                // What is kept names the computer.
                open.is_unwritten = true;
                has_changed = true;
                continue;
            }
            // The list has said something newer than the room itself, and by that the room is shorter than it was. It can be
            // another log, and then its watch would wait for numbers that come again in a week.
            if let Some((head, said)) = around.its_head
                && said > open.heard
                && room.head().is_some_and(|told| head < told)
            {
                open.heard = said;
                if let Some(watch) = open.watch.take() {
                    room.watch_ended(watch);
                }
                room.list_says(head);
            }
            if let Some(row) = around.its_row {
                room.row_says(row);
            }
        }
        if has_changed {
            self.is_stale(true);
        }
    }

    /// What this computer has said goes with it.
    pub(crate) fn forget_computer(&mut self, computer: &ComputerKey) {
        let theirs = self
            .kept
            .extract_if(.., |_, kept| kept.computer == *computer);
        // On the disk they go with everything else of it.
        theirs.for_each(drop);
        // An open room goes to another computer that has it, see `follow`.
    }

    /// The computer that an open room is read from.
    pub(crate) fn computer_of(&self, id: &RoomId) -> Option<&ComputerKey> {
        let open = self.all.iter().find(|its| its.id == *id)?;
        open.room.as_ref().map(Room::computer)
    }

    /// The Fonsos in an open room.
    pub(crate) fn fonsos_in(&self, id: &RoomId) -> impl Iterator<Item = &FonsoId> {
        let open = self.all.iter().find(|its| its.id == *id);
        let room = open.and_then(|open| open.room.as_ref());
        room.into_iter().flat_map(Room::fonsos)
    }

    /// Those of these rows of the shown room that are posts, see [`Views::posts_in`](crate::Views::posts_in).
    pub(crate) fn posts_in<'a>(&'a self, id: &RoomId, keys: &'a [RowKey]) -> Vec<PostNear<'a>> {
        let shown = self.shown.as_ref().filter(|shown| shown.id == *id);
        let rows = shown.map_or(&[][..], |shown| shown.page.rows());
        let open = self.all.iter().find(|its| its.id == *id);
        let room = open.and_then(|open| open.room.as_ref());
        let wanted: HashSet<&RowKey> = keys.iter().collect();
        let post = |line: &'a RoomPageRow| {
            let (author, written_in, words) = match line {
                RoomPageRow::There { row, .. } => match &row.what {
                    Shown::Post(post) => {
                        let author = match &post.author.who {
                            Who::Member { fonso } => fonso.as_ref(),
                            Who::You | Who::Room | Who::Unknown => None,
                        };
                        let written_in = room.and_then(|room| room.written_in(post.seq));
                        (author, written_in, &*post.written)
                    }
                    _ => return None,
                },
                RoomPageRow::Waits { written, .. } => (None, None, &**written),
            };
            Some(PostNear {
                row: line.key(),
                author,
                written_in,
                words,
            })
        };
        let posts = rows.iter().filter(|row| wanted.contains(row.key()));
        let posts: HashMap<&RowKey, PostNear<'a>> = posts
            .filter_map(post)
            .map(|post| (post.row, post))
            .collect();
        keys.iter()
            .filter_map(|key| posts.get(key).copied())
            .collect()
    }

    pub(crate) fn post_for_copy(
        &self,
        id: &RoomId,
        seq: u64,
        name: impl Fn(&FonsoId) -> Option<Arc<str>>,
    ) -> Option<(&PostRow, HashMap<String, Named>)> {
        let shown = self.shown.as_ref().filter(|shown| shown.id == *id)?;
        let post = shown.page.rows().iter().find_map(|line| match line {
            RoomPageRow::There { row, .. } if row.seq == Some(seq) => match &row.what {
                Shown::Post(post) => Some(post.as_ref()),
                _ => None,
            },
            _ => None,
        })?;
        let open = self.all.iter().find(|its| its.id == *id)?;
        Some((post, open.room.as_ref()?.names_for_copy(name)))
    }

    pub(crate) fn sent_for_copy(
        &self,
        id: &RoomId,
        command: &chat_outbox::MessageId,
        name: impl Fn(&FonsoId) -> Option<Arc<str>>,
    ) -> Option<(&phone_words::Written, HashMap<String, Named>)> {
        let shown = self.shown.as_ref().filter(|shown| shown.id == *id)?;
        let written = shown.page.rows().iter().find_map(|line| match line {
            RoomPageRow::Waits { post, written, .. } if post.id == *command => {
                Some(written.as_ref())
            }
            _ => None,
        })?;
        let room = self.all.iter().find(|its| its.id == *id)?.room.as_ref();
        let names = room.map_or_else(HashMap::new, |room| room.names_for_copy(name));
        Some((written, names))
    }

    /// Whether a room needs another watch than the one it has, and whether it has a question.
    pub(crate) fn needs(&self, id: &RoomId) -> (bool, bool) {
        let open = self.all.iter().find(|its| its.id == *id);
        let room = open.and_then(|open| open.room.as_ref());
        room.map_or((false, false), |room| {
            (room.needs_watch(), room.needs_reading())
        })
    }

    /// The watch that has to be opened now, instead of any other of this room.
    pub(crate) fn watch(&mut self, id: &RoomId, its_head: Option<(u64, u64)>) -> Option<Ask> {
        let open = self.find(id)?;
        let room = open.room.as_mut()?;
        if let Some((head, said)) = its_head
            && said > open.heard
        {
            room.list_says(head);
        }
        let ask = room.watch()?;
        open.watch = Some(ask.ticket);
        Some(ask)
    }

    /// The next question of a room. While it has no watch, that is also what a watch would have brought.
    pub(crate) fn read(&mut self, id: &RoomId) -> Option<Ask> {
        let open = self.find(id)?;
        let room = open.room.as_mut()?;
        if !room.needs_reading() {
            room.catch_up();
        }
        room.next_read()
    }

    /// The question that follows from the last answer, if one does.
    pub(crate) fn read_on(&mut self, id: &RoomId) -> Option<Ask> {
        let open = self.find(id)?;
        let room = open.room.as_mut()?;
        // While a watch is open, it brings the rest.
        if !room.needs_reading() && room.is_behind() {
            room.catch_up();
        }
        room.next_read()
    }

    /// Takes in what has come. `count` is how many times something has come of all rooms.
    pub(crate) fn hears(
        &mut self,
        id: &RoomId,
        ticket: Ticket,
        hears: RoomHears,
        count: u64,
        now: Now,
    ) -> (RoomSaid, Vec<RoomShows>) {
        let is_shown = self.shown() == Some(id);
        let Some(open) = self.all.iter_mut().find(|its| its.id == *id) else {
            return (RoomSaid::Taken, Vec::new());
        };
        let Some(room) = &mut open.room else {
            return (RoomSaid::Taken, Vec::new());
        };
        let is_answer = matches!(hears, RoomHears::Answer(_));
        let taken = match &hears {
            RoomHears::Notice(body) => room.notice(ticket, body),
            RoomHears::Answer(body) => room.answer(ticket, body),
            RoomHears::WatchOver => {
                if open.watch == Some(ticket) {
                    open.watch = None;
                }
                room.watch_ended(ticket);
                Ok(false)
            }
            RoomHears::TooLarge => {
                room.too_large(ticket);
                Ok(false)
            }
            RoomHears::NotOffered | RoomHears::Failed | RoomHears::GaveUp => {
                room.failed(ticket);
                Ok(false)
            }
        };
        let fails = |failing: Option<(Millis, bool)>, cant_be_read| {
            Some((failing.map_or(now.steady, |(since, _)| since), cant_be_read))
        };
        // What nobody waits for any more may be from another computer than the one that has the room now.
        let was_taken = taken == Ok(true);
        let said = match taken {
            Ok(true) => {
                open.heard = count;
                open.failing = None;
                open.refused = false;
                open.is_unwritten = true;
                RoomSaid::Taken
            }
            Ok(false) => {
                match hears {
                    RoomHears::NotOffered => open.refused = true,
                    RoomHears::Failed => open.failing = fails(open.failing, false),
                    _ => {}
                }
                RoomSaid::Taken
            }
            Err(why) => {
                open.failing = fails(open.failing, true);
                RoomSaid::Unreadable(why.reason().to_owned())
            }
        };
        let mut shows = Vec::new();
        if was_taken && taken_has_posts(&hears) {
            let body = match &hears {
                RoomHears::Notice(body) | RoomHears::Answer(body) => str::from_utf8(body).ok(),
                _ => None,
            };
            shows = shows_of(room, body, &self.posts, false);
        }
        let is_waited_for = if is_answer {
            let awaits = open.awaits_answer;
            open.awaits_answer &= room.needs_reading();
            awaits
        } else {
            taken_has_posts(&hears) && mem::take(&mut open.awaits_watch)
        };
        if is_shown {
            self.is_stale(is_waited_for);
        }
        (said, shows)
    }

    /// The person has done something in the room that is shown. Gives how far they have read, if it's that.
    pub(crate) fn on(&mut self, id: &RoomId, what: OnRoom) -> Option<ReadTo> {
        let open = self.find(id)?;
        match what {
            OnRoom::Older(gap) => open.room.as_mut()?.older(gap),
            OnRoom::GoTo(seq) => {
                let way = if seq == 0 {
                    Way::Gone
                } else {
                    open.room
                        .as_mut()
                        .map_or(Way::Coming, |room| room.go_to(seq))
                };
                open.goal_number += 1;
                open.goal = Some(Goal {
                    number: open.goal_number,
                    seq,
                    way,
                });
            }
            OnRoom::Moved => {
                if open
                    .goal
                    .as_ref()
                    .is_some_and(|goal| goal.way == Way::Coming)
                {
                    open.goal = None;
                    self.is_stale(true);
                }
                return None;
            }
            OnRoom::Read(seq) => return open.room.as_ref()?.read_to(seq),
            // The caller looks after the links.
            OnRoom::Near { .. } => return None,
        }
        open.awaits_answer = true;
        self.is_stale(true);
        None
    }

    /// These posts are in the outbox now. Gives what the outbox has to hear, because the shown room has some of them already.
    pub(crate) fn set_posts(&mut self, posts: Vec<Message>) -> Vec<RoomShows> {
        self.posts = posts;
        self.is_stale(true);
        let all = self.all.iter().filter_map(|open| open.room.as_ref());
        all.flat_map(|room| shows_of(room, None, &self.posts, true))
            .collect()
    }

    /// The draft of a room answers this post now, or none.
    pub(crate) fn answers(&mut self, room: RoomId, seq: Option<u64>) {
        let before = match seq {
            Some(seq) => self.answering.insert(room, seq),
            None => self.answering.remove(&room),
        };
        if before != seq {
            self.is_stale(true);
        }
    }

    /// Whom these words address in an open room, and what kind of room it is as far as it was read.
    pub(crate) fn addresses(
        &self,
        id: &RoomId,
        text: &str,
        name: impl Fn(&FonsoId) -> Option<Arc<str>>,
    ) -> (Addresses, RoomKind) {
        let open = self.all.iter().find(|its| its.id == *id);
        let room = open.and_then(|open| open.room.as_ref());
        room.map(|room| (room.addresses(text, name), room.kind()))
            .unwrap_or_default()
    }

    /// The person has agreed to a post, or that has come to nothing.
    pub(crate) fn agrees(&mut self, room: RoomId, seq: u64, is_under_way: bool) {
        if is_under_way {
            self.agreeing.insert((room, seq));
        } else {
            self.agreeing.remove(&(room, seq));
        }
        self.is_stale(true);
    }

    /// Whether the page of the shown room has to be made now.
    pub(crate) fn is_due(&self, now: Now) -> bool {
        self.shown.as_ref().is_some_and(|shown| {
            let has_time = shown.is_stale
                && (shown.is_waited_for || shown.next_at().is_none_or(|at| at <= now.steady));
            has_time || shown.look_again_at.is_some_and(|at| at <= now.steady)
        })
    }

    /// Makes the page of the shown room.
    pub(crate) fn make(&mut self, beside: &Beside<'_>, now: Now) {
        let Some(shown) = &mut self.shown else {
            return;
        };
        let Some(open) = self.all.iter_mut().find(|its| its.id == shown.id) else {
            return;
        };
        let mut waits: Vec<&Message> = (self.posts.iter())
            .filter(|post| is_for(post, &shown.id))
            .collect();
        shown.is_stale = false;
        shown.is_waited_for = false;
        shown.made = Some(now.steady);

        let mut facts = RoomPageFacts {
            computer: open.room.as_ref().map(|room| room.computer().clone()),
            computer_name: beside.computer_name.clone(),
            reach: beside.reach,
            ..RoomPageFacts::default()
        };
        if let Some(listed) = beside.listed {
            facts.title.clone_from(&listed.title);
            facts.kind = listed.kind;
            facts.state = listed.state;
            facts.fault = listed.fault;
            facts.can_post = listed.can_post;
        }
        let mut rows = Vec::new();
        let mut whole = open.room.as_ref().map(Room::as_a_whole);
        if let Some(room) = &mut open.room {
            if let Some(goal) = &mut open.goal
                && goal.way == Way::Coming
            {
                goal.way = room.go_to(goal.seq);
            }
            let page = room.page(beside.name);
            if page.kind != RoomKind::Unknown || page.title.is_some() {
                facts.title = page.title.or(facts.title);
                facts.kind = page.kind;
                facts.state = page.state;
                facts.fault = page.fault;
            }
            facts.can_post = page.can_post.or(facts.can_post);
            facts.hub = page.hub;
            facts.person = page.person;
            facts.is_empty = page.is_empty && waits.is_empty();
            facts.is_behind = page.is_behind;
            let answers = self.answering.get(&shown.id);
            facts.answers = answers.map(|seq| room.answers(*seq, beside.name));
            let names = room.mentionable(beside.name).into_iter();
            let names = names.map(|Mentionable { name, fonso }| NameInRoom {
                face: (fonso.as_ref())
                    .map(|fonso| beside.faces.of(fonso, FaceIn::Bell))
                    .unwrap_or_default(),
                name,
                fonso,
            });
            facts.names = names.collect();
            facts.offers_all = room.has_others();
            let there: HashSet<&RowKey> = page.rows.iter().map(|row| &row.key).collect();
            waits.retain(|post| !there.contains(&key_of(post)));
            let agreeing = &mut self.agreeing;
            let mut line = |row: phone_rooms::Row| {
                let agreement = match &row.what {
                    Shown::Post(post) => {
                        let its = (shown.id.clone(), post.seq);
                        if post.you_agreed {
                            agreeing.remove(&its);
                            OwnAgreement::Stands
                        } else if agreeing.contains(&its) {
                            OwnAgreement::UnderWay
                        } else {
                            OwnAgreement::None
                        }
                    }
                    _ => OwnAgreement::None,
                };
                RoomPageRow::There { row, agreement }
            };
            rows.extend(page.rows.into_iter().map(&mut line));
        }
        facts.goal.clone_from(&open.goal);
        if let Some(whole) = &mut whole {
            // Until it was read, the list says these.
            whole.title.clone_from(&facts.title);
            (whole.kind, whole.state, whole.fault) = (facts.kind, facts.state, facts.fault);
            whole.may_leave &= !facts.state.has_ended();
        }
        if shown.whole.as_deref() != whole.as_ref() {
            shown.whole = whole.map(Arc::new);
        }
        // As in the room: what a post answers isn't said when that one is the last post above it.
        let last = rows.iter().rev().find_map(|row| match row {
            RoomPageRow::There { row, .. } => match &row.what {
                Shown::Post(post) => Some(post.seq),
                _ => None,
            },
            RoomPageRow::Waits { .. } => None,
        });
        let room = open.room.as_ref();
        rows.extend(waits.into_iter().enumerate().filter_map(|(nth, post)| {
            Some(RoomPageRow::Waits {
                key: key_of(post),
                answers: answered_by(post)
                    .filter(|seq| nth > 0 || last != Some(*seq))
                    .zip(room)
                    .map(|(seq, room)| room.answers(seq, beside.name)),
                post: Box::new(RoomPost::of(post, &self.words, |_| facts.title.clone())?),
                written: match room {
                    Some(room) => room.as_drawn(&post.text, beside.name),
                    None => {
                        Arc::new(Growing::stored(&post.text, Tags::None, &Alone).into_written())
                    }
                },
            })
        }));

        let fails_at =
            (open.failing).map(|(since, cant_be_read)| (since + FAILS_FOR, cant_be_read));
        facts.trouble = match fails_at {
            _ if open.refused => Some(BoardTrouble::NotOffered),
            Some((at, true)) if at <= now.steady => Some(BoardTrouble::CantBeRead),
            Some((at, false)) if at <= now.steady => Some(BoardTrouble::Fails),
            _ => None,
        };
        shown.look_again_at = fails_at.map(|(at, _)| at).filter(|at| *at > now.steady);
        shown.page.set(rows, facts);
    }

    /// When something has to be done although nothing happens, on the clock that only runs forward.
    pub(crate) fn wake_at(&self) -> Option<Millis> {
        let rooms = self.all.iter().flat_map(|open| {
            let leaves = open.left.map(|at| at.saturating_add(STAYS));
            let silent = open.silent.filter(|(_, is_over)| !is_over);
            let silent = silent.map(|(since, _)| since.saturating_add(TAKEN_OVER_AFTER));
            [leaves, silent]
        });
        let shown = self.shown.iter().flat_map(|shown| {
            let next = shown.next_at().filter(|_| shown.is_stale);
            [next, shown.look_again_at]
        });
        rooms.chain(shown).flatten().min()
    }

    /// Lets go of what nobody looks at any more, and hands out what has to be written. `leaving` writes all that is open.
    pub(crate) fn write(&mut self, now: Now, leaving: bool, store: &mut Vec<StoreAction>) {
        let is_over =
            |open: &OpenRoom| (open.left).is_some_and(|at| at.saturating_add(STAYS) <= now.steady);
        let mut all = mem::take(&mut self.all);
        for open in &mut all {
            if leaving || is_over(open) {
                self.keep(open, store);
            }
        }
        all.retain(|open| !is_over(open));
        self.all = all;
        while self.kept.len() > KEPT {
            let Some(oldest) = self.kept.values().min_by_key(|kept| kept.used) else {
                break;
            };
            let oldest = oldest.room.clone();
            self.kept.remove(&oldest);
            self.gone.push(oldest);
        }
        store.extend(
            mem::take(&mut self.gone)
                .into_iter()
                .map(StoreAction::ForgetRoom),
        );
    }

    fn keep(&mut self, open: &mut OpenRoom, store: &mut Vec<StoreAction>) {
        let Some(room) = &open.room else {
            return;
        };
        let body = mem::take(&mut open.is_unwritten)
            .then(|| room.to_file())
            .flatten();
        let kept = self.kept.get_mut(&open.id);
        match (kept, body) {
            (Some(kept), body)
                if body.as_ref().is_none_or(|body| **body == *kept.body)
                    && kept.computer == *room.computer() =>
            {
                if kept.used != open.used {
                    kept.used = open.used;
                    store.push(StoreAction::RoomUsed {
                        room: open.id.clone(),
                        used: open.used,
                    });
                }
            }
            (_, Some(body)) => {
                let kept = KeptRoom {
                    room: open.id.clone(),
                    computer: room.computer().clone(),
                    body: body.into(),
                    used: open.used,
                };
                self.kept.insert(open.id.clone(), kept.clone());
                store.push(StoreAction::Room(kept));
            }
            // Nothing new was read, so what is on the disk is as good as before.
            (_, None) => {}
        }
    }

    pub(crate) fn has_news(&self) -> bool {
        self.shown
            .as_ref()
            .is_some_and(|shown| shown.page.has_news())
    }

    pub(crate) fn take(&mut self, id: &RoomId, revision: u64) -> Option<RoomNews> {
        let shown = self.shown.as_mut().filter(|shown| shown.id == *id)?;
        if !shown.page.has_news() {
            return None;
        }
        let (rows, facts) = shown.page.take_as(revision);
        Some(RoomNews { rows, facts })
    }

    pub(crate) fn start_over(&mut self, id: &RoomId) {
        if let Some(shown) = self.shown.as_mut().filter(|shown| shown.id == *id) {
            shown.page.start_over();
        }
    }

    /// See [`Views::compared`](crate::Views::compared).
    pub(crate) fn compared(&self) -> u64 {
        self.shown.as_ref().map_or(0, |shown| shown.page.compared())
    }
}

impl Shows {
    /// The next batch that nobody waits for comes then.
    fn next_at(&self) -> Option<Millis> {
        self.made.map(|made| made.saturating_add(BETWEEN_BATCHES))
    }
}

/// Asks for older posts when only a few are there above which something is missing.
///
/// Only what stands together at the end of a room is kept. If the app was closed while its first page was still on its way, that
/// can be a single event, and the person would find an empty room that is up to date.
fn fill(room: &mut Room) {
    let page = room.page(|_| None);
    let mut posts = 0;
    for row in page.rows.iter().rev() {
        match (&row.key, &row.what) {
            (RowKey::Gap(below), _) => return room.older(*below),
            (_, Shown::Post(_)) => posts += 1,
            _ => {}
        }
        if posts == ENOUGH {
            return;
        }
    }
}

fn is_for(post: &Message, id: &RoomId) -> bool {
    matches!(&post.to, To::Room { room, .. } if room.room == id.as_str())
}

/// The number of the post that this one answers.
fn answered_by(post: &Message) -> Option<u64> {
    match &post.to {
        To::Room { answers, .. } => *answers,
        To::Fonso { .. } | To::Chat { .. } => None,
    }
}

/// The key that the post has once the room shows it.
fn key_of(post: &Message) -> RowKey {
    RowKey::Sent(post.id.as_str().into())
}

fn taken_has_posts(hears: &RoomHears) -> bool {
    matches!(hears, RoomHears::Notice(_) | RoomHears::Answer(_))
}

/// What the outbox has to hear of a room. An event has the same id on every computer, so a post that was given to one computer
/// is found in the copy of another one, too. What is under way says only the computer that has just said it, in `body`.
///
/// With `only_there` nothing is said unless the outbox still holds a post that the room shows.
fn shows_of(
    room: &Room,
    body: Option<&str>,
    posts: &[Message],
    only_there: bool,
) -> Vec<RoomShows> {
    let its: Vec<&Message> = posts
        .iter()
        .filter(|post| is_for(post, room.id()))
        .collect();
    if its.is_empty() {
        return Vec::new();
    }
    let sent: Vec<_> = room.sent_posts().map(MessageId::new).collect();
    if only_there && !its.iter().any(|post| sent.contains(&post.id)) {
        let page = room.page(|_| None);
        let there: HashSet<&RowKey> = page.rows.iter().map(|row| &row.key).collect();
        let is_there = |post: &&Message| {
            matches!(post.state, State::Taken { .. }) && there.contains(&key_of(post))
        };
        if !its.iter().any(is_there) {
            return Vec::new();
        }
    }
    let events: Vec<String> = room.arrived().map(str::to_owned).collect();
    let mut computers: BTreeSet<&str> = BTreeSet::new();
    for post in its {
        if let To::Room { room, .. } = &post.to {
            computers.insert(room.computer.as_str());
        }
    }
    let shows = computers.into_iter().map(|computer| RoomShows {
        room: chat_outbox::Room {
            computer: chat_outbox::ComputerId::new(computer),
            room: room.id().as_str().to_owned(),
        },
        events: events.clone(),
        posts: sent.clone(),
        oldest: room.whole_since(),
        waiting: (body.filter(|_| computer == room.computer().as_str())).map(WaitingPosts::read),
    });
    shows.collect()
}
