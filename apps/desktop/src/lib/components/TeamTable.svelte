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
    winrateColor,
    winrateTextColor
  } from '../format';
  import type { AggregateDto, PlayerDto, Side } from '../types';
  import ShipTypeIcon from './ShipTypeIcon.svelte';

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

  function chipStyle(value: number | null): string {
    const background = winrateColor(value);
    return background
      ? `background:${background};color:${winrateTextColor(background)}`
      : '';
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
        <div class="agg"><span>账号 WR</span><b>{pct(aggregate.avgAccountWinrate)}</b></div>
        <div class="agg"><span>单船 WR</span><b>{pct(aggregate.avgShipWinrate)}</b></div>
        <div class="agg"><span>场均伤害</span><b>{num(aggregate.avgShipDmg)}</b></div>
      </div>
    </div>
    <div class="comp">
      {#each players as player (player.accountId ?? player.name)}
        <i style="--type-color:{shipClassColor(player.ship.class)}" title={typeTitle(player)}></i>
      {/each}
    </div>
  </header>

  <div class="col-groups">
    <span class="stripe-spacer"></span>
    <span class="ship-spacer"></span>
    <span class="who"></span>
    <span class="group account">账号</span>
    <span class="group ship">单船</span>
    <span class="badge-spacer"></span>
  </div>

  <div class="col-head">
    <span class="stripe-spacer"></span>
    <span class="ship-spacer"></span>
    <span class="who">玩家 / 舰船</span>
    <span class="num battles">场次</span>
    <span class="num wr">胜率</span>
    <span class="num ship-battles">场次</span>
    <span class="num ship-wr">胜率</span>
    <span class="num dmg">场均伤害</span>
    <span class="badge-spacer"></span>
  </div>

  <div class="rows" role="list">
    {#each players as player, index (player.accountId ?? player.name)}
      <div
        class="row"
        role="listitem"
        class:is-hidden={player.hidden}
        class:is-self={player.relation === 'self'}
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
          <ShipTypeIcon ship={player.ship} />
          <span class="tier">{tierLabel(player.ship.tier)}</span>
        </span>
        <span class="who">
          <span class="line1">
            {#if player.clanTag}<span class="clan">[{player.clanTag}]</span>{/if}
            <span class="pname">{player.name}</span>
            {#if player.relation === 'self'}<span class="self-chip">你</span>{/if}
            {#if player.hidden}<span class="hidden-chip">隐藏</span>{/if}
          </span>
          <span class="line2">
            <span class="ship">{player.ship.name}</span>
            <span class="dot">·</span>
            <span class="shiptype">{player.ship.classLabel}</span>
          </span>
        </span>
        <span class="num battles">{num(known(player.stats.account.battles))}</span>
        <span class="num wr">
          {#if known(player.stats.account.winrate) !== null}
            <span class="wr-chip" style={chipStyle(known(player.stats.account.winrate))}>
              {pct(known(player.stats.account.winrate))}
            </span>
          {:else}
            <span class="wr-empty">—</span>
          {/if}
        </span>
        <span class="num ship-battles">{num(known(player.stats.ship.battles))}</span>
        <span class="num ship-wr">
          {#if known(player.stats.ship.winrate) !== null}
            <span class="wr-chip" style={chipStyle(known(player.stats.ship.winrate))}>
              {pct(known(player.stats.ship.winrate))}
            </span>
          {:else}
            <span class="wr-empty">—</span>
          {/if}
        </span>
        <span class="num dmg">{num(known(player.stats.ship.avgDmg))}</span>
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
