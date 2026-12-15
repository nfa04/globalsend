package org.localsend.localsend_app

import android.Manifest
import android.annotation.SuppressLint
import android.app.Activity
import android.bluetooth.BluetoothDevice
import android.bluetooth.BluetoothGatt
import android.bluetooth.BluetoothGattCallback
import android.bluetooth.BluetoothGattCharacteristic
import android.bluetooth.BluetoothGattDescriptor
import android.bluetooth.BluetoothGattServer
import android.bluetooth.BluetoothGattServerCallback
import android.bluetooth.BluetoothGattService
import android.bluetooth.BluetoothManager
import android.bluetooth.BluetoothProfile
import android.bluetooth.BluetoothStatusCodes
import android.bluetooth.le.AdvertiseCallback
import android.bluetooth.le.AdvertiseData
import android.bluetooth.le.AdvertiseSettings
import android.bluetooth.le.ScanCallback
import android.bluetooth.le.ScanFilter
import android.bluetooth.le.ScanResult
import android.bluetooth.le.ScanSettings
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.ParcelUuid
import io.flutter.plugin.common.MethodCall
import io.flutter.plugin.common.MethodChannel
import java.util.Collections
import java.util.IdentityHashMap
import java.util.UUID

private const val REQUEST_CODE_BLUETOOTH = 6
private const val RETRY_AFTER_MS = 15_000L
private const val OPERATION_TIMEOUT_MS = 5_000L

// The same as in packages/nearby/src/ble/mod.rs
private val SERVICE_UUID = UUID.fromString("7a2c9d14-5e3b-4f8a-9c61-2b0e6d4a8f37")
private val TO_PERIPHERAL_UUID = UUID.fromString("7a2c9d14-5e3b-4f8a-9c61-2b0e6d4a8f38")
private val FROM_PERIPHERAL_UUID = UUID.fromString("7a2c9d14-5e3b-4f8a-9c61-2b0e6d4a8f39")

/// Turns notifications on and off, defined by the Bluetooth specification.
private val CONFIGURATION_UUID = UUID.fromString("00002902-0000-1000-8000-00805f9b34fb")

/// Carries packets over Bluetooth LE. What they mean is up to the Rust code.
///
/// Looks for other devices (central) and is visible to them (peripheral).
/// Everything runs on the main thread.
@SuppressLint("MissingPermission")
class Bluetooth(private val activity: Activity, private val channel: MethodChannel) {
    private val handler = Handler(Looper.getMainLooper())
    private val manager get() = activity.getSystemService(Context.BLUETOOTH_SERVICE) as BluetoothManager

    private val permissions: Array<String>
        get() = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            arrayOf(Manifest.permission.BLUETOOTH_SCAN, Manifest.permission.BLUETOOTH_ADVERTISE, Manifest.permission.BLUETOOTH_CONNECT)
        } else {
            arrayOf(Manifest.permission.ACCESS_FINE_LOCATION)
        }

    /// Set once the Rust code listens.
    private var wanted = false
    private var asked = false
    private var scanning = false
    private var server: BluetoothGattServer? = null

    /// The connections this device opened, by address.
    private val centrals = mutableMapOf<String, BluetoothGatt>()
    private val activeGatts = Collections.newSetFromMap(IdentityHashMap<BluetoothGatt, Boolean>())
    /// Three bytes of a packet are taken by the protocol.
    private val mtus = mutableMapOf<String, Int>()
    private val writes = mutableMapOf<String, MethodChannel.Result>()
    private val writeTimeouts = mutableMapOf<String, Runnable>()

    /// The centrals which get notifications, by address.
    private val subscribers = mutableMapOf<String, BluetoothDevice>()
    private val notifications = ArrayDeque<Pair<ByteArray, MethodChannel.Result>>()
    private var notifying: MethodChannel.Result? = null
    private var notifyAnySent = false
    private val notifyQueue = ArrayDeque<BluetoothDevice>()

    private inline fun safely(block: () -> Unit) {
        try {
            block()
        } catch (_: SecurityException) {
        }
    }

    fun handle(call: MethodCall, result: MethodChannel.Result) {
        when (call.method) {
            "start" -> {
                wanted = true
                start()
                result.success(null)
            }

            "write" -> {
                val link = call.argument<String>("link")
                val data = call.argument<ByteArray>("data")
                if (link == null || data == null) {
                    result.success(false)
                } else {
                    write(link, data, result)
                }
            }

            "notify" -> {
                val data = call.argument<ByteArray>("data")
                if (data == null) {
                    result.success(false)
                } else {
                    notifications.add(data to result)
                    nextNotification()
                }
            }

            else -> result.notImplemented()
        }
    }

    fun onRequestPermissionsResult(requestCode: Int, grantResults: IntArray) {
        if (requestCode != REQUEST_CODE_BLUETOOTH) {
            return
        }
        // Empty if another permission was being asked for, then it is asked again later.
        if (grantResults.isEmpty()) {
            asked = false
        }
        start()
    }

    fun onResume() = start()

    /// Scanning in the background only costs battery.
    fun onPause() = stopScan()

    fun dispose() {
        wanted = false
        stopScan()
        safely { manager.adapter?.bluetoothLeAdvertiser?.stopAdvertising(advertiseCallback) }
        cleanupConnections()
    }

    private fun cleanupConnections() {
        handler.removeCallbacksAndMessages(null)
        writeTimeouts.clear()
        for (pending in writes.values) {
            pending.success(false)
        }
        writes.clear()
        notifying?.success(false)
        notifying = null
        while (notifications.isNotEmpty()) {
            notifications.removeFirst().second.success(false)
        }
        notifyQueue.clear()
        subscribers.clear()
        mtus.clear()
        activeGatts.clear()
        for (gatt in centrals.values) {
            safely { gatt.close() }
        }
        centrals.clear()
        safely { server?.close() }
        server = null
    }

    private fun start() {
        val adapter = manager.adapter ?: return
        if (!wanted) {
            return
        }
        if (permissions.any { activity.checkSelfPermission(it) != PackageManager.PERMISSION_GRANTED }) {
            if (!asked) {
                asked = true
                activity.requestPermissions(permissions, REQUEST_CODE_BLUETOOTH)
            }
            return
        }
        // Tried again when the app is resumed, e.g. after turning on Bluetooth.
        if (!adapter.isEnabled) {
            scanning = false
            cleanupConnections()
            return
        }
        startPeripheral()
        startScan()
    }

    // Central

    private val scanCallback = object : ScanCallback() {
        override fun onScanResult(callbackType: Int, result: ScanResult) {
            handler.post { connect(result.device) }
        }

        override fun onScanFailed(errorCode: Int) {
            handler.post { scanning = false }
        }
    }

    private fun startScan() {
        val scanner = manager.adapter?.bluetoothLeScanner ?: return
        if (scanning) {
            return
        }
        scanning = true
        try {
            scanner.startScan(
                listOf(ScanFilter.Builder().setServiceUuid(ParcelUuid(SERVICE_UUID)).build()),
                ScanSettings.Builder().setScanMode(ScanSettings.SCAN_MODE_BALANCED).build(),
                scanCallback,
            )
        } catch (_: SecurityException) {
            scanning = false
        }
    }

    private fun stopScan() {
        if (scanning) {
            scanning = false
            safely { manager.adapter?.bluetoothLeScanner?.stopScan(scanCallback) }
        }
    }

    private fun connect(device: BluetoothDevice) {
        if (!centrals.containsKey(device.address)) {
            try {
                val gatt = device.connectGatt(activity, false, gattCallback, BluetoothDevice.TRANSPORT_LE)
                if (gatt != null) {
                    activeGatts.add(gatt)
                    centrals[device.address] = gatt
                }
            } catch (_: SecurityException) {
            }
        }
    }

    private fun drop(gatt: BluetoothGatt) {
        if (!activeGatts.remove(gatt)) {
            return
        }
        val address = gatt.device.address
        mtus.remove(address)
        channel.invokeMethod("centralClosed", mapOf("link" to address))
        completeWrite(address, false)
        safely {
            gatt.disconnect()
            gatt.close()
        }
        // Not again right away.
        handler.postDelayed({
            if (centrals[address] === gatt) {
                centrals.remove(address)
            }
        }, RETRY_AFTER_MS)
    }

    private fun completeWrite(address: String, success: Boolean) {
        writeTimeouts.remove(address)?.let(handler::removeCallbacks)
        writes.remove(address)?.success(success)
    }

    private val gattCallback = object : BluetoothGattCallback() {
        override fun onConnectionStateChange(gatt: BluetoothGatt, status: Int, newState: Int) {
            handler.post {
                if (newState == BluetoothProfile.STATE_CONNECTED && status == BluetoothGatt.GATT_SUCCESS) {
                    try {
                        if (!gatt.requestMtu(517)) {
                            gatt.discoverServices()
                        }
                    } catch (_: SecurityException) {
                        drop(gatt)
                    }
                } else {
                    drop(gatt)
                }
            }
        }

        override fun onMtuChanged(gatt: BluetoothGatt, mtu: Int, status: Int) {
            handler.post {
                if (status == BluetoothGatt.GATT_SUCCESS) {
                    mtus[gatt.device.address] = mtu
                }
                try {
                    gatt.discoverServices()
                } catch (_: SecurityException) {
                    drop(gatt)
                }
            }
        }

        override fun onServicesDiscovered(gatt: BluetoothGatt, status: Int) {
            handler.post {
                if (status != BluetoothGatt.GATT_SUCCESS) {
                    drop(gatt)
                    return@post
                }
                val service = gatt.getService(SERVICE_UUID)
                val notify = service?.getCharacteristic(FROM_PERIPHERAL_UUID)
                val configuration = notify?.getDescriptor(CONFIGURATION_UUID)
                val subscribed = try {
                    configuration != null && gatt.setCharacteristicNotification(notify, true)
                } catch (_: SecurityException) {
                    false
                }
                if (!subscribed || configuration == null) {
                    drop(gatt)
                    return@post
                }
                val enable = BluetoothGattDescriptor.ENABLE_NOTIFICATION_VALUE
                try {
                    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                        gatt.writeDescriptor(configuration, enable)
                    } else {
                        @Suppress("DEPRECATION")
                        configuration.value = enable
                        @Suppress("DEPRECATION")
                        gatt.writeDescriptor(configuration)
                    }
                } catch (_: SecurityException) {
                    drop(gatt)
                }
            }
        }

        override fun onDescriptorWrite(gatt: BluetoothGatt, descriptor: BluetoothGattDescriptor, status: Int) {
            handler.post {
                if (status == BluetoothGatt.GATT_SUCCESS) {
                    val maxPacket = (mtus[gatt.device.address] ?: 23) - 3
                    channel.invokeMethod("centralOpened", mapOf("link" to gatt.device.address, "maxPacket" to maxPacket))
                } else {
                    drop(gatt)
                }
            }
        }

        override fun onCharacteristicWrite(gatt: BluetoothGatt, characteristic: BluetoothGattCharacteristic, status: Int) {
            handler.post { completeWrite(gatt.device.address, status == BluetoothGatt.GATT_SUCCESS) }
        }

        override fun onCharacteristicChanged(gatt: BluetoothGatt, characteristic: BluetoothGattCharacteristic, value: ByteArray) {
            val data = value.copyOf()
            handler.post { channel.invokeMethod("centralReceived", mapOf("link" to gatt.device.address, "data" to data)) }
        }

        @Deprecated("Called before Android 13")
        @Suppress("DEPRECATION")
        override fun onCharacteristicChanged(gatt: BluetoothGatt, characteristic: BluetoothGattCharacteristic) {
            if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) {
                onCharacteristicChanged(gatt, characteristic, characteristic.value ?: return)
            }
        }
    }

    private fun write(address: String, data: ByteArray, result: MethodChannel.Result) {
        val gatt = centrals[address]
        val characteristic = gatt?.getService(SERVICE_UUID)?.getCharacteristic(TO_PERIPHERAL_UUID)
        if (gatt == null || characteristic == null || writes.containsKey(address)) {
            result.success(false)
            return
        }
        writes[address] = result
        val timeout = Runnable {
            if (writes[address] === result) {
                writeTimeouts.remove(address)
                writes.remove(address)?.success(false)
            }
        }
        writeTimeouts[address] = timeout
        handler.postDelayed(timeout, OPERATION_TIMEOUT_MS)

        val started = try {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                val type = BluetoothGattCharacteristic.WRITE_TYPE_DEFAULT
                gatt.writeCharacteristic(characteristic, data, type) == BluetoothStatusCodes.SUCCESS
            } else {
                @Suppress("DEPRECATION")
                characteristic.value = data
                @Suppress("DEPRECATION")
                gatt.writeCharacteristic(characteristic)
            }
        } catch (_: SecurityException) {
            false
        }
        if (!started) {
            completeWrite(address, false)
        }
    }

    // Peripheral

    private val advertiseCallback = object : AdvertiseCallback() {
        override fun onStartFailure(errorCode: Int) {
            handler.post {
                safely { server?.close() }
                server = null
            }
        }
    }

    private fun startAdvertising() {
        val advertiser = manager.adapter?.bluetoothLeAdvertiser ?: return
        safely {
            advertiser.startAdvertising(
                AdvertiseSettings.Builder().setAdvertiseMode(AdvertiseSettings.ADVERTISE_MODE_BALANCED).setConnectable(true).build(),
                AdvertiseData.Builder().setIncludeDeviceName(false).addServiceUuid(ParcelUuid(SERVICE_UUID)).build(),
                advertiseCallback,
            )
        }
    }

    private fun startPeripheral() {
        if (manager.adapter?.bluetoothLeAdvertiser == null || server != null) {
            return
        }
        val server = try {
            manager.openGattServer(activity, serverCallback)
        } catch (_: SecurityException) {
            null
        } ?: return
        this.server = server

        val service = BluetoothGattService(SERVICE_UUID, BluetoothGattService.SERVICE_TYPE_PRIMARY)
        service.addCharacteristic(
            BluetoothGattCharacteristic(
                TO_PERIPHERAL_UUID,
                BluetoothGattCharacteristic.PROPERTY_WRITE,
                BluetoothGattCharacteristic.PERMISSION_WRITE,
            ),
        )
        val notify = BluetoothGattCharacteristic(
            FROM_PERIPHERAL_UUID,
            BluetoothGattCharacteristic.PROPERTY_NOTIFY,
            BluetoothGattCharacteristic.PERMISSION_READ,
        )
        notify.addDescriptor(
            BluetoothGattDescriptor(
                CONFIGURATION_UUID,
                BluetoothGattDescriptor.PERMISSION_READ or BluetoothGattDescriptor.PERMISSION_WRITE,
            ),
        )
        service.addCharacteristic(notify)
        val added = try {
            server.addService(service)
        } catch (_: SecurityException) {
            false
        }
        if (!added) {
            safely { server.close() }
            this.server = null
        }
    }

    private val serverCallback = object : BluetoothGattServerCallback() {
        override fun onServiceAdded(status: Int, service: BluetoothGattService) {
            handler.post {
                if (status == BluetoothGatt.GATT_SUCCESS && server != null) {
                    startAdvertising()
                } else {
                    safely { server?.close() }
                    server = null
                }
            }
        }

        override fun onConnectionStateChange(device: BluetoothDevice, status: Int, newState: Int) {
            handler.post {
                if (newState == BluetoothProfile.STATE_DISCONNECTED) {
                    subscribers.remove(device.address)
                    channel.invokeMethod("peripheralClosed", mapOf("client" to device.address))
                }
            }
        }

        override fun onCharacteristicWriteRequest(
            device: BluetoothDevice,
            requestId: Int,
            characteristic: BluetoothGattCharacteristic,
            preparedWrite: Boolean,
            responseNeeded: Boolean,
            offset: Int,
            value: ByteArray,
        ) {
            val data = value.copyOf()
            handler.post {
                if (responseNeeded) {
                    safely { server?.sendResponse(device, requestId, BluetoothGatt.GATT_SUCCESS, offset, null) }
                }
                if (characteristic.uuid == TO_PERIPHERAL_UUID) {
                    channel.invokeMethod("peripheralReceived", mapOf("client" to device.address, "data" to data))
                }
            }
        }

        override fun onDescriptorWriteRequest(
            device: BluetoothDevice,
            requestId: Int,
            descriptor: BluetoothGattDescriptor,
            preparedWrite: Boolean,
            responseNeeded: Boolean,
            offset: Int,
            value: ByteArray,
        ) {
            val enabled = value.contentEquals(BluetoothGattDescriptor.ENABLE_NOTIFICATION_VALUE)
            handler.post {
                if (descriptor.uuid == CONFIGURATION_UUID) {
                    if (enabled) {
                        subscribers[device.address] = device
                    } else {
                        subscribers.remove(device.address)
                    }
                }
                if (responseNeeded) {
                    safely { server?.sendResponse(device, requestId, BluetoothGatt.GATT_SUCCESS, offset, null) }
                }
            }
        }

        override fun onNotificationSent(device: BluetoothDevice, status: Int) {
            handler.post {
                if (status == BluetoothGatt.GATT_SUCCESS) {
                    notifyAnySent = true
                }
                notifyNextDevice()
            }
        }
    }

    /// Only one notification can be on its way.
    private fun nextNotification() {
        if (notifying != null) {
            return
        }
        val (data, result) = notifications.removeFirstOrNull() ?: return
        val characteristic = server?.getService(SERVICE_UUID)?.getCharacteristic(FROM_PERIPHERAL_UUID)
        if (characteristic == null || subscribers.isEmpty()) {
            result.success(false)
            nextNotification()
            return
        }
        notifying = result
        notifyAnySent = false
        notifyData = data
        notifyQueue.clear()
        notifyQueue.addAll(subscribers.values)
        handler.postDelayed(notifyTimeout, OPERATION_TIMEOUT_MS)
        notifyNextDevice()
    }

    private var notifyData = ByteArray(0)

    private val notifyTimeout = Runnable { finishNotification(false) }

    private fun notifyNextDevice() {
        if (notifying == null) {
            return
        }
        val server = server
        val characteristic = server?.getService(SERVICE_UUID)?.getCharacteristic(FROM_PERIPHERAL_UUID)
        while (server != null && characteristic != null) {
            val device = notifyQueue.removeFirstOrNull() ?: break
            val started = try {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                    server.notifyCharacteristicChanged(device, characteristic, false, notifyData) == BluetoothStatusCodes.SUCCESS
                } else {
                    @Suppress("DEPRECATION")
                    characteristic.value = notifyData
                    @Suppress("DEPRECATION")
                    server.notifyCharacteristicChanged(device, characteristic, false)
                }
            } catch (_: SecurityException) {
                false
            }
            if (started) {
                return
            }
        }
        finishNotification(notifyAnySent)
    }

    private fun finishNotification(sent: Boolean) {
        handler.removeCallbacks(notifyTimeout)
        val result = notifying ?: return
        notifying = null
        result.success(sent)
        nextNotification()
    }
}
