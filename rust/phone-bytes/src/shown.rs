//! A few values that cross in another form than the core has them in, because Kotlin has no place for theirs.
//!
//! Which members cross in such a form stands in `CROSS_AS` of `phone-mirror`.

use phone_core::Zeroizing;
use phone_core::phone_question::NoPhoto;

/// Whether more photos can stand beside a field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanAdd {
    /// So many more.
    More(u64),
    /// None, for this reason.
    No(NoPhoto),
}

pub(crate) fn can_add(from: &Result<usize, NoPhoto>) -> CanAdd {
    match from {
        Ok(count) => CanAdd::More(*count as u64),
        Err(why) => CanAdd::No(*why),
    }
}

/// The kind that a project had when its computer last said it.
#[derive(Clone, Debug, PartialEq)]
pub enum LastKind {
    /// It had none.
    NoKind,
    /// This one.
    Is(phone_project::Kind),
}

pub(crate) fn last_kind(last: &Option<Option<phone_project::Kind>>) -> Option<LastKind> {
    let kind = last.as_ref()?;
    Some(kind.clone().map_or(LastKind::NoKind, LastKind::Is))
}

/// A computer that doesn't have a saved key yet, because CortexKit there is too old.
#[derive(Clone, Debug, PartialEq)]
pub enum WaitingOn {
    /// One that isn't paired with this phone.
    NotPaired,
    /// This one.
    Computer(phone_secrets::At),
}

pub(crate) fn waiting_on(computers: &[Option<phone_secrets::At>]) -> Vec<WaitingOn> {
    let waits = |its: &Option<_>| {
        its.clone()
            .map_or(WaitingOn::NotPaired, WaitingOn::Computer)
    };
    computers.iter().map(waits).collect()
}

/// What the person has typed into a sealed field, whole, in UTF-8. Whoever has made the bytes wipes them once the command is given.
pub struct TypedSecret(pub Zeroizing<Vec<u8>>);

/// Without a word of it, not even its length.
impl std::fmt::Debug for TypedSecret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TypedSecret(..)")
    }
}

/// The bytes move and aren't copied, so nothing of them stays here.
pub(crate) fn typed(TypedSecret(mut bytes): TypedSecret) -> phone_feature::Typed {
    #[cfg(feature = "examples")]
    crate::examples::remember(&bytes);
    phone_feature::Typed::new(std::mem::take(&mut *bytes))
}

/// Bytes of which nothing may stay in memory: a whole file, or what a passkey has given. Whoever is done with them wipes them.
#[derive(Clone, PartialEq, Eq)]
pub struct WipedBytes(pub Zeroizing<Vec<u8>>);

/// Not even how many there are.
impl std::fmt::Debug for WipedBytes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("WipedBytes(..)")
    }
}

pub(crate) fn wiped(from: &phone_feature::WipedBytes) -> WipedBytes {
    WipedBytes(Zeroizing::new(from.bytes().to_vec()))
}

/// The bytes move and aren't copied.
pub(crate) fn to_be_wiped(WipedBytes(mut bytes): WipedBytes) -> phone_feature::WipedBytes {
    phone_feature::WipedBytes::new(std::mem::take(&mut *bytes))
}

/// The form of a hire, to be given to Android's saved state as it is. It holds the person's words.
#[derive(Clone, PartialEq, Eq)]
pub struct SavedForm(pub Zeroizing<Vec<u8>>);

/// Without the content.
impl std::fmt::Debug for SavedForm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SavedForm(..)")
    }
}

pub(crate) fn saved_form(from: &phone_hiring::Saved) -> SavedForm {
    SavedForm(Zeroizing::new(from.bytes().to_vec()))
}

/// The bytes move and aren't copied.
pub(crate) fn form_again(SavedForm(mut bytes): SavedForm) -> phone_hiring::Saved {
    phone_hiring::Saved::new(std::mem::take(&mut *bytes))
}

/// The 24 recovery words in their order, in UTF-8, with one space between two of them. They're bytes and no texts, because a text can't be
/// wiped. **Whoever has drawn them wipes them when their page goes.**
#[derive(Clone, PartialEq, Eq)]
pub struct RecoveryWords(pub Zeroizing<Vec<u8>>);

/// None of the words.
impl std::fmt::Debug for RecoveryWords {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("RecoveryWords(..)")
    }
}

pub(crate) fn recovery_words(from: &phone_recovery::Words) -> RecoveryWords {
    let size = from.list().map(|word| word.len() + 1).sum();
    // In one piece from the beginning, because one that grows leaves its old self in memory.
    let mut all = Zeroizing::new(Vec::with_capacity(size));
    for word in from.list() {
        if !all.is_empty() {
            all.push(b' ');
        }
        all.extend_from_slice(word.as_bytes());
    }
    RecoveryWords(all)
}

// The bytes have no place for a list of lists, so these name what is in the outer one.

/// A row of a table on a card of the chat.
#[derive(Clone, Debug, PartialEq)]
pub struct CardRow {
    /// As many as the table has columns.
    pub cells: Vec<CardCell>,
}

/// A cell of such a row.
#[derive(Clone, Debug, PartialEq)]
pub struct CardCell {
    /// What stands in it, one behind the other.
    pub pieces: Vec<phone_display::Piece>,
}

pub(crate) fn card_rows(from: &[Vec<Vec<phone_display::Piece>>]) -> Vec<CardRow> {
    let cell = |pieces: &Vec<_>| CardCell {
        pieces: pieces.clone(),
    };
    let row = |cells: &Vec<Vec<_>>| CardRow {
        cells: cells.iter().map(cell).collect(),
    };
    from.iter().map(row).collect()
}

/// The colors of one line of code.
#[derive(Clone, Debug, PartialEq)]
pub struct LineColors {
    /// What lies over it. The places are those in the line.
    pub styles: Vec<phone_words::Styled>,
}

pub(crate) fn line_colors(from: &[Vec<phone_words::Styled>]) -> Vec<LineColors> {
    let line = |styles: &Vec<_>| LineColors {
        styles: styles.clone(),
    };
    from.iter().map(line).collect()
}
/// A place in a list that may have no app sentence. A row is retained even when its sentence isn't there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApprovalSentenceSlot {
    /// What an approval says at this place, when it has something to say.
    pub sentence: Option<sentences::Sentence>,
}

pub(crate) fn approval_sentence_slots(
    sentences: &[Option<sentences::Sentence>],
) -> Vec<ApprovalSentenceSlot> {
    sentences
        .iter()
        .map(|sentence| ApprovalSentenceSlot {
            sentence: sentence.clone(),
        })
        .collect()
}

/// A card's wording, only when all the card sentences on this view can be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApprovalCard {
    /// What language a screen reader should use for the card's sentences.
    pub language: &'static str,
    /// The wording by its path in the card, in path order.
    pub lines: Vec<ApprovalCardLine>,
}

/// A displayed text and the place it came from in the card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApprovalCardLine {
    /// Matches `At::Card` on the page or glance.
    pub path: String,
    /// How to draw this text without asking the card again.
    pub wording: CardWording,
}

/// The two voices an approval's displayed card text can have.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CardWording {
    /// The app's paragraphs in the person's language.
    Ours {
        /// Keep sentence pieces typed so names and values are still formatted by the screen.
        paragraphs: phone_causes::filed::Paragraphs,
    },
    /// The card's own words, with no known language.
    AsWritten,
}

pub(crate) fn approval_card(from: &Option<approval_words::CardSays>) -> Option<ApprovalCard> {
    let card = from.as_ref()?;
    Some(ApprovalCard {
        language: card.language.tag(),
        lines: card
            .all()
            .map(|(path, text)| ApprovalCardLine {
                path: path.into(),
                wording: phone_causes::filed::paragraphs(text)
                    .map_or(CardWording::AsWritten, |paragraphs| CardWording::Ours {
                        paragraphs,
                    }),
            })
            .collect(),
    })
}
