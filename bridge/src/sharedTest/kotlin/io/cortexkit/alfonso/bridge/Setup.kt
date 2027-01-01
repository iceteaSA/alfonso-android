package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.join.GivenNames
import io.cortexkit.alfonso.bridge.question.DecimalMark
import java.io.File
import java.util.concurrent.Executor

internal val SIZES = Sizes(dock = 96, sheet = 72, list = 48, call = 250, look = 148)

/** The setup of an app whose folders are all below this one. */
internal fun setup(folder: File, world: String?, notifications: Notifications = NoNotifications, appLanguage: (() -> String)? = null, deliver: Executor) =
    Core.Setup(folder, Core.Folders(folder), File(folder, "cache/demo"), SIZES, DecimalMark.Point, "1", hasMicrophone = true, world, notifications, appLanguage, deliver)

/** What a core is opened with, for a test that has no [Core]. */
internal fun opening(folder: File, world: String?) = Opening(
    Config(
        starts = 1,
        phone = GivenNames(byPerson = "A phone", maker = "", model = ""), computers = Computers.Real, folder = File(folder, "store").path, cacheFolder = File(folder, "cache").path, sizes = SIZES, appVersion = "1", freshCache = false,
        filesFolder = File(folder, "outgoing").path, voiceFolder = File(folder, "voice").path, hasMicrophone = true, front = true, view = View.Home, open = null, decimalMark = DecimalMark.Point,
        network = null, seed = 1, onScreen = emptyList(),
    ),
    alertsFolder = File(folder, "alerts").path, world = world,
)
