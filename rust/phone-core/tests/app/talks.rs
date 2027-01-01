//! The rooms: what the toy computers have of them, what the list and the page of one room have to say, and what it costs.
//!
//! A room is a log, and the event with a number is the same on every computer. A copy goes only so far: `Truth::rooms` has
//! the number of its last event. What nobody has said on the phone follows from the number alone, so a page can be compared
//! with what was so without keeping any log.

use std::collections::BTreeSet;

use phone_core::phone_changes::{AgreeToPost, Answer, Tap};
use phone_core::phone_documents::{Chat, Opens, Source, State as DocumentState, Stored, Target};
use phone_core::phone_rooms::{Count, RowKey, Shown, Way, Who};
use phone_core::phone_words::{Alone, Growing, Named, Style, Tags};
use phone_core::{
    BoardTrouble, Call, ComputerKey, End, Kind, LinkIn, Millis, OnMessage, OnRoom, OpenDocument,
    OpenPage, OwnAgreement, PostLinks, Reach, Refused, RoomEntry, RoomPageFacts, RoomPageRow,
    TextStands, View, WatchEnd, WatchId,
};
use serde_json::{Value, json};

use crate::alerting::About;
use crate::asked::{STRICT_ROOM, answered, refused, text};
use crate::changing::Manner;
use crate::computer::{Computer, Service, bytes, params};
use crate::screens::RoomPage;
use crate::support::{HOUR, MINUTE, SECOND, START};
use crate::truth::{At, Truth, Written, box_of, key_of, name_of};
use crate::world::{Conduct, World};

/// The Fonso that is in every room, if it's still there. The others in the rooms are somebody else's.
const FONSO: &str = "agent_0001";

/// What the person has said in a room.
#[derive(Clone, Debug)]
pub enum Own {
    Post {
        send: String,
        words: String,
        at: Millis,
    },
    Agrees {
        post: u64,
        send: String,
        at: Millis,
    },
}

fn person() -> Value {
    json!({"kind": "member", "harness": "ck-operator", "sessionId": "operator"})
}

fn member(name: &str) -> Value {
    json!({"kind": "member", "harness": "opencode", "sessionId": format!("ses-{name}")})
}

fn is_post(seq: u64) -> bool {
    !seq.is_multiple_of(17) && !seq.is_multiple_of(11)
}

fn words(room: &str, seq: u64) -> String {
    format!("{room} says {seq}")
}

/// Too large for a notice: the watch only says that it's there.
fn is_large(seq: u64) -> bool {
    seq.is_multiple_of(23)
}

impl Truth {
    /// The event with this number, as every computer has it that has come so far.
    fn event(&self, room: &str, seq: u64) -> Value {
        let mut event = json!({
            "seq": seq, "roomId": room, "eventId": format!("ev:{room}:{seq}"), "author": member("ada"),
            "createdAt": START - 100 * HOUR + seq as i64 * MINUTE,
        });
        let more = match self.said.get(&(room.to_owned(), seq)) {
            Some(Own::Post { send, words, at }) => json!({
                "kind": "post", "author": person(), "eventId": format!("ev_{send}"), "createdAt": at,
                "body": {
                    "text": words, "sendId": send, "mentions": [],
                    "replyToSeq": self.asked.chosen.get(send).and_then(|(answers, _)| *answers),
                },
            }),
            Some(Own::Agrees { post, send, at }) => json!({
                "kind": "signal", "author": person(), "eventId": format!("ev_{send}"), "createdAt": at,
                "targetSeq": post,
                "body": {"kind": "ACK_AGREE", "note": null, "targetSeq": post, "sendId": send},
            }),
            None if seq.is_multiple_of(17) => json!({"kind": "of_another_year", "body": {}}),
            None if seq.is_multiple_of(11) => {
                let post = (1..seq).rev().find(|seq| self.is_post(room, *seq));
                json!({
                    "kind": "signal", "targetSeq": post,
                    "body": {"kind": "ACK_AGREE", "note": null, "targetSeq": post},
                })
            }
            None => {
                let mut author = member(["ada", "bo", "fonso"][(seq / 2 % 3) as usize]);
                if let Some(written) = self.written.get(&(room.to_owned(), seq)) {
                    author = member(written.by.as_deref().unwrap_or("ada"));
                    if let Some(fonso) = &written.by {
                        author["agentId"] = fonso.as_str().into();
                    }
                    if let Some(at) = written.on {
                        author["computer"] = json!({"id": box_of(at), "name": name_of(at)});
                    }
                }
                let mentions = if seq.is_multiple_of(5) {
                    vec![person()]
                } else {
                    Vec::new()
                };
                json!({
                    "kind": "post", "author": author,
                    "body": {"text": self.words_of(room, seq), "mentions": mentions, "replyToSeq": null},
                })
            }
        };
        let members = event.as_object_mut().expect("an object");
        members.extend(more.as_object().expect("an object").clone());
        event
    }

    fn words_of(&self, room: &str, seq: u64) -> String {
        let written = self.written.get(&(room.to_owned(), seq));
        written.map_or_else(|| words(room, seq), |its| its.words.clone())
    }

    fn own(&self, room: &str, seq: u64) -> Option<&Own> {
        self.said.get(&(room.to_owned(), seq))
    }

    pub fn is_post(&self, room: &str, seq: u64) -> bool {
        match self.own(room, seq) {
            Some(own) => matches!(own, Own::Post { .. }),
            None => is_post(seq),
        }
    }

    fn has_agreed(&self, room: &str, post: u64, head: u64) -> bool {
        let mut all = self
            .said
            .range((room.to_owned(), 0)..=(room.to_owned(), head));
        all.any(|(_, own)| matches!(own, Own::Agrees { post: its, .. } if *its == post))
    }

    /// The unread posts of this copy, and how many of them name the person.
    fn unread(&self, at: At, room: &str) -> (u64, u64) {
        let head = self.rooms[&(at, room.to_owned())];
        let read = self.read.get(room).copied().unwrap_or(0);
        let theirs = |seq: &u64| self.own(room, *seq).is_none() && is_post(*seq);
        let unread: Vec<u64> = (read + 1..=head).filter(theirs).collect();
        let named = unread.iter().filter(|seq| seq.is_multiple_of(5)).count();
        (unread.len() as u64, named as u64)
    }

    pub fn room_row(&self, at: At, room: &str, head: u64) -> Value {
        let (unread, named) = self.unread(at, room);
        json!({
            "room": {
                "roomId": room, "title": format!("Room {room}"), "mode": "channel", "state": "active",
                "updatedAt": START + head as i64,
            },
            "headSeq": head, "unreadCount": unread, "mentionCount": named, "canPost": true,
        })
    }

    /// Something new is in the room, and this computer has it first. It has everything before that, too.
    pub fn is_said(&mut self, at: At, room: &str, own: Own) {
        let heads = self.rooms.iter().filter(|((_, its), _)| its == room);
        let seq = heads.map(|(_, head)| *head).max().unwrap_or(0) + 1;
        if matches!(own, Own::Post { .. }) {
            // Who posts has read what stands above.
            self.read.insert(room.to_owned(), seq);
        }
        self.said.insert((room.to_owned(), seq), own);
        self.rooms.insert((at, room.to_owned()), seq);
    }

    /// Every copy goes as far as the furthest one.
    pub fn rooms_come_together(&mut self) {
        for (at, room) in self.rooms.keys().cloned().collect::<Vec<_>>() {
            let its = self.rooms.iter().filter(|((_, its), _)| *its == room);
            let furthest = its.map(|(_, head)| *head).max().unwrap_or(0);
            self.rooms.insert((at, room), furthest);
        }
    }

    pub fn agrees(&mut self, at: At, call: &Call, real: Millis) -> Answer {
        let params = params(call, &["roomId", "kind", "seq", "sendId"]);
        assert_eq!(params["kind"], "ACK_AGREE");
        let (room, send) = (text(&params, "roomId"), text(&params, "sendId"));
        let post = params["seq"].as_u64().expect("a number");
        let head = self.rooms.get(&(at, room.clone())).copied();
        if head.is_none_or(|head| head < post) || !self.is_post(&room, post) {
            return refused("signal_target_not_post");
        }
        let receipt =
            json!({"roomId": room, "eventId": format!("ev_{send}"), "state": "committed"});
        if self.asked.is_new(at, &send) {
            let own = Own::Agrees {
                post,
                send: send.clone(),
                at: real,
            };
            self.is_said(at, &room, own);
        }
        self.asked.receipt(at, send, receipt)
    }

    pub fn reads_a_room(&mut self, at: At, call: &Call) -> Answer {
        let params = params(call, &["roomId", "throughSeq"]);
        let room = text(&params, "roomId");
        let Some(head) = self.rooms.get(&(at, room.clone())) else {
            return refused("room_not_found");
        };
        let through = params["throughSeq"].as_u64().expect("a number");
        let read = self.read.entry(room.clone()).or_default();
        *read = (*read).max(through.min(*head));
        let read = *read;
        let (unread, named) = self.unread(at, &room);
        answered(json!({
            "roomId": room, "readSeq": read, "unreadCount": unread, "mentionCount": named,
        }))
    }

    /// The posts that the room has refused, until the person has settled them.
    fn pending(&self, at: At, room: &str) -> Vec<Value> {
        let refused = self.asked.refused_posts(at, room);
        let row = |send: &String| {
            json!({
                "kind": "post", "sendId": send, "eventId": format!("ev_{send}"), "state": "rejected",
                "reason": "rate_limited", "createdAt": START,
            })
        };
        refused.iter().map(row).collect()
    }
}

/// What the watch of a room has told so far.
pub struct Told {
    room: String,
    through: u64,
    pending: Vec<Value>,
}

impl Computer {
    /// Answers `rooms.read_for_user`.
    pub fn read_room(&self, call: &Call, truth: &Truth) -> Result<Vec<u8>, &'static str> {
        let params = params(call, &["roomId", "sinceSeq", "limit"]);
        let room = params["roomId"].as_str().expect("a room");
        let Some(head) = truth.rooms.get(&(self.at, room.to_owned())).copied() else {
            return Err("not_found");
        };
        let since = params["sinceSeq"].as_u64().expect("a number");
        let limit = params["limit"].as_u64().expect("a number");
        assert!((1..=50).contains(&limit));
        let through = head.min(since + limit);
        let events: Vec<Value> = (since + 1..=through)
            .map(|seq| truth.event(room, seq))
            .collect();
        let named =
            |name: &str, shown: &str| json!({"identity": member(name), "displayName": shown});
        let mut fonso = named("fonso", "An older name");
        fonso["agentId"] = FONSO.into();
        let mut answer = json!({
            "events": events, "servedSeq": through.max(since.min(head)), "canPost": true, "canAck": true,
            "snapshot": {
                "headSeq": head,
                "members": [
                    named("ada", "Ada"), named("bo", "Bo"), fonso,
                    {"identity": person(), "displayName": "Robin"},
                ],
                "room": {
                    "roomId": room, "title": format!("Room {room}"), "mode": "channel", "state": "active",
                },
            },
        });
        let pending = truth.pending(self.at, room);
        if !pending.is_empty() {
            answer["pending"] = pending.into();
        }
        Ok(bytes(&answer))
    }

    /// Opens `rooms.posts_watch`. `None` if the computer doesn't have the room.
    pub fn watch_room(
        &mut self,
        watch: WatchId,
        call: &Call,
        truth: &Truth,
    ) -> Option<Vec<Vec<u8>>> {
        let params = params(call, &["roomId", "sinceSeq", "limit"]);
        let room = params["roomId"].as_str().expect("a room").to_owned();
        truth.rooms.get(&(self.at, room.clone()))?;
        assert_eq!(params["limit"], 50);
        let mut told = Told {
            room,
            through: params["sinceSeq"].as_u64().expect("a number"),
            pending: Vec::new(),
        };
        let mut notices = tell(self.at, &mut told, truth);
        if notices.is_empty() {
            // The first notice comes in any case.
            notices.push(notice(&told, Vec::new()));
        }
        self.talks.insert(watch, told);
        Some(notices.iter().map(bytes).collect())
    }

    pub fn talks_go_on(&mut self, truth: &Truth) -> Vec<(WatchId, Service, Vec<u8>)> {
        self.talks
            .retain(|watch, _| self.watches.contains_key(watch));
        let mut notices = Vec::new();
        for (watch, told) in &mut self.talks {
            for notice in tell(self.at, told, truth) {
                notices.push((*watch, Service::Room, bytes(&notice)));
            }
        }
        notices
    }
}

fn notice(told: &Told, events: Vec<Value>) -> Value {
    let mut notice = json!({
        "kind": "changes", "events": events, "servedSeq": told.through, "canPost": true, "canAck": true,
    });
    if !told.pending.is_empty() {
        notice["pending"] = told.pending.clone().into();
    }
    notice
}

/// The notices that lead from what was told to what is so.
fn tell(at: At, told: &mut Told, truth: &Truth) -> Vec<Value> {
    let head = truth.rooms[&(at, told.room.clone())];
    let pending = truth.pending(at, &told.room);
    let mut is_news = pending != told.pending;
    told.pending = pending;
    let mut notices = Vec::new();
    while is_news || told.through < head {
        is_news = false;
        let next = told.through + 1..=head;
        let events: Vec<u64> = next.take_while(|seq| !is_large(*seq)).take(50).collect();
        told.through = events.last().copied().unwrap_or(told.through);
        let its = events
            .iter()
            .map(|seq| truth.event(&told.room, *seq))
            .collect();
        notices.push(notice(told, its));
        if events.len() < 50 && told.through < head {
            told.through += 1;
            notices.push(json!({"kind": "resync", "servedSeq": told.through}));
        }
    }
    notices
}

fn count(number: u64) -> Option<Count> {
    match number {
        0 => None,
        1..=99 => Some(Count::Exactly(number as u8)),
        _ => Some(Count::Over99),
    }
}

impl World {
    pub fn show_room(&mut self, room: &str) {
        self.show(View::Room(room.into()));
    }

    pub fn on_room(&mut self, what: OnRoom) {
        let View::Room(room) = self.view.clone() else {
            panic!("another page is shown");
        };
        if let OnRoom::Read(seq) = what {
            self.alerting.reads(room.as_str(), seq);
        }
        self.command(Kind::OnRoom(room, what));
    }

    pub fn room(&self) -> &RoomPage {
        let page = self.screens.room.as_ref().expect("the page is there");
        assert_eq!(
            View::Room(page.room.clone()),
            self.view,
            "another room's page"
        );
        page
    }

    /// So much is posted in a room, on this computer.
    pub fn talk(&mut self, at: At, room: &str, posts: u64) {
        self.change_truth(|truth| *truth.rooms.entry((at, room.into())).or_default() += posts);
    }

    /// The person agrees to a post of the room that is shown.
    pub fn agree(&mut self, post: u64) -> u64 {
        let page = self.room();
        let computer = page
            .facts()
            .computer
            .clone()
            .expect("somebody has the room");
        let room = page.room.as_str().to_owned();
        let mut all = 0..self.computers.len();
        let at = all
            .find(|at| key_of(*at) == computer.as_str())
            .expect("one of ours");
        self.taps_once(
            at,
            Tap::AgreeToPost(AgreeToPost { room, post }),
            "rooms.signal",
        )
    }

    /// A page that was drawn: each row is an event of this room as it really is, they are in their order, and where one is
    /// missing the page says so. The person's own posts that wait stand below, and none of them is there twice.
    pub fn room_was_so(&self, page: &RoomPage) {
        let room = page.room.as_str();
        let heads = self.truth.rooms.iter().filter(|((_, its), _)| its == room);
        let head = heads.map(|(_, head)| *head).max().unwrap_or(0);
        let (mut last, mut has_gap, mut has_waiting) = (0, false, false);
        for line in &page.rows.rows {
            let row = match line {
                RoomPageRow::Waits {
                    key, post, written, ..
                } => {
                    has_waiting = true;
                    assert_eq!(*key, RowKey::Sent(post.id.as_str().into()));
                    // Pending posts are Markdown too. Compare their rendered words, not the table or code delimiters in the source.
                    let expected = Growing::stored(&post.text, Tags::None, &Alone).into_written();
                    assert_eq!(written.plain(), expected.plain());
                    assert_eq!(post.room.as_str(), room);
                    continue;
                }
                RoomPageRow::There { row, .. } => row,
            };
            assert!(!has_waiting, "something stands below a post that waits");
            match row.key {
                RowKey::New => continue,
                RowKey::Gap(_) => {
                    has_gap = true;
                    continue;
                }
                RowKey::Event(_) | RowKey::Sent(_) => {}
            }
            let seq = row.seq.expect("an event has a number");
            assert!(
                last < seq && seq <= head,
                "{seq} after {last}, and the room ends at {head}"
            );
            let missing = (last + 1..seq).find(|seq| self.truth.is_post(room, *seq));
            assert!(
                has_gap || missing.is_none(),
                "{room} misses {missing:?} in silence"
            );
            (last, has_gap) = (seq, false);
            let Shown::Post(post) = &row.what else {
                panic!("{:?} in a room where nothing but posts happens", row.what);
            };
            match self.truth.own(room, seq) {
                Some(Own::Post { send, words, .. }) => {
                    assert_eq!(row.key, RowKey::Sent(send.as_str().into()));
                    assert_eq!(
                        (post.words.as_str(), &post.author.who),
                        (words.as_str(), &Who::You)
                    );
                }
                own => {
                    assert!(own.is_none(), "{own:?} is no post");
                    assert_eq!(post.words.as_str(), self.truth.words_of(room, seq));
                    assert_ne!(post.author.who, Who::You);
                }
            }
            if post.you_agreed {
                assert!(
                    self.truth.has_agreed(room, seq, head),
                    "nobody agreed to {seq}"
                );
            }
        }
    }

    /// The room that is shown says what is so, up to its end.
    pub fn check_room(&self) {
        let page = self.room();
        self.room_was_so(page);
        let room = page.room.as_str();
        let has_it =
            |at: &At| self.is_paired(*at) && self.truth.rooms.contains_key(&(*at, room.to_owned()));
        let ats: Vec<At> = (0..self.computers.len()).filter(has_it).collect();
        let facts = page.facts();
        if ats.is_empty() {
            assert_eq!(facts.computer, None);
            return;
        }
        let on = facts.computer.as_ref().expect("somebody has it");
        let at = ats.into_iter().find(|at| key_of(*at) == on.as_str());
        let at = at.expect("it's read from a computer that has it");
        let head = self.truth.rooms[&(at, room.to_owned())];
        let last = page.numbers().last().copied().unwrap_or(0);
        let missing = (last + 1..=head).find(|seq| self.truth.is_post(room, *seq));
        assert_eq!(missing, None, "{room} ends at {last}, and goes to {head}");
        assert_eq!(facts.title.as_deref(), Some(&*format!("Room {room}")));
        assert_eq!((facts.reach, facts.trouble), (Some(Reach::Answering), None));
        assert_eq!((facts.is_behind, facts.can_post), (false, Some(true)));
        assert_eq!(facts.person.as_deref(), Some("Robin"));
        for line in &page.rows.rows {
            let RoomPageRow::There { row, agreement } = line else {
                continue;
            };
            let Shown::Post(post) = &row.what else {
                continue;
            };
            let has_agreed = self.truth.has_agreed(room, post.seq, head);
            let expected = if has_agreed {
                OwnAgreement::Stands
            } else {
                OwnAgreement::None
            };
            assert_eq!(*agreement, expected, "the agreement to {}", post.seq);
            if let Who::Member { fonso: Some(fonso) } = &post.author.who {
                let known = self.truth.fonsos.get(fonso.as_str());
                let name = known.map_or("An older name", |fonso| &fonso.name);
                assert_eq!(post.author.name.as_deref(), Some(name));
            }
        }
    }

    /// The list has every room once, and the numbers of the computer that it's read from.
    pub fn check_room_list(&self) {
        let paired = |at: &At| self.is_paired(*at);
        let rooms = self.truth.rooms.keys().filter(|(at, _)| paired(at));
        let there: BTreeSet<&str> = rooms.map(|(_, room)| room.as_str()).collect();
        let several = self.membership.computers.len() > 1;
        let page = &self.screens.room_list;
        let mut shown = BTreeSet::new();
        for line in &page.rows {
            let RoomEntry::Room(room) = &line.room else {
                panic!("nothing is being made");
            };
            shown.insert(room.room.as_str());
            let mut ats = (0..self.computers.len()).filter(paired);
            let at = ats
                .find(|at| key_of(*at) == room.computer.as_str())
                .expect("one of ours");
            let computer = line.computer.as_ref().map(|its| its.name.to_string());
            assert_eq!(computer, several.then(|| name_of(at)));
            let (unread, named) = self.truth.unread(at, room.room.as_str());
            assert_eq!(
                (room.unread, room.names_you),
                (count(unread), count(named)),
                "{}",
                room.room
            );
        }
        assert_eq!(shown, there, "the rooms");
        assert_eq!(page.rows.len(), there.len());
        let facts = page.facts.as_ref().expect("the page is there");
        assert!(facts.is_read && facts.is_whole);
        let names_you = page
            .rows
            .iter()
            .any(|line| matches!(&line.room, RoomEntry::Room(room) if room.names_you.is_some()));
        let home = self.screens.home.facts.as_ref().expect("the page is there");
        assert_eq!(home.rooms_name_you, names_you, "the dot");
    }
}

impl RoomPage {
    pub fn facts(&self) -> &RoomPageFacts {
        self.rows.facts.as_ref().expect("the page is there")
    }

    /// The numbers of the posts, in their order.
    pub fn numbers(&self) -> Vec<u64> {
        let rows = self.rows.rows.iter();
        rows.filter_map(|line| match line {
            RoomPageRow::There { row, .. } => row.seq,
            RoomPageRow::Waits { .. } => None,
        })
        .collect()
    }

    /// Whatever two phones have in common that have held the room for different times: its end, without what depends on when
    /// it was opened or what was above a row when it came.
    ///
    /// A phone that has closed the room and opened it again may hold fewer events than one that has just read it, because only
    /// those that stand together at the end are kept. Its page says that there is more, and `whole` rows are left to compare.
    pub fn end(&self, whole: usize) -> Vec<(RowKey, String, OwnAgreement, usize)> {
        let rows = self.rows.rows.iter().filter_map(|line| match line {
            RoomPageRow::There { row, agreement } => match &row.what {
                Shown::Post(post) => Some((
                    row.key.clone(),
                    format!("{:?}: {}", post.author, post.words.as_str()),
                    *agreement,
                    post.agreed.len(),
                )),
                _ => None,
            },
            // Only the phone that has sent it knows of it.
            RoomPageRow::Waits { .. } => None,
        });
        let mut rows: Vec<_> = rows.collect();
        rows.reverse();
        rows.truncate(whole);
        rows
    }

    /// How many posts stand below the last gap. The person's own that wait aren't counted.
    pub fn whole(&self) -> usize {
        let rows = self.rows.rows.iter().rev();
        let rows = rows.filter_map(|line| match line {
            RoomPageRow::There { row, .. } => Some(row),
            RoomPageRow::Waits { .. } => None,
        });
        let below = rows.take_while(|row| !matches!(row.key, RowKey::Gap(_)));
        below.filter(|row| row.seq.is_some()).count()
    }

    fn gap(&self) -> Option<u64> {
        self.rows.rows.iter().rev().find_map(|line| match line {
            RoomPageRow::There { row, .. } => match row.key {
                RowKey::Gap(below) => Some(below),
                _ => None,
            },
            RoomPageRow::Waits { .. } => None,
        })
    }

    fn waiting(&self) -> usize {
        let rows = self.rows.rows.iter();
        rows.filter(|line| matches!(line, RoomPageRow::Waits { .. }))
            .count()
    }
}

/// The person goes to a room and does something there, or in the one that is shown.
pub fn the_person_is_in_a_room(world: &mut World) {
    if !matches!(world.view, View::Room(_)) || world.random.once_in(4) {
        let room = format!("rm_{}", world.random.below(4));
        world.show_room(&room);
        let rest = world.random.between(0, 3 * SECOND);
        world.run(rest);
    }
    let view = world.view.clone();
    let is_drawn = |page: &&RoomPage| View::Room(page.room.clone()) == view;
    let Some(page) = world.screens.room.as_ref().filter(is_drawn).cloned() else {
        return;
    };
    let numbers = page.numbers();
    match world.random.below(9) {
        0 | 1 => {
            if let Some(gap) = page.gap() {
                world.on_room(OnRoom::Older(gap));
            }
        }
        2 if !numbers.is_empty() => {
            let to = world.random.below(numbers[numbers.len() - 1] as usize + 2) as u64;
            world.on_room(OnRoom::GoTo(to));
        }
        3 | 4 if !numbers.is_empty() => {
            // Most often they read to the end.
            let place = if world.random.once_in(3) {
                world.random.below(numbers.len())
            } else {
                numbers.len() - 1
            };
            world.on_room(OnRoom::Read(numbers[place]));
        }
        5 | 6 => {
            let on = page.facts().computer.clone();
            let mut all = 0..world.computers.len();
            if let Some(at) =
                all.find(|at| on.as_ref().is_some_and(|on| key_of(*at) == on.as_str()))
            {
                world.post(at, page.room.as_str());
            }
        }
        7 => {
            // Only a post without an agreement of theirs offers it.
            let open: Vec<u64> = (page.rows.rows.iter())
                .filter_map(|line| match line {
                    RoomPageRow::There {
                        row,
                        agreement: OwnAgreement::None,
                    } => row.seq,
                    _ => None,
                })
                .collect();
            if !open.is_empty() && page.facts().computer.is_some() {
                let post = world.random.one_of(&open);
                world.agree(post);
            }
        }
        _ => {
            let on = world.random.below(world.computers.len() + 1);
            let posts = 1 + world.random.below(120) as u64;
            world.talk(on, page.room.as_str(), posts);
        }
    }
}

pub const ROOM: &str = "rm_1";

/// A world at rest with as many computers, on each of which the room has gone so far. The person has read nothing of it.
pub fn with_a_room(heads: &[u64]) -> World {
    let mut world = World::new(heads.len(), 1);
    world.change_truth(|truth| {
        truth.hire(0);
        for (at, head) in heads.iter().enumerate() {
            truth.rooms.insert((at, ROOM.into()), *head);
        }
    });
    world.comes_to_rest();
    world.check_pages();
    world
}

/// These posts are on the screen, as after a page that has come to rest.
fn near(world: &mut World, posts: &[u64]) {
    world.on_room(OnRoom::Near {
        on_screen: posts.iter().map(|seq| RowKey::Event(*seq)).collect(),
        beside: Vec::new(),
    });
    world.run(3 * SECOND);
}

/// What the links of a post open, as the screen has it.
fn links_of(world: &World, post: u64) -> Option<PostLinks> {
    let its = world.room().links.get(&RowKey::Event(post)).cloned();
    its.filter(|its| !(its.links.is_empty() && its.not_paired.is_empty()))
}

/// The computers that have the documents of a post, in the order of its links.
#[track_caller]
fn places_of(world: &World, post: u64) -> Vec<Source> {
    let its = links_of(world, post).expect("it has links").links;
    let source = |(_, opens): (Target, Opens)| match opens {
        Opens::Document { source, .. } => source,
        other => panic!("{other:?}"),
    };
    its.into_iter().map(source).collect()
}

#[test]
fn a_whole_room_table_keeps_mentions_and_does_not_read_from_the_computer() {
    let mut world = with_a_room(&[38]);
    let seq = 38;
    world.change_truth(|truth| {
        truth.written.insert(
            (ROOM.into(), seq),
            Written {
                by: Some(FONSO.into()),
                on: None,
                words: format!(
                    "| Name | Mark |\n|---|---|\n{}",
                    "| @all | yes |\n".repeat(450)
                ),
            },
        );
    });
    world.show_room(ROOM);
    world.run(5 * SECOND);
    let post = world
        .room()
        .rows
        .rows
        .iter()
        .find_map(|line| match line {
            RoomPageRow::There { row, .. } if row.seq == Some(seq) => match &row.what {
                Shown::Post(post) => Some(post),
                _ => None,
            },
            _ => None,
        })
        .unwrap();
    let open = OpenDocument::RoomWhole {
        room: ROOM.into(),
        seq,
        block: post.written.blocks[0].number,
        within: Vec::new(),
    };
    let looks = world.tally.looks.clone();
    world.open_document(open.clone());
    world.run(SECOND);
    let doc = world.document();
    assert!(matches!(
        doc.state(),
        DocumentState::Ready {
            file: Stored::Memory,
            ..
        }
    ));
    assert!(matches!(
        doc.news.text.as_ref().unwrap().is,
        TextStands::Table { count: 450, .. }
    ));
    assert!(
        doc.table[&0].cells[0]
            .styles
            .iter()
            .any(|span| span.style == Style::Mention(Named::Everybody))
    );
    assert_eq!(world.tally.looks, looks);

    let mut missing = open;
    if let OpenDocument::RoomWhole { seq, .. } = &mut missing {
        *seq = 99;
    }
    let command = world.command(Kind::Open(OpenPage::Document(missing)));
    world.run(SECOND);
    assert_eq!(world.screens.ends[&command], End::Refused(Refused::Gone));
}

#[test]
fn the_document_screen_keeps_a_whole_outbox_post_after_the_room_gets_it() {
    let mut world = with_a_room(&[38]);
    world.show_room(ROOM);
    world.run(SECOND);
    world.lose_network();
    world.settle();
    let id = world.command_at(
        0,
        Kind::Post(phone_core::Post {
            edition: 0,
            room: ROOM.into(),
            urgent: false,
            answers: None,
            text: format!(
                "| Name | Mark |\n|---|---|\n{}",
                "| @all | yes |\n".repeat(450)
            ),
        }),
    );
    world.run(SECOND);
    let (command, block) = world
        .room()
        .rows
        .rows
        .iter()
        .find_map(|line| match line {
            RoomPageRow::Waits { post, written, .. } => {
                Some((post.id.clone(), written.blocks[0].number))
            }
            _ => None,
        })
        .expect("the outbox has a row while the phone is offline");
    let open = world.open_page(OpenPage::Document(OpenDocument::SentWhole {
        command,
        block,
        within: Vec::new(),
    }));
    world.run(SECOND);
    assert_eq!(
        world.screens.ends[&open],
        End::Done,
        "the waiting post can open"
    );
    let before = world.document().news.text.as_ref().unwrap().is.clone();
    assert!(matches!(before, TextStands::Table { count: 450, .. }));
    let state = world.document().state().clone();
    assert!(matches!(
        state,
        DocumentState::Ready {
            file: Stored::Memory,
            ..
        }
    ));
    assert!(world.truth.own(ROOM, 39).is_none());
    world.change_network(0);
    world.run(30 * SECOND);
    assert_eq!(world.screens.ends[&id], End::Done);
    assert!(matches!(world.truth.own(ROOM, 39), Some(Own::Post { .. })));
    assert_eq!(world.document().state(), &state);
    assert_eq!(world.document().news.text.as_ref().unwrap().is, before);
}

/// Two Fonsos on two computers name a file by the same path, and each means its own. Somebody who is no Fonso names it, too, and nobody
/// can say whose file that is. Nobody is asked about posts that aren't near.
#[test]
fn a_file_in_a_post_is_looked_for_where_its_author_is() {
    let mut world = with_a_room(&[40, 40]);
    let ada = FONSO.to_owned();
    let mut bo = String::new();
    let plan = "[plan](/w/plan.md:3)";
    world.change_truth(|truth| {
        bo = truth.hire(1);
        let mut writes = |seq, who: Option<&String>, words: String| {
            let written = Written {
                by: who.cloned(),
                on: None,
                words,
            };
            truth.written.insert((ROOM.into(), seq), written);
        };
        writes(38, Some(&ada), format!("{plan} and [this](/w/gone.md)"));
        writes(36, Some(&bo), format!("{plan} is better"));
        writes(35, None, format!("{plan} and [the sketch](art_12ab34cd)"));
        writes(20, Some(&ada), format!("{plan} of last week"));
    });
    world.library.has(0, "/w/plan.md", b"# Of Ada\n".to_vec());
    world.library.has(1, "/w/plan.md", b"# Of Bo\n".to_vec());
    world.library.has_artifact(
        1,
        "art_12ab34cd",
        Some("text/plain"),
        b"A sketch\n".to_vec(),
    );
    let asked = |world: &World| world.library.calls.get("operator.file_status").copied();
    world.run(5 * SECOND);
    world.show_room(ROOM);
    world.run(5 * SECOND);
    assert_eq!(asked(&world), None, "nothing is near yet");

    near(&mut world, &[35, 36, 38]);
    assert_eq!(asked(&world), Some(2), "one question for each computer");
    let file = |at: At| Source::File {
        computer: key_of(at).as_str().into(),
        path: "/w/plan.md".into(),
    };
    let sketch = Source::Artifact {
        computer: key_of(1).as_str().into(),
        id: "art_12ab34cd".into(),
    };
    assert_eq!(
        places_of(&world, 38),
        [file(0)],
        "and /w/gone.md stays words"
    );
    assert_eq!(places_of(&world, 36), [file(1)]);
    assert_eq!(places_of(&world, 35), [sketch], "the file stays words");
    assert_eq!(links_of(&world, 20), None);
    let chat = |at: At, fonso: &str| {
        LinkIn::Chat(Chat {
            computer: key_of(at).as_str().into(),
            harness: "opencode".into(),
            session: format!("ses-{fonso}").into(),
        })
    };
    let from = |world: &World, post| links_of(world, post).expect("links").from;
    assert_eq!(from(&world, 38), chat(0, &ada));
    assert_eq!(from(&world, 36), chat(1, &bo));
    assert_eq!(from(&world, 35), LinkIn::Elsewhere);
    // The same posts once more cost nothing.
    let came = world.room().links_came;
    near(&mut world, &[35, 36, 38]);
    assert_eq!((asked(&world), world.room().links_came), (Some(2), came));

    let PostLinks { from, links, .. } = links_of(&world, 36).expect("links");
    world.open_document(OpenDocument::Linked {
        from,
        link: Box::new(links[0].1.clone()),
    });
    world.run(5 * SECOND);
    assert_eq!(world.shown_bytes(), b"# Of Bo\n");
    // Back in the room everything is said again.
    world.show_room(ROOM);
    world.run(SECOND);
    near(&mut world, &[35, 36, 38]);
    assert_eq!(places_of(&world, 36), [file(1)]);

    // The Fonso goes on at the other computer. The post doesn't say where it was written, so its file is looked for there.
    world.change_truth(|truth| truth.arrives(&bo, 0));
    world.run(MINUTE);
    assert_eq!(places_of(&world, 36), [file(0)]);
    // And when nobody has the Fonso any more, its file is only words.
    world.change_truth(|truth| _ = truth.fonsos.remove(&bo));
    world.run(MINUTE);
    assert_eq!(links_of(&world, 36), None);
    assert_eq!(places_of(&world, 38), [file(0)]);
}

/// A newer post names the computer on which it was written. Then its file is there and nowhere else, wherever its author is now, and also
/// when that is nobody whom the phone knows.
#[test]
fn a_post_that_names_its_computer_has_its_files_there() {
    let mut world = with_a_room(&[40, 40]);
    let ada = FONSO.to_owned();
    world.change_truth(|truth| {
        let mut writes = |seq, by: Option<&String>, on| {
            let written = Written {
                by: by.cloned(),
                on: Some(on),
                words: "[plan](/w/plan.md)".into(),
            };
            truth.written.insert((ROOM.into(), seq), written);
        };
        writes(38, Some(&ada), 1);
        writes(36, Some(&ada), 0);
        writes(35, None, 1);
        // The phone isn't paired with that one.
        writes(32, Some(&ada), 7);
    });
    world.library.has(0, "/w/plan.md", b"# Here\n".to_vec());
    world.library.has(1, "/w/plan.md", b"# There\n".to_vec());
    world.run(5 * SECOND);
    world.show_room(ROOM);
    world.run(SECOND);
    near(&mut world, &[32, 35, 36, 38]);
    let place = |world: &World, post| match &places_of(world, post)[..] {
        [Source::File { computer, .. }] => computer.clone(),
        other => panic!("{other:?}"),
    };
    let key = |at: At| -> ComputerKey { key_of(at).as_str().into() };
    // Ada is at the first computer now, and wrote the one post at the other.
    assert_eq!(place(&world, 38), key(1));
    assert_eq!(place(&world, 36), key(0));
    assert_eq!(place(&world, 35), key(1));
    let elsewhere = links_of(&world, 32).expect("it says that its computer isn't paired");
    assert_eq!(elsewhere.links, [], "not where she is now");
    let plan = Target::File {
        path: "/w/plan.md".into(),
        line: None,
    };
    assert_eq!(elsewhere.not_paired, [plan]);
    let paired = [35, 36, 38].map(|post| links_of(&world, post).expect("links").not_paired);
    assert_eq!(paired, [const { Vec::new() }; 3]);
    let session = |post| match links_of(&world, post).expect("links").from {
        LinkIn::Chat(chat) => (chat.computer, chat.session.to_string()),
        other => panic!("{other:?}"),
    };
    assert_eq!(session(38), (key(1), format!("ses-{ada}")));
    assert_eq!(session(35), (key(1), "ses-ada".to_owned()));
    // The move of its author changes nothing about it.
    world.change_truth(|truth| truth.arrives(&ada, 1));
    world.run(MINUTE);
    assert_eq!((place(&world, 36), place(&world, 38)), (key(0), key(1)));
}

/// How many watches, readings and further pages of readings a room has cost.
fn asked(world: &mut World) -> (u32, u32, u32) {
    let of = |all: &std::collections::BTreeMap<Service, u32>| {
        all.get(&Service::Room).copied().unwrap_or(0)
    };
    let tally = &world.tally;
    let asked = (of(&tally.watches), of(&tally.readings), tally.more_calls);
    world.forget_the_past();
    asked
}

fn batches(world: &World) -> u32 {
    let view = View::Room(ROOM.into());
    world.screens.batches.get(&view).copied().unwrap_or(0)
}

#[test]
fn a_room_that_was_never_read_is_there_with_one_watch_and_one_reading() {
    let mut world = with_a_room(&[200]);
    world.show_room(ROOM);
    world.settle();
    let facts = world.room().facts();
    assert_eq!(
        facts.title.as_deref(),
        Some("Room rm_1"),
        "the list knows it"
    );
    assert!(world.room().rows.rows.is_empty() && !facts.is_empty);
    world.run(SECOND);
    world.check_room();
    let bytes = world.page_bytes;
    println!("a new room: {bytes:?} bytes, {} batches", batches(&world));
    assert_eq!(asked(&mut world), (1, 1, 0));
    // One line is above the first unread post, and the oldest that is there isn't that. So "New" is nowhere.
    assert_eq!(world.room().gap(), Some(0));
    world.run(HOUR);
    assert_eq!(asked(&mut world), (0, 0, 0), "at rest nothing is asked for");
    assert_eq!(world.core().wake_at(), None);
}

#[test]
fn a_room_that_is_up_to_date_costs_one_watch_and_no_write_but_that_it_was_opened() {
    let mut world = with_a_room(&[200]);
    world.show_room(ROOM);
    world.run(SECOND);
    let jobs = world.jobs;
    world.show(View::Home);
    world.run(MINUTE);
    println!(
        "closing a new room: {} jobs of the storage",
        world.jobs - jobs
    );
    world.forget_the_past();
    let jobs = world.jobs;
    world.show_room(ROOM);
    world.settle();
    assert_eq!(
        world.room().numbers().last(),
        Some(&200),
        "from the last time, at once"
    );
    world.run(SECOND);
    world.check_room();
    let bytes = world.page_bytes;
    println!(
        "a room up to date: {bytes:?} bytes, {} batches",
        batches(&world)
    );
    assert_eq!(asked(&mut world), (1, 0, 0));
    assert_eq!(world.jobs - jobs, 0, "nothing is written while it's open");
    world.show(View::Home);
    world.run(MINUTE);
    println!("closing it: {} jobs of the storage", world.jobs - jobs);
}

/// Older posts come one page after the other, and none of them waits for the one before longer than its answer takes.
#[test]
fn who_scrolls_up_gets_page_after_page_until_the_beginning() {
    let mut world = with_a_room(&[200]);
    world.show_room(ROOM);
    world.run(SECOND);
    world.forget_the_past();
    let begun = world.now();
    let mut pages = 0;
    while let Some(gap) = world.room().gap() {
        world.on_room(OnRoom::Older(gap));
        world.settle();
        world.run(200);
        pages += 1;
        assert!(pages < 10, "it never ends");
    }
    assert_eq!(world.room().numbers()[0], 1);
    world.check_room();
    let (watches, readings, more) = asked(&mut world);
    assert_eq!((watches, readings + more), (0, pages));
    assert!(
        world.now() - begun <= SECOND,
        "nobody waits between two pages"
    );
}

#[test]
fn a_hundred_posts_in_ten_seconds_are_at_most_eleven_batches_and_only_the_large_ones_are_read() {
    let mut world = with_a_room(&[230]);
    world.show_room(ROOM);
    world.run(5 * SECOND);
    world.forget_the_past();
    for _ in 0..100 {
        world.talk(0, ROOM, 1);
        world.run(100);
    }
    world.run(SECOND);
    world.check_room();
    let batches = batches(&world);
    let (watches, readings, more) = asked(&mut world);
    println!("a hundred posts: {batches} batches, {readings} readings, {more} more calls");
    assert!((5..=11).contains(&batches), "{batches}");
    // Every 23rd is too large for a notice, and is read by itself.
    assert_eq!((watches, readings + more), (0, 4));
    // One that comes alone is there at once.
    world.run(5 * SECOND);
    world.talk(0, ROOM, 1);
    world.run(100);
    world.check_room();
}

/// The room was read at one computer, and another one that has less of it took over before the first had heard it.
#[test]
fn a_computer_that_had_less_than_was_read_hears_it_again_when_it_has_all() {
    let mut world = with_a_room(&[60, 55]);
    world.show_room(ROOM);
    world.run(SECOND);
    world.vanish(0, 0);
    world.run(42 * SECOND);
    world.on_room(OnRoom::Read(60));
    world.run(SECOND);
    assert_eq!(world.truth.read[ROOM], 55, "it takes no more than it has");
    world.talk(1, ROOM, 5);
    world.run(5 * SECOND);
    assert_eq!(world.truth.read[ROOM], 60);
    // And one more post is a new one, although the list has said "1" before.
    world.talk(1, ROOM, 1);
    world.show(View::Rooms);
    world.run(SECOND);
    world.come_back(0);
    world.change_truth(Truth::rooms_come_together);
    world.run(MINUTE);
    world.check_room_list();
    let marks = world.truth.asked.done.iter();
    let marks = marks.filter(|(_, what, _)| *what == "rooms.mark_read");
    assert_eq!(marks.count(), 2);
}

#[test]
fn the_list_names_the_person_until_they_have_read_and_the_computer_hears_it_once() {
    let mut world = with_a_room(&[12]);
    let home = |world: &World| {
        world
            .screens
            .home
            .facts
            .clone()
            .expect("it's there")
            .rooms_name_you
    };
    world.show(View::Rooms);
    world.settle();
    world.check_room_list();
    assert!(home(&world), "the posts 5 and 10 name them");
    world.show_room(ROOM);
    world.run(SECOND);
    world.break_session(0, 0);
    world.vanish(0, 0);
    // It can't hear it yet, and the page needn't wait for that.
    world.on_room(OnRoom::Read(9));
    world.settle();
    world.show(View::Rooms);
    world.settle();
    let numbers = |world: &World| match &world.screens.room_list.rows[0].room {
        RoomEntry::Room(room) => (room.unread, room.names_you),
        RoomEntry::Making(_) => panic!("it's there"),
    };
    assert_eq!(numbers(&world), (count(2), count(1)), "10 and 12 are left");
    assert!(home(&world));
    world.show_room(ROOM);
    world.on_room(OnRoom::Read(12));
    // The same once more is nothing new.
    world.on_room(OnRoom::Read(12));
    world.on_room(OnRoom::Read(9));
    world.settle();
    assert!(!home(&world), "the dot goes at once");
    world.come_back(0);
    world.run(2 * MINUTE);
    let read = world
        .truth
        .asked
        .done
        .iter()
        .filter(|(_, what, _)| *what == "rooms.mark_read");
    let through: Vec<_> = read
        .map(|(_, _, params)| params["throughSeq"].clone())
        .collect();
    assert_eq!(
        through,
        [12],
        "the later one has taken the place of the earlier one"
    );
    world.show(View::Rooms);
    world.run(SECOND);
    world.check_room_list();
    assert!(
        world
            .screens
            .app
            .as_ref()
            .expect("the first page")
            .done
            .is_empty()
    );
}

/// From the tap on it stands in the room, and it's never there twice, nor gone, whatever comes first: its receipt or the
/// room itself.
#[test]
fn a_post_stands_in_its_room_from_the_tap_on_and_once() {
    for manner in [
        None,
        Some(Manner::Slow(5 * SECOND)),
        Some(Manner::Late(5 * SECOND)),
        Some(Manner::LosesTheAnswer),
    ] {
        let mut world = with_a_room(&[8]);
        world.show_room(ROOM);
        world.run(SECOND);
        if let Some(manner) = manner {
            world.manners.insert(0, manner);
        }
        let id = world.post(0, ROOM);
        let key = RowKey::Sent(format!("{id:016x}").into());
        world.settle();
        for step in 0..90 {
            if step == 45 {
                // Let answers through again after checking the row with the answer delayed or lost.
                world.manners.clear();
            }
            let rows = &world.room().rows.rows;
            let place = rows
                .iter()
                .position(|line| phone_core::Keyed::key(line) == &key);
            assert_eq!(place, Some(rows.len() - 1), "{manner:?} after {step} steps");
            world.run(SECOND);
        }
        world.check_room();
        assert_eq!(world.room().waiting(), 0, "{manner:?}: the room has it");
        assert_eq!(
            world.screens.rooms.posts,
            [],
            "{manner:?}: and the outbox doesn't"
        );
    }
}

#[test]
fn a_shared_room_settles_a_post_when_the_sending_computer_disappears() {
    use phone_core::chat_outbox::{Found, Kept, MessageId, Now, Outbox, Record};

    let mut world = with_a_room(&[8, 8]);
    world.show_room(ROOM);
    world.run(SECOND);
    assert_eq!(
        world.room().facts().computer.as_ref().unwrap().as_str(),
        key_of(0)
    );

    world.manners.insert(0, Manner::LosesTheAnswer);
    let id = format!("{:016x}", world.post(0, ROOM));
    let key = RowKey::Sent(id.as_str().into());
    let restored = |world: &World| {
        let store = phone_store::open(phone_store::Opening {
            folder: world.folder.path(),
            app_version: "1.0",
            fresh_cache: false,
        })
        .unwrap()
        .sent;
        crate::entrance::unlock(&store);
        let kept = store
            .outbox()
            .unwrap()
            .into_iter()
            .map(|message| Kept {
                id: MessageId::new(message.id),
                record: Record::new(message.record),
            })
            .collect();
        let now = Now {
            steady: world.now(),
            real: world.real(),
        };
        Outbox::start(Found { kept, follow: true }, now).0
    };
    let only_committed = |world: &World| {
        let matching: Vec<_> = world
            .room()
            .rows
            .rows
            .iter()
            .filter(|row| phone_core::Keyed::key(*row) == &key)
            .collect();
        matches!(matching.as_slice(), [RoomPageRow::There { .. }])
    };
    // Let the call reach the computer, but break the session before the answer or the watch can bring the post back.
    world.run(world.delay);
    assert_eq!(world.truth.asked.count("rooms.post", "sendId", &id), 1);
    assert_eq!(world.room().waiting(), 1);
    world.vanish(0, 0);
    world.change_truth(Truth::rooms_come_together);
    world.run(MINUTE);

    assert_eq!(
        world.room().facts().computer.as_ref().unwrap().as_str(),
        key_of(1)
    );
    assert!(only_committed(&world));
    assert!(
        world.screens.rooms.posts.is_empty(),
        "the outbox has let go of the post"
    );

    // The first computer never gave a receipt. The room's copy must settle the record before the app can retry it.
    world.end_core();
    let outbox = restored(&world);
    assert!(outbox.all_messages().is_empty());
    // Only the settled id is kept to prevent reuse; the post itself is no longer in storage.
    assert_eq!(outbox.settled_ids(), [MessageId::new(id.as_str())]);
    world.go_front_unopened();
    world.open();
    world.show_room(ROOM);
    world.run(MINUTE);
    assert_eq!(
        world.room().facts().computer.as_ref().unwrap().as_str(),
        key_of(1)
    );
    assert!(only_committed(&world));
    assert!(world.screens.rooms.posts.is_empty());

    world.manners.clear();
    world.come_back(0);
    world.run(MINUTE);
    assert_eq!(world.truth.asked.count("rooms.post", "sendId", &id), 1);
}

#[test]
fn a_refused_post_stays_in_its_room_until_the_person_ends_it() {
    let mut world = with_a_room(&[8]);
    world.talk(0, STRICT_ROOM, 3);
    world.show_room(STRICT_ROOM);
    world.run(SECOND);
    let id = world.post(0, STRICT_ROOM);
    world.run(MINUTE);
    assert_eq!(world.room().waiting(), 1);
    let post = world
        .room()
        .rows
        .rows
        .iter()
        .find_map(|row| match row {
            RoomPageRow::Waits { post, .. } => Some(post),
            RoomPageRow::There { .. } => None,
        })
        .unwrap();
    assert_eq!(
        post.standing.stands,
        phone_feature::causes::outbox::MessageLook::Stopped
    );
    assert_eq!(post.standing.code.as_deref(), Some("rate_limited"));
    let reason = post.standing.says.as_ref().unwrap();
    assert!(sentences::text(&reason.title).starts_with("Didn’t reach "));
    assert!(
        post.standing
            .buttons
            .iter()
            .any(|(command, _)| *command == phone_core::chat_outbox::Command::Delete)
    );
    world.does_with_a_post(
        phone_core::chat_outbox::MessageId::new(format!("{id:016x}")),
        OnMessage::Delete,
    );
    world.run(MINUTE);
    assert_eq!(world.room().waiting(), 0);
    world.check_room();
}

#[test]
fn an_agreement_is_under_way_until_the_room_has_it_and_goes_back_after_a_refusal() {
    let mut world = with_a_room(&[8]);
    world.show_room(ROOM);
    world.run(SECOND);
    let state = |world: &World| {
        let rows = world.room().rows.rows.iter();
        let mut its = rows.filter_map(|line| match line {
            RoomPageRow::There { row, agreement } if row.seq == Some(7) => Some(*agreement),
            _ => None,
        });
        its.next().expect("it's there")
    };
    world.manners.insert(0, Manner::Refuses("terminal"));
    let refused = world.agree(7);
    world.settle();
    assert_eq!(state(&world), OwnAgreement::UnderWay);
    world.run(SECOND);
    assert_eq!(state(&world), OwnAgreement::None);
    assert!(matches!(
        world.screens.ends[&refused],
        phone_core::End::Refused(_)
    ));
    // The answer gets lost, and the same tap goes once more under its own id.
    world.manners.insert(0, Manner::LosesTheAnswer);
    world.agree(7);
    world.run(25 * SECOND);
    world.manners.clear();
    world.run(MINUTE);
    assert_eq!(state(&world), OwnAgreement::Stands);
    world.check_room();
    let done = world
        .truth
        .said
        .values()
        .filter(|own| matches!(own, Own::Agrees { .. }));
    assert_eq!(done.count(), 1);
}

/// Until forty seconds have gone by the page only says that its computer is silent. When that one is back before, nothing
/// has happened.
#[test]
fn another_computer_takes_over_after_forty_seconds_and_no_row_goes() {
    let mut world = with_a_room(&[60, 55]);
    world.show_room(ROOM);
    world.run(SECOND);
    let on = |world: &World| {
        world
            .room()
            .facts()
            .computer
            .clone()
            .expect("somebody has it")
    };
    assert_eq!(on(&world).as_str(), key_of(0));
    let before = world.room().numbers();
    world.vanish(0, 0);
    world.run(30 * SECOND);
    assert_eq!(on(&world).as_str(), key_of(0));
    assert!(matches!(
        world.room().facts().reach,
        Some(Reach::Silent { .. })
    ));
    world.come_back(0);
    world.run(MINUTE);
    assert_eq!(on(&world).as_str(), key_of(0));
    world.check_room();
    assert_eq!(world.room().numbers(), before);
    world.forget_the_past();

    world.vanish(0, 0);
    world.run(42 * SECOND);
    assert_eq!(on(&world).as_str(), key_of(1));
    // It lags behind, and what the first one had stays.
    assert_eq!(world.room().numbers(), before);
    assert_eq!(world.room().facts().reach, Some(Reach::Answering));
    world.talk(1, ROOM, 10);
    world.run(2 * SECOND);
    world.check_room();
    assert_eq!(world.room().numbers().last(), Some(&65));
    // The first one is back, and the page stays where it is.
    world.come_back(0);
    world.run(MINUTE);
    assert_eq!(on(&world).as_str(), key_of(1));
    assert_eq!(world.room().numbers()[..before.len()], before);
}

#[test]
fn a_room_goes_on_at_another_computer_when_its_own_is_unpaired() {
    let mut world = with_a_room(&[60, 60]);
    world.show_room(ROOM);
    world.run(SECOND);
    let before = world.room().numbers();
    let on = world
        .room()
        .facts()
        .computer
        .clone()
        .expect("somebody has it");
    let gone = (0..2)
        .find(|at| key_of(*at) == on.as_str())
        .expect("one of ours");
    world.join(crate::world::member_of([1 - gone]));
    world.settle();
    assert_eq!(world.room().numbers(), before);
    world.run(MINUTE);
    world.check_room();
    // With the last one everything of the room goes, from the disk as well.
    world.join(crate::world::member_of([]));
    world.run(MINUTE);
    assert_eq!(world.room().facts(), &RoomPageFacts::default());
    assert!(world.room().rows.rows.is_empty());
}

/// The computer goes before it has heard how far was read, and is paired once more.
#[test]
fn what_was_read_at_a_computer_that_is_unpaired_is_unread_again() {
    let mut world = with_a_room(&[8]);
    world.show_room(ROOM);
    world.run(SECOND);
    world.vanish(0, 0);
    world.on_room(OnRoom::Read(8));
    world.run(SECOND);
    world.join(crate::world::member_of([]));
    world.run(SECOND);
    world.come_back(0);
    world.join(crate::world::member_of([0]));
    world.show(View::Rooms);
    world.run(MINUTE);
    world.check_room_list();
    world.show_room(ROOM);
    world.run(SECOND);
    world.on_room(OnRoom::Read(8));
    world.run(SECOND);
    assert_eq!(world.truth.read[ROOM], 8);
}

/// Only what stood together at the end of the room was kept, and that was a single post.
#[test]
fn a_room_that_was_left_before_its_first_page_came_is_filled_the_next_time() {
    let mut world = with_a_room(&[60]);
    world.behave(0, Service::Room, Conduct::Slow(MINUTE));
    world.show_room(ROOM);
    world.run(SECOND);
    world.talk(0, ROOM, 1);
    world.run(2 * SECOND);
    assert_eq!(world.room().numbers(), [61]);
    world.show(View::Home);
    world.run(MINUTE);
    world.is_good_at(0, Service::Room);
    world.show_room(ROOM);
    world.settle();
    assert_eq!(world.room().numbers(), [61]);
    world.run(SECOND);
    world.check_room();
    assert!(world.room().whole() > 30);
}

/// Each post that names the person has an alert of its own. Another computer with the same room can have sent it.
#[test]
fn a_room_that_was_read_takes_its_alerts_away_and_those_that_come_too_late() {
    let mut world = with_a_room(&[8, 8]);
    world.may_alert();
    world.run(SECOND);
    let post = |seq| About::Post(ROOM.into(), seq);
    let old = [(0, 6), (1, 7), (0, 8)].map(|(at, seq)| world.alert(at, post(seq)).unwrap());
    let other = world.alert(0, About::Post("another".into(), 2)).unwrap();
    world.go_back();
    world.run(SECOND);
    world.go_front();
    world.show_room(ROOM);
    world.run(SECOND);
    assert_eq!(world.tags_on_screen().len(), 4, "seeing isn't reading");
    world.on_room(OnRoom::Read(7));
    world.run(SECOND);
    let mut left = vec![old[2].clone(), other.clone()];
    left.sort();
    assert_eq!(world.tags_on_screen(), left);
    // One that has come while the app is in front goes, too.
    world.talk(0, ROOM, 1);
    world.talk(1, ROOM, 1);
    world.run(SECOND);
    world.alert(1, post(9)).unwrap();
    world.on_room(OnRoom::Read(9));
    world.run(SECOND);
    assert_eq!(world.tags_on_screen(), [other.as_str()]);
    // Google brings one late.
    assert_eq!(world.alert(0, post(5)), None);
    assert_eq!(world.tags_on_screen(), [other.as_str()]);
    world.go_back();
    world.run(SECOND);
    world.go_front();
    world.run(SECOND);
    assert_eq!(world.tags_on_screen(), [other]);
}

#[test]
fn a_room_list_can_suppress_a_read_mention_but_not_one_beyond_its_head() {
    let mut world = with_a_room(&[8]);
    world.may_alert();
    world.change_truth(|truth| {
        truth.read.insert(ROOM.into(), 8);
    });
    world.comes_to_rest();
    assert_eq!(world.alert(0, About::Post(ROOM.into(), 8)), None);
    assert!(world.alert(0, About::Post(ROOM.into(), 9)).is_some());
}

#[test]
fn a_room_that_cant_be_watched_is_read_twice_a_minute() {
    let mut world = with_a_room(&[60]);
    world.behave(0, Service::Room, Conduct::EndsWatches(0, WatchEnd::NotNow));
    world.show_room(ROOM);
    world.run(SECOND);
    world.check_room();
    world.talk(0, ROOM, 120);
    world.run(31 * SECOND);
    world.check_room();
    world.is_good_at(0, Service::Room);
    world.run(10 * MINUTE);
    world.forget_the_past();
    world.talk(0, ROOM, 1);
    world.run(SECOND);
    world.check_room();
}

#[test]
fn what_nobody_can_read_is_read_again_and_said_after_ten_seconds() {
    let mut world = with_a_room(&[60]);
    world.behave(0, Service::Room, Conduct::GarbledAnswers);
    world.show_room(ROOM);
    world.run(5 * SECOND);
    assert_eq!(world.room().facts().trouble, None);
    world.run(10 * SECOND);
    assert_eq!(world.room().facts().trouble, Some(BoardTrouble::CantBeRead));
    world.is_good_at(0, Service::Room);
    world.run(30 * SECOND);
    world.check_room();
    // A notice that can't be read is made up for by a reading.
    world.behave(0, Service::Room, Conduct::GarbledNotices);
    world.talk(0, ROOM, 1);
    world.run(200);
    world.is_good_at(0, Service::Room);
    world.run(5 * SECOND);
    world.check_room();
}

/// A room that was left goes on for a moment, so going back and forth costs nothing.
#[test]
fn who_comes_back_within_fifteen_seconds_finds_the_room_as_it_was() {
    let mut world = with_a_room(&[60]);
    world.show_room(ROOM);
    world.run(SECOND);
    world.forget_the_past();
    let rows = world.room().rows.rows.clone();
    world.show(View::Home);
    world.run(14 * SECOND);
    world.show_room(ROOM);
    world.settle();
    assert_eq!(world.room().rows.rows, rows);
    world.run(MINUTE);
    assert_eq!(asked(&mut world), (0, 0, 0));
    world.show(View::Home);
    world.run(15 * SECOND);
    assert!(
        world.computers[0]
            .watches
            .values()
            .all(|its| *its != Service::Room)
    );
}

#[test]
fn ten_rooms_are_kept_and_a_new_start_shows_them_without_any_computer() {
    let mut world = with_a_room(&[60]);
    let name = |number: usize| format!("many_{number:02}");
    world.change_truth(|truth| {
        for number in 0..12 {
            truth.rooms.insert((0, name(number)), 60);
        }
    });
    for number in 0..12 {
        world.show_room(&name(number));
        world.run(2 * SECOND);
    }
    // The last one is still open when the app leaves the front.
    world.go_back();
    world.settle();
    world.end_core();
    world.vanish(0, 0);
    world.go_front_unopened();
    world.open();
    for number in 0..12 {
        world.show_room(&name(number));
        world.settle();
        let is_there = !world.room().rows.rows.is_empty();
        assert_eq!(is_there, number >= 2, "{number}");
    }
}

/// Far more has come than anybody reads. The page begins anew at the newest posts and says that something is between.
#[test]
fn a_room_that_has_gone_far_ahead_begins_at_its_end() {
    let mut world = with_a_room(&[60]);
    world.show_room(ROOM);
    world.run(SECOND);
    world.show(View::Home);
    world.run(MINUTE);
    world.talk(0, ROOM, 1_000);
    world.run(MINUTE);
    world.forget_the_past();
    world.show_room(ROOM);
    world.run(SECOND);
    world.check_room();
    assert!(world.room().gap().is_some());
    let (watches, readings, more) = asked(&mut world);
    assert!(
        (watches, readings + more) <= (1, 2),
        "{watches} {readings} {more}"
    );
    // The way to a post that isn't here leads there once it has come.
    world.on_room(OnRoom::GoTo(500));
    world.settle();
    let goal = |world: &World| world.room().facts().goal.clone().expect("somebody tapped");
    assert_eq!(goal(&world).way, Way::Coming);
    world.run(SECOND);
    let goal = goal(&world);
    assert_eq!((goal.number, goal.way), (1, Way::Here(RowKey::Event(500))));
}

#[test]
fn the_room_waits_for_a_future_post_until_the_person_moves_or_leaves() {
    let mut world = with_a_room(&[8]);
    world.show_room(ROOM);
    world.run(SECOND);
    let way = |world: &World| {
        world
            .room()
            .facts()
            .goal
            .as_ref()
            .map(|goal| goal.way.clone())
    };

    world.on_room(OnRoom::GoTo(9));
    world.settle();
    assert_eq!(way(&world), Some(Way::Coming));
    world.on_room(OnRoom::Read(8));
    near(&mut world, &[8]);
    world.talk(0, ROOM, 1);
    world.run(SECOND);
    assert_eq!(way(&world), Some(Way::Here(RowKey::Event(9))));

    world.on_room(OnRoom::GoTo(10));
    world.settle();
    assert_eq!(way(&world), Some(Way::Coming));
    world.on_room(OnRoom::Moved);
    world.talk(0, ROOM, 1);
    world.run(SECOND);
    assert_eq!(way(&world), None);
    world.on_room(OnRoom::GoTo(10));
    world.settle();
    assert_eq!(way(&world), Some(Way::Here(RowKey::Event(10))));

    world.on_room(OnRoom::GoTo(11));
    world.settle();
    assert_eq!(way(&world), Some(Way::Coming));
    world.show(View::Home);
    world.talk(0, ROOM, 1);
    world.show_room(ROOM);
    world.run(SECOND);
    assert_eq!(way(&world), None);
    world.on_room(OnRoom::GoTo(11));
    world.settle();
    assert_eq!(way(&world), Some(Way::Gone));
}
