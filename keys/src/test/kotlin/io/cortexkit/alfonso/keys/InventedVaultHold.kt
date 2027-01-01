package io.cortexkit.alfonso.keys

import io.cortexkit.alfonso.bridge.approvalwords.VaultHoldWords
import io.cortexkit.alfonso.bridge.features.VaultHold
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Of
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence

internal fun studioVaultHold(language: Language = Language.English): VaultHold {
    val studioName = Piece.Name(studio.name, Of.Computer, null)
    val text = if (language == Language.Turkish) listOf(
        Piece.Words("Bu telefonda "), studioName,
        Piece.Words(" bilgisayarındaki kasada saklanan gizli bilgileri henüz kullanamazsınız. "), studioName,
        Piece.Words(" bilgisayarında Alfonso’nun “Bilgisayarlar” sayfasını açıp bu telefonun kasayı kullanmasına izin verin. Bunun yerine aynı bilgisayarda aşağıdaki komutu çalıştırabilirsiniz."),
    ) else listOf(
        Piece.Words("Confirm this phone on "), studioName,
        Piece.Words(" first. Until then, its secrets can’t be used from this phone. On "), studioName,
        Piece.Words(", open Computers and allow vault use for this phone, or run the command below."),
    )
    return VaultHold(studio.key, VaultHoldWords(Sentence(language, text), "ck callosum vault-hold clear 0123456789abcdef0123456789abcdef"))
}
