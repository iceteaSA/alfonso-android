package io.cortexkit.alfonso.navigation

import io.cortexkit.alfonso.bridge.RemovalFacts
import io.cortexkit.alfonso.bridge.WouldBeLost

/** Nobody removes a computer from the account. */
internal val noRemoval = RemovalFacts(
    page = null, lost = WouldBeLost(emptyList(), emptyList(), emptyList(), 0, emptyList(), emptyList(), emptyList(), 0),
    offers = emptyList(), reminders = emptyList(), list = null,
)
