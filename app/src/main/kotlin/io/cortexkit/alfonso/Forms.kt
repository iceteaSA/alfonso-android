package io.cortexkit.alfonso

import android.os.Bundle
import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.FeaturePage
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.SavedForm
import io.cortexkit.alfonso.bridge.changes.Words
import io.cortexkit.alfonso.bridge.features.HiringAt
import io.cortexkit.alfonso.bridge.features.Open
import io.cortexkit.alfonso.bridge.features.OpenHiring
import io.cortexkit.alfonso.bridge.makeup.Tab
import io.cortexkit.alfonso.bridge.members.Draft
import io.cortexkit.alfonso.bridge.members.Joins
import io.cortexkit.alfonso.bridge.members.Named
import io.cortexkit.alfonso.navigation.Destination
import kotlinx.coroutines.flow.StateFlow
import io.cortexkit.alfonso.bridge.members.Open as OpenMembers
import io.cortexkit.alfonso.bridge.members.Page as MembersAt

/**
 * A form that isn't lost when Android ends the app behind the person. The core gives the bytes in the form's page, and nobody else reads them.
 *
 * @property name of its part in what Android keeps.
 * @property pages where the core's pages of this feature come.
 * @property pack what is on this page. Null when nothing is filled in. It receives the key of the opening that holds the page.
 * @property opens what [Needs.OfFeature.about] says of the page, and with what the feature is opened then. Null when the bytes make no sense.
 */
internal class Form<P : Any>(
    val name: String, val pages: (Core) -> StateFlow<FeaturePage<P>?>, private val pack: (P, Any?) -> Bundle?, val opens: (Bundle) -> Pair<Any, Open>?,
) {
    constructor(name: String, pages: (Core) -> StateFlow<FeaturePage<P>?>, keeps: (P) -> Bundle?, opens: (Bundle) -> Pair<Any, Open>?) :
        this(name, pages, { page, _ -> keeps(page) }, opens)

    /** What Android has given back. It counts until the page has come that was opened with it, because until then nobody else has it. */
    private var kept: Pair<Any, Bundle>? = null

    fun keeps(page: P, about: Any? = null) = pack(page, about)

    fun goesOn(all: Bundle, open: OpenPages) {
        val its = all.getBundle(name) ?: return
        val (about, with) = opens(its) ?: return
        kept = about to its
        open.goesOnWith(about, with)
    }

    fun keeps(all: Bundle, core: Core, open: OpenPages) {
        val page = pages(core).value
        val before = kept?.takeIf { (about, _) -> open.isOnItsWay(about, page?.opening) }
        if (before == null) kept = null
        val now = before?.second ?: page?.let { made ->
            open.aboutOf(made.opening)?.let { about -> made.page?.let { keeps(it, about) } }
        }
        if (now != null) all.putBundle(name, now)
    }
}

/** All forms of the app. Whoever builds an area with one adds it. */
internal val forms: List<Form<*>> = listOf(
    Form(
        name = "hiring-form",
        pages = { it.pages.hiring },
        keeps = { page ->
            (page.at as? HiringAt.Form)?.let {
                Bundle().apply {
                    putString("computer", it.computer.text)
                    putByteArray("bytes", it.saved.bytes.array)
                }
            }
        },
        opens = { bundle ->
            val computer = bundle.getString("computer")
            val bytes = bundle.getByteArray("bytes")
            if (computer == null || bytes == null) null
            else HIRING_PAGE to Open.Hiring(OpenHiring.Again(ComputerKey(computer), SavedForm(Bytes(bytes))))
        },
    ),
    // The core has the whole form in its page, so nothing of it is only on the screen.
    Form(
        name = "new-room",
        pages = { it.pages.members },
        keeps = { page ->
            (page.its as? MembersAt.NewRoom)?.newRoomPage?.draft?.takeIf {
                it.title != null || it.fonsos.isNotEmpty() || it.joins != Joins.InviteOnly || it.computer != null
            }?.let { draft ->
                Bundle().apply {
                    putString("title", draft.title?.text)
                    putString("joins", draft.joins.name)
                    putStringArray("fonsos", draft.fonsos.map { it.fonso?.text }.toTypedArray())
                    putStringArray("names", draft.fonsos.map { it.name }.toTypedArray())
                    putString("computer", draft.computer?.text)
                }
            }
        },
        opens = { bundle ->
            val names = bundle.getStringArray("names").orEmpty()
            val fonsos = bundle.getStringArray("fonsos").orEmpty().mapIndexed { at, fonso -> Named(fonso?.let(::FonsoId), names.getOrNull(at)) }
            val joins = Joins.entries.find { it.name == bundle.getString("joins") } ?: Joins.InviteOnly
            NEW_ROOM to Open.Members(OpenMembers.NewRoom(Draft(bundle.getString("title")?.let(::Words), joins, fonsos, bundle.getString("computer")?.let(::ComputerKey))))
        },
    ),
    // What the person has changed on it and not saved. An empty page has nothing to keep.
    Form(
        name = "made-of",
        pages = { it.pages.makeup },
        pack = { page, about ->
            val visit = (about as? MakeupVisit)?.takeIf { it.fonso == page.fonso.id }?.visit
            if (visit == null) null else page.draft?.let {
                Bundle().apply {
                    putString("fonso", page.fonso.id.text)
                    putString("tab", page.rows?.tab?.name)
                    putInt("visit", visit)
                    putByteArray("bytes", it.array)
                }
            }
        },
        opens = { bundle ->
            val fonso = bundle.getString("fonso")
            val bytes = bundle.getByteArray("bytes")
            val tab = Tab.entries.find { it.name == bundle.getString("tab") } ?: Tab.Tools
            // What an older version has kept has no visit. That's 0, the first one.
            if (fonso == null || bytes == null) null
            else madeOf(Destination.MadeOf(FonsoId(fonso), tab, visit = bundle.getInt("visit")), Bytes(bytes)).run { about to open }
        },
    ),
)
