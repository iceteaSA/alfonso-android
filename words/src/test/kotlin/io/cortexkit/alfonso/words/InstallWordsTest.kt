package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.approval.NoCheck
import io.cortexkit.alfonso.bridge.approval.Pale
import io.cortexkit.alfonso.bridge.approval.Part
import io.cortexkit.alfonso.bridge.approval.Paragraph
import io.cortexkit.alfonso.bridge.approval.SignedLine
import io.cortexkit.alfonso.bridge.install.AccessBox
import io.cortexkit.alfonso.bridge.install.AccessChange
import io.cortexkit.alfonso.bridge.install.AccessOperation
import io.cortexkit.alfonso.bridge.install.Recipient
import io.cortexkit.alfonso.bridge.install.Changed
import io.cortexkit.alfonso.bridge.install.Archive
import io.cortexkit.alfonso.bridge.install.Aspect
import io.cortexkit.alfonso.bridge.install.Asked
import io.cortexkit.alfonso.bridge.install.Choice
import io.cortexkit.alfonso.bridge.install.ChoiceKind
import io.cortexkit.alfonso.bridge.install.Choices
import io.cortexkit.alfonso.bridge.install.Choosing
import io.cortexkit.alfonso.bridge.install.Comparison
import io.cortexkit.alfonso.bridge.install.Content
import io.cortexkit.alfonso.bridge.install.Difference
import io.cortexkit.alfonso.bridge.install.End
import io.cortexkit.alfonso.bridge.install.Failure
import io.cortexkit.alfonso.bridge.install.FileChange
import io.cortexkit.alfonso.bridge.install.FileState
import io.cortexkit.alfonso.bridge.install.Files
import io.cortexkit.alfonso.bridge.install.Flaw
import io.cortexkit.alfonso.bridge.install.FlowUpdateWhy
import io.cortexkit.alfonso.bridge.install.From
import io.cortexkit.alfonso.bridge.install.Here
import io.cortexkit.alfonso.bridge.install.Line
import io.cortexkit.alfonso.bridge.install.Mark
import io.cortexkit.alfonso.bridge.install.More
import io.cortexkit.alfonso.bridge.install.Need
import io.cortexkit.alfonso.bridge.install.NeededBy
import io.cortexkit.alfonso.bridge.install.NoYes
import io.cortexkit.alfonso.bridge.install.NotChecked
import io.cortexkit.alfonso.bridge.install.NotSent
import io.cortexkit.alfonso.bridge.install.PackageKind
import io.cortexkit.alfonso.bridge.install.Permissions
import io.cortexkit.alfonso.bridge.install.Plugin
import io.cortexkit.alfonso.bridge.install.PluginAction
import io.cortexkit.alfonso.bridge.install.PluginRow
import io.cortexkit.alfonso.bridge.install.PluginUpdate
import io.cortexkit.alfonso.bridge.install.Proposal
import io.cortexkit.alfonso.bridge.install.Prose
import io.cortexkit.alfonso.bridge.install.Refusal
import io.cortexkit.alfonso.bridge.install.Risk
import io.cortexkit.alfonso.bridge.install.Row as FlowRow
import io.cortexkit.alfonso.bridge.install.Saved
import io.cortexkit.alfonso.bridge.install.Scope
import io.cortexkit.alfonso.bridge.install.ScopeRow
import io.cortexkit.alfonso.bridge.install.Section
import io.cortexkit.alfonso.bridge.install.Service
import io.cortexkit.alfonso.bridge.install.SignIn
import io.cortexkit.alfonso.bridge.install.State as InstallState
import io.cortexkit.alfonso.bridge.install.Status
import io.cortexkit.alfonso.bridge.install.TextContent
import io.cortexkit.alfonso.bridge.install.TextOf
import io.cortexkit.alfonso.bridge.install.TextPage
import io.cortexkit.alfonso.bridge.install.TextState
import io.cortexkit.alfonso.bridge.install.Tools
import io.cortexkit.alfonso.bridge.install.UnderWay
import io.cortexkit.alfonso.bridge.install.UsedBy
import io.cortexkit.alfonso.bridge.install.User
import io.cortexkit.alfonso.bridge.install.What
import io.cortexkit.alfonso.bridge.install.Wrong
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class InstallWordsTest {
    private val kinds = listOf<PackageKind>(
        PackageKind.Plugin, PackageKind.Skill, PackageKind.Flow, PackageKind.Persona,
        PackageKind.MemoryPack, PackageKind.Ability, PackageKind.Other("future-kind"),
    )
    private val sampleProse = Prose(listOf(Paragraph(listOf(Part.Words("The author's own words")))))

    @Test
    fun `the words of installing cover every code and follow the pictures`() {
        val out = FourthSupport()

        // Headings and the yes.
        for (kind in kinds) {
            for (what in listOf(What.Add, What.Update(null), What.ApproveHere)) {
                out.show("Title $what $kind", InstallWords.title(what, kind, "studio"))
                out.show("Kind ${kind::class.simpleName}", InstallWords.kind(kind))
            }
            for (means in Means.values()) {
                out.show("Yes Add $means", InstallWords.yes(What.Add, "studio", false, means))
                out.show("Yes Twice $means", InstallWords.yes(What.Add, "studio", true, means))
                out.show("Yes Update $means", InstallWords.yes(What.Update(null), "studio", false, means))
                out.show("Yes ApproveHere $means", InstallWords.yes(What.ApproveHere, "studio", false, means))
            }
        }
        assertEquals("Install with your fingerprint", Finished.text(InstallWords.yes(What.Add, "studio", false, Means.Fingerprint)))
        assertEquals("Update with your face", Finished.text(InstallWords.yes(What.Update(null), "studio", false, Means.Face)))
        out.show("Twice note true", InstallWords.twiceNote(true, "studio"))
        assertNull(InstallWords.twiceNote(false, "studio"))

        InstallWords.progressTitle().let { out.show("Progress title", it) }
        assertEquals("Installation", Finished.text(InstallWords.progressTitle()))
        assertEquals("Update this automation?", Finished.text(InstallWords.title(What.Update(null), PackageKind.Flow)))
        assertEquals("Install this persona?", Finished.text(InstallWords.title(What.Add, PackageKind.Persona)))

        InstallWords.tryAgain().let { out.show("Try again", it) }
        InstallWords.checkAgain().let { out.show("Check again", it) }
        InstallWords.checkStatus().let { out.show("Check status", it) }
        InstallWords.close().let { out.show("Close", it) }
        InstallWords.cancel().let { out.show("Cancel", it) }
        InstallWords.doneLabel().let { out.show("Done", it) }
        InstallWords.partOfRequestLabel().let { out.show("Part of request", it) }
        InstallWords.includedWithParentLabel().let { out.show("Included with parent", it) }
        InstallWords.connectHeading().let { out.show("Connect heading", it) }
        out.show("Approve before some", InstallWords.approveBeforeNote(true))
        out.show("Approve before none", InstallWords.approveBeforeNote(false))

        out.show("Expires", InstallWords.expires(End.At(3_600_000L), 0L)?.words)
        out.show("Expires minutes", InstallWords.expires(End.At(300_000L), 0L)?.words)
        assertNull(InstallWords.expires(End.At(100L), 200L))
        out.show("End unknown", InstallWords.endNote(End.NotKnown))
        out.show("End null", InstallWords.endNote(null))

        // How the sheet stands.
        val comp = io.cortexkit.alfonso.bridge.install.Computer("m1", "studio", false)
        val sampleRefusal: Refusal = Refusal.NotAllowed
        out.showEach("Checking", InstallWords.state(InstallState.Checking, "studio"))
        out.showEach("Reviewing", InstallWords.state(InstallState.Reviewing, "studio"))
        out.showEach("Signing", InstallWords.state(InstallState.Signing, "studio"))
        out.showEach("Saving", InstallWords.state(InstallState.Saving, "studio", kind = PackageKind.Plugin, what = What.Add))
        out.showEach("Saving approval", InstallWords.state(InstallState.Saving, "studio", kind = PackageKind.Plugin, what = What.ApproveHere))
        out.showEach("No reply asking", InstallWords.state(InstallState.NoReply(true), "studio"))
        out.showEach("No reply not asking", InstallWords.state(InstallState.NoReply(false), "studio"))
        assertEquals(
            listOf("No reply yet. studio didn’t answer.", "Check whether the installation was saved."),
            InstallWords.state(InstallState.NoReply(false), "studio").map(::sayText),
        )
        assertEquals("Looking whether it was installed…", sayText(InstallWords.state(InstallState.NoReply(true), "studio")[1]))
        out.showEach("Never arrived", InstallWords.state(InstallState.NeverArrived, "studio"))
        out.showEach("Saved flow", InstallWords.state(InstallState.Saved(Saved("5.0.0", listOf(comp to Here.Ready))), "studio", kind = PackageKind.Flow))
        out.showEach("Saved persona", InstallWords.state(InstallState.Saved(Saved("1.0.0", listOf(comp to Here.Ready))), "studio", kind = PackageKind.Persona))
        assertEquals("No Fonso has been hired.", sayText(InstallWords.state(InstallState.Saved(Saved("1.0.0", emptyList())), "studio", kind = PackageKind.Persona)[1]))
        out.showEach("Refused", InstallWords.state(InstallState.Refused(sampleRefusal), "studio"))
        out.showEach("NotSent state", InstallWords.state(InstallState.NotSent(NotSent.NoWay), "studio"))

        listOf<Here>(Here.Ready, Here.Waiting(listOf("Automations")), Here.Waiting(emptyList()), Here.NeedsApproval, Here.NotAvailable, Here.NotKnown, Here.Offline)
            .forEach { here -> out.show("Here $here", InstallWords.here(here)) }

        for (ns in listOf(NotSent.NotStored, NotSent.NoWay, NotSent.Expired)) {
            out.show("NotSent $ns", InstallWords.notSent(ns, "studio"))
        }
        for (f in listOf<Failure>(
            Failure.NoAnswer, Failure.NotReadable, Failure.OldReview,
            Failure.FileMismatch("@example/flow"), Failure.Refused(Refusal.Declined),
        )) {
            out.showEach("Failure $f", InstallWords.failureLines(f, "studio"))
            out.show("Failure title $f", InstallWords.failureTitle(f, "studio"))
        }

        // Why nobody can say yes.
        assertNull(InstallWords.noYes(null))
        assertNull(InstallWords.noYes(NoYes.ReadingTicks))
        assertNull(InstallWords.noYes(NoYes.AllowMoreAccess))
        val reviewWithChoices = FourthReviews.sampleReview().copy(
            choices = listOf(Choices("pick", "Pick your rooms", null, listOf("@example/flow" to "1.0"), ChoiceKind.Destination, 1, 3, listOf(Choice("a", "Room A", false)))),
        )
        val noYesList = listOf<NoYes>(
            NoYes.NoComputerName, NoYes.NotWhatWasAsked, NoYes.ForAProposal, NoYes.UpdateTheApp(2),
            NoYes.NotClear(1), NoYes.Hidden(2), NoYes.Incomplete(1), NoYes.Incomplete(3),
            NoYes.FlowUpdate("@example/flow", FlowUpdateWhy.NotCompared),
            NoYes.FlowUpdate("@example/flow", FlowUpdateWhy.ErasesValues),
            NoYes.Expired, NoYes.TicksNotRead, NoYes.CannotSign(Pale.ComputerTooOld), NoYes.CannotSign(Pale.NotReadYet),
            NoYes.TooLarge, NoYes.Choose("pick", 1, 3, 0), NoYes.Choose("other", 2, 4, 1),
        )
        noYesList.forEach { ny -> out.show("NoYes $ny", InstallWords.noYes(ny, reviewWithChoices, "studio")) }
        // The sentence at the button names the list, because it stands away from it. Ten things can be chosen there.
        val rooms = reviewWithChoices.copy(choices = listOf(reviewWithChoices.choices.single().copy(options = List(10) { Choice("r$it", "Room $it", false) })))
        fun rooms(least: Long, most: Long) = out.show("Choose $least to $most", InstallWords.noYes(NoYes.Choose("pick", least, most, 0), rooms, "studio"))
        rooms(0, 0)
        rooms(0, 3)
        rooms(2, 2)
        rooms(1, 2)
        rooms(1, 10)
        assertEquals("Choose 2 to 4 in “Pick your rooms”", rooms(2, 4))
        assertEquals(
            "studio couldn’t check everything: 1 package is missing.",
            sayText(InstallWords.noYes(NoYes.Incomplete(1), null, "studio")!!),
        )
        assertEquals(
            "studio couldn’t check everything: 0 packages are missing.",
            sayText(InstallWords.noYes(NoYes.Incomplete(0), null, "studio")!!),
        )

        // Line at the bottom.
        val lines = listOf<Line>(
            Line.ReviewChanged, Line.NotSent(NotSent.NotStored), Line.NoAnswer, Line.PermissionsChanged,
            Line.NothingApproved, Line.NoCheck(NoCheck.Other), Line.Signed(SignedLine.NotVerified),
        )
        lines.forEach { line -> out.show("Line $line", InstallWords.line(line, "studio")) }
        assertEquals("The review changed. This is what holds now.", sayText(InstallWords.line(Line.ReviewChanged)))

        for (n in listOf(0L, 1L, 2L)) out.show("Permissions count $n", InstallWords.permissionsCount(Permissions(n, 8, null, 1000)))
        out.show("Permissions size", InstallWords.permissionsSize(Permissions(2, 8, 5 * 1024 * 1024L, 10L)))
        out.show("Permissions too many", InstallWords.permissionsTooMany(Permissions(9, 8, null, 1000)))
        assertNull(InstallWords.permissionsTooMany(Permissions(2, 8, null, 1000)))
        val choosing = Choosing("pick", listOf("f1", "f2"), listOf("f1"))
        out.show("Only here yes", InstallWords.onlyHere(choosing, "f1", "studio"))
        assertNull(InstallWords.onlyHere(choosing, "f2", "studio"))
        val asked = Asked("studio", What.Add, PackageKind.Plugin, "@example/notion", "1.0.0", null, "Notion")
        out.show("Under way", InstallWords.underWay(UnderWay(asked, InstallState.Saving, true)))
        assertNull(InstallWords.underWay(UnderWay(asked, InstallState.Reviewing, false)))
        out.show("Changed banner", InstallWords.line(Line.ReviewChanged))

        // Refusals: every one.
        val refusals = listOf<Refusal>(
            Refusal.Changed, Refusal.Replaced, Refusal.Expired, Refusal.NotThere,
            Refusal.Incomplete(listOf(NotChecked("@a/p", "1", null, "module_off"))), Refusal.ForAProposal,
            Refusal.Declined, Refusal.NobodyToAsk("no_key"), Refusal.NotNeeded, Refusal.WrongChoice("pick"),
            Refusal.OtherPermissions, Refusal.Applying, Refusal.KeyWasUsed, Refusal.TooLarge(listOf("@a/p" to "1")),
            Refusal.ModuleSilent("prefrontal"), Refusal.ModuleSilent(null),
            Refusal.ModuleRefused("cerebellum", listOf("@a/p")), Refusal.ModuleRefused(null, listOf("@a/p")),
            Refusal.ModuleBroken("plexus", "@a/p"), Refusal.ModuleBroken(null, null),
            Refusal.HeldByAnother("@a/p", listOf("@b/q")), Refusal.NeedsNewerApp("feature_x"), Refusal.NotAllowed, Refusal.Other("future_code"),
        )
        refusals.forEach { r -> out.show("Refusal ${r::class.simpleName}", InstallWords.refusal(r, "studio")) }
        InstallWords.refusalPackages(listOf("@example/notion" to "2.0.0", "@example/slack" to "1.4.0")).forEach { line -> out.showLine("Too large pkg", line) }

        // NotChecked codes.
        val codes = listOf("capability_missing", "consumer_unavailable", "module_off", "no_consumer", "dependent_skipped", "role_not_provided", "brand_new_code")
        val items = codes.flatMap { code ->
            listOf(NotChecked("@cortexkit/flow-keeper", "2.1.0", "basal", code), NotChecked("@cortexkit/flow-keeper", "2.1.0", null, code))
        }
        items.forEach { item -> out.show("NotChecked ${item.code} mod=${item.module != null}", InstallWords.notCheckedLine(item, ComputerName("studio", null))) }
        out.showEach("NotChecked cut at 5", InstallWords.notCheckedLines(items, ComputerName("studio", null), limit = 5))
        out.show("NotChecked empty", InstallWords.notCheckedLines(emptyList(), null).firstOrNull())

        // Review packages and groups.
        listOf(
            Status.Added to false, Status.Present to false, Status.Present to true,
            Status.Updated("1.0.0") to false, Status.Removed to false, Status.Other("new_status") to false,
        ).forEach { (s, needs) -> out.show("Status $s needs=$needs", InstallWords.status(s, needs)) }
        assertEquals("There already", sayText(InstallWords.status(Status.Present)))

        out.show("Publisher certified", InstallWords.publisherLine(From.Publisher("@cortexkit", "fp", true), "5.0.0"))
        out.show("Publisher update", InstallWords.publisherLine(From.Publisher("@cortexkit", "fp", true), "5.0.0", "4.8.0"))
        out.show("Publisher outside", InstallWords.publisherLine(From.Publisher("@other", "fp2", false), "1.2.0"))
        out.show("Publisher GitHub", InstallWords.publisherLine(From.GitHub("abc123"), "a1b2c3"))
        assertEquals("CortexKit · 4.8.0 → 5.0.0", sayText(InstallWords.publisherLine(From.Publisher("@cortexkit", "fp", true), "5.0.0", "4.8.0")))
        assertEquals("CortexKit · 1.0.0", sayText(InstallWords.publisherLine(From.Publisher("@cortexkit", "fp", true), "1.0.0")))
        out.show("From outside certified", InstallWords.fromIsOutside(From.Publisher("@cortexkit", "fp", true)))
        out.show("From outside false", InstallWords.fromIsOutside(From.Publisher("@other", "fp2", false)))
        out.show("From outside github", InstallWords.fromIsOutside(From.GitHub("d")))

        run { val review = FourthReviews.sampleReview()
            review.packages.forEach { pkg ->
                out.showLine("Pkg name", InstallWords.packageNameLine(pkg))
                out.showLines("Pkg summary", InstallWords.packageSummary(pkg))
                out.showLine("Pkg title", InstallWords.subjectTitleLine(review.subject))
                out.showLines("Subject summary", InstallWords.subjectSummary(review.subject))
                InstallWords.packageParents(pkg).forEach { out.showLine("Parent", it) }
                InstallWords.packageSkills(pkg).forEach { out.showLine("Skill", it) }
            }
            out.show("Version label", InstallWords.versionLine(review.subject.version))
            val withProposal = review.copy(proposal = Proposal(askedBy = "fonso-1", hires = null))
            out.show("Requested by known", InstallWords.proposalNote(withProposal) { "Juniper" })
            out.show("Requested by unknown", InstallWords.proposalNote(withProposal) { null })
            assertNull(InstallWords.proposalNote(review.copy(proposal = null)))
            out.showLine("Package version line 2", InstallWords.packageVersionLine("@x/y", "1.0.0"))

            review.sections.forEach { section -> installSection(out, section) }
            review.update?.let { u ->
                u.files.forEach { f -> out.show("Files comparable", InstallWords.filesComparable(f)) }
            }
        }

        // Explicit small objects that don't depend on a random review having everything.
        val neededBy = NeededBy("@example/notion", "2.0.0", "basal")
        val signIn = SignIn(Need("google-workspace", null), listOf(neededBy))
        out.showLine("Need google", InstallWords.needLine(signIn.need))
        out.showLine("Need slack", InstallWords.needLine(Need("slack", null)))
        out.showLine("Need address", InstallWords.needLine(Need("mcp", "https://mcp.example.com")))
        out.showLine("Need provider", InstallWords.needLine(Need("trello", null)))
        out.showLine("Need fallback", InstallWords.needLine(Need("x", " ")))
        InstallWords.neededByLines(signIn).forEach { out.showLine("Needed by", it) }
        out.showLine("Package version line", InstallWords.packageVersionLine("@example/notion", "2.0.0"))

        val choices = Choices("k", "Which calendars?", Prose(listOf(Paragraph(listOf(Part.Words("One or more"))))), listOf("@a/p" to "1.0"), ChoiceKind.Fonsos, 1, 2, listOf(Choice("a", "Work", false), Choice("b", "Work", true)))
        out.showLine("Choice heading", InstallWords.choiceHeading(choices))
        out.showLine("Choice heading blank", InstallWords.choiceHeading(choices.copy(label = " ")))
        InstallWords.choiceNote(choices).forEach { out.showLine("Choice note", it) }
        InstallWords.choicePackages(choices).forEach { out.showLine("Choice package", it) }
        out.show("Choice limit 1..2", InstallWords.choiceLimit(choices))
        out.show("Choice limit exact", InstallWords.choiceLimit(choices.copy(least = 2, most = 2)))
        out.show("Choice limit up to", InstallWords.choiceLimit(choices.copy(least = 0, most = 3)))
        out.show("Choice limit none", InstallWords.choiceLimit(choices.copy(least = 0, most = 0)))
        out.show("Choice limit at least", InstallWords.choiceLimit(choices.copy(least = 1, most = 2, options = choices.options)))
        listOf<ChoiceKind>(ChoiceKind.Ability("magic-context"), ChoiceKind.Destination, ChoiceKind.Fonsos, ChoiceKind.Other("later")).forEach { ck ->
            out.show("ChoiceKind $ck", InstallWords.choiceKind(ck))
        }
        out.showLine("Choice text", InstallWords.choiceText(choices.options[0]))
        out.showLine("Choice text blank", InstallWords.choiceText(Choice("id", " ", false)))
        out.showLine("Choice id", InstallWords.choiceId(choices.options[1]))
        assertNull(InstallWords.choiceId(choices.options[0]))

        Aspect.values().forEach { aspect -> out.show("Aspect $aspect", InstallWords.aspect(aspect)) }
        InstallWords.differenceLines(listOf(Difference("@example/notion", listOf(Aspect.Version, Aspect.Access)))).forEach { (line, aspects) ->
            out.showLine("Difference pkg", line)
            out.showEach("Difference aspects", aspects)
        }
        val wrongs = listOf<Wrong>(Wrong.NotKnown("later"), Wrong.NotKnown(null), Wrong.NotReadable, Wrong.Contradicts, Wrong.Hidden)
        wrongs.forEach { w -> out.show("Wrong $w", InstallWords.wrong(w)) }
        InstallWords.flaws(wrongs.map { Flaw("packages[0]", it) }).forEach { out.show("Flaw", it) }

        out.showLines("Prose", InstallWords.prose(Prose(listOf(Paragraph(listOf(Part.Words("Plain "), Part.Code("\\u202e"), Part.Words(" text")))))))
        out.showLines("Verbatim", InstallWords.verbatim(Prose(listOf(Paragraph(listOf(Part.Words("line one"))), Paragraph(emptyList()), Paragraph(listOf(Part.Words("line three")))))))
        out.showLines("Access lines", InstallWords.accessLines(listOf("Posts in #general")))
        out.showLines("Access lines empty", InstallWords.accessLines(emptyList()))
        assertEquals("Nothing", Finished.text(InstallWords.accessLines(emptyList()).first()))
        out.show("Can read", InstallWords.canReadLabel())
        out.show("Can change", InstallWords.canChangeLabel())
        out.show("Before", InstallWords.beforeLabel())
        out.show("After", InstallWords.afterLabel())
        out.show("Details", InstallWords.detailsLabel())
        out.show("Source", InstallWords.sourceLabel())
        out.show("Compare", InstallWords.compareLabel())
        out.show("Used by", InstallWords.usedByLabel())

        // Text pages.
        val src = TextOf.Source("@example/flow")
        val fls = TextOf.Files("@example/flow")
        out.show("Text title src", InstallWords.textTitle(src))
        out.show("Text title files", InstallWords.textTitle(fls))
        out.show("Loading src", InstallWords.textState(TextState.Loading(1024, 4096), src))
        out.show("Loading files", InstallWords.textState(TextState.Loading(0, 0), fls))
        assertNull(InstallWords.textState(TextState.Ready, src))
        out.show("Failed src", InstallWords.textState(TextState.Failed, src))
        out.show("Failed files", InstallWords.textState(TextState.Failed, fls))
        out.show("Text loaded", InstallWords.textLoaded(TextState.Loading(1024, 4096)))
        val textPage = TextPage(io.cortexkit.alfonso.bridge.install.TextId(1), src, TextState.Loading(1, 2))
        out.show("Text state page", InstallWords.textState(textPage))
        out.showLine("Text language", InstallWords.textLanguage(TextContent.Source("javascript", Prose(listOf(Paragraph(listOf(Part.Words("let x = 1;"))))))))
        out.showLines("Text source lines", InstallWords.textLines(TextContent.Source("javascript", Prose(listOf(Paragraph(listOf(Part.Words("let x = 1;"))))))))
        assertEquals(emptyList<Line>(), InstallWords.textLines(TextContent.Files(Comparison(emptyList(), false, null))))

        out.show("Comparison cut", InstallWords.comparisonCut(Comparison(emptyList(), true, null)))
        assertNull(InstallWords.comparisonCut(Comparison(emptyList(), false, null)))
        out.show("Files can't compare", InstallWords.filesComparable(Files("@example/flow", Archive("1", "d1"), Archive("2", "d2"), false)))
        assertNull(InstallWords.filesComparable(Files("@example/flow", Archive("1", "d1"), Archive("2", "d2"), true)))
        val fc = FileChange("src/run.js", Changed.Changed, FileState(10, "digest-a"), FileState(20, "digest-b"), Prose(listOf(Paragraph(listOf(Part.Words("+let y = 2;"))))))
        out.showLine("File path", InstallWords.filePath(fc))
        out.showLine("File path blank", InstallWords.filePath(fc.copy(path = " ")))
        out.showLines("File before", InstallWords.fileSide(fc.before))
        out.showLines("File null side", InstallWords.fileSide(null))
        out.showLines("File diff", InstallWords.fileDiff(fc))
        assertNull(InstallWords.fileNoDiff(fc))
        out.show("File no diff", InstallWords.fileNoDiff(fc.copy(lines = null)))

        for (ub in listOf<UsedBy?>(
            null,
            UsedBy(listOf(User("fonso-1", "@example/flow", "auto"), User("fonso-2", "@example/flow", "manual")), total = 5, isCut = true),
            UsedBy(emptyList(), total = 0, isCut = false),
            UsedBy(listOf(User("fonso-1", "@example/flow", "auto")), total = 1, isCut = false),
            UsedBy(listOf(User("fonso-1", "@example/flow", "auto")), total = 2, isCut = false),
        )) {
            out.show("UsedBy total", InstallWords.usedByTotal(ub))
            out.show("UsedBy cut note", InstallWords.usedByCutNote(ub, "studio"))
        }
        val user = User("fonso-1", "@example/flow", "auto")
        out.showLine("User name", InstallWords.userName(user) { "Juniper" })
        out.showLine("User name fallback", InstallWords.userName(user) { null })
        out.showLine("User package", InstallWords.userPackage(user))
        out.show("Detach auto", InstallWords.detach("auto"))
        out.show("Detach other", InstallWords.detach("custom"))

        // Changed and Flow rows.
        listOf<Changed>(Changed.Added, Changed.Removed, Changed.Changed, Changed.Other("later")).forEach { c ->
            val row = FlowRow("Runs", c, null, "Every morning")
            out.showLine("Flow row label", InstallWords.flowRowLabel(row))
            out.show("Flow row change", InstallWords.flowRowChange(row))
            out.showLine("Flow row before", InstallWords.flowRowBefore(row))
            out.showLine("Flow row after", InstallWords.flowRowAfter(row))
            out.show("Changed", InstallWords.changed(c))
        }

        // Access growth: every kind of More, every item branch.
        out.showEach("Access unknown", InstallWords.accessChange(null))
        out.showEach("Access erases", InstallWords.accessChange(AccessChange(emptyList(), true)))
        out.showEach("Access nothing more", InstallWords.accessChange(AccessChange(emptyList(), false)))
        val plain = AccessOperation("plexus", "github_read", null)
        val told = plain.copy(text = Prose(listOf(Paragraph(listOf(Part.Words("Example Forge: Read issues and comments."))))))
        val named = Recipient.Named("fonso-1")
        val mores = listOf(
            More.OperationAdded(plain), More.OperationAdded(told), More.OperationMutates(plain), More.OperationMutates(told), More.ModelSpend(null), More.ModelSpend(told.text),
            More.OperationSpends(plain), More.OperationSpends(told), More.DelegateAdded(plain), More.DelegateAdded(told), More.AdditionalBoards, More.ReadAdditionalBoards,
            More.AdditionalStatus, More.MoreFonsosPerRun(25), More.DifferentFonso, More.NewWorkspace, More.AllWorkspaces, More.AdditionalSummaryRecipient, More.AdditionalRoom,
            More.EndWaits, More.WakeForSummary, More.SummaryWithMessage, More.SilentSummary, More.OwnerNotices, More.AttentionNotices, More.BreakThrough(Recipient.Running),
            More.BreakThrough(Recipient.Audience), More.BreakThrough(named), More.RoomMentions("#tidepool"), More.ReadFacts, More.FactsAbout(named), More.ReadFactsText,
            More.FactsAbout(Recipient.Running), More.FactsAbout(Recipient.Audience), More.Claim(Recipient.Audience, "task"), More.Claim(named, "task"),
            More.Claim(Recipient.Running, "task"), More.FolderAdded("/Users/mila/harbour"), More.FolderWider("/Users/mila/harbour"), More.FolderWrite("/Users/mila/harbour"),
            More.SiteAdded("api.example.com"), More.SiteMethod("api.example.com", "POST"), More.KeyAdded, More.KeyWider, More.PrivateProvider("external-model"),
            More.SpendingLimitRemoved, More.MoreSpendingPerRun, More.MoreSpending, More.ShorterSpendingWindow, More.EventTrigger("orders"), More.TemplateSettingsChanged, More.TemplateChanged,
        )
        mores.forEach { m -> out.show("More $m", InstallWords.moreLine(m)) }
        assertEquals("Can use a new operation of Example Forge: Read issues and comments.", Finished.text(InstallWords.moreLine(More.OperationAdded(told))))
        assertEquals("Can use a new operation: “plexus.github_read”", Finished.text(InstallWords.moreLine(More.OperationAdded(plain))))
        // The exact name stands there whatever the publisher says about the operation.
        for (more in listOf(More.OperationAdded(told), More.OperationMutates(told), More.OperationSpends(told), More.DelegateAdded(told))) assertEquals("plexus.github_read", InstallWords.moreName(more))
        val box = AccessBox("@example/activity", Prose(listOf(Paragraph(listOf(Part.Words("GitHub activity"))))), mores, false)
        assertEquals("GitHub activity can do more after this update", out.show("Access title", InstallWords.accessTitle(box)))
        assertEquals("Allow more access for GitHub activity", out.show("Access box", InstallWords.accessAllow(box)))
        assertEquals("Allow more access for “@example/activity”", Finished.text(InstallWords.accessAllow(box.copy(title = Prose(emptyList())))))
        out.showEach("Access with more", InstallWords.accessChange(AccessChange(listOf(mores.first()), false)))

        // Plugins.
        val service = Service("Notion", "https://api.notion.com", Tools.Reviewed(4, 2), listOf(Scope("read", "Read pages")))
        out.showLines("Plugin service none", InstallWords.pluginServiceLines(null))
        out.showLines("Plugin service some", InstallWords.pluginServiceLines(service))
        listOf(Tools.Reviewed(0, 0), Tools.Reviewed(1, 1), Tools.Reviewed(2, 3), Tools.FromTheServer, Tools.Other("new_tools")).forEach { t ->
            out.show("Plugin tools $t", InstallWords.pluginTools(t))
            InstallWords.pluginToolFacts(t).forEach { (label, value) -> out.show("Tool fact label", label); out.show("Tool fact value", value) }
        }
        out.showLine("Scope label", InstallWords.scopeText(Scope("s.read", "Read things")))
        out.showLine("Scope code only", InstallWords.scopeText(Scope("s.read", null)))
        out.showLine("Scope nothing", InstallWords.scopeText(Scope(" ", " ")))
        out.showLine("Scope code", InstallWords.scopeCode(Scope("s.read", null)))
        assertNull(InstallWords.scopeMark(ScopeRow(Scope("s", null), null)))
        listOf(Mark.New, Mark.Removed, Mark.Kept).forEach { m -> out.show("Mark $m", InstallWords.scopeMark(ScopeRow(Scope("s", null), m))) }

        val plugin = Plugin("@example/notion", "2.0", service, listOf(ScopeRow(Scope("s", "Read"), Mark.New)), listOf(Need("notion", "https://notion.so")), listOf(sampleProse), PluginUpdate("1.0", true, emptyList()))
        out.show("Keeps access yes", InstallWords.keepsAccess(PluginUpdate("1.0", true, emptyList()), true))
        out.show("Keeps access no service", InstallWords.keepsAccess(PluginUpdate("1.0", false, emptyList()), false))
        out.show("Keeps access loses signin", InstallWords.keepsAccess(PluginUpdate("1.0", false, emptyList()), true))
        out.show("Plugin update note", InstallWords.pluginUpdateNote(plugin))
        InstallWords.flowWarnings(io.cortexkit.alfonso.bridge.install.Flow("@f", "1", false, sampleProse, sampleProse, sampleProse, sampleProse, listOf("reads"), emptyList(), listOf(sampleProse), emptyList(), io.cortexkit.alfonso.bridge.install.Source("js", 10, "d"), null)).forEach { out.showLine("Flow warning", it) }
        InstallWords.pluginWarnings(plugin).forEach { out.showLine("Plugin warning", it) }
        assertNull(InstallWords.pluginUpdateNote(plugin.copy(update = null)))

        val paRead = PluginAction(Risk.Read, asksFirst = true, targets = listOf("email"), title = "Read mail", sendsEmail = false, isUnavailable = false, returnsCredentials = false, hasLimitedInputs = false)
        val paWrite = PluginAction(Risk.Write, asksFirst = false, targets = listOf("web.host", "calendar"), title = "Write events", sendsEmail = false, isUnavailable = true, returnsCredentials = true, hasLimitedInputs = true)
        val paMail = PluginAction(Risk.Destructive, asksFirst = true, targets = emptyList(), title = null, sendsEmail = true, isUnavailable = false, returnsCredentials = false, hasLimitedInputs = false)
        listOf(Risk.Read, Risk.Write, Risk.Destructive, Risk.Other("later")).forEach { r -> out.show("Risk $r", InstallWords.risk(r)) }
        out.show("Targets one", InstallWords.targetLine(listOf("email")))
        out.show("Targets many", InstallWords.targetLine(listOf("email", "web.host", "other-kind", "email")))
        assertNull(InstallWords.targetLine(emptyList()))
        for (pa in listOf(paRead, paWrite, paMail)) out.showEach("Action lines", InstallWords.actionLines(pa))

        val pluginRows = listOf<PluginRow>(
            PluginRow.ServiceAdded(service), PluginRow.ServiceRemoved(service),
            PluginRow.Address("https://old.example", "https://new.example"),
            PluginRow.Tools("reviewed", "from_server"),
            PluginRow.Tools("custom before", "custom after"),
            PluginRow.SignIn(Need("google-workspace", null), Need("slack", null)),
            PluginRow.SignIn(Need("google-workspace", null), Need("google-workspace", null)),
            PluginRow.SignIn(null, Need("slack", null)),
            PluginRow.Action("send_mail", Changed.Changed, paMail, paWrite, listOf("inputs", "destinations", "wording", "preview", "risk_source", "other", "future")),
            PluginRow.Action(" ", Changed.Added, null, paMail.copy(title = null), emptyList()),
            PluginRow.ServiceAdded(service.copy(name = " ")),
        )
        pluginRows.forEach { row ->
            out.show("Plugin row mark", InstallWords.pluginRowMark(row))
            out.showLine("Plugin row title", InstallWords.pluginRowTitle(row))
            out.showLines("Plugin row before", InstallWords.pluginRowBefore(row))
            out.showLines("Plugin row after", InstallWords.pluginRowAfter(row))
        }
        listOf("inputs", "destinations", "wording", "preview", "risk_source", "other", "unknown_reason").forEach { r ->
            InstallWords.alsoChanged(listOf(r)).forEach { out.show("Also $r", it) }
        }

        // Walk core-invented sheets, reviews and texts too.
        val pages = FourthPages(99).catalogs(30) { it.sheet != null }
        pages.forEach { p ->
            val sheet = p.sheet ?: return@forEach
            InstallWords.state(sheet).forEach { out.show("Core sheet state", it) }
            out.show("Core sheet yes", InstallWords.yes(sheet.asked.what, sheet.computer.name, sheet.asksTwice, Means.Fingerprint))
            out.show("Core sheet title", InstallWords.title(sheet.asked))
            InstallWords.noYes(sheet)?.let { out.show("Core sheet noYes", it) }
            sheet.line?.let { out.show("Core sheet line", InstallWords.line(it, sheet.computer.name)) }
            sheet.text?.let { tp ->
                out.show("Core text title", InstallWords.textTitle(tp.of))
                out.show("Core text state", InstallWords.textState(tp))
            }
        }

        // What stands on the pages whatever has happened.
        for (fixed in listOf(R.string.pkg_persona_note, R.string.pkg_runs, R.string.pkg_explanation, R.string.pkg_checksum, R.string.pkg_scopes_note, R.string.pkg_actions_changed)) out.show("Fixed", say(fixed))
        out.show("Scopes", InstallWords.scopesLabel(isUpdate = false))
        out.show("Scopes of an update", InstallWords.scopesLabel(isUpdate = true))
        val added = InstallWords.flowRowValues(FlowRow("Can change", Changed.Added, null, "Posts to one room"))
        out.showEach("Flow row values", added)
        assertEquals(listOf("Before: Nothing", "Now: Posts to one room"), added.map(Finished::text))
        val cut = UsedBy(listOf(User("a", "p", "auto"), User("a", "q", "auto"), User("b", "p", "auto")), 5, isCut = true)
        assertEquals("Used by at least 2 Fonsos", Finished.text(InstallWords.usedByHeading(cut)))
        assertEquals("Used by 2 Fonsos", Finished.text(InstallWords.usedByHeading(cut.copy(isCut = false))))
        assertEquals("Show all 2", Finished.text(InstallWords.showAll(cut)))

        // A screen takes it from the resources by itself.
        out.show("Above the button until the rows were read", say(R.string.pkg_scroll_to_the_end))
        out.write("install-story", "pkg_")
    }

    private fun installSection(out: FourthSupport, section: Section) {
        out.showLine("Section label", InstallWords.sectionLabel(section))
        InstallWords.sectionProseLines(section).forEach { out.showLine("Section text", it) }
        when (val content = section.content) {
            is Content.Flows -> content.flows.forEach { flow ->
                InstallWords.prose(flow.title).forEach { out.showLine("Flow title", it) }
                InstallWords.prose(flow.purpose).forEach { out.showLine("Flow purpose", it) }
                InstallWords.prose(flow.runs).forEach { out.showLine("Flow runs", it) }
                InstallWords.prose(flow.explanation).forEach { out.showLine("Flow explanation", it) }
                InstallWords.accessLines(flow.canRead).forEach { out.showLine("Flow canRead", it) }
                InstallWords.accessLines(flow.canChange).forEach { out.showLine("Flow canChange", it) }
                InstallWords.sourceInfo(flow.source)?.let { out.showLine("Flow language", it) }
                flow.update?.let { u ->
                    InstallWords.flowUpdateChanges(u).forEach { out.showLine("Flow update changes", it) }
                    InstallWords.accessChange(u.access).forEach { out.show("Flow update access", it) }
                }
            }
            is Content.Plugins -> Unit
            is Content.Text -> Unit
        }
    }

    private fun sayText(sentence: Sentence): String = Finished.text(sentence)
}
