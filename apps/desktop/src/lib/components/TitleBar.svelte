<script lang="ts">
  import {
    FolderOpen,
    Minus,
    Moon,
    RefreshCw,
    Settings2,
    Square,
    Sun,
    X
  } from '@lucide/svelte';

  import { battleTypeLabel } from '../format';
  import { windowAction } from '../ipc';
  import { BATTLE_PHASE, type BattlePhase, type BattlefieldDto } from '../types';

  let {
    appName,
    appVersion,
    theme,
    battle,
    phase,
    elapsed,
    autoRefresh,
    onToggleTheme,
    onToggleAutoRefresh,
    onAction
  }: {
    appName: string;
    appVersion: string;
    theme: 'dark' | 'light';
    battle: BattlefieldDto | null;
    phase: BattlePhase;
    elapsed: string;
    autoRefresh: boolean;
    onToggleTheme: () => void;
    onToggleAutoRefresh: () => void;
    onAction: (action: string) => void;
  } = $props();

  const playerCount = $derived(
    battle ? `${battle.allies.length}v${battle.enemies.length}` : ''
  );
  const statusLabel = $derived(
    phase === BATTLE_PHASE.Loading
      ? '加载中'
      : phase === BATTLE_PHASE.Error
        ? '读取失败'
        : phase === BATTLE_PHASE.Ended
          ? '战斗结束'
          : phase === BATTLE_PHASE.Historical
            ? '历史回放'
            : battle
              ? '战斗中'
              : '等待战斗'
  );
</script>

<header class="titlebar" data-tauri-drag-region>
  <div class="brand" data-tauri-drag-region>
    <svg
      class="brand-mark"
      viewBox="0 0 24 24"
      fill="none"
      aria-hidden="true"
    >
      <circle cx="12" cy="12" r="10.2" stroke="currentColor" stroke-width="1" opacity=".28" />
      <path d="M12 12 L20.8 9.4" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" />
      <circle cx="19.2" cy="9.9" r="1.15" fill="currentColor" />
      <path d="M12 16 L14.5 12 L12 8 L9.5 12 Z" fill="currentColor" />
    </svg>
    {#if appName}<span class="brand-name">{appName}</span>{/if}
    {#if appVersion}<span class="brand-ver">{appVersion}</span>{/if}
  </div>

  <div class="battle-status" data-tauri-drag-region>
    <span
      class="status-dot"
      class:waiting={phase === BATTLE_PHASE.Idle && !battle}
      class:loading={phase === BATTLE_PHASE.Loading}
      class:error={phase === BATTLE_PHASE.Error}
      class:ended={phase === BATTLE_PHASE.Ended}
      class:historical={phase === BATTLE_PHASE.Historical}
    ></span>
    <span class="status-main">{statusLabel}</span>
    {#if battle}
      <span class="battle-server" title="服务器">{battle.server}</span>
      <span class="status-sep">·</span>
      <span>{battleTypeLabel(battle.battleType)} {playerCount}</span>
      <span class="status-sep">·</span>
      <span class="mono">{elapsed}</span>
    {/if}
  </div>

  <span class="titlebar-spacer" data-tauri-drag-region></span>

  <div class="titlebar-actions">
    <button
      class="auto-refresh"
      class:active={autoRefresh}
      aria-pressed={autoRefresh}
      title={autoRefresh ? '暂停自动刷新回放' : '恢复自动刷新回放'}
      onclick={onToggleAutoRefresh}
    >
      <span class="auto-refresh-dot"></span>
      <span>自动刷新</span>
    </button>
    <button class="icon-btn" title="重新读取最近对局" aria-label="重新读取最近对局" onclick={() => onAction('refresh')}>
      <RefreshCw size={16} strokeWidth={1.6} />
    </button>
    <button class="icon-btn" title="打开回放文件" aria-label="打开回放文件" onclick={() => onAction('open')}>
      <FolderOpen size={16} strokeWidth={1.6} />
    </button>
    <button class="icon-btn" title="设置" aria-label="设置" onclick={() => onAction('settings')}>
      <Settings2 size={16} strokeWidth={1.6} />
    </button>
    <button class="icon-btn" title="切换深色 / 浅色" aria-label="切换深色 / 浅色" onclick={onToggleTheme}>
      {#if theme === 'dark'}
        <Moon size={16} strokeWidth={1.6} />
      {:else}
        <Sun size={16} strokeWidth={1.6} />
      {/if}
    </button>
  </div>

  <div class="win-controls">
    <button class="win-btn" title="最小化" aria-label="最小化" onclick={() => void windowAction('minimize')}>
      <Minus size={12} strokeWidth={1.4} />
    </button>
    <button class="win-btn" title="最大化" aria-label="最大化" onclick={() => void windowAction('toggleMaximize')}>
      <Square size={12} strokeWidth={1.4} />
    </button>
    <button class="win-btn close" title="关闭" aria-label="关闭" onclick={() => void windowAction('close')}>
      <X size={12} strokeWidth={1.4} />
    </button>
  </div>
</header>

<style>
  .battle-server {
    padding: 2px 6px;
    border: 1px solid var(--line);
    border-radius: 4px;
    background: var(--surface-3);
    color: var(--text-2);
    font: 600 10px/1 var(--font-mono);
    letter-spacing: 0.04em;
  }
  .status-dot.historical {
    background: var(--accent);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 16%, transparent);
    animation: none;
  }
  .auto-refresh {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 28px;
    padding: 0 8px;
    margin-right: 2px;
    border: 1px solid var(--line);
    border-radius: 6px;
    background: transparent;
    color: var(--text-3);
    font: 600 10px/1 var(--font-ui);
    letter-spacing: 0.04em;
    cursor: pointer;
  }
  .auto-refresh:hover {
    color: var(--text-2);
    background: var(--surface-2);
  }
  .auto-refresh.active {
    color: var(--text);
    border-color: color-mix(in srgb, var(--good) 35%, var(--line));
    background: color-mix(in srgb, var(--good) 10%, transparent);
  }
  .auto-refresh-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--text-3);
  }
  .auto-refresh.active .auto-refresh-dot {
    background: var(--good);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--good) 14%, transparent);
  }
</style>