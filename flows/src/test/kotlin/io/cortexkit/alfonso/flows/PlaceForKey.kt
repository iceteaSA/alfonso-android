package io.cortexkit.alfonso.flows

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.features.SecretsPage
import io.cortexkit.alfonso.bridge.secrets.About
import io.cortexkit.alfonso.bridge.secrets.At
import io.cortexkit.alfonso.bridge.secrets.Field
import io.cortexkit.alfonso.bridge.secrets.FieldName
import io.cortexkit.alfonso.bridge.secrets.Saving
import io.cortexkit.alfonso.bridge.secrets.SealedField
import io.cortexkit.alfonso.bridge.secrets.ServicePage
import io.cortexkit.alfonso.bridge.secrets.Sheet
import io.cortexkit.alfonso.bridge.secrets.SheetId

/** Only the core gives out the number of a sheet. */
private val id = SheetId::class.java.getDeclaredMethod("box-impl", Long::class.java).apply { isAccessible = true }.invoke(null, 4L) as SheetId

/** What the core says when the place for the key of an invented service is open. */
internal val placeForKey = SecretsPage(
    null, emptyList(), "",
    Sheet.Service(
        ServicePage(
            id, At(pc, "home-pc"), About("Tide Tables", "https://tides.example/keys", "Tide Tables keeps what you ask for 30 days.", false), null,
            listOf(SealedField(Field.Part(FieldName("api_key", 200)), false, null, "API key", false, false)), false, Saving.Editing(null), null, false,
        ),
    ),
    emptyList(), listOf(pc to ComputerName("home-pc", null)), null, emptyList(), emptyList(),
)
