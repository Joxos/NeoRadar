import {
  error as pluginError,
  info as pluginInfo,
  warn as pluginWarn
} from '@tauri-apps/plugin-log';

import { isTauri } from '../ipc';
import type { LogEntry, LogLevel } from '../types';

export type LogCategory =
  | 'ui'
  | 'load'
  | 'provider'
  | 'results'
  | 'watch'
  | 'settings'
  | 'update'
  | 'preview';

/**
 * In-memory run log rendered by the balance panel; every entry is mirrored to
 * tauri-plugin-log (stdout + rolling file) unless `persist` is false.
 */
export class RunLog {
  entries = $state<LogEntry[]>([]);

  push(
    level: LogLevel,
    message: string,
    category: LogCategory = 'ui',
    persist = true
  ): void {
    this.entries.push({ level, message });
    if (!persist || !isTauri) {
      return;
    }
    const line = `[${category}] ${message}`;
    const sink = level === 'error' ? pluginError : level === 'warn' ? pluginWarn : pluginInfo;
    void sink(line).catch(() => {
      // Logging must never break the UI.
    });
  }
}
