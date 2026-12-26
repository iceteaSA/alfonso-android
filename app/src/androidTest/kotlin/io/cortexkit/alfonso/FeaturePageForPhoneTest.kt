package io.cortexkit.alfonso

import io.cortexkit.alfonso.bridge.FeaturePage
import io.cortexkit.alfonso.bridge.ListChange
import io.cortexkit.alfonso.bridge.Page
import io.cortexkit.alfonso.bridge.View
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow

internal fun <P : Any> StateFlow<FeaturePage<P>?>.publishFeature(core: Int, opening: Long, page: P) {
    val bridge = "io.cortexkit.alfonso.bridge."
    val contentType = Class.forName(bridge + "Content")
    val feature = Class.forName(bridge + "Content\$Feature").getConstructor(java.lang.Long.TYPE, java.lang.Boolean.TYPE)
        .newInstance(Long.MAX_VALUE, false)
    val batchType = Class.forName(bridge + "Batch")
    val batch = batchType.getConstructor(View::class.java, java.lang.Long.TYPE, contentType)
        .newInstance(View.Feature("test"), 1L, feature)
    val madeType = Class.forName(bridge + "Made")
    val noChanges = emptyArray<ListChange<*>>()
    val made = madeType.getConstructor(java.lang.Integer.TYPE, batchType, Page::class.java, noChanges.javaClass)
        .newInstance(core, batch, null, noChanges)
    val featurePageType = Class.forName(bridge + "FeaturePage")
    val constructor = featurePageType.getConstructor(madeType, java.lang.Long.TYPE, Any::class.java)
    @Suppress("UNCHECKED_CAST")
    val reply = constructor.newInstance(made, opening, page) as FeaturePage<P>
    (this as MutableStateFlow<FeaturePage<P>?>).value = reply
}
