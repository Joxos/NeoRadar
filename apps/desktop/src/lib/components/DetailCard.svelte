<script lang="ts">
  import { known, num, pct, playerLabel, tierLabel } from '../format';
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

<div class="detail overlay-surface show" data-side={side} style="left:{left}px; top:{top}px;">
  <div class="detail-head">
    <span class="detail-name">{playerLabel(player)}</span>
    <span class="detail-ship">{player.ship.name} · {tierLabel(player.ship.tier)}</span>
  </div>

  {#if player.hidden}
    <div class="detail-hidden">该玩家隐藏了战绩，账号与单船数据不可用。</div>
  {:else}
    <div class="popover-grid">
      <div class="popover-col">
        <span class="detail-col-title">账号</span>
        <div class="detail-row"><span>场次</span><b>{num(known(account.battles))}</b></div>
        <div class="detail-row"><span>胜率</span><b>{pct(known(account.winrate))}</b></div>
        <div class="detail-row"><span>场均经验</span><b>{num(known(account.avgExp))}</b></div>
      </div>
      <div class="detail-divider"></div>
      <div class="popover-col">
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

<style>
  /* The border/background/shadow chrome comes from `.overlay-surface`; this
     block owns only the detail card's own layout and content. */
  .detail {
    position: fixed;
    z-index: var(--z-popover);
    width: 326px;
    padding: 12px 13px 11px;
    opacity: 0;
    transform: translateY(3px);
    pointer-events: none;
    transition: opacity 120ms ease, transform 120ms ease;
  }
  .detail.show { opacity: 1; transform: none; }
  .detail-head { display: flex; align-items: baseline; gap: 7px; }
  .detail-name { font-size: 13px; font-weight: 600; }
  .detail-ship { color: var(--text-3); font-size: 10.5px; }
  .popover-grid { display: grid; grid-template-columns: 1fr 1px 1fr; gap: 10px; margin-top: 10px; }
  .popover-col { display: flex; flex-direction: column; gap: 5px; }
  .detail-col-title { font-size: 9px; letter-spacing: 0.14em; color: var(--text-3); text-transform: uppercase; }
  .detail-row { display: flex; align-items: baseline; justify-content: space-between; gap: 8px; font-size: 11px; }
  .detail-row span { color: var(--text-3); }
  .detail-row b {
    font: 600 11px/1 var(--font-mono);
    font-variant-numeric: tabular-nums;
    color: var(--text);
  }
  .detail-divider { background: var(--line); }
  .detail-sub {
    display: flex;
    gap: 12px;
    margin-top: 9px;
    padding-top: 8px;
    border-top: 1px solid var(--line);
    color: var(--text-3);
    font-size: 10px;
  }
  .detail-sub b { color: var(--text-2); font-family: var(--font-mono); font-weight: 600; }
  .detail-hidden { margin-top: 9px; color: var(--text-3); font-size: 11px; }
</style>
