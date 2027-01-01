// Made by rust/phone-mirror from alfonso-rules/crates/approval-words/src/lib.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approvalwords

/** The kind of device the app runs on. */
enum class Device {
    /** A phone running Android. */
    AndroidPhone,

    /** An iPhone. */
    IPhone,

    /** An iPad. */
    IPad,

    /** A computer. */
    Computer,
}
