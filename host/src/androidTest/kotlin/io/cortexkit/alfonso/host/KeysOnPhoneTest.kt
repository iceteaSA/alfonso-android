package io.cortexkit.alfonso.host

import android.app.KeyguardManager
import android.content.ContentProviderClient
import android.hardware.biometrics.BiometricManager
import android.os.Build
import android.os.Bundle
import android.os.Process
import android.os.RemoteException
import android.os.SystemClock
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.security.KeyStore
import java.security.Signature
import java.security.interfaces.ECPublicKey
import org.junit.After
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertSame
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeFalse
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class KeysOnPhoneTest {
    private val storage = CountingStorage()
    private val keys = Keys(storage, Thread::sleep)
    private val androidStore = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }

    private val secret = ByteArray(32) { (3 * it).toByte() }
    private val challenge = ByteArray(32) { (200 - it).toByte() }

    @Before
    @After
    fun removeAllKeys() = androidStore.aliases().toList().forEach(androidStore::deleteEntry)

    private fun wrap() = (keys.wrap(secret) as Answer.KeyWrapped).wrapped

    @Test
    fun aWrappedKeyOpensAfterTheProcessHasEnded() {
        val (wrapped, first) = inOtherProcess { call(OtherProcess.WRAP, secret) }
        endProcess(first)

        val (opened, second) = inOtherProcess { call(OtherProcess.UNWRAP, wrapped) }

        assertNotEquals(first, second)
        assertArrayEquals(secret, opened)
        assertArrayEquals(secret, (keys.unwrap(wrapped) as Answer.KeyUnwrapped).key)
    }

    @Test
    fun aKeyWrappedByAnotherKeyOfTheSameNameIsGone() {
        val wrapped = wrap()
        androidStore.deleteEntry("store")
        wrap()

        assertSame(Answer.KeyGone, keys.unwrap(wrapped))
    }

    /** The simulated phones have no screen lock. With one, only a person can finish a signature. */
    @Test
    fun withoutAScreenLockNoApprovalKeyCanBeMade() {
        assumeFalse(storage.canCheckPerson())
        assertSame(Answer.NoScreenLock, keys.lookAtApproval("approval-1"))
        assertSame(Answer.NoScreenLock, keys.makeApproval("approval-1", challenge))
        assertSame(Answer.NoScreenLock, keys.beginCheck())
    }

    /** `adb shell locksettings set-pin 1234` gives the phone a lock, and `locksettings clear --old 1234` takes it away. */
    @Test
    fun withAScreenLockAnApprovalKeyIsThereButDoesntSignWithoutTheCheck() {
        assumeTrue(storage.canCheckPerson())
        assertSame(Answer.NoApprovalKey, keys.lookAtApproval("approval-1"))
        val answer = keys.makeApproval("approval-1", challenge) as Answer.ApprovalKey
        val made = answer.publicKey
        assertTrue("Android's own certificate has the challenge", wasMadeWith(challenge, answer.chain.first()))
        assertFalse("and it is read", wasMadeWith(ByteArray(32), answer.chain.first()))
        assertArrayEquals("one that is right stays", made, (keys.makeApproval("approval-1", challenge) as Answer.ApprovalKey).publicKey)
        assertArrayEquals(made, (keys.lookAtApproval("approval-1") as Answer.ApprovalKey).publicKey)
        val begun = (keys.beginApproval("approval-1") as Answer.SignatureBegun).begun
        assertThrows(Exception::class.java) { keys.finishApproval(begun, byteArrayOf(1)) }
    }

    /** The rule on which every "it's the person" stands: Android signs only after its own check. */
    @Test
    fun withAScreenLockNobodyIsVerifiedWithoutTheCheck() {
        assumeTrue(storage.canCheckPerson())
        val begun = (keys.beginCheck() as Answer.SignatureBegun).begun
        assertThrows(Exception::class.java) { keys.finishCheck(begun) }
    }

    @Test
    @Suppress("DEPRECATION")
    fun aPinWithoutBiometricsOnAndroid10IsNotReportedAsNoScreenLock() {
        assumeTrue(Build.VERSION.SDK_INT == Build.VERSION_CODES.Q)
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        assumeTrue(context.getSystemService(KeyguardManager::class.java).isDeviceSecure)
        val biometric = context.getSystemService(BiometricManager::class.java).canAuthenticate()
        assumeTrue(biometric == BiometricManager.BIOMETRIC_ERROR_NONE_ENROLLED || biometric == BiometricManager.BIOMETRIC_ERROR_NO_HARDWARE)

        assertFalse(
            "approval setup asks the person to set a screen lock when their PIN is already set",
            keys.makeApproval("approval-1", challenge) == Answer.NoScreenLock,
        )
    }

    /** Also on a phone without a screen lock, where there's no approval key and so nobody asks for this one. */
    @Test
    fun aTapKeySignsWithoutAPromptAndItsCertificateSaysSo() {
        val made = keys.makeTap("tap-1", challenge) as Answer.ApprovalKey
        val attestation = Attestation.of(made.chain)
        assertArrayEquals(challenge, attestation.challenge)
        assertEquals("only signing", listOf(2), attestation.purposes)
        assertEquals("P-256", 1, attestation.curve)
        assertTrue("no check of the person", attestation.needsNoPerson)

        val message = byteArrayOf(1, 2, 3)
        val signature = (keys.signByTap("tap-1", message) as Answer.ApprovalSigned).signature
        val verifier = Signature.getInstance("SHA256withECDSA").apply { initVerify(certificate(made.chain[0]).publicKey) }
        verifier.update(message)
        assertTrue(verifier.verify(signature))
    }

    @Test
    fun aDeletedKeyIsGoneAfterThreeLooks() {
        val wrapped = wrap()
        androidStore.deleteEntry("store")
        storage.looks = 0
        val start = SystemClock.elapsedRealtime()

        assertSame(Answer.KeyGone, keys.unwrap(wrapped))

        assertEquals(3, storage.looks)
        assertTrue(SystemClock.elapsedRealtime() - start >= 2_000)
    }

    @Test
    fun theWrappingKeyNeverLeavesTheKeyStore() {
        wrap()
        assertEquals(null, androidStore.getKey("store", null).encoded)
    }

    @Test
    fun aReleaseKeyIsWhatTheProofAsksFor() {
        val chain = (keys.makeRelease("release-1", challenge) as Answer.ReleaseKeyMade).chain

        val certificates = chain.map(::certificate)
        for ((certificate, signer) in certificates.zipWithNext()) certificate.verify(signer.publicKey)

        val attestation = Attestation.of(chain)
        assertArrayEquals(challenge, attestation.challenge)
        assertEquals("only signing", listOf(2), attestation.purposes)
        assertEquals("only SHA-256", listOf(4), attestation.digests)
        assertEquals("EC", 3, attestation.algorithm)
        assertEquals(256, attestation.keySize)
        assertEquals("P-256", 1, attestation.curve)
        assertEquals("made inside the key store", 0, attestation.origin)
        assertTrue("no check of the person", attestation.needsNoPerson)

        val signatures = List(2) { (keys.signRelease("release-1", challenge) as Answer.ReleaseProofSigned).signature }
        assertFalse(signatures[0].contentEquals(signatures[1]))
        for (signature in signatures) {
            val verifier = Signature.getInstance("SHA256withECDSA").apply { initVerify(certificates[0].publicKey) }
            verifier.update(challenge)
            assertTrue(verifier.verify(signature))
        }
    }

    @Test
    fun aReleaseKeyMadeTwiceIsANewOneUnderTheSameName() {
        val other = ByteArray(32) { 1 }
        val chains = listOf(challenge, other).map { (keys.makeRelease("release-1", it) as Answer.ReleaseKeyMade).chain }

        assertEquals(listOf("release-1"), (keys.listRelease() as Answer.ReleaseKeys).names)
        assertArrayEquals(other, Attestation.of(chains[1]).challenge)
        val (first, second) = chains.map { (certificate(it[0]).publicKey as ECPublicKey).w }
        assertNotEquals(first, second)
    }

    @Test
    fun releaseKeysAreListedAndDeleted() {
        wrap()
        keys.makeRelease("release-1", challenge)
        keys.makeRelease("release-2", challenge)
        assertEquals(setOf("release-1", "release-2"), (keys.listRelease() as Answer.ReleaseKeys).names.toSet())

        repeat(2) { assertSame(Answer.KeyDeleted, keys.delete("release-1")) }

        assertEquals(listOf("release-2"), (keys.listRelease() as Answer.ReleaseKeys).names)
        assertSame(Answer.KeyGone, keys.signRelease("release-1", challenge))
    }

    private class CountingStorage(private val real: AndroidKeyStorage = AndroidKeyStorage(InstrumentationRegistry.getInstrumentation().targetContext)) : KeyStorage by real {
        var looks = 0
        override fun find(name: String) = real.find(name).also { looks++ }
    }

    private fun <T> inOtherProcess(work: ContentProviderClient.() -> T): T =
        // Unstable, because Android also ends whoever uses the ordinary client of a process that ends.
        application.contentResolver.acquireUnstableContentProviderClient(OtherProcess.AUTHORITY)!!.use(work)

    private fun ContentProviderClient.call(method: String, bytes: ByteArray): Pair<ByteArray, Int> {
        val result = call(method, null, Bundle().apply { putByteArray(OtherProcess.BYTES, bytes) })!!
        return result.getByteArray(OtherProcess.BYTES)!! to result.getInt(OtherProcess.PROCESS)
    }

    private fun endProcess(process: Int) {
        assertNotEquals(Process.myPid(), process)
        Process.killProcess(process)
        waitUntil("the end of the other process") {
            try {
                inOtherProcess { call(OtherProcess.WRAP, secret).second } != process
            } catch (_: RemoteException) {
                false
            }
        }
    }
}
