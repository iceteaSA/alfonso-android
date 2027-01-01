// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.automations.AutomationKey as AutomationKeyOfAutomations
import io.cortexkit.alfonso.bridge.automations.Filter as FilterOfAutomations
import io.cortexkit.alfonso.bridge.automations.View as ViewOfAutomations
import io.cortexkit.alfonso.bridge.flat.InAutomationsAutomationKey as FlatInAutomationsAutomationKey
import io.cortexkit.alfonso.bridge.flat.InAutomationsFilter as FlatInAutomationsFilter
import io.cortexkit.alfonso.bridge.flat.InAutomationsView as FlatInAutomationsView
import io.cortexkit.alfonso.bridge.flat.InAutomationsViewVariant as FlatInAutomationsViewVariant

/** Each function puts one value into the buffer and returns its place there. */
internal class AutomationsWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inAutomationsView(from: ViewOfAutomations): Int = when (from) {
        is ViewOfAutomations.All -> {
            val search = text(from.search)
            val filter = inAutomationsFilter(from.filter)
            FlatInAutomationsView.startInAutomationsView(to)
            FlatInAutomationsView.addVariant(to, FlatInAutomationsViewVariant.All)
            FlatInAutomationsView.addSearch(to, search)
            FlatInAutomationsView.addFilter(to, filter)
            FlatInAutomationsView.endInAutomationsView(to)
        }
        is ViewOfAutomations.Kind -> {
            val id = text(from.id)
            val filter = inAutomationsFilter(from.filter)
            FlatInAutomationsView.startInAutomationsView(to)
            FlatInAutomationsView.addVariant(to, FlatInAutomationsViewVariant.Kind)
            FlatInAutomationsView.addId(to, id)
            FlatInAutomationsView.addFilter(to, filter)
            FlatInAutomationsView.endInAutomationsView(to)
        }
        is ViewOfAutomations.Paused -> {
            val filter = inAutomationsFilter(from.filter)
            FlatInAutomationsView.startInAutomationsView(to)
            FlatInAutomationsView.addVariant(to, FlatInAutomationsViewVariant.Paused)
            FlatInAutomationsView.addFilter(to, filter)
            FlatInAutomationsView.endInAutomationsView(to)
        }
        is ViewOfAutomations.Templates -> {
            val search = text(from.search)
            FlatInAutomationsView.startInAutomationsView(to)
            FlatInAutomationsView.addVariant(to, FlatInAutomationsViewVariant.Templates)
            FlatInAutomationsView.addSearch(to, search)
            FlatInAutomationsView.endInAutomationsView(to)
        }
        is ViewOfAutomations.Template -> {
            val text = text(from.text)
            FlatInAutomationsView.startInAutomationsView(to)
            FlatInAutomationsView.addVariant(to, FlatInAutomationsViewVariant.Template)
            FlatInAutomationsView.addText(to, text)
            FlatInAutomationsView.endInAutomationsView(to)
        }
        ViewOfAutomations.Removed -> {
            FlatInAutomationsView.startInAutomationsView(to)
            FlatInAutomationsView.addVariant(to, FlatInAutomationsViewVariant.Removed)
            FlatInAutomationsView.endInAutomationsView(to)
        }
    }

    fun inAutomationsFilter(from: FilterOfAutomations): Int {
        val fonsos = places(from.fonsos) { text(it.text) }
        val workspaces = places(from.workspaces) { text(it) }
        FlatInAutomationsFilter.startInAutomationsFilter(to)
        FlatInAutomationsFilter.addFonsos(to, fonsos)
        FlatInAutomationsFilter.addWorkspaces(to, workspaces)
        return FlatInAutomationsFilter.endInAutomationsFilter(to)
    }

    fun inAutomationsAutomationKey(from: AutomationKeyOfAutomations): Int {
        val computer = text(from.computer.text)
        val id = text(from.id)
        FlatInAutomationsAutomationKey.startInAutomationsAutomationKey(to)
        FlatInAutomationsAutomationKey.addComputer(to, computer)
        FlatInAutomationsAutomationKey.addId(to, id)
        return FlatInAutomationsAutomationKey.endInAutomationsAutomationKey(to)
    }
}
