//! Where a picture stands, and how large it is there.

/// A place on the screens that shows a Fonso's picture. The list is closed: a new screen that needs another size gets a
/// line here and in [`Sizes`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Use {
    /// The dock. There is one picture in the size of the chosen Fonso, and Android makes the others smaller. So a dock that
    /// moves needs no other pictures. The board shows this same picture.
    Dock,
    /// The head of a question or an approval.
    Sheet,
    /// A row of a list, such as the bell.
    List,
    /// The large creature on the page of a call (250 dp on a screen; dp is Android's density-independent unit, so pixels are
    /// dp × the screen's density). It is wanted only while a page of a call is open, and a smaller finished picture of the
    /// same creature is shown until this one is drawn.
    ///
    /// What throwing files away means for a picture this large: while the call page is open, its want has
    /// [`Effort::Make`](crate::Effort::Make), so both the file the row shows and the wanted file in this size are in `needed`
    /// and survive every tidying and clearing, even past the 24 MB budget. Once the call page closes and no row with
    /// `Effort::Make` shows or wants it any more, it is no longer in `needed`: when the app next leaves the front and files
    /// are tidied, it is the FIRST unneeded file to go — before every small unneeded picture, however recently that one was
    /// used, and without waiting for the 14-day age or the 24 MB budget. At density 3 one file is 750 by 750 pixels, that is
    /// 8 + 4·750² = 2,250,008 bytes (about 2.25 MB, many times a row picture's size), and nobody needs it again soon after
    /// the call page closes. [`Event::Clear`](crate::Event::Clear) (the person wants the room back) also takes it once it is
    /// unneeded. Android may empty the cache folder at any time, which brings it back through `FileGone` like any other
    /// picture, drawn again a few times at most while the app is in the front.
    Call,
    /// The large creature at the top of the page on which the look of a new Fonso is picked. It's wanted only while that page is open, and
    /// its file goes as early as one for [`Call`](Self::Call).
    Look,
}

impl Use {
    /// All of them.
    pub const ALL: [Self; 5] = [Self::Dock, Self::Sheet, Self::List, Self::Call, Self::Look];
}

/// The length of an edge in pixels for each [`Use`], on the screen as it is now. The look of the app decides them, and
/// they come from there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sizes {
    /// For [`Use::Dock`]: the size of the chosen Fonso.
    pub dock: u32,
    /// For [`Use::Sheet`].
    pub sheet: u32,
    /// For [`Use::List`].
    pub list: u32,
    /// For [`Use::Call`]. In pixels, and larger than all the other sizes here: 250 dp (`250 × density` pixels).
    pub call: u32,
    /// For [`Use::Look`]: larger than all rows and smaller than the page of a call.
    pub look: u32,
}

impl Sizes {
    /// The pixels of this use.
    pub fn of(&self, place: Use) -> u32 {
        match place {
            Use::Dock => self.dock,
            Use::Sheet => self.sheet,
            Use::List => self.list,
            Use::Call => self.call,
            Use::Look => self.look,
        }
    }

    /// Whether `pixels` is a size that only the large pictures of one page have: that of a call, and that on which a look is picked.
    /// Both are larger than every row, so a file larger than all of those was made for such a page — also one drawn at a higher density
    /// before the sizes changed, whose pixel count is none of today's.
    pub(crate) fn is_of_one_page(&self, pixels: u32) -> bool {
        pixels > self.dock.max(self.sheet).max(self.list)
    }
}
