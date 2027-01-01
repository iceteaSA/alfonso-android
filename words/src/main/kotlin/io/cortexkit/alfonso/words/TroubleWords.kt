package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.causes.Leads
import io.cortexkit.alfonso.bridge.causes.Quoted

object TroubleWords {
    fun quote(quote: Quoted): Sentence = say(R.string.quoted, Filling.Quoted(quote.text))

    fun chooseModel(): Sentence = say(R.string.trouble_choose_model)

    fun appUpdate(): Sentence = say(R.string.app_update)

    fun step(step: Leads): Sentence? = when (step) {
        is Leads.SignIns -> say(R.string.trouble_open_sign_ins)
        Leads.Permissions -> say(R.string.approval_open_permissions)
        Leads.Automations -> say(R.string.trouble_open_automations)
        Leads.Computers -> say(R.string.menu_computers)
        is Leads.InstallProgram -> say(R.string.programs_install)
        is Leads.ChooseModel -> chooseModel()
        is Leads.Provider -> say(R.string.trouble_open_provider, Filling.Name(step.company))
        Leads.UnlockVault -> null
    }
}
