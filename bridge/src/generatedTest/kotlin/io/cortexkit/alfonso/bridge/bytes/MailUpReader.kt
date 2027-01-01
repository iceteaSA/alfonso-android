// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.flat.InMailOnMail as FlatInMailOnMail
import io.cortexkit.alfonso.bridge.flat.InMailOnMailVariant as FlatInMailOnMailVariant
import io.cortexkit.alfonso.bridge.mail.OnMail as OnMailOfMail
import io.cortexkit.alfonso.bridge.mailrules.Private as PrivateOfMailrules

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class MailUpReader(private val all: UpReader) {

    fun inMailOnMail(from: FlatInMailOnMail): OnMailOfMail = when (val variant = from.variant()) {
        FlatInMailOnMailVariant.Back -> OnMailOfMail.Back
        FlatInMailOnMailVariant.Pressed -> OnMailOfMail.Pressed(key = from.key())
        FlatInMailOnMailVariant.Picked -> OnMailOfMail.Picked(key = from.key())
        FlatInMailOnMailVariant.Searched -> OnMailOfMail.Searched(text = PrivateOfMailrules(from.text()))
        FlatInMailOnMailVariant.Touching -> OnMailOfMail.Touching(touches = from.touches())
        FlatInMailOnMailVariant.AddRule -> OnMailOfMail.AddRule(field = all.mailrules.inMailrulesField(from.field()))
        FlatInMailOnMailVariant.RemoveRule -> OnMailOfMail.RemoveRule(field = all.mailrules.inMailrulesField(from.field()))
        FlatInMailOnMailVariant.TypedFrom -> OnMailOfMail.TypedFrom(text = PrivateOfMailrules(from.text()))
        FlatInMailOnMailVariant.EndedFrom -> OnMailOfMail.EndedFrom
        FlatInMailOnMailVariant.RemoveFrom -> OnMailOfMail.RemoveFrom(address = PrivateOfMailrules(from.address()))
        FlatInMailOnMailVariant.TypedSubject -> OnMailOfMail.TypedSubject(text = PrivateOfMailrules(from.text()))
        FlatInMailOnMailVariant.SawEnd -> OnMailOfMail.SawEnd(key = from.key())
        FlatInMailOnMailVariant.Handled -> OnMailOfMail.Handled(number = from.number())
        else -> throw BadBytes("OnMailOfMail $variant")
    }
}
