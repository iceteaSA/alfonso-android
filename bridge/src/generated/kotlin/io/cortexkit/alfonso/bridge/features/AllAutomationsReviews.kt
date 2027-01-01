// Made by rust/phone-mirror from rust/phone-all/src/automations/reviews.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

/** A choice or a read on one computer's restore card. */
enum class ReviewAction {
    /** Ask for current status without making a choice. */
    Refresh,

    /** Read the receipt of a choice that may have arrived. */
    Check,

    /** Show which automations could start running again. */
    CanGoOn,

    /** Read reminders from the beginning. */
    Reminders,

    /** Read the next page of reminders. */
    MoreReminders,

    /** Allow the eligible automations to run from now on. */
    SwitchBackOn,

    /** Leave everything off. Also used for Done when none can resume. */
    KeepOff,
}
