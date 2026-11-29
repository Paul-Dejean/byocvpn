package com.byocvpn.androidvpn

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.VpnService
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.ParcelFileDescriptor

class ByocVpnService : VpnService() {
    companion object {
        private const val IPV4_DEFAULT_ROUTE = "0.0.0.0"
        private const val IPV6_DEFAULT_ROUTE = "::"
        private const val NOTIFICATION_CHANNEL_ID = "byocvpn-session"
        private const val NOTIFICATION_CHANNEL_NAME = "VPN session"
        private const val NOTIFICATION_ID = 1
        private const val CONNECTED_NOTIFICATION_TEXT = "VPN connected"
        private const val BLOCKED_NOTIFICATION_TEXT = "VPN dropped, traffic is blocked"

        private val mainHandler = Handler(Looper.getMainLooper())
        private val pendingActions = mutableListOf<(ByocVpnService) -> Unit>()

        @Volatile
        private var runningService: ByocVpnService? = null

        fun runWithService(context: Context, action: (ByocVpnService) -> Unit) {
            mainHandler.post {
                val service = runningService
                if (service != null) {
                    action(service)
                } else {
                    pendingActions.add(action)
                    context.startService(Intent(context, ByocVpnService::class.java))
                }
            }
        }

        fun protectSocket(socketFileDescriptor: Int): Boolean {
            val service = runningService ?: return false
            return service.protect(socketFileDescriptor)
        }

        fun isRunning(): Boolean = runningService != null

        fun readLockdownStatus(): SystemLockdownStatus {
            val service = runningService
            if (service == null || Build.VERSION.SDK_INT < Build.VERSION_CODES.Q) {
                return SystemLockdownStatus(isAlwaysOn = false, isLockdownEnabled = false)
            }
            return SystemLockdownStatus(
                isAlwaysOn = service.isAlwaysOn,
                isLockdownEnabled = service.isLockdownEnabled,
            )
        }

        fun stopRunningService() {
            mainHandler.post { runningService?.stopSession() }
        }
    }

    private var activeInterface: ParcelFileDescriptor? = null

    override fun onCreate() {
        super.onCreate()
        runningService = this
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        runPendingActions()
        return START_NOT_STICKY
    }

    override fun onRevoke() {
        closeActiveInterface()
        runningService = null
        stopSelf()
    }

    override fun onDestroy() {
        closeActiveInterface()
        runningService = null
        super.onDestroy()
    }

    fun establishTunnelInterface(request: TunnelInterfaceRequest): Int {
        val tunnelInterface = buildInterface(request).establish()
            ?: throw IllegalStateException("VPN permission has not been granted")
        val tunnelFileDescriptor = tunnelInterface.dup().detachFd()
        replaceActiveInterface(tunnelInterface)
        showSessionNotification(CONNECTED_NOTIFICATION_TEXT)
        return tunnelFileDescriptor
    }

    fun establishBlockingInterface(request: TunnelInterfaceRequest) {
        val blockingInterface = buildInterface(request)
            .addDisallowedApplication(packageName)
            .establish()
            ?: throw IllegalStateException("VPN permission has not been granted")
        replaceActiveInterface(blockingInterface)
        showSessionNotification(BLOCKED_NOTIFICATION_TEXT)
    }

    private fun stopSession() {
        closeActiveInterface()
        stopForegroundNotification()
        stopSelf()
    }

    private fun buildInterface(request: TunnelInterfaceRequest): Builder {
        val builder = Builder()
            .setSession(request.sessionName)
            .setMtu(request.mtu)

        var hasIpv4Address = false
        var hasIpv6Address = false
        for (address in request.addresses) {
            val (hostAddress, prefixLength) = splitCidr(address)
            builder.addAddress(hostAddress, prefixLength)
            if (hostAddress.contains(':')) {
                hasIpv6Address = true
            } else {
                hasIpv4Address = true
            }
        }
        if (hasIpv4Address) {
            builder.addRoute(IPV4_DEFAULT_ROUTE, 0)
        }
        if (hasIpv6Address) {
            builder.addRoute(IPV6_DEFAULT_ROUTE, 0)
        }

        for (dnsServer in request.dnsServers) {
            builder.addDnsServer(dnsServer)
        }

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            builder.setMetered(false)
        }
        return builder
    }

    private fun replaceActiveInterface(newInterface: ParcelFileDescriptor) {
        val previousInterface = activeInterface
        activeInterface = newInterface
        previousInterface?.close()
    }

    private fun closeActiveInterface() {
        activeInterface?.close()
        activeInterface = null
    }

    private fun showSessionNotification(text: String) {
        val notification = buildSessionNotification(text)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            startForeground(
                NOTIFICATION_ID,
                notification,
                ServiceInfo.FOREGROUND_SERVICE_TYPE_SYSTEM_EXEMPTED,
            )
        } else {
            startForeground(NOTIFICATION_ID, notification)
        }
    }

    private fun buildSessionNotification(text: String): Notification {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val channel = NotificationChannel(
                NOTIFICATION_CHANNEL_ID,
                NOTIFICATION_CHANNEL_NAME,
                NotificationManager.IMPORTANCE_LOW,
            )
            getSystemService(NotificationManager::class.java).createNotificationChannel(channel)
        }

        val builder = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            Notification.Builder(this, NOTIFICATION_CHANNEL_ID)
        } else {
            @Suppress("DEPRECATION")
            Notification.Builder(this)
        }
        builder
            .setContentTitle(applicationInfo.loadLabel(packageManager))
            .setContentText(text)
            .setSmallIcon(applicationInfo.icon)
            .setOngoing(true)

        val launchIntent = packageManager.getLaunchIntentForPackage(packageName)
        if (launchIntent != null) {
            builder.setContentIntent(
                PendingIntent.getActivity(
                    this,
                    0,
                    launchIntent,
                    PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
                ),
            )
        }
        return builder.build()
    }

    private fun stopForegroundNotification() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N) {
            stopForeground(STOP_FOREGROUND_REMOVE)
        } else {
            @Suppress("DEPRECATION")
            stopForeground(true)
        }
    }

    private fun runPendingActions() {
        val actions = pendingActions.toList()
        pendingActions.clear()
        actions.forEach { action -> action(this) }
    }

    private fun splitCidr(address: String): Pair<String, Int> {
        val hostAddress = address.substringBefore('/')
        val defaultPrefixLength = if (hostAddress.contains(':')) 128 else 32
        val prefixLength = address.substringAfter('/', "").toIntOrNull() ?: defaultPrefixLength
        return Pair(hostAddress, prefixLength)
    }
}

data class SystemLockdownStatus(val isAlwaysOn: Boolean, val isLockdownEnabled: Boolean)
