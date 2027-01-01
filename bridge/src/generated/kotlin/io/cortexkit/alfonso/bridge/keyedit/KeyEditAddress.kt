// Made by rust/phone-mirror from alfonso-rules/crates/key-edit/src/address.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.keyedit

/** What is wrong with an address. */
enum class AddressTrouble {
    /** There's a space or a line break inside. */
    Space,

    /** It begins with `http://`. A secret is never sent without encryption. */
    NotSecure,

    /** It begins with another scheme. */
    OtherScheme,

    /** It has a user name in it. */
    UserName,

    /** It has a question mark in it. */
    Question,

    /** It has a `#` in it. */
    Fragment,

    /** It isn't the name of a computer in the internet. */
    NotAName,

    /** It's too long. */
    TooLong,

    /** A `*` stands only in front, for one name: `*.example.com`. A login has none at all. */
    Star,

    /** Everybody can have an address below this one, for example `*.github.io`. */
    PublicDomain,

    /** There's no such port. */
    Port,

    /** A login counts only for the usual port. */
    NoPortHere,

    /** This vault can't keep a key for a port yet. */
    NoPortsYet,

    /** Here only a name can be used, not a number. */
    UseTheName,

    /** It's a number, and not written in the one way that means the same to every program. */
    NumberForm,

    /** It's the number of the computer itself, or of nobody in particular. */
    NumberRefused,

    /** It's there twice. */
    Twice,
}
