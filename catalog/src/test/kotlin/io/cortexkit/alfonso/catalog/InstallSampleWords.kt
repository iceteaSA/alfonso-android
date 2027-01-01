package io.cortexkit.alfonso.catalog

import io.cortexkit.alfonso.bridge.approvalwords.PermissionWords
import io.cortexkit.alfonso.bridge.approvalwords.TicksWords
import io.cortexkit.alfonso.bridge.features.CatalogWords
import io.cortexkit.alfonso.bridge.install.Content
import io.cortexkit.alfonso.bridge.install.From
import io.cortexkit.alfonso.bridge.install.Page
import io.cortexkit.alfonso.bridge.install.Review
import io.cortexkit.alfonso.bridge.install.State
import io.cortexkit.alfonso.bridge.install.What
import io.cortexkit.alfonso.bridge.packagewords.AccessSays
import io.cortexkit.alfonso.bridge.packagewords.By
import io.cortexkit.alfonso.bridge.packagewords.ChoicesSays
import io.cortexkit.alfonso.bridge.packagewords.Fact
import io.cortexkit.alfonso.bridge.packagewords.FlowSays
import io.cortexkit.alfonso.bridge.packagewords.InstallSays
import io.cortexkit.alfonso.bridge.packagewords.Line
import io.cortexkit.alfonso.bridge.packagewords.NotesSays
import io.cortexkit.alfonso.bridge.packagewords.OptionSays
import io.cortexkit.alfonso.bridge.packagewords.OutsideSays
import io.cortexkit.alfonso.bridge.packagewords.PackageSays
import io.cortexkit.alfonso.bridge.packagewords.ReviewSays
import io.cortexkit.alfonso.bridge.packagewords.SignInsSays
import io.cortexkit.alfonso.bridge.packagewords.TicksSays
import io.cortexkit.alfonso.bridge.packagewords.UsedBySays
import io.cortexkit.alfonso.bridge.packagewords.YesSays

/** As the crate `package-words` says it: only what the ticks allow is signed on this phone. Without that the computer asks, and the words say so. */
internal fun yesWords(page: Page) =
    (if (page.asked.what is What.Update) "Update" else "Install") + if ((page.permissions?.ticked ?: 0) > 0) "" else ", then verify it’s you"

internal fun installSampleWords(words: CatalogWords, page: Page): CatalogWords {
    val update = page.asked.what is What.Update
    val deciding = (page.state == State.Reviewing || page.state == State.Signing) && page.review != null
    val yes = if (deciding) YesSays(
        label(yesWords(page)), page.state == State.Signing,
        page.noYes?.let { label("Not ready") }, null, null,
    ) else null
    return words.copy(
        install = InstallSays(
            label("Review"), Line.Own(page.asked.title ?: page.asked.name), Line.Own(page.asked.name), emptyList(), false,
            emptyList(), emptyList(), null, null, page.access.map {
                val title = if (it.`package`.contains("github")) "GitHub activity" else "Morning report"
                AccessSays(it.`package`, label("Access"), emptyList(), label("Allow more access for $title"))
            }, emptyList(), page.ticksAllow?.let {
                TicksSays(TicksWords(label("Permissions"), null, List(30) { PermissionWords(label("On studio and home-pc"), null) }), null, emptyList())
            }, yes, null, if (page.canCheckAgain) label("Check status") else null,
            label(if (page.state is State.NoReply) "Close" else "Cancel"),
        ),
        review = page.review?.let { reviewWords(it, update) },
    )
}

private fun reviewWords(review: Review, update: Boolean): ReviewSays {
    val packages = review.packages.map { known ->
        val flow = review.sections.any { (it.content as? Content.Flows)?.flows?.any { flow -> flow.`package` == known.name } == true }
        val publisher = known.from as? From.Publisher
        PackageSays(
            Line.Own(review.subject.title ?: known.name), Line.Own(known.name), label("Package"), By(Line.Own(publisher?.scope ?: "Publisher"), null),
            label(known.version), label("Change"), null, emptyList(), null, null, null,
            if (flow) FlowSays(null, emptyList(), Fact(label("Reads"), emptyList()), Fact(label("Changes data"), emptyList()),
                emptyList(), emptyList(), emptyList(), null, label("Details"), emptyList(), label("Source code")) else null,
            null, known.changelog?.let { notes -> NotesSays(label("What’s new"), label("Written by @orchard"),
                notes.entries.map { Line.Own(it.version) to it.changes }, null) },
            review.update?.files?.firstOrNull { it.`package` == known.name }?.let { label("Compare files") to null },
        )
    }
    return ReviewSays(
        listOf(label(if (update) "Changes" else "Overview"), label("Details")), null, emptyList(), null, emptyList(),
        if (review.packages.any { (it.from as? From.Publisher)?.isCertified == false }) OutsideSays(label("This package is from an outside publisher."), emptyList()) else null,
        null, packages, emptyList(), if (review.signIns.isNotEmpty()) SignInsSays(label("Sign-ins"), emptyList(), label("You can approve before connecting")) else null,
        review.choices.map { list ->
            ChoicesSays(list.key, Line.Own(list.label), emptyList(), null,
                list.options.map { OptionSays(it.id, Line.Own(it.label), null) }, label("Choose"))
        }, if (update && packages.none { it.notes != null }) label("No release notes are available. See Details to compare files.") else null,
        review.update?.usedBy?.let { used -> UsedBySays(label("Used by ${used.total} Fonsos"), used.users.distinctBy { it.fonso }.map { it.fonso to Line.Own(it.fonso) }, label("Show all"), null) },
    )
}
