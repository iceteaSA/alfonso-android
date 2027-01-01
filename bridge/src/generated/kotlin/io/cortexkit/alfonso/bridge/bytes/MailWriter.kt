// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InMailOnMail as FlatInMailOnMail
import io.cortexkit.alfonso.bridge.flat.InMailOnMailVariant as FlatInMailOnMailVariant
import io.cortexkit.alfonso.bridge.mail.OnMail as OnMailOfMail

/** Each function puts one value into the buffer and returns its place there. */
internal class MailWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inMailOnMail(from: OnMailOfMail): Int = when (from) {
        OnMailOfMail.Back -> {
            FlatInMailOnMail.startInMailOnMail(to)
            FlatInMailOnMail.addVariant(to, FlatInMailOnMailVariant.Back)
            FlatInMailOnMail.endInMailOnMail(to)
        }
        is OnMailOfMail.Pressed -> {
            FlatInMailOnMail.startInMailOnMail(to)
            FlatInMailOnMail.addVariant(to, FlatInMailOnMailVariant.Pressed)
            FlatInMailOnMail.addKey(to, from.key)
            FlatInMailOnMail.endInMailOnMail(to)
        }
        is OnMailOfMail.Picked -> {
            FlatInMailOnMail.startInMailOnMail(to)
            FlatInMailOnMail.addVariant(to, FlatInMailOnMailVariant.Picked)
            FlatInMailOnMail.addKey(to, from.key)
            FlatInMailOnMail.endInMailOnMail(to)
        }
        is OnMailOfMail.Searched -> {
            val text = text(from.text.text)
            FlatInMailOnMail.startInMailOnMail(to)
            FlatInMailOnMail.addVariant(to, FlatInMailOnMailVariant.Searched)
            FlatInMailOnMail.addText(to, text)
            FlatInMailOnMail.endInMailOnMail(to)
        }
        is OnMailOfMail.Touching -> {
            FlatInMailOnMail.startInMailOnMail(to)
            FlatInMailOnMail.addVariant(to, FlatInMailOnMailVariant.Touching)
            FlatInMailOnMail.addTouches(to, from.touches)
            FlatInMailOnMail.endInMailOnMail(to)
        }
        is OnMailOfMail.AddRule -> {
            FlatInMailOnMail.startInMailOnMail(to)
            FlatInMailOnMail.addVariant(to, FlatInMailOnMailVariant.AddRule)
            FlatInMailOnMail.addField(to, from.field.ordinal)
            FlatInMailOnMail.endInMailOnMail(to)
        }
        is OnMailOfMail.RemoveRule -> {
            FlatInMailOnMail.startInMailOnMail(to)
            FlatInMailOnMail.addVariant(to, FlatInMailOnMailVariant.RemoveRule)
            FlatInMailOnMail.addField(to, from.field.ordinal)
            FlatInMailOnMail.endInMailOnMail(to)
        }
        is OnMailOfMail.TypedFrom -> {
            val text = text(from.text.text)
            FlatInMailOnMail.startInMailOnMail(to)
            FlatInMailOnMail.addVariant(to, FlatInMailOnMailVariant.TypedFrom)
            FlatInMailOnMail.addText(to, text)
            FlatInMailOnMail.endInMailOnMail(to)
        }
        OnMailOfMail.EndedFrom -> {
            FlatInMailOnMail.startInMailOnMail(to)
            FlatInMailOnMail.addVariant(to, FlatInMailOnMailVariant.EndedFrom)
            FlatInMailOnMail.endInMailOnMail(to)
        }
        is OnMailOfMail.RemoveFrom -> {
            val address = text(from.address.text)
            FlatInMailOnMail.startInMailOnMail(to)
            FlatInMailOnMail.addVariant(to, FlatInMailOnMailVariant.RemoveFrom)
            FlatInMailOnMail.addAddress(to, address)
            FlatInMailOnMail.endInMailOnMail(to)
        }
        is OnMailOfMail.TypedSubject -> {
            val text = text(from.text.text)
            FlatInMailOnMail.startInMailOnMail(to)
            FlatInMailOnMail.addVariant(to, FlatInMailOnMailVariant.TypedSubject)
            FlatInMailOnMail.addText(to, text)
            FlatInMailOnMail.endInMailOnMail(to)
        }
        is OnMailOfMail.SawEnd -> {
            FlatInMailOnMail.startInMailOnMail(to)
            FlatInMailOnMail.addVariant(to, FlatInMailOnMailVariant.SawEnd)
            FlatInMailOnMail.addKey(to, from.key)
            FlatInMailOnMail.endInMailOnMail(to)
        }
        is OnMailOfMail.Handled -> {
            FlatInMailOnMail.startInMailOnMail(to)
            FlatInMailOnMail.addVariant(to, FlatInMailOnMailVariant.Handled)
            FlatInMailOnMail.addNumber(to, from.number)
            FlatInMailOnMail.endInMailOnMail(to)
        }
    }
}
