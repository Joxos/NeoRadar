import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { open } from '@tauri-apps/plugin-dialog';

import { DEFAULT_SETTINGS } from './settings';
import type {
  AppInfoDto,
  BattleEndedEvent,
  BattlePhase,
  BattleProgressEvent,
  BattleResultsDto,
  BattleStateEvent,
  BattlefieldDto,
  GameAssetsDto,
  GameAssetsRequest,
  SettingsDto
} from './types';

export const isTauri =
  typeof window !== 'undefined' &&
  '__TAURI_INTERNALS__' in (window as unknown as Record<string, unknown>);

function requireTauri(): void {
  if (!isTauri) {
    throw new Error('桌面后端不可用：请使用 pnpm tauri dev 启动应用。');
  }
}

export async function loadBattle(path: string): Promise<BattlefieldDto> {
  requireTauri();
  return invoke<BattlefieldDto>('load_battle', { path });
}

export async function getSettings(): Promise<SettingsDto> {
  if (!isTauri) {
    return structuredClone(DEFAULT_SETTINGS);
  }
  return invoke<SettingsDto>('get_settings');
}

export async function getAppInfo(): Promise<AppInfoDto> {
  if (!isTauri) {
    return { productName: document.title, version: '' };
  }
  return invoke<AppInfoDto>('app_info');
}

export async function getAutoRefresh(): Promise<boolean> {
  if (!isTauri) return true;
  return invoke<boolean>('get_auto_refresh');
}

export async function setAutoRefresh(enabled: boolean): Promise<void> {
  if (!isTauri) return;
  await invoke('set_auto_refresh', { enabled });
}

export async function saveSettings(settings: SettingsDto): Promise<SettingsDto> {
  requireTauri();
  return invoke<SettingsDto>('save_settings', { settings });
}

export async function getCurrentBattle(): Promise<BattlefieldDto | null> {
  if (!isTauri) return null;
  return invoke<BattlefieldDto | null>('get_current_battle');
}

export async function getCurrentPhase(): Promise<BattlePhase | null> {
  if (!isTauri) return null;
  return invoke<BattlePhase | null>('get_current_phase');
}

export async function refreshBattle(): Promise<BattlefieldDto | null> {
  requireTauri();
  return invoke<BattlefieldDto | null>('refresh_battle');
}

export async function setWatchStatus(
  accountId: number,
  server: string,
  status: string
): Promise<BattlefieldDto> {
  requireTauri();
  return invoke<BattlefieldDto>('set_watch_status', {
    accountId,
    server,
    status
  });
}

export async function copyText(text: string): Promise<void> {
  if (isTauri) {
    await invoke('copy_text', { text });
    return;
  }
  try {
    await navigator.clipboard.writeText(text);
  } catch {
    const textarea = document.createElement('textarea');
    textarea.value = text;
    textarea.style.position = 'fixed';
    textarea.style.opacity = '0';
    document.body.appendChild(textarea);
    textarea.select();
    try {
      document.execCommand('copy');
    } finally {
      textarea.remove();
    }
  }
}

export async function pickDirectory(): Promise<string | null> {
  if (!isTauri) return null;
  const selected = await open({
    directory: true,
    multiple: false,
    title: '选择 World of Warships 根目录'
  });
  return typeof selected === 'string' ? selected : null;
}

export async function pickReplay(): Promise<string | null> {
  if (!isTauri) return null;
  const selected = await open({
    directory: false,
    multiple: false,
    title: '打开回放或 tempArenaInfo.json',
    filters: [
      { name: 'Replay / tempArenaInfo', extensions: ['json', 'wowsreplay'] }
    ]
  });
  return typeof selected === 'string' ? selected : null;
}

export async function onBattleState(
  handler: (payload: BattleStateEvent) => void
): Promise<UnlistenFn> {
  if (!isTauri) return () => {};
  return listen<BattleStateEvent>('battle:state', (event) => handler(event.payload));
}

export async function onBattleReady(
  handler: (payload: BattlefieldDto) => void
): Promise<UnlistenFn> {
  if (!isTauri) return () => {};
  return listen<BattlefieldDto>('battle:ready', (event) => handler(event.payload));
}

export async function onBattleProgress(
  handler: (payload: BattleProgressEvent) => void
): Promise<UnlistenFn> {
  if (!isTauri) return () => {};
  return listen<BattleProgressEvent>('battle:progress', (event) => handler(event.payload));
}

export async function onBattleEnded(
  handler: (payload: BattleEndedEvent) => void
): Promise<UnlistenFn> {
  if (!isTauri) return () => {};
  return listen<BattleEndedEvent>('battle:ended', (event) => handler(event.payload));
}

export async function loadBattleResults(replayPath: string): Promise<BattleResultsDto> {
  requireTauri();
  return invoke<BattleResultsDto>('load_battle_results', { replayPath });
}

/** Unpacks the battle's game-owned assets from the client install. */
export async function loadGameAssets(request: GameAssetsRequest): Promise<GameAssetsDto> {
  requireTauri();
  return invoke<GameAssetsDto>('load_game_assets', { request });
}

export type WindowAction = 'minimize' | 'toggleMaximize' | 'close';

export async function windowAction(action: WindowAction): Promise<void> {
  if (!isTauri) return;
  const window = getCurrentWindow();
  if (action === 'minimize') {
    await window.minimize();
  } else if (action === 'toggleMaximize') {
    await window.toggleMaximize();
  } else {
    await window.close();
  }
}
