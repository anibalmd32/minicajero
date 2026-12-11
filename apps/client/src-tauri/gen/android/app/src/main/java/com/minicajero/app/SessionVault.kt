package com.minicajero.app

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

class SessionVault(context: Context) {
  private val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)

  fun read(): String? {
    val stored = prefs.getString(TOKEN_ENTRY, null) ?: return null
    return runCatching { decrypt(stored) }.getOrElse {
      clear()
      null
    }
  }

  fun save(token: String) {
    val written = prefs.edit().putString(TOKEN_ENTRY, encrypt(token)).commit()
    check(written) { "No se pudo guardar la sesión" }
  }

  fun clear() {
    prefs.edit().remove(TOKEN_ENTRY).commit()
    keyStore().deleteEntry(KEY_ALIAS)
  }

  private fun encrypt(plain: String): String {
    val cipher = Cipher.getInstance(TRANSFORMATION)
    cipher.init(Cipher.ENCRYPT_MODE, secretKey())
    cipher.updateAAD(ASSOCIATED_DATA)
    val sealed = cipher.iv + cipher.doFinal(plain.toByteArray(Charsets.UTF_8))
    return Base64.encodeToString(sealed, Base64.NO_WRAP)
  }

  private fun decrypt(stored: String): String {
    val sealed = Base64.decode(stored, Base64.NO_WRAP)
    val key = existingKey() ?: error("Sin clave")
    val cipher = Cipher.getInstance(TRANSFORMATION)
    cipher.init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(TAG_BITS, sealed, 0, IV_BYTES))
    cipher.updateAAD(ASSOCIATED_DATA)
    val plain = cipher.doFinal(sealed, IV_BYTES, sealed.size - IV_BYTES)
    return String(plain, Charsets.UTF_8)
  }

  private fun keyStore(): KeyStore = KeyStore.getInstance(KEYSTORE).apply { load(null) }

  private fun existingKey(): SecretKey? = keyStore().getKey(KEY_ALIAS, null) as? SecretKey

  private fun secretKey(): SecretKey = existingKey() ?: generateKey()

  private fun generateKey(): SecretKey {
    val purposes = KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT
    val spec = KeyGenParameterSpec.Builder(KEY_ALIAS, purposes)
      .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
      .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
      .setKeySize(KEY_BITS)
      .setRandomizedEncryptionRequired(true)
      .build()
    val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, KEYSTORE)
    generator.init(spec)
    return generator.generateKey()
  }

  private companion object {
    const val KEYSTORE = "AndroidKeyStore"
    const val KEY_ALIAS = "minicajero.device-session"
    const val PREFS_NAME = "minicajero.session"
    const val TOKEN_ENTRY = "device-session"
    const val TRANSFORMATION = "AES/GCM/NoPadding"
    const val KEY_BITS = 256
    const val TAG_BITS = 128
    const val IV_BYTES = 12
    val ASSOCIATED_DATA = "com.minicajero.app/device-session".toByteArray(Charsets.UTF_8)
  }
}
