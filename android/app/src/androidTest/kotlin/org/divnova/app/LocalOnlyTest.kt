package org.divnova.app

import android.content.pm.PackageManager
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith

/** The installed application, as Android sees it: no way to reach a remote service. */
@RunWith(AndroidJUnit4::class)
class LocalOnlyTest {
    @Test
    fun theInstalledAppCannotReachTheNetwork() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        @Suppress("DEPRECATION")
        val asked = context.packageManager.getPackageInfo(context.packageName, PackageManager.GET_PERMISSIONS).requestedPermissions.orEmpty()
        assertEquals(emptyList<String>(), asked.filter { "INTERNET" in it || "NETWORK" in it || "WIFI" in it || "BLUETOOTH" in it })
        assertEquals(PackageManager.PERMISSION_DENIED, context.checkSelfPermission(android.Manifest.permission.INTERNET))
    }
}
