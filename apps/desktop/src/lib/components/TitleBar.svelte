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
    <img class="brand-mark" src="/app-icon.png" alt="" aria-hidden="true" />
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

  /* ---------- titlebar ---------- */
  .titlebar {
    display: flex;
    align-items: center;
    gap: 14px;
    padding-left: 18px;
    border-bottom: 1px solid var(--line);
    background: var(--titlebar);
    backdrop-filter: blur(22px) saturate(1.15);
    -webkit-backdrop-filter: blur(22px) saturate(1.15);
    user-select: none;
  }
  .brand { display: flex; align-items: center; gap: 9px; min-width: 226px; }
  .brand-mark { width: 23px; height: 23px; border-radius: 5px; object-fit: contain; flex: 0 0 auto; }
  .brand-name { font-size: 15px; font-weight: 600; letter-spacing: 0.2px; }
  .brand-ver {
    font: 9.5px/1 var(--font-mono);
    color: var(--text-3);
    border: 1px solid var(--line);
    border-radius: 4px;
    padding: 3px 5px;
    margin-left: 2px;
  }
  .battle-status {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 30px;
    padding: 0 12px;
    border: 1px solid var(--line);
    border-radius: 999px;
    background: var(--surface-2);
    color: var(--text-2);
    font-size: 13px;
    white-space: nowrap;
  }
  .status-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--good);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--good) 14%, transparent);
    animation: pulse 2.6s ease-in-out infinite;
  }
  .status-dot.waiting {
    background: var(--text-3);
    box-shadow: none;
    animation: none;
  }
  .status-main { color: var(--text); font-weight: 600; }
  .status-sep { color: var(--text-3); }
  .titlebar-spacer { flex: 1; }
  .titlebar-actions {
    display: flex;
    align-items: center;
    gap: 3px;
  }
  .win-controls { display: flex; align-self: stretch; height: var(--titlebar-h); margin-left: 7px; }
  .win-btn {
    width: 46px;
    height: 100%;
    display: grid;
    place-items: center;
    border: 0;
    background: transparent;
    color: var(--text-2);
    cursor: default;
  }
  .win-btn :global(svg) {
    width: 12px;
    height: 12px;
    stroke: currentColor;
    fill: none;
    stroke-width: 1.2;
  }
  .win-btn:hover { background: var(--surface-2); color: var(--text); }
  .win-btn.close:hover { background: #c42b1c; color: #fff; }

  /* ---------- live states / actions ---------- */
  .status-dot.loading {
    background: var(--accent);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 16%, transparent);
  }
  .status-dot.error {
    background: var(--bad);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--bad) 16%, transparent);
    animation: none;
  }
  .status-dot.ended {
    background: var(--text-2);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--text-2) 12%, transparent);
    animation: none;
  }

  @keyframes pulse {
    0%, 100% { opacity: 1; box-shadow: 0 0 0 3px color-mix(in srgb, var(--good) 14%, transparent); }
    50% { opacity: 0.55; box-shadow: 0 0 0 5px color-mix(in srgb, var(--good) 6%, transparent); }
  }
</style>
