package io.cortexkit.alfonso.keys

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.secrets.CardKey
import io.cortexkit.alfonso.bridge.secrets.ReportKey
import io.cortexkit.alfonso.bridge.secrets.RowKey
import io.cortexkit.alfonso.bridge.secrets.SavingId
import io.cortexkit.alfonso.bridge.signins.Place
import io.cortexkit.alfonso.bridge.signins.Seen
import java.lang.reflect.Modifier

// What only the core gives out, such as the number of a row that was seen. No screen can make one, and the compiler sees to that, so a test has to go around it.

private inline fun <reified T : Any> made(vararg parts: Any?): T {
    val constructor = T::class.java.declaredConstructors.first { it.parameterCount == parts.size && it.parameterTypes.none { type -> type.simpleName == "DefaultConstructorMarker" } }
    constructor.isAccessible = true
    return constructor.newInstance(*parts) as T
}

/** For a type with a single value in it, which is only an object where Kotlin puts it into a box. */
private inline fun <reified T : Any> boxed(value: Any): T {
    val box = T::class.java.declaredMethods.first { it.name == "box-impl" && Modifier.isStatic(it.modifiers) }
    return box.invoke(null, value) as T
}

internal fun place(computer: ComputerKey, id: String): Place = made(computer.text, id, 0L)
internal fun seen(place: Place, revision: Long = 1): Seen = made(place, revision)
internal fun cardKey(name: String, vault: ComputerKey = home.key): CardKey = made(name, "1 of $name", vault.text)
internal fun rowKey(id: String, on: String, vault: ComputerKey = home.key): RowKey = made(id, "digest of $id", on, vault.text)
internal fun reportKey(id: String, computer: String, reading: Long = 7, vault: ComputerKey = studio.key): ReportKey = made(vault.text, reading, computer, id, "digest of $id")
internal fun savingId(text: String): SavingId = boxed(text)
internal fun choosing(number: Long): io.cortexkit.alfonso.bridge.signins.SheetId = boxed(number)
internal fun sheetId(number: Long): io.cortexkit.alfonso.bridge.secrets.SheetId = boxed(number)
internal fun seenEdit(state: Long = 1, sheet: Long = 9): io.cortexkit.alfonso.bridge.secrets.SeenEdit = made(sheet, state)
internal fun fieldId(number: Long): io.cortexkit.alfonso.bridge.secrets.FieldId = boxed(number)
internal fun recoveryPageId(number: Long): io.cortexkit.alfonso.bridge.recovery.PageId = boxed(number)
