package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.asAndroidPath
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.withTransform
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp

/**
 * All signs of the app, drawn with a line of 1.8 in a square of 24. TalkBack says none of them: a sign
 * always stands beside words, or on a [RoundButton], which has a name.
 *
 * @property lines the drawing, in the letters that SVG has for a path.
 * @property turns it shows a direction, so where people write from right to left it's drawn the other way round.
 */
enum class Sign(private val lines: String, internal val turns: Boolean = false) {
    /** To the page before. */
    Back("M14.5 5.5L8 12l6.5 6.5", turns = true),
    Close("M6 6l12 12M18 6L6 18"),

    /** At the end of a row that leads somewhere. */
    Arrow("M9.5 6l6 6-6 6", turns = true),

    /** On a card that leads to the page where something is answered. */
    Go("M5 12h14M13 6l6 6-6 6", turns = true),

    /** The same downwards, between two things that stand below each other. */
    GoDown("M12 5v14M6 13l6 6 6-6"),

    /** Something unfolds. */
    Down("M7 10l5 5 5-5"),
    Up("M7 14l5-5 5 5"),

    /** Leads out of the app. */
    Out("M8 16L16 8M9.5 8H16v6.5", turns = true),
    Plus("M12 5v14M5 12h14"),
    Minus("M5 12h14"),
    Unassigned("M12 4.5a7.5 7.5 0 1 0 0 15a7.5 7.5 0 0 0 0-15zM6.7 17.3L17.3 6.7"),
    Menu("M4 7h16M4 12h16M4 17h16"),
    Grid("M4 5.5A1.5 1.5 0 0 1 5.5 4H9A1.5 1.5 0 0 1 10.5 5.5V9A1.5 1.5 0 0 1 9 10.5H5.5A1.5 1.5 0 0 1 4 9ZM13.5 5.5A1.5 1.5 0 0 1 15 4H18.5A1.5 1.5 0 0 1 20 5.5V9A1.5 1.5 0 0 1 18.5 10.5H15A1.5 1.5 0 0 1 13.5 9ZM4 15A1.5 1.5 0 0 1 5.5 13.5H9A1.5 1.5 0 0 1 10.5 15V18.5A1.5 1.5 0 0 1 9 20H5.5A1.5 1.5 0 0 1 4 18.5ZM13.5 15A1.5 1.5 0 0 1 15 13.5H18.5A1.5 1.5 0 0 1 20 15V18.5A1.5 1.5 0 0 1 18.5 20H15A1.5 1.5 0 0 1 13.5 18.5Z"),
    Sliders("M4 8h7m4 0h5M4 16h3m4 0h9M11 5v6M7 13v6"),

    /** More that can be done. */
    More("M5.2 12a0.8 0.8 0 1 0 1.6 0a0.8 0.8 0 1 0 -1.6 0zM11.2 12a0.8 0.8 0 1 0 1.6 0a0.8 0.8 0 1 0 -1.6 0zM17.2 12a0.8 0.8 0 1 0 1.6 0a0.8 0.8 0 1 0 -1.6 0z"),
    Filter("M4 7h16M7 12h10M10 17h4"),
    Search("M4.5 11a6.5 6.5 0 1 0 13 0a6.5 6.5 0 1 0 -13 0zM16 16l4.5 4.5"),
    Tick("M7 12.5l3.5 3.5L17 8.5"),

    /** What somebody has written has reached the other one. A single [Tick] says that it's on the way there. */
    Ticks("M2.5 12.5l4 4 8.5-9M11 15.5l1 1L20.5 7.5"),
    Bell("M6 16.5V11a6 6 0 0 1 12 0v5.5l1.5 2h-15zM10 21h4"),
    BellOff("M6 16.5V11a6 6 0 0 1 12 0v5.5l1.5 2h-15zM10 21h4M4 4l16 16"),

    /** How the phone checks that it's the person: these two, or a [Lock]. A button gets the right one with `check` of a [MainButton]. */
    Finger("M7 11a5 5 0 0 1 10 0c0 4-.5 6-1.5 8M12 11c0 4-.5 6.5-2 9M9.5 11a2.5 2.5 0 0 1 5 0c0 4-.3 6-1 8.5M4.5 13.5c0-7 3-9.5 7.5-9.5s7.5 3 7.5 7.5"),
    Face("M4.5 8.5V7A2.5 2.5 0 0 1 7 4.5h1.5M15.5 4.5H17A2.5 2.5 0 0 1 19.500 7v1.5M19.500 15.5V17a2.5 2.5 0 0 1-2.5 2.500h-1.5M8.500 19.500H7A2.5 2.5 0 0 1 4.5 17v-1.5M9 9.300v1.200M15 9.300v1.200M12.200 9.300v3.500h-1M9 15.300c1.700 1.400 4.300 1.400 6 0"),
    Shield("M12 3.5l7 2.5v5.5c0 4.5-3 7.5-7 9-4-1.5-7-4.5-7-9V6zM9 12l2.2 2.2L15.2 10"),
    Lock("M7.5 11h9a2 2 0 0 1 2 2v5a2 2 0 0 1 -2 2h-9a2 2 0 0 1 -2 -2v-5a2 2 0 0 1 2 -2zM8.5 11V8a3.5 3.5 0 0 1 7 0v3"),
    Key("M4.5 12a3.5 3.5 0 1 0 7 0a3.5 3.5 0 1 0 -7 0zM11.5 12H20v3M16.5 12v2.5"),
    Eye("M3 12c2.5-4 5.5-6 9-6s6.5 2 9 6c-2.5 4-5.5 6-9 6s-6.5-2-9-6zM9.5 12a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0 -5 0z"),
    EyeOff("M3 12c2.5-4 5.5-6 9-6s6.5 2 9 6c-2.5 4-5.5 6-9 6s-6.5-2-9-6zM9.5 12a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0 -5 0zM4 4l16 16"),
    Computer("M5.5 5h13a1.5 1.5 0 0 1 1.5 1.5v8a1.5 1.5 0 0 1 -1.5 1.5h-13a1.5 1.5 0 0 1 -1.5 -1.5v-8a1.5 1.5 0 0 1 1.5 -1.5zM9 20h6M12 16v4"),
    Laptop("M6.5 5h11a1.5 1.5 0 0 1 1.5 1.5v7a1.5 1.5 0 0 1 -1.5 1.5h-11a1.5 1.5 0 0 1 -1.5 -1.5v-7a1.5 1.5 0 0 1 1.5 -1.5zM2.5 18.5h19"),

    /** This phone, or another one. */
    Phone("M9.5 3.5h5a2.5 2.5 0 0 1 2.5 2.5v12a2.5 2.5 0 0 1 -2.5 2.5h-5a2.5 2.5 0 0 1 -2.5 -2.5v-12a2.5 2.5 0 0 1 2.5 -2.5zM11 17.5h2"),
    PhoneOff("M9.5 3.5h5a2.5 2.5 0 0 1 2.5 2.5v12a2.5 2.5 0 0 1 -2.5 2.5h-5a2.5 2.5 0 0 1 -2.5 -2.5v-12a2.5 2.5 0 0 1 2.5 -2.5zM4 4l16 16"),

    /** Another device than this one. */
    Devices("M5 4h4a1.5 1.5 0 0 1 1.5 1.5v10a1.5 1.5 0 0 1 -1.5 1.5h-4a1.5 1.5 0 0 1 -1.5 -1.5v-10a1.5 1.5 0 0 1 1.5 -1.5zM14.5 7h5a1.5 1.5 0 0 1 1.5 1.5v10a1.5 1.5 0 0 1 -1.5 1.5h-5a1.5 1.5 0 0 1 -1.5 -1.5v-10a1.5 1.5 0 0 1 1.5 -1.5z"),

    /** A computer that can’t be reached. */
    Away("M7 18h10a4 4 0 0 0 .5-8A5.5 5.5 0 0 0 7 9.5 4.3 4.3 0 0 0 7 18zM4 4l16 16"),
    People("M6 9a3 3 0 1 0 6 0a3 3 0 1 0 -6 0zM3.5 19c.5-3.5 2.5-5 5.5-5s5 1.5 5.5 5M15.5 6.5a3 3 0 0 1 0 5M17 14.5c2 .7 3 2.2 3.5 4.5"),

    /** A persona, or somebody. */
    Person("M8.5 8a3.5 3.5 0 1 0 7 0a3.5 3.5 0 1 0 -7 0zM5 19.5c.6-4 3-6 7-6s6.4 2 7 6"),

    /** A room is written with this sign. */
    Room("M9.5 4.5L8 19.5M16 4.5l-1.5 15M5 9.5h14.5M4.5 14.5H19"),

    /** A chat. */
    Bubble("M8 4h9a3 3 0 0 1 3 3v4a3 3 0 0 1-3 3h-3l-4 4v-4H8a3 3 0 0 1-3-3V7a3 3 0 0 1 3-3z"),

    /** A note on something. */
    Quote("M6 5h12a2.5 2.5 0 0 1 2.5 2.5v6A2.5 2.5 0 0 1 18 16h-6l-4 4v-4H6a2.5 2.5 0 0 1-2.5-2.5v-6A2.5 2.5 0 0 1 6 5zM8 9h8M8 12h5"),
    Reply("M10 7L5 12l5 5M5 12h9a5 5 0 0 1 5 5v1", turns = true),
    /** What stands behind something else: the end of a chain. */
    Behind("M7 5v6.5a3 3 0 0 0 3 3h7.500M14 11l3.500 3.500-3.500 3.500", turns = true),

    /** Somebody agrees. */
    Agree("M4 11h3.5v8H4zM7.5 11l4-7c1.5 0 2.5 1 2.3 2.5L13.3 10H18a2 2 0 0 1 2 2.3l-1 5A2 2 0 0 1 17 19H7.5"),
    Send("M12 19V5M6 11l6-6 6 6"),
    Microphone("M12 3.5h0a3 3 0 0 1 3 3v5a3 3 0 0 1 -3 3h0a3 3 0 0 1 -3 -3v-5a3 3 0 0 1 3 -3zM5.5 11.5a6.5 6.5 0 0 0 13 0M12 18v3"),
    MicrophoneOff("M9 9v2.5a3 3 0 0 0 5 2.2M15 11V6.5a3 3 0 0 0-6-.6M5.5 11.5a6.5 6.5 0 0 0 10.6 5M18.3 13.5c.1-.6.2-1.3.2-2M12 18v3M4 4l16 16"),
    Loud("M4 9.5v5h3.5L12 18.5v-13L7.5 9.5zM15.5 9a4.5 4.5 0 0 1 0 6M18 6.5a8 8 0 0 1 0 11"),

    /** Where the sound of a call can come out, beside the phone itself. */
    Headphones("M4 14h2.5a1.8 1.8 0 0 1 1.8 1.8v2.7a1.8 1.8 0 0 1 -1.8 1.8h-.7a1.8 1.8 0 0 1 -1.8 -1.8V12a8 8 0 0 1 16 0v6.5a1.8 1.8 0 0 1 -1.8 1.8h-.7a1.8 1.8 0 0 1 -1.8 -1.8v-2.7a1.8 1.8 0 0 1 1.8 -1.8H20"),
    Call("M6.5 4h3l1.5 4-2 1.5a11 11 0 0 0 5.5 5.5l1.5-2 4 1.5v3a2 2 0 0 1-2.2 2A16 16 0 0 1 4.5 6.2 2 2 0 0 1 6.5 4z"),
    HangUp("M4 14.5c-.5-2 0-3.5 1.5-4.5 4-2.5 9-2.5 13 0 1.5 1 2 2.5 1.5 4.5-.2.7-.8 1-1.5.8l-2.7-.8c-.6-.2-1-.7-.9-1.3l.1-1.6c-2-.6-4-.6-6 0l.1 1.6c.1.6-.3 1.1-.9 1.3l-2.7.8c-.7.2-1.3-.1-1.5-.8z"),

    /** A video, or the picture in a call. */
    Film("M6 6.5h7a2.5 2.5 0 0 1 2.5 2.5v6a2.5 2.5 0 0 1 -2.5 2.5h-7a2.5 2.5 0 0 1 -2.5 -2.5v-6a2.5 2.5 0 0 1 2.5 -2.5zM15.5 10.5l5-3v9l-5-3z"),
    Camera("M4 8h3l1.5-2.5h7L17 8h3v11H4zM8.5 13a3.5 3.5 0 1 0 7 0a3.5 3.5 0 1 0 -7 0z"),
    Picture("M6.5 5h11a2.5 2.5 0 0 1 2.5 2.5v9a2.5 2.5 0 0 1 -2.5 2.5h-11a2.5 2.5 0 0 1 -2.5 -2.5v-9a2.5 2.5 0 0 1 2.5 -2.5zM5 17l5-5 3.5 3.5L16 13l4 4M14.3 9a1.2 1.2 0 1 0 2.4 0a1.2 1.2 0 1 0 -2.4 0z"),
    File("M7 3.5h7l4 4v13H7zM14 3.5v4h4"),

    /** A document with words. */
    Text("M7 3.5h7l4 4V20.5H7zM14 3.5V8h4M10 12.5h5M10 16h5"),
    Folder("M3.5 6.5a2 2 0 0 1 2-2h4l2 2.5h7a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z"),
    Terminal("M4 5.5h16v13H4zM7.5 9.5l3 2.5-3 2.5M12.5 15h4"),
    Copy("M10.5 8h7a2.5 2.5 0 0 1 2.5 2.5v7a2.5 2.5 0 0 1 -2.5 2.5h-7a2.5 2.5 0 0 1 -2.5 -2.5v-7a2.5 2.5 0 0 1 2.5 -2.5zM16 8V6.5A2.5 2.5 0 0 0 13.5 4h-7A2.5 2.5 0 0 0 4 6.5v7A2.5 2.5 0 0 0 6.5 16H8"),
    Share("M12 15V4M8 7.5L12 4l4 3.5M6 11H5v9h14v-9h-1"),
    Save("M12 4v11M8 11.5l4 3.5 4-3.5M5 19.5h14"),
    Link("M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1"),
    Globe("M3.5 12a8.5 8.5 0 1 0 17 0a8.5 8.5 0 1 0 -17 0zM3.5 12h17M12 3.5c3 3 3 14 0 17M12 3.5c-3 3-3 14 0 17"),
    Mail("M6 5.5h12a2.5 2.5 0 0 1 2.5 2.5v8a2.5 2.5 0 0 1 -2.5 2.5h-12a2.5 2.5 0 0 1 -2.5 -2.5v-8a2.5 2.5 0 0 1 2.5 -2.5zM4.5 7.5l7.5 6 7.5-6"),
    Pen("M5 19l1-4L16 5l3 3L9 18z"),

    /** To draw on a photo: a broad pen that lets it through, an arrow, a box, a box that covers, and letters. */
    Marker("M8 13l6.5-8 4 3.5L12 16.5zM8 13l-1.5 4.5L12 16.5M5 20.5h13"),
    Slant("M5 19L18.5 5.5M10 5h9v9"),
    Frame("M6.5 6h11a2 2 0 0 1 2 2v8a2 2 0 0 1 -2 2h-11a2 2 0 0 1 -2 -2v-8a2 2 0 0 1 2 -2z"),
    Cover("M6.5 6h11a2 2 0 0 1 2 2v8a2 2 0 0 1 -2 2h-11a2 2 0 0 1 -2 -2v-8a2 2 0 0 1 2 -2zM6 7.6h12M6 9.2h12M6 10.8h12M6 12.4h12M6 14h12M6 15.6h12M6 16.8h12"),
    Letters("M5.5 7.5V5.5h13v2M12 5.5v13M9 18.5h6"),
    Bin("M5 7h14M10 7V4.5h4V7M7 7l1 12.5h8L17 7M10.5 10.5v6M13.5 10.5v6"),
    Undo("M8 6L4 10l4 4M4.5 10H14a5 5 0 0 1 0 10h-3", turns = true),
    Redo("M16 6l4 4-4 4M19.5 10H10a5 5 0 0 0 0 10h3", turns = true),
    Reset("M5 12a7 7 0 1 0 7-7c-2.5 0-4.5 1-6 3M5 4.5V8.5h4"),

    /** Something repeats, or starts over. */
    Again("M5 9.5a7.5 7.5 0 0 1 13-2.5M19 14.5a7.5 7.5 0 0 1-13 2.5M18 3.5V7h-3.5M6 20.5V17h3.5"),
    Sort("M8 19V5M4.5 8.5L8 5l3.5 3.5M16 5v14M12.5 15.5L16 19l3.5-3.5"),
    Clock("M3.5 12a8.5 8.5 0 1 0 17 0a8.5 8.5 0 1 0 -17 0zM12 7.5V12l3 2"),
    Timer("M4.5 13a7.5 7.5 0 1 0 15 0a7.5 7.5 0 1 0 -15 0zM12 9v4l2.5 1.5M9.5 3h5"),
    Day("M6.5 5.5h11a2.5 2.5 0 0 1 2.5 2.5v9.5a2.5 2.5 0 0 1 -2.5 2.5h-11a2.5 2.5 0 0 1 -2.5 -2.5v-9.5a2.5 2.5 0 0 1 2.5 -2.5zM4 10h16M8.5 3.5v4M15.5 3.5v4"),

    /** Do not disturb. */
    Quiet("M19 14.5A7.5 7.5 0 0 1 9.5 5 7.5 7.5 0 1 0 19 14.5z"),
    Flag("M6 21V4h11l-2 4 2 4H6"),

    /** It has worked. */
    Good("M3.5 12a8.5 8.5 0 1 0 17 0a8.5 8.5 0 1 0 -17 0zM8.5 12.2l2.4 2.4 4.7-5"),

    /** It hasn’t. */
    Bad("M3.5 12a8.5 8.5 0 1 0 17 0a8.5 8.5 0 1 0 -17 0zM9.3 9.3l5.4 5.4M14.7 9.3l-5.4 5.4"),

    /** A step that is still to come. */
    Ring("M4 12a8 8 0 1 0 16 0a8 8 0 1 0 -16 0z"),
    Warning("M12 4l9 16H3zM12 10v5M12 17.5v.5"),

    /** The same on a ground of its own. */
    Exclaims("M12 7v6M12 16.5v.3"),

    /** Light and dark. */
    Look("M4 12a8 8 0 1 0 16 0a8 8 0 1 0 -16 0zM12 4v16M15 5v14M18 7v10"),
    Gear("M8.8 12a3.2 3.2 0 1 0 6.4 0a3.2 3.2 0 1 0 -6.4 0zM12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.1 2.1M16.3 16.3l2.1 2.1M5.6 18.4l2.1-2.1M16.3 7.7l2.1-2.1"),
    Disk("M5.5 13h13a1.5 1.5 0 0 1 1.5 1.5v3a1.5 1.5 0 0 1 -1.5 1.5h-13a1.5 1.5 0 0 1 -1.5 -1.5v-3a1.5 1.5 0 0 1 1.5 -1.5zM5 13l2-7h10l2 7M16.5 16h.5"),

    /** Diagnostics. */
    Pulse("M3 12h4l2.5-6 4 12 2.5-6h5"),

    /** What the app may do. */
    Hand("M8 12V6.5a1.5 1.5 0 0 1 3 0V11V5a1.5 1.5 0 0 1 3 0v6V7a1.5 1.5 0 0 1 3 0v7a6 6 0 0 1-6 6c-3 0-4.5-1.5-6-4l-1.5-3a1.5 1.5 0 0 1 2.5-1.5z"),
    Plug("M9 3.5V8M15 3.5V8M6.5 8h11v3.5a5.5 5.5 0 0 1-11 0zM12 17v3.5"),
    Flow("M5.5 4h4a1.5 1.5 0 0 1 1.5 1.5v2a1.5 1.5 0 0 1 -1.5 1.5h-4a1.5 1.5 0 0 1 -1.5 -1.5v-2a1.5 1.5 0 0 1 1.5 -1.5zM14.5 15h4a1.5 1.5 0 0 1 1.5 1.5v2a1.5 1.5 0 0 1 -1.5 1.5h-4a1.5 1.5 0 0 1 -1.5 -1.5v-2a1.5 1.5 0 0 1 1.5 -1.5zM7.5 9v5a3 3 0 0 0 3 3H13", turns = true),

    /** An ability. */
    Spark("M12 4l1.8 5.2L19 11l-5.2 1.8L12 18l-1.8-5.2L5 11l5.2-1.8zM18.5 16v4M16.5 18h4"),
    Book("M12 6.5C10 5 7 4.5 4 4.8v13c3-.3 6 .2 8 1.7 2-1.5 5-2 8-1.7v-13c-3-.3-6 .2-8 1.7zM12 6.5v13"),

    /** A package. */
    Box("M12 3.5l7.5 4v9L12 20.5l-7.5-4v-9zM4.5 7.5L12 11.5l7.5-4M12 11.5v9"),

    /** What a Fonso remembers. */
    Brain("M12 5.5a3 3 0 0 0-5.5 1A3.2 3.2 0 0 0 4.5 12 3.2 3.2 0 0 0 6.5 17 3 3 0 0 0 12 18zM12 5.5a3 3 0 0 1 5.5 1A3.2 3.2 0 0 1 19.5 12a3.2 3.2 0 0 1-2 5A3 3 0 0 1 12 18z"),
    Tool("M13.5 7l3-3 3.5 3.5-3 3zM14.5 8.5L5 18l1.5 1.5L16 10M9.5 5.5L12 3l3 3"),

    /** Several that judge by themselves: a consult. */
    Temple("M4 19h16M6 19V9M10 19V9M14 19V9M18 19V9M3.5 9L12 4l8.5 5z"),
    Purse("M6 6h12a2.5 2.5 0 0 1 2.5 2.5v7.5a2.5 2.5 0 0 1 -2.5 2.5h-12a2.5 2.5 0 0 1 -2.5 -2.5v-7.5a2.5 2.5 0 0 1 2.5 -2.5zM15.5 12.3h1"),
    Dial("M3.5 12a8.5 8.5 0 1 0 17 0a8.5 8.5 0 1 0 -17 0zM12 12l3.5-3.5"),

    /** Ten seconds on. */
    Forward10("M12 5a7.5 7.5 0 1 0 7.5 7.5M12 5l3-2.5M12 5l3 2.5"),

    /** Ten seconds back. */
    Back10("M12 5a7.5 7.5 0 1 1-7.5 7.5M12 5l-3-2.5M12 5L9 7.5"),
    Play("M8 5l11 7-11 7z"),
    Pause("M8.5 5v14M15.5 5v14"),
    Stop("M9 7h6a2 2 0 0 1 2 2v6a2 2 0 0 1 -2 2h-6a2 2 0 0 1 -2 -2v-6a2 2 0 0 1 2 -2z"),
    /** Somebody is taken out of something. */
    PersonMinus("M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2M13 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0zM16 11h6"),

    /** The way out of something that goes on without the person. */
    Door("M13 4H6v16h7M10.5 12H20M16.5 8.5L20 12l-3.5 3.5", turns = true),

    // What a step of a Fonso's work was done with, where none of the others says it.

    /** The window of a program. */
    Window("M5.5 5h13a2 2 0 0 1 2 2v10a2 2 0 0 1 -2 2h-13a2 2 0 0 1 -2 -2v-10a2 2 0 0 1 2 -2zM3.5 9.5h17"),
    Question("M3.5 12a8.5 8.5 0 1 0 17 0a8.5 8.5 0 1 0 -17 0zM9.7 9.8a2.4 2.4 0 1 1 3.500 2.100c-.8.4-1.200.9-1.200 1.800M12 16.500v.2"),
    List("M9 7h11M9 12h11M9 17h11M4.500 7h.6M4.500 12h.6M4.500 17h.6"),
    Stamp("M10 13V9.500a3 3 0 1 1 4 0V13M6 13h12a1.500 1.500 0 0 1 1.500 1.500V17h-15v-2.500a1.500 1.500 0 0 1 1.500 -1.500zM5 20.500h14"),
    Pointer("M6 4.500l12.500 6-5.500 2-2 5.500z"),
    Keyboard("M5 6.500h14a2 2 0 0 1 2 2v7a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-7a2 2 0 0 1 2 -2zM7 10h.6M11.700 10h.6M16.400 10h.6M8 14h8"),
    Bookmark("M7 4.500h10v15l-5-4-5 4z"),
    Braces("M9 5c-2 0-2.500 1-2.500 2.500v2c0 1.500-.8 2.500-2 2.500 1.200 0 2 1 2 2.500v2c0 1.500.5 2.500 2.500 2.500M15 5c2 0 2.500 1 2.500 2.500v2c0 1.500.8 2.500 2 2.500-1.200 0-2 1-2 2.500v2c0 1.500-.5 2.500-2.500 2.500"),
    PersonPlus("M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2M13 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0zM19 8v6m-3-3h6"),

    /** Opens the explanations of a page. It has no circle of its own, because the round button is one. */
    Info("M12 11v6.500M12 6.500v.3"),
    ;

    /** Read when it's needed for the first time, and then kept: most pages show a handful of them. */
    internal val path: Path by lazy(LazyThreadSafetyMode.PUBLICATION) { PathParser().parsePathString(lines).toPath() }

    /**
     * The same lines for something that is drawn without Compose, such as the words of a Fonso. They lie in a square of 24 and are drawn with a
     * line of 1.8 with round ends. Nobody changes them: they are the ones that every page draws.
     */
    val onCanvas: android.graphics.Path get() = path.asAndroidPath()
}

@Composable
internal fun Drawn(sign: Sign, size: Dp, color: Color, modifier: Modifier = Modifier) {
    Spacer(
        modifier.size(size).drawWithCache {
            val part = this.size.width / 24
            val line = Stroke(1.8f, cap = StrokeCap.Round, join = StrokeJoin.Round)
            val isTurned = sign.turns && layoutDirection == LayoutDirection.Rtl
            onDrawBehind {
                withTransform({
                    if (isTurned) scale(-1f, 1f)
                    scale(part, part, Offset.Zero)
                }) { drawPath(sign.path, color, style = line) }
            }
        },
    )
}

/** A sign by itself, beside words that a page puts together with a part of its own. */
@Composable
fun SignOf(sign: Sign, size: Dp = 22.dp, tone: Tone = Tone.Ink) = Drawn(sign, size, tone.color(colors))

/** In which color something is said. */
enum class Tone {
    Ink, Soft, Faint, Amber, Brick, Moss, Link;

    internal fun color(colors: Colors): Color = when (this) {
        Ink -> colors.ink
        Soft -> colors.soft
        Faint -> colors.faint
        Amber -> colors.amber
        Brick -> colors.brick
        Moss -> colors.moss
        Link -> colors.link
    }
}
