import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';

import type { AppInfoDto, BattlefieldDto } from './types';

export const isTauri =
  typeof window !== 'undefined' &&
  '__TAURI_INTERNALS__' in (window as unknown as Record<string, unknown>);

function requireTauri(): void {
  if (!isTauri) {
    throw new Error('桌面后端不可用：请使用 pnpm tauri dev 启动应用。');
  }
}

export async function loadSampleBattle(): Promise<BattlefieldDto> {
  if (!isTauri) {
    const response = await fetch('/sample-battle.json');
    if (!response.ok) {
      throw new Error(`浏览器预览样例加载失败（HTTP ${response.status}）。`);
    }
    return (await response.json()) as BattlefieldDto;
  }
  return invoke<BattlefieldDto>('load_sample_battle');
}

export async function loadBattle(path: string): Promise<BattlefieldDto> {
  requireTauri();
  return invoke<BattlefieldDto>('load_battle', { path });
}

export async function appInfo(): Promise<AppInfoDto> {
  requireTauri();
  return invoke<AppInfoDto>('app_info');
}

export async function copyText(text: string): Promise<void> {
  try {
    await navigator.clipboard.writeText(text);
    return;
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
