package dev.socketsweep;

import android.app.usage.StorageStats;
import android.app.usage.StorageStatsManager;
import android.content.Context;
import android.os.Process;
import android.os.UserHandle;
import android.os.storage.StorageManager;

/**
 * Per-package internal storage, from {@link StorageStatsManager}: the same
 * figures Settings shows as an app's size, data and cache. Read only.
 */
final class AppStats {
    private final StorageStatsManager manager;
    private final UserHandle user = Process.myUserHandle();
    private boolean failed;

    private AppStats(StorageStatsManager manager) {
        this.manager = manager;
    }

    /** Null when the phone offers no storage stats service to this process. */
    static AppStats create(Context context) {
        StorageStatsManager manager = context.getSystemService(StorageStatsManager.class);
        return manager == null ? null : new AppStats(manager);
    }

    /**
     * Bytes of {code, data excluding cache, cache} for {@code pkg}, or null
     * when the phone will not say for this package (a permission it is
     * denied, a package that vanished, a storage error): one app costs only
     * its own figures.
     */
    long[] query(String pkg) {
        try {
            StorageStats stats =
                    manager.queryStatsForPackage(StorageManager.UUID_DEFAULT, pkg, user);
            long cache = stats.getCacheBytes();
            // getDataBytes includes the cache; split it so the three add up.
            long data = Math.max(0, stats.getDataBytes() - cache);
            return new long[] {stats.getAppBytes(), data, cache};
        } catch (Exception e) {
            if (!failed) {
                // The first reason is enough to tell a denied permission from
                // a broken package; the host only sees that stats are missing.
                failed = true;
                System.err.println("socketsweep-helper: no stats for " + pkg + ": " + e);
            }
            return null;
        }
    }
}
