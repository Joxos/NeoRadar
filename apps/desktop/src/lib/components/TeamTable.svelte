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

  type TagKind = 'none' | 'ape' | 'unicum' | 'hidden';

  function tagKind(player: PlayerDto): TagKind {
    if (player.hidden) return 'hidden';
    const winrate = known(player.stats.account.winrate);
    const battles = known(player.stats.account.battles);
    if (winrate == null) return 'none';
    if (winrate * 100 <= 47 && (battles ?? 0) >= 0) return 'ape';
    if (winrate * 100 > 58 && (battles ?? 0) >= 500) return 'unicum';
    return 'none';
  }

  const TAGS: Record<TagKind, { icon: string; label: string }> = {
    none: { icon: '', label: '未分类' },
    ape: { icon: '🐵', label: '下等马' },
    unicum: { icon: '🏅', label: '上等马' },
    hidden: { icon: '🚫', label: '隐藏战绩' }
  };

  function tagOf(player: PlayerDto): { icon: string; label: string; background: string; color: string } {
    const kind = tagKind(player);
    const winrate = known(player.stats.account.winrate);
    const background = kind === 'hidden' ? '#39434f' : (winrateColor(winrate) ?? '#39434f');
    return {
      ...TAGS[kind],
      background,
      color: kind === 'hidden' ? 'var(--text-2)' : winrateTextColor(background)
    };
  }

  function statColor(value: number | null): string {
    return winrateColor(value) ?? 'var(--text-3)';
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
  </header>

  <div class="col-head">
    <span class="stripe-spacer"></span>
    <span class="ship-spacer"></span>
    <span class="who">玩家 / 舰船</span>
    <span class="stat-head account">账号<small>场次 · 胜率</small></span>
    <span class="stat-head ship">单船<small>场次 · 胜率 · 场均</small></span>
    <span class="tag-head">成分</span>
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
            {#if player.watchStatus !== 'none'}
              <span class="watch-inline {player.watchStatus}" title={watchLabel(player.watchStatus)}>
                {@html watchIcon(player.watchStatus)}
              </span>
            {/if}
          </span>
          <span class="line2">
            <span class="ship">{player.ship.name}</span>
            <span class="dot">·</span>
            <span class="shiptype">{player.ship.classLabel}</span>
          </span>
        </span>
        <span class="stat-col account">
          <span class="stat-value battles">{num(known(player.stats.account.battles))}</span>
          <span class="stat-value wr" style="color:{statColor(known(player.stats.account.winrate))}">
            {pct(known(player.stats.account.winrate))}
          </span>
        </span>
        <span class="stat-col ship">
          <span class="stat-value battles">{num(known(player.stats.ship.battles))}</span>
          <span class="stat-value wr" style="color:{statColor(known(player.stats.ship.winrate))}">
            {pct(known(player.stats.ship.winrate))}
          </span>
          <span class="stat-value dmg">{num(known(player.stats.ship.avgDmg))}</span>
        </span>
        <span
          class="tag-block"
          style="background:{tagOf(player).background};color:{tagOf(player).color}"
          title={tagOf(player).label}
        >
          {#if tagOf(player).icon}<span class="tag-icon">{tagOf(player).icon}</span>{/if}
        </span>
      </div>
    {/each}
  </div>
</section>
