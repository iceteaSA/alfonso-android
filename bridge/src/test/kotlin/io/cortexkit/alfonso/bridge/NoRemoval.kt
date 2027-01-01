package io.cortexkit.alfonso.bridge

/** Nobody removes a computer from the account. */
internal val noRemoval = RemovalFacts(
    page = null, lost = WouldBeLost(emptyList(), emptyList(), emptyList(), 0, emptyList(), emptyList(), emptyList(), 0),
    offers = emptyList(), reminders = emptyList(), list = null,
)
