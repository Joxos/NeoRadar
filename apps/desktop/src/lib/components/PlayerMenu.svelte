<script lang="ts">
  import { playerLabel } from '../format';
  import type { PlayerDto } from '../types';

  let {
    player,
    x,
    y,
    onselect,
    oncopy,
    onclose
  }: {
    player: PlayerDto;
    x: number;
    y: number;
    onselect: (status: string) => void;
    oncopy: () => void;
    onclose: () => void;
  } = $props();

  const left = $derived(Math.max(8, Math.min(x, window.innerWidth - 236)));
  const top = $derived(Math.max(8, Math.min(y, window.innerHeight - 330)));
  const disabled = $derived(player.accountId === null);
</script>

<button class="player-menu-backdrop" aria-label="关闭玩家菜单" onclick={onclose}></button>
<div class="player-menu overlay-surface" style="left:{left}px; top:{top}px" role="menu">
  <div class="player-menu-head">
    <span>{playerLabel(player)}</span>
    <span>{player.ship.name}</span>
  </div>
  <button role="menuitem" disabled={disabled} class:active={player.watchStatus === 'positive'} onclick={() => onselect('positive')}>
    正向关注
  </button>
  <button role="menuitem" disabled={disabled} class:active={player.watchStatus === 'negative'} onclick={() => onselect('negative')}>
    负向关注
  </button>
  <button role="menuitem" disabled={disabled} class:active={player.watchStatus === 'cheater'} onclick={() => onselect('cheater')}>
    作弊嫌疑
  </button>
  <div class="player-menu-sep"></div>
  <button role="menuitem" onclick={oncopy}>复制战绩</button>
  <div class="player-menu-sep"></div>
  <button role="menuitem" class="player-menu-cancel" onclick={onclose}>关闭菜单</button>
</div>

<style>
  /* Chrome (border/background/shadow) is shared with DetailCard. */
  .player-menu-backdrop {
    position: fixed;
    inset: 0;
    z-index: var(--z-menu-backdrop);
    border: 0;
    padding: 0;
    background: transparent;
    cursor: default;
  }
  .player-menu {
    position: fixed;
    z-index: var(--z-menu);
    width: 236px;
    padding: 6px;
  }
  .player-menu-head {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 8px 10px 9px;
    border-bottom: 1px solid var(--line);
    font-size: 13px;
    font-weight: 600;
  }
  .player-menu-head span:last-child {
    color: var(--text-3);
    font-size: 11px;
    font-weight: 400;
  }
  .player-menu button {
    display: block;
    width: 100%;
    padding: 8px 10px;
    border: 0;
    border-radius: 5px;
    background: transparent;
    color: var(--text);
    font-size: 13px;
    text-align: left;
    cursor: pointer;
  }
  .player-menu button:hover { background: var(--surface-2); }
  .player-menu button:disabled { opacity: 0.4; cursor: default; }
  .player-menu button.active {
    color: var(--accent);
    background: color-mix(in srgb, var(--accent) 8%, transparent);
  }
  .player-menu button.active::after { content: "✓"; float: right; font-size: 12px; }
  .player-menu-sep { height: 1px; margin: 4px 2px; background: var(--line); }
  .player-menu-cancel { color: var(--text-3) !important; }
</style>
