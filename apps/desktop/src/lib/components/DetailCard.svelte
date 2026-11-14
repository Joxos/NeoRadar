<script lang="ts">
  import { known, num, pct, tierLabel } from '../format';
  import type { PlayerDto, Side } from '../types';

  let {
    player,
    side,
    left,
    top
  }: {
    player: PlayerDto;
    side: Side;
    left: number;
    top: number;
  } = $props();

  const account = $derived(player.stats.account);
  const ship = $derived(player.stats.ship);
  const stats = $derived(player.stats);
</script>

<div class="detail show" data-side={side} style="left:{left}px; top:{top}px;">
  <div class="detail-head">
    <span class="detail-name">
      {#if player.clanTag}[{player.clanTag}] {/if}{player.name}
    </span>
    <span class="detail-ship">{player.ship.name} · {tierLabel(player.ship.tier)}</span>
  </div>

  {#if player.hidden}
    <div class="detail-hidden">该玩家隐藏了战绩，账号与单船数据不可用。</div>
  {:else}
    <div class="detail-grid">
      <div class="detail-col">
        <span class="detail-col-title">账号</span>
        <div class="detail-row"><span>场次</span><b>{num(known(account.battles))}</b></div>
        <div class="detail-row"><span>胜率</span><b>{pct(known(account.winrate))}</b></div>
        <div class="detail-row"><span>加权</span><b>{pct(known(stats.weightedWinrate))}</b></div>
        <div class="detail-row"><span>场均经验</span><b>{num(known(account.avgExp))}</b></div>
      </div>
      <div class="detail-divider"></div>
      <div class="detail-col">
        <span class="detail-col-title">单船</span>
        <div class="detail-row"><span>场次</span><b>{num(known(ship.battles))}</b></div>
        <div class="detail-row"><span>胜率</span><b>{pct(known(ship.winrate))}</b></div>
        <div class="detail-row"><span>场均伤害</span><b>{num(known(ship.avgDmg))}</b></div>
      </div>
    </div>

    <div class="detail-sub">
      <span>单人 <b>{pct(known(stats.soloWinrate))}</b></span>
      <span>双排 <b>{pct(known(stats.div2Winrate))}</b></span>
      <span>三排 <b>{pct(known(stats.div3Winrate))}</b></span>
    </div>
  {/if}
</div>
