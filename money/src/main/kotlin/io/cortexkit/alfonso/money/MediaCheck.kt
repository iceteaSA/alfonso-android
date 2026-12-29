package io.cortexkit.alfonso.money

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.budgets.CheckPage
import io.cortexkit.alfonso.bridge.budgets.CheckState
import io.cortexkit.alfonso.bridge.features.OnBudgets
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.words.BudgetWords
import io.cortexkit.alfonso.words.R

private enum class Choose { Fonso, Project }

@Composable
internal fun MediaCheck(page: CheckPage, faces: Map<FonsoId, Face>, words: BudgetWords, does: (OnBudgets) -> Unit, close: () -> Unit) {
    var sees by rememberSaveable { mutableStateOf<Choose?>(null) }
    val back = { if (sees == null) close() else sees = null }
    val title = when (sees) {
        null -> R.string.budget_check
        Choose.Fonso -> R.string.budget_choose_fonso
        Choose.Project -> R.string.budget_check_project
    }
    key(sees) {
        ListSheet(back, say(title), actions = { RoundButton(Sign.Close, say(R.string.page_close), back) }, isAboutOne = true) {
            when (sees) {
                null -> {
                    note(say(words.about(page)))
                    if (page.fonsos.isNotEmpty() || page.projects.isNotEmpty()) item("choose", "action") {
                        RowsCard {
                            if (page.fonsos.isNotEmpty()) Row(say(words.fonso(page)), over = say(R.string.budget_check_fonso), end = End.Down, onTap = { sees = Choose.Fonso })
                            if (page.projects.isNotEmpty()) Row(say(words.project(page)), over = say(R.string.budget_check_project), end = End.Down, onTap = { sees = Choose.Project })
                        }
                    }
                    words.state(page)?.let { note(say(it)) }
                    (page.state as? CheckState.Checked)?.let { answer ->
                        for (kind in answer.kinds) {
                            section(say(words.media(kind.media)))
                            for (line in words.decides(kind)) note(say(line))
                        }
                    }
                }
                Choose.Fonso -> rowsCard(page.fonsos, { it.first.text }) { (id, name) ->
                    Row(own(name), start = Start.AFace(faces[id]?.shown() ?: FaceOf(null)), end = End.Check(id == page.fonso?.id), onTap = {
                        does(OnBudgets.CheckFonso(id))
                        sees = null
                    })
                }
                Choose.Project -> {
                    item("no-project", "row") {
                        Row(say(R.string.budget_no_project), end = End.Check(page.project == null), onTap = {
                            does(OnBudgets.CheckProject(null))
                            sees = null
                        })
                    }
                    rowsCard(page.projects, { it.id }) { project ->
                        Row(own(project.name), end = End.Check(project.id == page.project?.id), onTap = {
                            does(OnBudgets.CheckProject(project.id))
                            sees = null
                        })
                    }
                }
            }
        }
    }
}
