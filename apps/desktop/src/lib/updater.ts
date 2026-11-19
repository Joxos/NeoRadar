import { confirm } from '@tauri-apps/plugin-dialog';
import { check } from '@tauri-apps/plugin-updater';

import { errorMessage } from './errors';
import { isTauri } from './ipc';
import type { RunLog } from './state/runLog.svelte';
import type { ToastController } from './state/toast.svelte';

/**
 * Checks the configured GitHub Release manifest once at startup. The packaged
 * Windows installer exits the app and restarts it after a successful install,
 * so there is no relaunch call here.
 */
export async function checkForUpdates(log: RunLog, toast: ToastController): Promise<void> {
  if (!isTauri || import.meta.env.DEV) {
    return;
  }

  try {
    const update = await check({ timeout: 15_000 });
    if (!update) {
      return;
    }

    const accepted = await confirm(
      `发现新版本 ${update.version}，是否现在下载并安装？`,
      {
        title: 'NeoRadar 更新',
        kind: 'info',
        okLabel: '更新',
        cancelLabel: '稍后'
      }
    );
    if (!accepted) {
      await update.close();
      return;
    }

    log.push('info', `正在下载 NeoRadar ${update.version}`, 'update');
    toast.notify(`正在下载 NeoRadar ${update.version}`);
    // On Windows this launches the NSIS updater and exits the app.
    await update.downloadAndInstall();
  } catch (cause) {
    // Offline launches and GitHub rate limits should never block the app.
    log.push('warn', `更新检查失败：${errorMessage(cause)}`, 'update', false);
  }
}
