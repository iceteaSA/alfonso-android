package io.cortexkit.alfonso.settings

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.PairedRow
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.SilentReason
import io.cortexkit.alfonso.bridge.computers.ComputerParts
import io.cortexkit.alfonso.bridge.computers.EndWord
import io.cortexkit.alfonso.bridge.computers.InList
import io.cortexkit.alfonso.bridge.computers.NewPart
import io.cortexkit.alfonso.bridge.computers.Opened
import io.cortexkit.alfonso.bridge.computers.Page
import io.cortexkit.alfonso.bridge.computers.PartLine
import io.cortexkit.alfonso.bridge.computers.PartsGroup
import io.cortexkit.alfonso.bridge.computers.Pulls
import io.cortexkit.alfonso.bridge.computers.Served
import io.cortexkit.alfonso.bridge.computers.UpdatesOf
import io.cortexkit.alfonso.bridge.computers.UpdatesPage
import io.cortexkit.alfonso.bridge.computers.UpdatesRow
import io.cortexkit.alfonso.bridge.computers.VersionNotes
import io.cortexkit.alfonso.bridge.join.Proof
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.bridge.sentences.TimeForm
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.ListItem
import io.cortexkit.alfonso.bridge.words.Numbered
import io.cortexkit.alfonso.bridge.words.StyledText
import io.cortexkit.alfonso.bridge.words.Written

internal val birchKey = ComputerKey("birch-key")
internal val oakKey = ComputerKey("oak-key")
internal val willowKey = ComputerKey("willow-key")

/**
 * Three invented computers of one person, as the core tells of them, with the sentences that it has for them in this language.
 *
 * @param now the moment of the pictures.
 */
internal class InventedVersions(private val now: Long, private val language: Language = Language.English) {
    private val isTurkish = language == Language.Turkish
    val birch = PairedRow(birchKey, ComputerName("Birch", null), Reach.Answering, 6, Proof.Accepted, alerts = true)
    val oak = PairedRow(oakKey, ComputerName("Oak server", null), Reach.Answering, 2, Proof.Accepted, alerts = true)
    val willow = PairedRow(willowKey, ComputerName("Willow", null), Reach.Silent(now - 21 * HOUR, SilentReason.NoAnswer), 0, Proof.Accepted, alerts = true)
    val all = listOf(birch, oak, willow)

    private fun says(english: String, turkish: String) = Sentence(language, listOf(Piece.Words(if (isTurkish) turkish else english)))
    private fun version(text: String) = Sentence(language, listOf(Piece.Words(text)))
    private fun updates(count: Int) = says(if (count == 1) "1 update" else "$count updates", "$count güncelleme")
    private val attention = EndWord(says("1 needs attention", "İlgilenilecek bölüm: 1"), needsAttention = true)

    private fun part(id: String, name: String, version: String) =
        PartLine(id, name, version(version), isOlder = false, newestOn = null, wrong = emptyList(), served = null)

    private fun older(id: String, name: String, version: String, newest: String) =
        part(id, name, version).copy(isOlder = true, newestOn = says("Birch has $newest", "Birch bilgisayarında sürüm $newest"))

    private val others = listOf(
        part("striatum", "AI Model Routing", "0.1.11"), part("cingulate", "Approvals", "0.102.0"), part("basal", "Automations", "0.1.7"),
        part("engram", "Backup and Restore", "0.1.8"), part("occipital", "Chat Views", "0.1.7"), part("callosum", "Connected Devices", "0.1.20"),
        part("claustrum", "Credential Vault", "0.14.0"),
        part("gateway", "MCP Gateway", "").copy(version = says("With Service Connections", "Service Connections ile birlikte")),
        part("broca", "Model Runner", "0.4.305"),
    )
    private val otherParts = says("Other parts", "Diğer bölümler")

    fun parts(computer: PairedRow, groups: List<PartsGroup>, below: EndWord? = null, version: String? = "0.25.76", stands: Sentence? = null, isAwaited: Boolean = false) =
        ComputerParts(computer.key, "CortexKit", version, below, computer.name.name.let { says("on $it", "$it bilgisayarında") }, stands, groups, isAwaited)

    /** Two of its parts are older than on Birch. */
    val ofOak = parts(
        oak,
        listOf(
            PartsGroup(
                says("Older than on another computer", "Başka bir bilgisayarda daha yeni"),
                listOf(older("prefrontal", "Agent Coordination", "0.1.20", "0.1.21"), older("aft", "Agent Foundational Toolkit", "0.87.0", "0.88.0")),
            ),
            PartsGroup(otherParts, others),
        ),
        EndWord(says("2 older than on Birch", "2 bölümün sürümü Birch bilgisayarındakinden eski"), needsAttention = false),
    )

    /** Each way in which something can be wrong. */
    val ofBirch = parts(
        birch,
        listOf(
            PartsGroup(
                says("Needs attention", "İlgilenilecek bölümler"),
                listOf(
                    part("engram", "Backup and Restore", "0.1.8").copy(
                        wrong = listOf(says("It isn’t running.", "Çalışmıyor."), says("There isn’t enough room on Birch to make the backup.", "Yedek almak için Birch bilgisayarında yeterli yer yok.")),
                    ),
                    part("broca", "Model Runner", "0.4.305").copy(wrong = listOf(says("It isn’t running.", "Çalışmıyor.")), served = Served("No health report for 40 seconds.")),
                    older("occipital", "Chat Views", "0.1.6", "0.1.7").copy(newestOn = says("Oak server has 0.1.7", "Oak server bilgisayarında sürüm 0.1.7"), served = Served("Replies are slow right now.")),
                ),
            ),
            PartsGroup(otherParts, others.filter { it.part !in setOf("engram", "broca", "occipital") }),
        ),
        EndWord(says("3 parts need attention", "3 bölümle ilgilenmeniz gerekiyor"), needsAttention = true),
        version = "0.25.79",
    )
    val fine = parts(birch, listOf(PartsGroup(otherParts, listOf(part("prefrontal", "Agent Coordination", "0.1.21")) + others)), version = "0.25.80")

    /** One that is off shows what it said last. */
    val ofWillow = parts(
        willow, listOf(PartsGroup(otherParts, others)), version = "0.25.73",
        stands = Sentence(
            language,
            listOf(Piece.Time(now - 21 * HOUR, TimeForm.Moment)).let { at -> if (isTurkish) at + Piece.Words(" itibarıyla çevrimdışı") else listOf(Piece.Words("Off, as of ")) + at },
        ),
    )
    val tooOld = says("Its CortexKit is too old to show its parts here.", "CortexKit sürümü bölümleri burada göstermek için çok eski.")
    val refused = says("Doesn’t show its parts to this device.", "Bölümlerini bu cihazla paylaşmıyor.")
    val notKnown = says("It isn’t known whether it has updates.", "Güncelleme olup olmadığı bilinmiyor.")
    val upToDate = says("Up to date", "Güncel")

    private fun words(vararg lines: String): Written {
        val items = lines.map { ListItem(null, listOf(Block.Paragraph(StyledText(it, emptyList())))) }
        return Written(listOf(Numbered(0, Block.List(null, items))), null)
    }

    val notes = Opened(
        isAwaited = false,
        notes = listOf(
            VersionNotes("0.1.22", words("A question that you answered on the phone goes on at once.", "Rooms keep their place when a Fonso writes.")),
            VersionNotes("0.1.21", words("A plan can be edited before it begins.")),
        ),
        older = null, comesWith = null,
        others = says("Birch has 0.1.21, Oak server 0.1.20, Willow 0.1.18.", "Birch bilgisayarında sürüm 0.1.21, Oak server bilgisayarında 0.1.20, Willow bilgisayarında 0.1.18."),
    )

    private fun new(part: String, name: String, from: String, to: String, opens: Boolean = true) =
        NewPart(part, name, version("$from → $to"), comesWith = null, opens = opens, opened = null)

    val new = listOf(
        new("core", "CortexKit", "0.25.73", "0.25.80"), new("prefrontal", "Agent Coordination", "0.1.18", "0.1.22"),
        new("aft", "Agent Foundational Toolkit", "0.86.0", "0.88.0"), new("broca", "Model Runner", "0.4.304", "0.4.306"),
        new("stdio", "Local MCP Servers", "1.0.0", "2.0.0", opens = false).copy(comesWith = says("Released with CortexKit.", "CortexKit ile birlikte gelir.")),
        new("plexus", "Service Connections", "0.1.5", "0.1.6", opens = false),
    )

    /** The rows with this one open. */
    fun open(part: String?, opened: Opened = notes) = new.map { if (it.part == part) it.copy(opened = opened) else it }
    fun of(computer: PairedRow, end: Sentence?, below: Sentence? = null, served: Served? = null) =
        UpdatesOf(computer.key, end, below, served, isAway = computer.reach != Reach.Answering)

    fun updates(new: List<NewPart> = open(null), computers: List<UpdatesOf> = listOf(of(birch, updates(2)), of(oak, updates(4)), of(willow, updates(9)))) =
        UpdatesPage(says("Updates", "Güncellemeler"), says("Your computers", "Bilgisayarlarınız"), computers, says("What’s new", "Yenilikler"), new)

    val page = Page(
        Pulls.Offered,
        UpdatesRow(says("Updates", "Güncellemeler"), says("For Birch, Oak server and Willow", "Birch, Oak server ve Willow için")),
        listOf(InList(birchKey, attention), InList(oakKey, EndWord(updates(4), needsAttention = false))),
        listOf(ofBirch, ofOak, ofWillow),
        updates(),
    )
}
