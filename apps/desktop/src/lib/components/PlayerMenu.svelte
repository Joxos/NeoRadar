<script lang="ts">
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
<div class="player-menu" style="left:{left}px; top:{top}px" role="menu">
  <div class="player-menu-head">
    <span>{#if player.clanTag}[{player.clanTag}] {/if}{player.name}</span>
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
  <button role="menuitem" disabled={disabled} onclick={() => onselect('none')}>
    取消关注
  </button>
  <button role="menuitem" onclick={oncopy}>复制战绩</button>
  <div class="player-menu-sep"></div>
  <button role="menuitem" class="player-menu-cancel" onclick={onclose}>关闭菜单</button>
</div>
