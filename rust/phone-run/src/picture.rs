//! The finished picture: flat lists with places, and the few questions about it that a screen asks while a finger moves it.

use std::{collections::HashMap, sync::Arc};

use phone_causes::Reasons;
use phone_details::OwnWords;

use crate::{
    answer::Step,
    layout::Layout,
    places::{Places, Point, Rect},
    rows::Card,
    tiles::{Seen, Tiles},
};

/// The picture of a run. It never changes: a new answer makes a new one.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    /// The cards in the order in which they are read out: row by row, and each from left to right.
    pub cards: Vec<Card>,
    /// The lines between them. They are drawn below the cards.
    pub lines: Vec<Line>,
    /// The grounds on which some of them stand. They are drawn below the lines.
    pub grounds: Vec<Ground>,
    /// How wide it is.
    pub width: f32,
    /// How high it is.
    pub height: f32,
    /// Where a page opens that hasn't shown this run yet.
    pub opens: Opens,
    /// What stands where.
    pub tiles: Tiles,
    /// The middle of each card that runs or waits for an answer, from the top. **"What's running" is offered as long as there's one and
    /// none of them is in sight at a size at which its words are drawn,** which is from a third on. A tap on it leads where
    /// [`opens`](Self::opens) says.
    pub whats_running: Vec<Point>,
    by_id: HashMap<Arc<str>, u32>,
    causes: Vec<(usize, Reasons)>,
}

/// Where a page opens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Opens {
    /// At this card, the topmost one that runs or waits for an answer. "What's running" leads there, too.
    Card {
        /// Its place in the list of the cards.
        card: u32,
    },
    /// At the top, because nothing runs, with this place from left to right in the middle.
    Top {
        /// The middle of the first row.
        middle: f32,
    },
}

/// A line from a step to one that needed it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    /// The card from which it leads.
    pub from: u32,
    /// The card to which it leads.
    pub to: u32,
    /// The four points of a cubic curve.
    pub points: [Point; 4],
    /// It's drawn dashed: the steps wait for each other in a circle, and here it was cut. No computer sends that.
    pub is_dashed: bool,
}

impl Line {
    /// A rectangle that it never leaves, with room for its width.
    pub fn bounds(&self) -> Rect {
        let [from, _, _, to] = self.points;
        let [_, leaves, arrives, _] = self.points;
        let left = from.x.min(to.x) - 1.0;
        let top = from.y.min(arrives.y) - 1.0;
        Rect {
            left,
            top,
            width: from.x.max(to.x) + 1.0 - left,
            height: leaves.y.max(to.y) + 1.0 - top,
        }
    }
}

/// The common ground of the steps of one round or one slice.
#[derive(Clone, Debug, PartialEq)]
pub struct Ground {
    /// Its name, that of the round or the slice.
    pub name: OwnWords,
    /// Where it is.
    pub place: Rect,
}

impl Picture {
    pub(crate) fn of(steps: &[Step], text: u16) -> Self {
        let layout = Layout::of(steps);
        let places = Places::of(&layout, text);
        let read: Vec<usize> = layout.rows.iter().flatten().copied().collect();
        let mut card_of = vec![0_u32; steps.len()];
        for (card, step) in read.iter().enumerate() {
            card_of[*step] = crate::number(card);
        }
        let mut cards: Vec<Card> = (read.iter())
            .map(|index| {
                let step = &steps[*index];
                Card {
                    id: step.id.clone(),
                    kind: step.kind.clone(),
                    name: step.name.clone(),
                    model: step.model.clone(),
                    effort: step.effort.clone(),
                    state: step.state,
                    time: step.time,
                    paused_reason: step.paused_reason.clone(),
                    failure: step.failure.clone(),
                    cause: None,
                    detail: step.detail.clone(),
                    opens: step.opens.clone(),
                    after: Vec::new(),
                    ground: None,
                    place: places.card(layout.spots[*index]),
                }
            })
            .collect();
        for edge in &layout.edges {
            cards[card_of[edge.child] as usize]
                .after
                .push(card_of[edge.parent]);
        }
        for (ground, region) in layout.regions.iter().enumerate() {
            for member in &region.members {
                cards[card_of[*member] as usize].ground = Some(crate::number(ground));
            }
        }
        let line = |is_dashed| {
            let (spots, places, card_of) = (&layout.spots, &places, &card_of);
            move |edge: &crate::layout::Edge| Line {
                from: card_of[edge.parent],
                to: card_of[edge.child],
                points: places.line(spots[edge.parent], spots[edge.child]),
                is_dashed,
            }
        };
        let lines: Vec<Line> = (layout.edges.iter().map(line(false)))
            .chain(layout.cut_edges.iter().map(line(true)))
            .collect();
        let grounds: Vec<Ground> = (layout.regions.iter())
            .map(|region| Ground {
                name: steps[region.header].name.clone(),
                place: places.ground(region),
            })
            .collect();
        let busy: Vec<u32> = (0..)
            .zip(&cards)
            .filter(|(_, card)| card.state.is_busy())
            .map(|(at, _)| at)
            .collect();
        Self {
            // The cards are in rows from the top, so the first one is the topmost.
            opens: busy.first().map_or_else(
                || Opens::Top {
                    middle: places.middle(layout.top_middle),
                },
                |first| Opens::Card { card: *first },
            ),
            tiles: Tiles::of(&cards, &lines, &grounds),
            by_id: (0..)
                .zip(&cards)
                .map(|(at, card)| (card.id.clone(), at))
                .collect(),
            causes: read
                .iter()
                .enumerate()
                .filter_map(|(card, step)| {
                    let step = &steps[*step];
                    (step.state == crate::State::Failed)
                        .then(|| Some((card, step.causes.clone()?)))
                        .flatten()
                })
                .collect(),
            whats_running: (busy.iter())
                .map(|at| cards[*at as usize].place.middle())
                .collect(),
            cards,
            lines,
            grounds,
            width: places.size.0,
            height: places.size.1,
        }
    }

    pub(crate) fn causes(&self) -> impl Iterator<Item = (usize, &Reasons)> {
        self.causes.iter().map(|(card, cause)| (*card, cause))
    }

    /// The card of a step, if the picture has it.
    pub fn card(&self, id: &str) -> Option<u32> {
        self.by_id.get(id).copied()
    }

    /// What is in this part of the picture. The parts of a picture cost what stands in them, and not what the whole one has.
    pub fn seen(&self, part: Rect) -> Seen {
        let mut seen = self.tiles.near(part);
        (seen.cards).retain(|at| self.cards[*at as usize].place.meets(&part));
        (seen.lines).retain(|at| self.lines[*at as usize].bounds().meets(&part));
        (seen.grounds).retain(|at| self.grounds[*at as usize].place.meets(&part));
        seen
    }

    /// From this size on, words are drawn on the cards. On smaller ones nobody could read them, and there each card has only the sign
    /// of its state.
    pub const WORDS_FROM: f32 = 1.0 / 3.0;

    /// Whether "What's running" is offered to somebody who sees this part of the picture at this size, where 1 is the size at which
    /// it's read: something runs or waits for an answer, and none of those cards is in sight with its words. In sight is a card whose
    /// middle is. When all cards are only signs, the way to what runs is offered although its sign may be there.
    pub fn offers_whats_running(&self, sees: Rect, scale: f32) -> bool {
        let is_read = |at: &Point| scale >= Self::WORDS_FROM && sees.has(*at);
        !self.whats_running.is_empty() && !self.whats_running.iter().any(is_read)
    }

    /// How far everything has moved for somebody who has seen `before` with this point in the middle of the screen.
    ///
    /// When this picture takes the place of the other one, the point in the middle has to become `middle` plus what comes out
    /// here. Then the step nearest to the middle stays exactly where it was. If it isn't in this picture, that's the next nearest
    /// one which is. The outcome isn't held at the edges of the picture, because that would move the step.
    pub fn moved_since(&self, before: &Self, middle: Point) -> Point {
        let both = before.cards.iter().filter_map(|old| {
            let new = &self.cards[self.card(&old.id)? as usize];
            Some((old.place, new.place))
        });
        // Between two cards at the same distance, such as two that are one over the other, the nearer middle decides.
        let distance = |place: &Rect| {
            let its = place.middle();
            let (x, y) = (its.x - middle.x, its.y - middle.y);
            (place.distance(middle), x * x + y * y)
        };
        let nearest = both.min_by(|(one, _), (other, _)| {
            let order = distance(one).partial_cmp(&distance(other));
            order.unwrap_or(std::cmp::Ordering::Equal)
        });
        nearest.map_or(Point::default(), |(old, new)| {
            let (old, new) = (old.middle(), new.middle());
            Point {
                x: new.x - old.x,
                y: new.y - old.y,
            }
        })
    }
}
