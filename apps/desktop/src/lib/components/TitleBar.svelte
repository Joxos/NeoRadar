<script lang="ts">
  import {
    Camera,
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
      <RefreshCw size={16} strokeWidth={1.6} />
    </button>
    <button class="icon-btn" title="打开回放文件" aria-label="打开回放文件" onclick={() => onAction('open')}>
      <FolderOpen size={16} strokeWidth={1.6} />
    </button>
    <button class="icon-btn" title="保存截图" aria-label="保存截图" onclick={() => onAction('screenshot')}>
      <Camera size={16} strokeWidth={1.6} />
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
