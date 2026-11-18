import { errorMessage } from '../errors';
import { getSettings, saveSettings } from '../ipc';
import type { SettingsDto } from '../types';
import type { RunLog } from './runLog.svelte';
import type { ToastController } from './toast.svelte';

/** Settings value, load/save IPC and the settings dialog visibility. */
export class SettingsController {
  value = $state<SettingsDto | null>(null);
  open = $state(false);
  needsSetup = $derived(this.value !== null && !this.value.gamePath);

  #log: RunLog;
  #toast: ToastController;

  constructor(deps: { log: RunLog; toast: ToastController }) {
    this.#log = deps.log;
    this.#toast = deps.toast;
  }

  async load(): Promise<void> {
    this.#log.push('info', '正在读取设置', 'settings');
    this.value = await getSettings();
    this.#log.push('success', '设置已载入', 'settings');
  }

  /** Returns false when settings are still loading, after telling the user. */
  show(): boolean {
    if (!this.value) {
      this.#toast.notify('设置仍在加载');
      return false;
    }
    this.open = true;
    return true;
  }

  close(): void {
    this.open = false;
  }

  async save(next: SettingsDto): Promise<void> {
    try {
      this.value = await saveSettings(next);
      this.open = false;
      this.#log.push('success', '设置已保存', 'settings');
      this.#toast.notify('设置已保存');
    } catch (cause) {
      const text = errorMessage(cause);
      this.#log.push('error', `设置保存失败：${text}`, 'settings');
      this.#toast.notify(text);
      throw cause;
    }
  }

  /** Browser-preview shortcut for `?setup=0`; the native app always reads disk. */
  overrideGamePath(path: string): void {
    if (this.value) {
      this.value = { ...this.value, gamePath: path };
    }
  }
}
