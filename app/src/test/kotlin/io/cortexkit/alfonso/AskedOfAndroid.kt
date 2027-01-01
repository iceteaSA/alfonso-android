package io.cortexkit.alfonso

import android.security.keystore.KeyGenParameterSpec
import io.cortexkit.alfonso.push.GoogleProject
import java.io.InputStream
import java.io.OutputStream
import java.security.Key
import java.security.KeyStoreSpi
import java.security.Provider
import java.security.SecureRandom
import java.security.Security
import java.security.cert.Certificate
import java.security.spec.AlgorithmParameterSpec
import java.util.Collections
import java.util.Date
import java.util.Enumeration
import java.util.concurrent.ConcurrentHashMap
import javax.crypto.KeyGeneratorSpi
import javax.crypto.SecretKey
import javax.crypto.spec.SecretKeySpec
import org.robolectric.annotation.Implementation
import org.robolectric.annotation.Implements
import org.robolectric.shadows.ShadowContextImpl

/** The whole app without anybody who is signed in, as it is after it was installed. Its library is the one with the test worlds, and the empty one stands for real computers. */
class EmptyApp : AlfonsoApplication() {
    override val world get() = "empty"
    override val project: GoogleProject? get() = null

    override fun onCreate() {
        KeysOfAndroid.install()
        super.onCreate()
    }
}

/**
 * What the app wants to know of Android, or wants it to do, for as long as somebody listens: **everything that has to do with the network, with a
 * permission, with the keys of the phone or with notifications.** Each with the lines of ours that have led there.
 */
internal object AskedOfAndroid {
    private val asked = ConcurrentHashMap<String, String>()
    @Volatile private var listens = false

    /** @return what was asked while [does] ran, and nothing before and after it. */
    fun during(does: () -> Unit): Map<String, String> {
        asked.clear()
        listens = true
        try {
            does()
        } finally {
            listens = false
        }
        return asked.toSortedMap()
    }

    fun hears(what: String) {
        if (listens) asked.computeIfAbsent(what) { Throwable().stackTrace.filter { "cortexkit" in it.className && "AskedOfAndroid" !in it.className && "Watched" !in it.className }.take(4).joinToString(" < ") }
    }

    /** The services that reach outside, or that say something about the phone and who uses it. */
    val SERVICES = setOf(
        "connectivity", "wifi", "wifip2p", "servicediscovery", "phone", "telecom", "bluetooth", "download", "notification", "keyguard", "biometric", "fingerprint", "face", "auth", "jobscheduler",
        "shortcut", "location", "camera", "media_projection", "account", "credential", "role", "vpn_management",
    )
}

/** What every context hands on in the end: which service is asked for, and which permission is looked at or asked for. */
@Implements(className = "android.app.ContextImpl", isInAndroidSdk = false)
class WatchedContext : ShadowContextImpl() {
    @Implementation
    override fun getSystemService(name: String): Any? {
        if (name in AskedOfAndroid.SERVICES) AskedOfAndroid.hears("the service $name")
        return super.getSystemService(name)
    }

    @Implementation
    override fun checkPermission(permission: String, process: Int, user: Int): Int {
        if (permission !in KEEP_WINDOWS_AWAY) AskedOfAndroid.hears("the permission $permission")
        return super.checkPermission(permission, process, user)
    }
}

/** With these, every page on which something is allowed keeps other windows away. The app has the first one since it was installed, and nobody is asked. */
private val KEEP_WINDOWS_AWAY = setOf("android.permission.HIDE_OVERLAY_WINDOWS", "android.permission.HIDE_NON_SYSTEM_OVERLAY_WINDOWS")

/** Android's store of keys, as far as the start of the app needs one. The Java of a computer has none of this name. */
@Suppress("DEPRECATION") // The newer constructor wants a text for the version, and Android's own class has only this one.
internal class KeysOfAndroid private constructor() : Provider(NAME, 1.0, "Keys in memory") {
    init {
        serves("KeyStore", NAME) { Store() }
        serves("KeyGenerator", "AES") { Makes() }
    }

    private fun serves(type: String, algorithm: String, make: () -> Any) = putService(
        object : Service(this, type, algorithm, "in memory", null, null) {
            override fun newInstance(parameter: Any?): Any {
                AskedOfAndroid.hears("the key store")
                return make()
            }
        },
    )

    private class Makes : KeyGeneratorSpi() {
        private lateinit var name: String

        override fun engineInit(parameters: AlgorithmParameterSpec, random: SecureRandom?) {
            name = (parameters as KeyGenParameterSpec).keystoreAlias
        }

        override fun engineInit(random: SecureRandom?) = error("a key without a name")
        override fun engineInit(size: Int, random: SecureRandom?) = error("a key without a name")
        override fun engineGenerateKey(): SecretKey = SecretKeySpec(ByteArray(32).also(SecureRandom()::nextBytes), "AES").also { keys[name] = it }
    }

    private class Store : KeyStoreSpi() {
        override fun engineGetKey(name: String, password: CharArray?): Key? = keys[name]
        override fun engineContainsAlias(name: String) = keys.containsKey(name)
        override fun engineIsKeyEntry(name: String) = keys.containsKey(name)
        override fun engineAliases(): Enumeration<String> = Collections.enumeration(keys.keys)
        override fun engineSize() = keys.size
        override fun engineDeleteEntry(name: String) {
            keys.remove(name)
        }

        override fun engineLoad(from: InputStream?, password: CharArray?) = Unit
        override fun engineStore(to: OutputStream?, password: CharArray?) = Unit
        override fun engineGetCertificateChain(name: String): Array<Certificate>? = null
        override fun engineGetCertificate(name: String): Certificate? = null
        override fun engineGetCreationDate(name: String): Date? = null
        override fun engineIsCertificateEntry(name: String) = false
        override fun engineGetCertificateAlias(certificate: Certificate?): String? = null
        override fun engineSetKeyEntry(name: String, key: Key?, password: CharArray?, chain: Array<out Certificate>?) = error("nobody brings keys")
        override fun engineSetKeyEntry(name: String, key: ByteArray?, chain: Array<out Certificate>?) = error("nobody brings keys")
        override fun engineSetCertificateEntry(name: String, certificate: Certificate?) = error("nobody brings keys")
    }

    companion object {
        private const val NAME = "AndroidKeyStore"
        private val keys = ConcurrentHashMap<String, SecretKey>()

        fun install() {
            Security.removeProvider(NAME)
            Security.addProvider(KeysOfAndroid())
        }
    }
}
