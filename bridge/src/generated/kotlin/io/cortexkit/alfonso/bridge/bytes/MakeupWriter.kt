// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InMakeupSkillWish as FlatInMakeupSkillWish
import io.cortexkit.alfonso.bridge.flat.InMakeupSkillWishVariant as FlatInMakeupSkillWishVariant
import io.cortexkit.alfonso.bridge.flat.InMakeupTap as FlatInMakeupTap
import io.cortexkit.alfonso.bridge.flat.InMakeupTapVariant as FlatInMakeupTapVariant
import io.cortexkit.alfonso.bridge.makeup.SkillWish as SkillWishOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Tap as TapOfMakeup

/** Each function puts one value into the buffer and returns its place there. */
internal class MakeupWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inMakeupTap(from: TapOfMakeup): Int = when (from) {
        is TapOfMakeup.Tool -> {
            val tag = text(from.tag)
            FlatInMakeupTap.startInMakeupTap(to)
            FlatInMakeupTap.addVariant(to, FlatInMakeupTapVariant.Tool)
            FlatInMakeupTap.addTag(to, tag)
            FlatInMakeupTap.addOn(to, from.on)
            FlatInMakeupTap.endInMakeupTap(to)
        }
        is TapOfMakeup.Way -> {
            val tag = text(from.tag)
            FlatInMakeupTap.startInMakeupTap(to)
            FlatInMakeupTap.addVariant(to, FlatInMakeupTapVariant.Way)
            FlatInMakeupTap.addTag(to, tag)
            FlatInMakeupTap.addWay(to, from.way.ordinal)
            FlatInMakeupTap.endInMakeupTap(to)
        }
        is TapOfMakeup.ServedBy -> {
            val tag = text(from.tag)
            val service = text(from.service)
            FlatInMakeupTap.startInMakeupTap(to)
            FlatInMakeupTap.addVariant(to, FlatInMakeupTapVariant.ServedBy)
            FlatInMakeupTap.addTag(to, tag)
            FlatInMakeupTap.addService(to, service)
            FlatInMakeupTap.endInMakeupTap(to)
        }
        is TapOfMakeup.Single -> {
            val tag = text(from.tag)
            val name = text(from.name)
            FlatInMakeupTap.startInMakeupTap(to)
            FlatInMakeupTap.addVariant(to, FlatInMakeupTapVariant.Single)
            FlatInMakeupTap.addTag(to, tag)
            FlatInMakeupTap.addName(to, name)
            FlatInMakeupTap.addOn(to, from.on)
            FlatInMakeupTap.endInMakeupTap(to)
        }
        is TapOfMakeup.Flow -> {
            val packageIt = text(from.`package`)
            FlatInMakeupTap.startInMakeupTap(to)
            FlatInMakeupTap.addVariant(to, FlatInMakeupTapVariant.Flow)
            FlatInMakeupTap.addPackageIt(to, packageIt)
            FlatInMakeupTap.addOn(to, from.on)
            FlatInMakeupTap.endInMakeupTap(to)
        }
        is TapOfMakeup.Skill -> {
            val id = text(from.id)
            val wish = inMakeupSkillWish(from.wish)
            val list = text(from.list)
            FlatInMakeupTap.startInMakeupTap(to)
            FlatInMakeupTap.addVariant(to, FlatInMakeupTapVariant.Skill)
            FlatInMakeupTap.addId(to, id)
            FlatInMakeupTap.addWish(to, wish)
            FlatInMakeupTap.addList(to, list)
            FlatInMakeupTap.endInMakeupTap(to)
        }
        is TapOfMakeup.Plugin -> {
            val packageIt = text(from.`package`)
            FlatInMakeupTap.startInMakeupTap(to)
            FlatInMakeupTap.addVariant(to, FlatInMakeupTapVariant.Plugin)
            FlatInMakeupTap.addPackageIt(to, packageIt)
            FlatInMakeupTap.addOn(to, from.on)
            FlatInMakeupTap.endInMakeupTap(to)
        }
        is TapOfMakeup.Ability -> {
            val id = text(from.id)
            FlatInMakeupTap.startInMakeupTap(to)
            FlatInMakeupTap.addVariant(to, FlatInMakeupTapVariant.Ability)
            FlatInMakeupTap.addId(to, id)
            FlatInMakeupTap.addOn(to, from.on)
            FlatInMakeupTap.endInMakeupTap(to)
        }
        is TapOfMakeup.AbilityChanges -> {
            val id = text(from.id)
            FlatInMakeupTap.startInMakeupTap(to)
            FlatInMakeupTap.addVariant(to, FlatInMakeupTapVariant.AbilityChanges)
            FlatInMakeupTap.addId(to, id)
            FlatInMakeupTap.addOn(to, from.on)
            FlatInMakeupTap.endInMakeupTap(to)
        }
        is TapOfMakeup.Pick -> {
            val ability = text(from.ability)
            val section = text(from.section)
            val id = text(from.id)
            FlatInMakeupTap.startInMakeupTap(to)
            FlatInMakeupTap.addVariant(to, FlatInMakeupTapVariant.Pick)
            FlatInMakeupTap.addAbility(to, ability)
            FlatInMakeupTap.addSection(to, section)
            FlatInMakeupTap.addId(to, id)
            FlatInMakeupTap.endInMakeupTap(to)
        }
    }

    fun inMakeupSkillWish(from: SkillWishOfMakeup): Int = when (from) {
        SkillWishOfMakeup.Default -> {
            FlatInMakeupSkillWish.startInMakeupSkillWish(to)
            FlatInMakeupSkillWish.addVariant(to, FlatInMakeupSkillWishVariant.Default)
            FlatInMakeupSkillWish.endInMakeupSkillWish(to)
        }
        is SkillWishOfMakeup.To -> {
            FlatInMakeupSkillWish.startInMakeupSkillWish(to)
            FlatInMakeupSkillWish.addVariant(to, FlatInMakeupSkillWishVariant.To)
            FlatInMakeupSkillWish.addUseIt(to, from.use.ordinal)
            FlatInMakeupSkillWish.endInMakeupSkillWish(to)
        }
    }
}
