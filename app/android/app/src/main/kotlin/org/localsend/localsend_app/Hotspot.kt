package org.localsend.localsend_app

import android.Manifest
import android.annotation.SuppressLint
import android.app.Activity
import android.content.Context
import android.content.pm.PackageManager
import android.location.LocationManager
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import android.net.NetworkRequest
import android.net.wifi.WifiManager
import android.net.wifi.WifiNetworkSpecifier
import android.net.wifi.p2p.WifiP2pConfig
import android.net.wifi.p2p.WifiP2pManager
import android.os.Build
import android.os.Handler
import android.os.Looper
import androidx.annotation.RequiresApi
import io.flutter.plugin.common.MethodCall
import io.flutter.plugin.common.MethodChannel

private const val REQUEST_CODE_HOTSPOT = 5
private const val JOIN_TIMEOUT_MS = 60_000

/// The ways to create a Wi-Fi Direct group, in the order they are tried.
private enum class GroupSettings { FIVE_GHZ, ANY_BAND, SYSTEM }

/// Creates a hotspot or joins the hotspot of another device.
///
/// The hotspot is preferably a Wi-Fi Direct group, which devices without Wi-Fi Direct see as a normal
/// access point. Some phones refuse to create one, then Android's local-only hotspot is used.
@SuppressLint("MissingPermission")
class Hotspot(private val activity: Activity) {
    private val handler = Handler(Looper.getMainLooper())
    private val connectivity get() = activity.getSystemService(Context.CONNECTIVITY_SERVICE) as ConnectivityManager

    private var manager: WifiP2pManager? = null
    private var channel: WifiP2pManager.Channel? = null
    private var reservation: WifiManager.LocalOnlyHotspotReservation? = null
    private var networkCallback: ConnectivityManager.NetworkCallback? = null
    private var pendingJoinResult: MethodChannel.Result? = null
    private var pendingStart: Pair<MethodCall, MethodChannel.Result>? = null

    fun handle(call: MethodCall, result: MethodChannel.Result) {
        when (call.method) {
            "start" -> requestPermissionThenStart(call, result)
            "stop" -> {
                closeLocalOnlyHotspot()
                removeGroup { result.success(null) }
            }

            "join" -> {
                if (Build.VERSION.SDK_INT < Build.VERSION_CODES.Q) {
                    result.error("UNSUPPORTED", "Requires Android 10", null)
                } else {
                    val ssid = call.argument<String>("ssid")
                    val password = call.argument<String>("password")
                    if (ssid == null || password == null) {
                        result.error("FAILED", "Invalid arguments", null)
                    } else {
                        join(ssid, password, result)
                    }
                }
            }

            "leave" -> {
                leave()
                result.success(null)
            }

            else -> result.notImplemented()
        }
    }

    fun dispose() {
        handler.removeCallbacksAndMessages(null)
        pendingStart?.second?.error("FAILED", "Disposed", null)
        pendingStart = null
        leave()
        closeLocalOnlyHotspot()
        removeGroup {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O_MR1) {
                channel?.close()
            }
            channel = null
            manager = null
        }
    }

    private val permissions: Array<String>
        get() = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            arrayOf(Manifest.permission.NEARBY_WIFI_DEVICES)
        } else {
            arrayOf(Manifest.permission.ACCESS_FINE_LOCATION, Manifest.permission.ACCESS_COARSE_LOCATION)
        }

    private fun hasPermission(): Boolean = activity.checkSelfPermission(permissions.first()) == PackageManager.PERMISSION_GRANTED

    private fun requestPermissionThenStart(call: MethodCall, result: MethodChannel.Result) {
        if (hasPermission()) {
            start(call, result)
        } else {
            pendingStart?.second?.error("FAILED", "Superseded by a new request", null)
            pendingStart = call to result
            activity.requestPermissions(permissions, REQUEST_CODE_HOTSPOT)
        }
    }

    fun onRequestPermissionsResult(requestCode: Int) {
        if (requestCode != REQUEST_CODE_HOTSPOT) {
            return
        }
        val (call, result) = pendingStart ?: return
        pendingStart = null
        if (hasPermission()) {
            start(call, result)
        } else {
            result.error("PERMISSION_DENIED", null, null)
        }
    }

    private fun start(call: MethodCall, result: MethodChannel.Result) {
        // Before Android 13, Wi-Fi Direct does not work with location turned off.
        if (Build.VERSION.SDK_INT in Build.VERSION_CODES.P until Build.VERSION_CODES.TIRAMISU) {
            val location = activity.getSystemService(Context.LOCATION_SERVICE) as LocationManager
            if (!location.isLocationEnabled) {
                result.error("FAILED", "Turn on location", null)
                return
            }
        }

        val manager = activity.applicationContext.getSystemService(Context.WIFI_P2P_SERVICE) as WifiP2pManager?
        val channel = this.channel ?: manager?.initialize(activity.applicationContext, Looper.getMainLooper(), null)
        if (manager == null || channel == null) {
            startLocalOnlyHotspot("No Wi-Fi Direct", result)
            return
        }
        this.manager = manager
        this.channel = channel

        val rawSsid = call.argument<String>("ssid")
        val password = call.argument<String>("password")
        if (rawSsid == null || password == null) {
            result.error("FAILED", "Invalid arguments", null)
            return
        }
        // Android requires this prefix for the name.
        val ssid = "DIRECT-gs-$rawSsid"

        // A group may be left over if the app was killed.
        closeLocalOnlyHotspot()
        removeGroup {
            val first = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) GroupSettings.FIVE_GHZ else GroupSettings.SYSTEM
            createGroup(manager, channel, ssid, password, first, result)
        }
    }

    private fun createGroup(
        manager: WifiP2pManager,
        channel: WifiP2pManager.Channel,
        ssid: String,
        password: String,
        settings: GroupSettings,
        result: MethodChannel.Result,
    ) {
        val listener = object : WifiP2pManager.ActionListener {
            override fun onSuccess() {
                readGroup(manager, channel, attempts = 20, result)
            }

            override fun onFailure(reason: Int) {
                // Not every adapter or country allows 5 GHz, and some phones only accept their own settings.
                val next = GroupSettings.values().getOrNull(settings.ordinal + 1)
                if (next != null) {
                    createGroup(manager, channel, ssid, password, next, result)
                } else {
                    startLocalOnlyHotspot("Wi-Fi Direct error $reason", result)
                }
            }
        }

        if (settings != GroupSettings.SYSTEM && Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            val config = try {
                WifiP2pConfig.Builder()
                    .setNetworkName(ssid)
                    .setPassphrase(password)
                    .setGroupOperatingBand(
                        if (settings == GroupSettings.FIVE_GHZ) {
                            WifiP2pConfig.GROUP_OWNER_BAND_5GHZ
                        } else {
                            WifiP2pConfig.GROUP_OWNER_BAND_AUTO
                        }
                    )
                    .build()
            } catch (e: IllegalArgumentException) {
                startLocalOnlyHotspot(e.message ?: "Invalid Wi-Fi Direct configuration", result)
                return
            }
            manager.createGroup(channel, config, listener)
        } else {
            // Android chooses name and password.
            manager.createGroup(channel, listener)
        }
    }

    /// Android chooses name, password and band.
    private fun startLocalOnlyHotspot(wifiDirectError: String, result: MethodChannel.Result) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) {
            result.error("FAILED", wifiDirectError, null)
            return
        }

        val callback = object : WifiManager.LocalOnlyHotspotCallback() {
            override fun onStarted(started: WifiManager.LocalOnlyHotspotReservation) {
                reservation = started
                val (ssid, password) = credentialsOf(started)
                if (ssid != null && password != null) {
                    result.success(mapOf("ssid" to ssid, "password" to password))
                } else {
                    closeLocalOnlyHotspot()
                    result.error("FAILED", "$wifiDirectError, the hotspot has no password", null)
                }
            }

            override fun onFailed(reason: Int) {
                result.error("FAILED", "$wifiDirectError, hotspot error $reason", null)
            }
        }

        val wifi = activity.applicationContext.getSystemService(Context.WIFI_SERVICE) as WifiManager
        try {
            wifi.startLocalOnlyHotspot(callback, handler)
        } catch (e: Exception) {
            // E.g. location is turned off, or a hotspot was requested already.
            result.error("FAILED", "$wifiDirectError, ${e.message}", null)
        }
    }

    @RequiresApi(Build.VERSION_CODES.O)
    @Suppress("DEPRECATION")
    private fun credentialsOf(started: WifiManager.LocalOnlyHotspotReservation): Pair<String?, String?> {
        return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            val config = started.softApConfiguration
            config.ssid to config.passphrase
        } else {
            val config = started.wifiConfiguration
            config?.SSID to config?.preSharedKey
        }
    }

    private fun closeLocalOnlyHotspot() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            reservation?.close()
        }
        reservation = null
    }

    /// The group is not available right after it has been created.
    private fun readGroup(manager: WifiP2pManager, channel: WifiP2pManager.Channel, attempts: Int, result: MethodChannel.Result) {
        manager.requestGroupInfo(channel) { group ->
            val ssid = group?.networkName
            val password = group?.passphrase
            if (ssid != null && password != null) {
                result.success(mapOf("ssid" to ssid, "password" to password))
            } else if (attempts > 1) {
                handler.postDelayed({ readGroup(manager, channel, attempts - 1, result) }, 250)
            } else {
                removeGroup {}
                result.error("FAILED", "The hotspot did not start", null)
            }
        }
    }

    private fun removeGroup(done: () -> Unit) {
        val manager = this.manager
        val channel = this.channel
        if (manager == null || channel == null) {
            done()
            return
        }
        manager.removeGroup(channel, object : WifiP2pManager.ActionListener {
            override fun onSuccess() = done()

            // There was no group.
            override fun onFailure(reason: Int) = done()
        })
    }

    @RequiresApi(Build.VERSION_CODES.Q)
    private fun join(ssid: String, password: String, result: MethodChannel.Result) {
        leave()

        val specifier = WifiNetworkSpecifier.Builder().setSsid(ssid)
        try {
            if (password.isNotEmpty()) {
                specifier.setWpa2Passphrase(password)
            }
        } catch (e: IllegalArgumentException) {
            result.error("FAILED", e.message, null)
            return
        }

        val request = NetworkRequest.Builder()
            .addTransportType(NetworkCapabilities.TRANSPORT_WIFI)
            .removeCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET)
            .setNetworkSpecifier(specifier.build())
            .build()

        pendingJoinResult = result
        val callback = object : ConnectivityManager.NetworkCallback() {
            override fun onAvailable(network: Network) {
                if (networkCallback !== this) {
                    return
                }
                // Without this, Android keeps sending through the network with internet access.
                connectivity.bindProcessToNetwork(network)
                pendingJoinResult?.success(null)
                pendingJoinResult = null
            }

            override fun onUnavailable() {
                if (networkCallback !== this) {
                    return
                }
                pendingJoinResult?.error("FAILED", "Could not join $ssid", null)
                pendingJoinResult = null
                leave()
            }

            override fun onLost(network: Network) {
                if (networkCallback === this) {
                    connectivity.bindProcessToNetwork(null)
                }
            }
        }
        networkCallback = callback

        // Android asks the user to approve.
        connectivity.requestNetwork(request, callback, handler, JOIN_TIMEOUT_MS)
    }

    private fun leave() {
        pendingJoinResult?.error("FAILED", "Cancelled", null)
        pendingJoinResult = null
        val callback = networkCallback ?: return
        networkCallback = null
        connectivity.bindProcessToNetwork(null)
        try {
            connectivity.unregisterNetworkCallback(callback)
        } catch (_: IllegalArgumentException) {
        }
    }
}
