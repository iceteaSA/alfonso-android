//! Every span of time and every size in this crate.

use phone_merge::Millis;

const SECOND: Millis = 1_000;
const MINUTE: Millis = 60 * SECOND;
const HOUR: Millis = 60 * MINUTE;
const KIB: u64 = 1024;
const MIB: u64 = 1024 * KIB;

/// After this time the answer to a question about a link, a size or a small picture isn't needed any more.
pub(crate) const CALL: Millis = 20 * SECOND;

/// The same for a piece of a document. A megabyte takes its time.
pub(crate) const PIECE_CALL: Millis = 30 * SECOND;

/// The end of a call is always reported. This only keeps a page from loading for ever if the caller loses a report.
pub(crate) const REPORT: Millis = 10 * SECOND;

/// So many paths go into one question about files. The computer refuses more.
pub(crate) const PATHS: usize = 32;

/// So many artifacts are asked about at once at each computer. Each one is a call of its own.
pub(crate) const ARTIFACTS_AT_ONCE: usize = 4;

/// So many small pictures come at once from each computer.
pub(crate) const SMALL_AT_ONCE: usize = 2;

/// "It isn't there" holds so long. A Fonso can write the file a moment later.
pub(crate) const ASK_AGAIN: Millis = 5 * MINUTE;

/// A question that got no answer is asked again after this.
pub(crate) const AFTER_A_FAILURE: Millis = 30 * SECOND;

/// The largest document that is loaded at all.
pub(crate) const LARGEST: u64 = 64 * MIB;

/// The largest document that the app shows itself.
pub(crate) const SHOWN: u64 = 8 * MIB;

/// The largest video that plays while it loads.
pub(crate) const PLAYED: u64 = 256 * MIB;

/// So many times its size has to be free on the phone for a video that is larger than everything else that is loaded.
pub(crate) const FREE: u64 = 2;

/// The same as [`SHOWN`] for a picture.
pub(crate) const PICTURE: u64 = 32 * MIB;

/// A picture with more pixels than this fits into the memory of no cheap phone, however few bytes it has.
pub(crate) const PIXELS: u64 = 100_000_000;

/// Markdown is drawn as a whole, so all of it is in memory. A larger one is shown as text, piece by piece.
pub(crate) const MARKDOWN: u64 = 512 * KIB;

/// The first piece of a file, which comes together with its size. An older computer never gives more at once.
pub(crate) const FILE_PIECE: u64 = 32 * KIB;

/// So many pieces of a file are asked for at once at an older computer, because a single small one mostly waits for the way there and back.
pub(crate) const FILE_PIECES_AT_ONCE: usize = 3;

/// The largest piece of everything else.
pub(crate) const PIECE: u64 = MIB;

/// A piece isn't made smaller than this after a loss.
pub(crate) const LEAST_PIECE: u64 = 64 * KIB;

/// The next try after a lost piece, unless a new session comes before.
pub(crate) const NEXT_TRY: Millis = 2 * SECOND;

/// So long after the first loss without a further byte, the page says that the computer can't be reached.
pub(crate) const PATIENCE: Millis = 20 * SECOND;

/// So often a document that changes while it's read is read anew by itself.
pub(crate) const READ_ANEW: u32 = 1;

/// So often a page loads a document again whose file has vanished from the phone.
pub(crate) const VANISHED: u32 = 2;

/// The progress is told whenever so many hundredths have come. A page that is told each of two thousand pieces would do
/// little else.
pub(crate) const STEP: u64 = 2;

/// The longest side of a small picture, as the computer makes them.
pub(crate) const SMALL_SIDE: u32 = 1_024;

/// The most bytes of a small picture.
pub(crate) const SMALL_BYTES: usize = 8 * 1024 * 1024;

/// A picture that a computer can't make smaller comes as a whole into its place, if it has no more bytes than this.
pub(crate) const WHOLE_IN_ITS_PLACE: u64 = 2 * MIB;

/// All files together have at most so many bytes.
pub(crate) const FOLDER: u64 = 50 * MIB;

/// The moment at which a picture was shown last in a chat is only written down when it's so much later than the one on the
/// storage. Scrolling would be a write for each picture otherwise.
pub(crate) const NOTED: Millis = HOUR;

/// The most files of a page of the web.
pub(crate) const PAGE_FILES: usize = 64;

/// The most bytes of one of them.
pub(crate) const PAGE_FILE: u64 = 8 * MIB;

/// The most bytes of all of them together.
pub(crate) const PAGE_BYTES: u64 = 20 * MIB;

/// The most bytes of the list that names them. A list of 64 files is far smaller, unless a page names endlessly many
/// things that aren't there.
pub(crate) const MANIFEST: u64 = MIB;

/// So many files of pages come at once from each computer. Most are so small that they mainly wait for the way there and
/// back. All together they fill the line no more than one piece of a document does.
pub(crate) const PAGE_FILES_AT_ONCE: usize = 4;

/// So long a page waits for a file that it needs.
pub(crate) const NEEDED: Millis = 30 * SECOND;

/// So many pages that run fully are remembered.
pub(crate) const CONFIRMED: usize = 200;

/// Whether there's a zero byte among the first ones tells text from the rest.
pub(crate) const NO_ZERO: usize = 8 * 1024;

/// The mark of a PDF stands among so many of its first bytes. Some programs write a line of their own before it.
pub(crate) const PDF_MARK: usize = 1_024;

/// Whether something looks like a change is seen in so many of its first bytes and lines.
pub(crate) const HEAD: usize = 16 * 1024;

/// See [`HEAD`].
pub(crate) const HEAD_LINES: usize = 40;

/// The longest name inside an archive that is looked at. A longer one is nothing that a person has packed.
pub(crate) const ENTRY_NAME: usize = 4_096;

/// So many lines around the wanted one are there at first, and so many more come each time.
pub(crate) const SECTION: u64 = 4_000;

/// A screen gets at most so many lines at a time.
pub(crate) const WINDOW_LINES: usize = 200;

/// A screen gets at most so many bytes at a time.
pub(crate) const WINDOW_BYTES: usize = 64 * 1024;

/// The words that somebody has found in a line are looked for so many lines above and below it, because a file changes meanwhile. It's the same
/// on all phones.
pub(crate) const MOVED: u64 = 200;

/// A longer line is cut.
pub(crate) const LINE: usize = 2_000;

/// The text is read from the storage in blocks of this size.
pub(crate) const BLOCK: usize = 64 * 1024;

/// At least every so many lines, the place where one begins is kept.
pub(crate) const MARK: u64 = 1_024;

/// The longest name for another app, in signs and in bytes. File systems take 255 bytes, and an app may put something in
/// front.
pub(crate) const NAME_SIGNS: usize = 100;

/// See [`NAME_SIGNS`].
pub(crate) const NAME_BYTES: usize = 200;
