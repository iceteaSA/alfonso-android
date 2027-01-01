package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.approval.Paragraph
import io.cortexkit.alfonso.bridge.approval.Part
import io.cortexkit.alfonso.bridge.install.AccessChange
import io.cortexkit.alfonso.bridge.install.AccessOperation
import io.cortexkit.alfonso.bridge.install.Archive
import io.cortexkit.alfonso.bridge.install.Choice
import io.cortexkit.alfonso.bridge.install.ChoiceKind
import io.cortexkit.alfonso.bridge.install.Choices
import io.cortexkit.alfonso.bridge.install.Changed
import io.cortexkit.alfonso.bridge.install.Changelog
import io.cortexkit.alfonso.bridge.install.ChangelogEntry
import io.cortexkit.alfonso.bridge.install.Comparison
import io.cortexkit.alfonso.bridge.install.Content
import io.cortexkit.alfonso.bridge.install.Files
import io.cortexkit.alfonso.bridge.install.Flow
import io.cortexkit.alfonso.bridge.install.FlowUpdate
import io.cortexkit.alfonso.bridge.install.From
import io.cortexkit.alfonso.bridge.install.More
import io.cortexkit.alfonso.bridge.install.Need
import io.cortexkit.alfonso.bridge.install.NeededBy
import io.cortexkit.alfonso.bridge.install.NotChecked
import io.cortexkit.alfonso.bridge.install.PackageKind
import io.cortexkit.alfonso.bridge.install.Package as ReviewPackage
import io.cortexkit.alfonso.bridge.install.Plugin
import io.cortexkit.alfonso.bridge.install.PluginAction
import io.cortexkit.alfonso.bridge.install.PluginRow
import io.cortexkit.alfonso.bridge.install.PluginUpdate
import io.cortexkit.alfonso.bridge.install.Proposal
import io.cortexkit.alfonso.bridge.install.Prose
import io.cortexkit.alfonso.bridge.install.Review
import io.cortexkit.alfonso.bridge.install.Risk
import io.cortexkit.alfonso.bridge.install.Row as FlowRow
import io.cortexkit.alfonso.bridge.install.Scope
import io.cortexkit.alfonso.bridge.install.ScopeRow
import io.cortexkit.alfonso.bridge.install.Section
import io.cortexkit.alfonso.bridge.install.Service
import io.cortexkit.alfonso.bridge.install.SignIn
import io.cortexkit.alfonso.bridge.install.Status
import io.cortexkit.alfonso.bridge.install.Subject
import io.cortexkit.alfonso.bridge.install.Tools
import io.cortexkit.alfonso.bridge.install.Update as ReviewUpdate
import io.cortexkit.alfonso.bridge.install.UsedBy
import io.cortexkit.alfonso.bridge.install.User

/** An invented review in the shape of the samples of `phone-install`, with flows, a plugin, sign-ins and choices. */
object FourthReviews {
    private fun prose(text: String) = Prose(listOf(Paragraph(listOf(Part.Words(text)))))

    fun sampleReview(proposal: Proposal? = null): Review {
        val flow = Flow(
            `package` = "@example/flow-tide",
            version = "2.0.0",
            isPresent = false,
            title = prose("Tide keeper"),
            purpose = prose("Watches the harbour tides"),
            runs = prose("Every morning at six"),
            explanation = prose("Reads tide tables and writes a note."),
            canRead = listOf("Tide tables for two ports"),
            canChange = listOf("Notes on the project board"),
            warnings = listOf(prose("May post when a tide is higher than usual.")),
            more = listOf("Notifies" to "Posts in #harbour"),
            source = io.cortexkit.alfonso.bridge.install.Source("javascript", 2048, "digest-source"),
            update = FlowUpdate(
                from = 4,
                changes = prose("Checks two more ports"),
                rows = listOf(FlowRow("Runs", Changed.Changed, "Every morning", "Every two hours")),
                access = AccessChange(listOf(More.OperationAdded(AccessOperation("tides", "read_extra", null))), erasesValues = false),
            ),
        )
        val service = Service(
            "Harbour API", "https://api.harbour.example", Tools.Reviewed(reads = 3, writes = 2),
            listOf(Scope("harbour.read", "Read harbour reports")),
        )
        val pluginAction = PluginAction(
            risk = Risk.Read, asksFirst = false, targets = listOf("web.host"), title = "Read tides",
            sendsEmail = false, isUnavailable = false, returnsCredentials = false, hasLimitedInputs = false,
        )
        val plugin = Plugin(
            `package` = "@example/harbour-plugin",
            version = "1.4.0",
            service = service,
            scopes = listOf(ScopeRow(Scope("harbour.read", "Read harbour reports"), mark = io.cortexkit.alfonso.bridge.install.Mark.Kept)),
            needs = listOf(Need("mcp", "https://api.harbour.example")),
            warnings = listOf(prose("Needs a sign-in on the computer.")),
            update = PluginUpdate(
                from = "1.3.0",
                keepsAccess = true,
                rows = listOf(
                    PluginRow.Action("read_tides", Changed.Added, null, pluginAction, listOf("inputs")),
                    PluginRow.Address("https://old.harbour.example", "https://api.harbour.example"),
                ),
            ),
        )
        val flowPkg = ReviewPackage(
            name = "@example/flow-tide", version = "2.0.0", kind = PackageKind.Flow, status = Status.Added,
            from = From.Publisher("@cortexkit", "fp-1", true), parents = emptyList(), summary = prose("A flow for the tides."),
            skills = listOf("tide-notes"), needsApprovalHere = false,
            changelog = Changelog(listOf(ChangelogEntry("2.0.0", listOf(prose("Reads the tides of every harbour.")))), earlierAreMissing = false),
        )
        val pluginPkg = ReviewPackage(
            name = "@example/harbour-plugin", version = "1.4.0", kind = PackageKind.Plugin,
            status = Status.Updated("1.3.0"), from = From.Publisher("@harbour", "fp-2", false),
            parents = listOf("@example/flow-tide"), summary = prose("Talks to the harbour service."),
            skills = emptyList(), needsApprovalHere = true,
            changelog = Changelog(listOf(ChangelogEntry("1.4.0", listOf(prose("Small fixes.")))), earlierAreMissing = true),
        )
        val textSection = Section(
            module = "basal", label = "Notes from the checker",
            content = Content.Text(prose("Read the source before you say yes."), listOf("@example/flow-tide" to "2.0.0")),
        )
        return Review(
            id = "review-1",
            digest = "digest-review",
            subject = Subject(PackageKind.Flow, "@example/flow-tide", "2.0.0", "Tide keeper", prose("A flow that watches tides.")),
            proposal = proposal,
            isComplete = true,
            notChecked = listOf(NotChecked("@example/small-skill", "0.3.0", "basal", "consumer_unavailable")),
            packages = listOf(flowPkg, pluginPkg),
            sections = listOf(
                textSection,
                Section(module = "basal", label = "Flows", content = Content.Flows(listOf(flow))),
                Section(module = "plexus", label = "Plugins", content = Content.Plugins(listOf(plugin))),
            ),
            signIns = listOf(SignIn(Need("google-workspace", null), null, listOf(NeededBy("@example/harbour-plugin", "1.4.0", "plexus")))),
            choices = listOf(
                Choices("fonsos", "For which Fonsos?", prose("Choose at least one"), listOf("@example/flow-tide" to "2.0.0"), ChoiceKind.Fonsos, 1, 2, listOf(
                    Choice("juniper", "Juniper", false), Choice("wren", "Wren", false),
                )),
            ),
            update = ReviewUpdate(
                files = listOf(Files("@example/flow-tide", Archive("1.0.0", "d1"), Archive("2.0.0", "d2"), canBeCompared = true)),
                usedBy = UsedBy(listOf(User("fonso-1", "@example/flow-tide", "auto")), total = 2, isCut = true),
                addsNoAccess = true,
            ),
            flaws = emptyList(),
        )
    }
}
