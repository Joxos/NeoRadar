<script lang="ts">
  import { normalizeWatchStatus, teamLabel, watchIcon, watchLabel } from '../format';
  import type { PlayerDto, Side } from '../types';

  let { players }: { players: PlayerDto[] } = $props();

  const hits = $derived(players.filter((player) => player.watchStatus !== 'none'));

  function sideOf(player: PlayerDto): Side {
    return player.relation === 'enemy' ? 'enemy' : 'ally';
  }
</script>

<section class="panel watch">
  <div class="panel-head">
    <span class="panel-title">
      关注命中 <span class="mono watch-count">{hits.length}</span>
    </span>
    <span class="micro">WATCHLIST</span>
  </div>

  <div class="watch-list">
    {#if hits.length === 0}
      <div class="watch-empty">本场没有命中关注名单的玩家</div>
    {:else}
      {#each hits as player (player.accountId ?? player.name)}
        <div class="watch-item">
          <span class="watch-ico {normalizeWatchStatus(player.watchStatus)}" title={watchLabel(player.watchStatus)}>
            {@html watchIcon(player.watchStatus)}
          </span>
          <span class="watch-name">{player.name}</span>
          <span class="watch-ship">{player.ship.name}</span>
          <span class="watch-team {sideOf(player)}">{teamLabel(sideOf(player))}</span>
        </div>
      {/each}
    {/if}
  </div>
</section>
