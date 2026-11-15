<script lang="ts">
  import { battleTypeLabel } from '../format';
  import { windowAction } from '../ipc';
  import type { BattlePhase, BattlefieldDto } from '../types';

  let {
    theme,
    battle,
    phase,
    elapsed,
    onToggleTheme,
    onAction
  }: {
    theme: 'dark' | 'light';
    battle: BattlefieldDto | null;
    phase: BattlePhase;
    elapsed: string;
    onToggleTheme: () => void;
    onAction: (action: string) => void;
  } = $props();

  const playerCount = $derived(
    battle ? `${battle.allies.length}v${battle.enemies.length}` : ''
  );
  const statusLabel = $derived(
    phase === 'loading'
      ? '加载中'
      : phase === 'error'
        ? '读取失败'
        : phase === 'ended'
          ? '战斗结束'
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
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      aria-hidden="true"
    >
      <circle cx="12" cy="12" r="9" opacity=".30" />
      <circle cx="12" cy="12" r="5.4" opacity=".55" />
      <path d="M12 3v9l6.2 3.9" />
      <circle cx="12" cy="12" r="1.35" fill="currentColor" stroke="none" />
    </svg>
    <span class="brand-name">NeoApeRadar</span>
    <span class="brand-ver">0.1.0</span>
  </div>

  <div class="battle-status" data-tauri-drag-region>
    <span
      class="status-dot"
      class:waiting={phase === 'idle' && !battle}
      class:loading={phase === 'loading'}
      class:error={phase === 'error'}
      class:ended={phase === 'ended'}
    ></span>
    <span class="status-main">{statusLabel}</span>
    {#if battle}
      <span class="status-sep">·</span>
      <span>{battleTypeLabel(battle.battleType)} {playerCount}</span>
      <span class="status-sep">·</span>
      <span class="mono">{elapsed}</span>
    {/if}
  </div>

  <span class="titlebar-spacer" data-tauri-drag-region></span>

  <div class="titlebar-actions">
    <span class="chip"><i></i>{battle?.server ?? '——'}</span>
    <button class="icon-btn" title="重新读取最近对局" aria-label="重新读取最近对局" onclick={() => onAction('refresh')}>
      <svg viewBox="0 0 16 16"><path d="M13.2 8a5.2 5.2 0 1 1-1.65-3.8" /><path d="M13.2 2.8v3.1h-3.1" /></svg>
    </button>
    <button class="icon-btn" title="打开回放文件" aria-label="打开回放文件" onclick={() => onAction('open')}>
      <svg viewBox="0 0 16 16"><path d="M2 5.4V12a1.4 1.4 0 0 0 1.4 1.4h9.2A1.4 1.4 0 0 0 14 12V6.4A1.4 1.4 0 0 0 12.6 5H8.2L6.8 3H3.4A1.4 1.4 0 0 0 2 4.4v1z" /></svg>
    </button>
    <button class="icon-btn" title="保存截图" aria-label="保存截图" onclick={() => onAction('screenshot')}>
      <svg viewBox="0 0 16 16"><rect x="2" y="4.4" width="12" height="8.8" rx="1.8" /><circle cx="8" cy="8.8" r="2.4" /><path d="M5.4 4.4 6.2 2.7h3.6l.8 1.7" /></svg>
    </button>
    <button class="icon-btn" title="设置" aria-label="设置" onclick={() => onAction('settings')}>
      <svg viewBox="0 0 16 16"><path d="M2.6 5.2h10.8M2.6 8h7.2M2.6 10.8h4.6" /><circle cx="12.1" cy="8" r="1.4" /><circle cx="9.4" cy="10.8" r="1.4" /></svg>
    </button>
    <button class="icon-btn" title="切换深色 / 浅色" aria-label="切换深色 / 浅色" onclick={onToggleTheme}>
      {#if theme === 'dark'}
        <svg viewBox="0 0 16 16"><path d="M13.6 10.3A6.1 6.1 0 0 1 5.7 2.4a6.1 6.1 0 1 0 7.9 7.9z" /></svg>
      {:else}
        <svg viewBox="0 0 16 16"><circle cx="8" cy="8" r="3.1" /><path d="M8 1.4v1.8M8 12.8v1.8M1.4 8h1.8M12.8 8h1.8M3.3 3.3l1.3 1.3M11.4 11.4l1.3 1.3M12.7 3.3l-1.3 1.3M4.6 11.4l-1.3 1.3" /></svg>
      {/if}
    </button>
  </div>

  <div class="win-controls">
    <button class="win-btn" title="最小化" aria-label="最小化" onclick={() => void windowAction('minimize')}>
      <svg viewBox="0 0 12 12"><path d="M2 6h8" /></svg>
    </button>
    <button class="win-btn" title="最大化" aria-label="最大化" onclick={() => void windowAction('toggleMaximize')}>
      <svg viewBox="0 0 12 12"><rect x="2.4" y="2.4" width="7.2" height="7.2" rx=".8" /></svg>
    </button>
    <button class="win-btn close" title="关闭" aria-label="关闭" onclick={() => void windowAction('close')}>
      <svg viewBox="0 0 12 12"><path d="m3 3 6 6M9 3 3 9" /></svg>
    </button>
  </div>
</header>
