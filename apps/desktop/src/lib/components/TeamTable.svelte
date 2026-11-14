<script lang="ts">
  import {
    known,
    num,
    pct,
    shipClassColor,
    teamLabel,
    tierLabel,
    watchIcon,
    watchLabel,
    wrClass
  } from '../format';
  import type { AggregateDto, PlayerDto, Side } from '../types';

  let {
    players,
    side,
    aggregate,
    onhover,
    onmenu,
    onleave
  }: {
    players: PlayerDto[];
    side: Side;
    aggregate: AggregateDto;
    onhover: (player: PlayerDto, side: Side, rect: DOMRect) => void;
    onmenu: (player: PlayerDto, event: MouseEvent) => void;
    onleave: () => void;
  } = $props();

  function typeTitle(player: PlayerDto): string {
    return `${player.ship.name} · ${player.ship.classLabel}`;
  }
</script>

<section class="team {side}">
  <header class="team-head">
    <div class="team-top">
      <div class="team-title">
        <span class="team-dot {side}"></span>
        {teamLabel(side)}
        <span class="micro">{side === 'ally' ? 'ALLIES' : 'ENEMIES'}</span>
        <span class="team-count">{players.length}</span>
      </div>
      <div class="team-agg">
        <div class="agg"><span>胜率</span><b>{pct(aggregate.avgAccountWinrate)}</b></div>
        <div class="agg"><span>加权</span><b>{pct(aggregate.avgWeightedWinrate)}</b></div>
        <div class="agg"><span>平均场次</span><b>{num(aggregate.avgBattles)}</b></div>
      </div>
    </div>
    <div class="comp">
      {#each players as player (player.accountId ?? player.name)}
        <i style="--type-color:{shipClassColor(player.ship.class)}" title={typeTitle(player)}></i>
      {/each}
    </div>
  </header>

  <div class="col-head">
    <span class="stripe-spacer"></span>
    <span class="ship-spacer"></span>
    <span class="who">玩家 / 舰船</span>
    <span class="num battles">场次</span>
    <span class="num wr">胜率</span>
    <span class="num weighted">加权</span>
    <span class="num shipwr">单船</span>
    <span class="badge-spacer"></span>
  </div>

  <div class="rows" role="list">
    {#each players as player, index (player.accountId ?? player.name)}
      <div
        class="row"
        role="listitem"
        class:is-hidden={player.hidden}
        class:watch-positive={player.watchStatus === 'positive'}
        class:watch-negative={player.watchStatus === 'negative'}
        class:watch-cheater={player.watchStatus === 'cheater'}
        style="--i:{index}"
        onmouseenter={(event: MouseEvent) =>
          onhover(player, side, (event.currentTarget as HTMLElement).getBoundingClientRect())}
        onmouseleave={onleave}
        oncontextmenu={(event: MouseEvent) => {
          event.preventDefault();
          onmenu(player, event);
        }}
      >
        <span class="stripe"></span>
        <span class="ship-badge" style="--type:{shipClassColor(player.ship.class)}">
          {player.ship.class}
          <span class="tier">{tierLabel(player.ship.tier)}</span>
        </span>
        <span class="who">
          <span class="line1">
            {#if player.clanTag}<span class="clan">[{player.clanTag}]</span>{/if}
            <span class="pname">{player.name}</span>
            {#if player.hidden}<span class="hidden-chip">隐藏</span>{/if}
          </span>
          <span class="line2">
            <span class="ship">{player.ship.name}</span>
            <span class="dot">·</span>
            <span class="shiptype">{player.ship.classLabel}</span>
          </span>
        </span>
        <span class="num battles">{num(known(player.stats.account.battles))}</span>
        <span class="num wr {wrClass(known(player.stats.account.winrate))}">
          {pct(known(player.stats.account.winrate))}
        </span>
        <span class="num weighted {wrClass(known(player.stats.weightedWinrate))}">
          {pct(known(player.stats.weightedWinrate))}
        </span>
        <span class="num shipwr">{pct(known(player.stats.ship.winrate))}</span>
        {#if player.watchStatus !== 'none'}
          <span class="badge {player.watchStatus}" title={watchLabel(player.watchStatus)}>
            {@html watchIcon(player.watchStatus)}
          </span>
        {:else}
          <span class="badge"></span>
        {/if}
      </div>
    {/each}
  </div>
</section>
