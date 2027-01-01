// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.flat.InMakeupSkillWish as FlatInMakeupSkillWish
import io.cortexkit.alfonso.bridge.flat.InMakeupSkillWishVariant as FlatInMakeupSkillWishVariant
import io.cortexkit.alfonso.bridge.flat.InMakeupTap as FlatInMakeupTap
import io.cortexkit.alfonso.bridge.flat.InMakeupTapVariant as FlatInMakeupTapVariant
import io.cortexkit.alfonso.bridge.makeup.PreviewTab as PreviewTabOfMakeup
import io.cortexkit.alfonso.bridge.makeup.SkillWish as SkillWishOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Tab as TabOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Tap as TapOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Use as UseOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Way as WayOfMakeup

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class MakeupUpReader(private val all: UpReader) {
    private val inMakeupTapSkillWish = FlatInMakeupSkillWish()

    fun inMakeupTab(number: Int): TabOfMakeup = TabOfMakeup.entries[number]

    fun inMakeupWay(number: Int): WayOfMakeup = WayOfMakeup.entries[number]

    fun inMakeupUse(number: Int): UseOfMakeup = UseOfMakeup.entries[number]

    fun inMakeupPreviewTab(number: Int): PreviewTabOfMakeup = PreviewTabOfMakeup.entries[number]

    fun inMakeupTap(from: FlatInMakeupTap): TapOfMakeup = when (val variant = from.variant()) {
        FlatInMakeupTapVariant.Tool -> TapOfMakeup.Tool(tag = from.tag(), on = from.on())
        FlatInMakeupTapVariant.Way -> TapOfMakeup.Way(tag = from.tag(), way = inMakeupWay(from.way()))
        FlatInMakeupTapVariant.ServedBy -> TapOfMakeup.ServedBy(tag = from.tag(), service = from.service())
        FlatInMakeupTapVariant.Single -> TapOfMakeup.Single(tag = from.tag(), name = from.name(), on = from.on())
        FlatInMakeupTapVariant.Flow -> TapOfMakeup.Flow(`package` = from.packageIt(), on = from.on())
        FlatInMakeupTapVariant.Skill -> TapOfMakeup.Skill(
            id = from.id(),
            wish = inMakeupSkillWish(from.wish(inMakeupTapSkillWish)),
            list = from.list(),
        )
        FlatInMakeupTapVariant.Plugin -> TapOfMakeup.Plugin(`package` = from.packageIt(), on = from.on())
        FlatInMakeupTapVariant.Ability -> TapOfMakeup.Ability(id = from.id(), on = from.on())
        FlatInMakeupTapVariant.AbilityChanges -> TapOfMakeup.AbilityChanges(id = from.id(), on = from.on())
        FlatInMakeupTapVariant.Pick -> TapOfMakeup.Pick(ability = from.ability(), section = from.section(), id = from.id())
        else -> throw BadBytes("TapOfMakeup $variant")
    }

    fun inMakeupSkillWish(from: FlatInMakeupSkillWish): SkillWishOfMakeup = when (val variant = from.variant()) {
        FlatInMakeupSkillWishVariant.Default -> SkillWishOfMakeup.Default
        FlatInMakeupSkillWishVariant.To -> SkillWishOfMakeup.To(use = inMakeupUse(from.useIt()))
        else -> throw BadBytes("SkillWishOfMakeup $variant")
    }
}
