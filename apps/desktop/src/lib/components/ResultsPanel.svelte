<script lang="ts">
  import { battleTypeLabel, mapLabel, num } from '../format';
  import type { BattleResultPlayerDto, BattleResultsDto } from '../types';
  import ShipTypeIcon from './ShipTypeIcon.svelte';

  type Tab = 'overview' | 'team' | 'personal' | 'economy';

  let {
    results,
    initialTab = 'overview',
    onclose
  }: {
    results: BattleResultsDto;
    initialTab?: Tab;
    onclose: () => void;
  } = $props();

  // svelte-ignore state_referenced_locally
  let activeTab = $state<Tab>(initialTab);

  const allies = $derived(
    results.players.filter((player) => player.ally).sort((a, b) => b.damage - a.damage)
  );
  const enemies = $derived(
    results.players.filter((player) => !player.ally).sort((a, b) => b.damage - a.damage)
  );
  const selfPlayer = $derived(results.players.find((player) => player.selfPlayer) ?? null);
  const outcome = $derived(
    results.won === true ? '胜利' : results.won === false ? '失败' : '对局结束'
  );

  const TABS: Array<{ id: Tab; label: string; caption: string }> = [
    { id: 'overview', label: '总览', caption: 'OVERVIEW' },
    { id: 'team', label: '团队', caption: 'TEAM' },
    { id: 'personal', label: '个人', caption: 'PERSONAL' },
    { id: 'economy', label: '经济', caption: 'ECONOMY' }
  ];

  interface TeamSummary {
    title: string;
    side: 'ally' | 'enemy';
    players: BattleResultPlayerDto[];
    damage: number;
    kills: number;
    top: BattleResultPlayerDto[];
    won: boolean | null;
  }

  function summarize(title: string, side: 'ally' | 'enemy', players: BattleResultPlayerDto[]): TeamSummary {
    return {
      title,
      side,
      players,
      damage: players.reduce((sum, player) => sum + player.damage, 0),
      kills: players.reduce((sum, player) => sum + player.kills, 0),
      top: players.slice(0, 3),
      won: results.won == null ? null : side === 'ally' ? results.won : !results.won
    };
  }

  const allySummary = $derived(summarize('我方', 'ally', allies));
  const enemySummary = $derived(summarize('敌方', 'enemy', enemies));
  const selfTeamPlayers = $derived(selfPlayer?.ally ? allies : enemies);
  const selfRank = $derived(
    selfPlayer
      ? selfTeamPlayers.findIndex((player) => player.accountId === selfPlayer.accountId) + 1
      : 0
  );
  const selfTeamDamage = $derived(
    selfTeamPlayers.reduce((sum, player) => sum + player.damage, 0)
  );
  const selfShare = $derived(
    selfPlayer && selfTeamDamage > 0 ? selfPlayer.damage / selfTeamDamage : 0
  );
  const selfTeamTop = $derived(
    Math.max(1, ...selfTeamPlayers.map((player) => player.damage))
  );
  const selfTeamAverage = $derived(
    selfTeamPlayers.length > 0 ? selfTeamDamage / selfTeamPlayers.length : 0
  );
  const economyRows = $derived(
    results.economy
      ? [
          { label: '基础银币', value: results.economy.credits },
          { label: '银币补偿', value: results.economy.creditsCompensation },
          { label: '银币扣款', value: results.economy.creditsPenalty },
          { label: '基础经验', value: results.economy.exp },
          { label: '经验扣款', value: results.economy.expPenalty }
        ]
      : []
  );
  const economyMax = $derived(Math.max(1, ...economyRows.map((row) => row.value)));
  const comparisons = $derived([
    {
      label: '总伤害',
      ally: Math.round(allySummary.damage),
      enemy: Math.round(enemySummary.damage),
      format: 'num' as const
    },
    {
      label: '总击杀',
      ally: Math.round(allySummary.kills),
      enemy: Math.round(enemySummary.kills),
      format: 'plain' as const
    },
    {
      label: '幸存',
      ally: allies.filter((player) => player.isAlive).length,
      enemy: enemies.filter((player) => player.isAlive).length,
      format: 'plain' as const
    }
  ]);

  function split(value: number, other: number): number {
    const total = value + other;
    return total <= 0 ? 50 : (value / total) * 100;
  }

  function duration(seconds: number | null): string {
    if (seconds == null) return '—';
    const minutes = Math.floor(seconds / 60);
    const rest = seconds % 60;
    return `${minutes}:${rest.toString().padStart(2, '0')}`;
  }

  function kills(player: BattleResultPlayerDto): string {
    return String(Math.round(player.kills));
  }

  function km(value: number): string {
    return value > 0 ? `${(value / 1000).toFixed(1)} km` : '—';
  }

  function time(seconds: number): string {
    if (!seconds) return '—';
    const minutes = Math.floor(seconds / 60);
    const rest = Math.round(seconds % 60);
    return `${minutes}:${rest.toString().padStart(2, '0')}`;
  }
</script>

<dialog open class="results-screen" aria-labelledby="results-title">
  <header class="results-top">
    <div class="results-brand">
      <span class="micro">BATTLE RESULTS</span>
      <h1 id="results-title">战斗结算</h1>
    </div>
    <div class="results-top-meta">
      <span>{mapLabel(results.mapName)}</span>
      <span class="sep">·</span>
      <span>{battleTypeLabel(results.battleType ?? '')}</span>
      <span class="sep">·</span>
      <span class="mono">{duration(results.durationSec)}</span>
      <span class="sep">·</span>
      <span>{results.players.length} 人</span>
    </div>
    <button class="ghost-btn results-close" onclick={onclose}>返回对局</button>
  </header>

  <div class="results-hero">
    <div class="result-outcome" class:won={results.won === true} class:lost={results.won === false}>
      <span class="outcome-label">{outcome}</span>
      <span class="outcome-duration">{duration(results.durationSec)}</span>
    </div>
    <div class="hero-self">
      {#if selfPlayer}
        <span class="micro">YOU</span>
        <span class="hero-self-name">
          {#if selfPlayer.clanTag}<span class="clan">[{selfPlayer.clanTag}]</span>{/if}
          {selfPlayer.name}
          <span class="hero-self-ship">{selfPlayer.ship.name}</span>
        </span>
        <span class="hero-self-stats">
          <b>{num(selfPlayer.damage)}</b> 伤害
          <span class="sep">·</span>
          <b>{kills(selfPlayer)}</b> 击杀
          <span class="sep">·</span>
          <b>{num(selfPlayer.exp)}</b> 经验
        </span>
      {:else}
        <span class="micro">YOU</span>
        <span class="hero-self-name">未识别到自己的结算数据</span>
      {/if}
    </div>
  </div>

  <nav class="results-tabs" aria-label="结算页面">
    {#each TABS as tab (tab.id)}
      <button
        class="results-tab"
        class:active={activeTab === tab.id}
        onclick={() => (activeTab = tab.id)}
      >
        <span class="tab-caption">{tab.caption}</span>
        <span>{tab.label}</span>
      </button>
    {/each}
  </nav>

  <div class="results-content">
    {#if activeTab === 'overview'}
      <div class="overview-grid">
        {#each [allySummary, enemySummary] as team (team.side)}
          <section class="overview-team {team.side}">
            <header class="overview-team-head">
              <span class="team-dot {team.side}"></span>
              <span class="overview-team-title">{team.title}</span>
              <span class="overview-team-result" class:won={team.won === true} class:lost={team.won === false}>
                {team.won === true ? '胜利' : team.won === false ? '失败' : '结束'}
              </span>
              <span class="overview-team-count">{team.players.length} 人</span>
            </header>
            <div class="overview-totals">
              <div class="overview-total">
                <span>总伤害</span>
                <b>{num(team.damage)}</b>
              </div>
              <div class="overview-total">
                <span>总击杀</span>
                <b>{Math.round(team.kills)}</b>
              </div>
            </div>
            <div class="overview-top">
              <span class="overview-top-caption">伤害前三</span>
              {#each team.top as player, index (player.accountId)}
                <div class="overview-top-row">
                  <span class="overview-rank">{index + 1}</span>
                  <span class="overview-name">
                    {#if player.clanTag}<span class="clan">[{player.clanTag}]</span>{/if}
                    {player.name}
                    {#if player.selfPlayer}<span class="self-chip">你</span>{/if}
                  </span>
                  <span class="overview-ship">{player.ship.name}</span>
                  <span class="num overview-damage">{num(player.damage)}</span>
                </div>
              {/each}
            </div>
          </section>
        {/each}
      </div>
      <div class="overview-lower">
        <section class="overview-compare">
          <header class="results-section-head">
            <span class="micro">COMPARISON</span>
            <span>团队对比</span>
          </header>
          {#each comparisons as row (row.label)}
            <div class="compare-row">
              <span class="compare-label">{row.label}</span>
              <div class="compare-bar">
                <i class="ally" style="width:{split(row.ally, row.enemy)}%"></i>
                <i class="enemy" style="width:{split(row.enemy, row.ally)}%"></i>
              </div>
              <span class="compare-values">
                <b class="ally">{row.format === 'num' ? num(row.ally) : row.ally}</b>
                <b class="enemy">{row.format === 'num' ? num(row.enemy) : row.enemy}</b>
              </span>
            </div>
          {/each}
        </section>
        <section class="overview-self">
          <header class="results-section-head">
            <span class="micro">YOU</span>
            <span>个人表现</span>
          </header>
          {#if selfPlayer}
            <div class="overview-self-name">
              {#if selfPlayer.clanTag}<span class="clan">[{selfPlayer.clanTag}]</span>{/if}
              {selfPlayer.name}
              <span class="self-chip">你</span>
            </div>
            <div class="overview-self-damage">{num(selfPlayer.damage)}</div>
            <div class="overview-self-stats">
              <span><b>{kills(selfPlayer)}</b> 击杀</span>
              <span><b>{num(selfPlayer.exp)}</b> 经验</span>
              <span><b>#{selfRank}</b> 队内伤害</span>
              <span><b>{Math.round(selfShare * 100)}%</b> 团队占比</span>
            </div>
          {:else}
            <div class="results-empty">未识别到自己的结算数据。</div>
          {/if}
        </section>
      </div>
      <div class="overview-note">
        结算数据来自 replay 内的公共战绩与基础经济字段；服务费/加成明细尚未解析。
      </div>
    {:else if activeTab === 'team'}
      <div class="results-teams">
        {#each [{ title: '我方', side: 'ally', players: allies }, { title: '敌方', side: 'enemy', players: enemies }] as team (team.side)}
          <section class="result-team {team.side}">
            <header class="result-team-head">
              <span class="team-dot {team.side}"></span>
              <span>{team.title}</span>
              <span class="micro">{team.side === 'ally' ? 'ALLIES' : 'ENEMIES'}</span>
              <span class="result-count">{team.players.length}</span>
            </header>
            <div class="result-col-head">
              <span>玩家 / 舰船</span>
              <span>伤害</span>
              <span>击杀</span>
              <span>经验</span>
            </div>
            {#each team.players as player (player.accountId)}
              <div class="result-row" class:is-self={player.selfPlayer} class:dead={!player.isAlive}>
                <span class="result-person">
                  <ShipTypeIcon ship={player.ship} />
                  <span class="result-who">
                    <span class="result-name">
                      {#if player.clanTag}<span class="clan">[{player.clanTag}]</span>{/if}
                      {player.name}
                      {#if player.selfPlayer}<span class="self-chip">你</span>{/if}
                    </span>
                    <span class="result-ship">{player.ship.name}</span>
                  </span>
                </span>
                <span class="num result-damage">{num(player.damage)}</span>
                <span class="num result-kills">{kills(player)}</span>
                <span class="num result-exp">{num(player.exp)}</span>
              </div>
            {/each}
          </section>
        {/each}
      </div>
    {:else if activeTab === 'personal'}
      {#if selfPlayer}
        <div class="personal-layout">
          <section class="personal-hero">
            <span class="micro">PERSONAL</span>
            <div class="personal-person">
              <ShipTypeIcon ship={selfPlayer.ship} />
              <div>
                <div class="personal-name">
                  {#if selfPlayer.clanTag}<span class="clan">[{selfPlayer.clanTag}]</span>{/if}
                  {selfPlayer.name}
                  <span class="self-chip">你</span>
                </div>
                <div class="personal-ship">{selfPlayer.ship.name} · {selfPlayer.ship.classLabel}</div>
              </div>
            </div>
            <div class="personal-damage">
              <span>造成伤害</span>
              <b>{num(selfPlayer.damage)}</b>
            </div>
            <div class="personal-big-row">
              <div><span>击杀</span><b>{kills(selfPlayer)}</b></div>
              <div><span>经验</span><b>{num(selfPlayer.exp)}</b></div>
              <div><span>基础经验</span><b>{num(selfPlayer.rawExp)}</b></div>
            </div>
          </section>
          <section class="personal-stats">
            <div class="personal-stat"><span>存活状态</span><b>{selfPlayer.isAlive ? '存活' : '沉没'}</b></div>
            <div class="personal-stat"><span>存活时间</span><b>{time(selfPlayer.lifeTimeSec)}</b></div>
            <div class="personal-stat"><span>剩余生命</span><b>{num(selfPlayer.remainedHp)} / {num(selfPlayer.maxHealth)}</b></div>
            <div class="personal-stat"><span>航行距离</span><b>{km(selfPlayer.distance)}</b></div>
            <div class="personal-stat"><span>占领分数</span><b>{num(selfPlayer.capturePoints)}</b></div>
            <div class="personal-stat"><span>打断占领</span><b>{num(selfPlayer.droppedCapturePoints)}</b></div>
            <div class="personal-stat"><span>侦察伤害</span><b>{num(selfPlayer.scoutingDamage)}</b></div>
            <div class="personal-stat"><span>团队</span><b>{selfPlayer.ally ? '我方' : '敌方'}</b></div>
          </section>
        </div>
        <div class="personal-breakdown">
          <section class="personal-compare">
            <header class="results-section-head">
              <span class="micro">TEAM DAMAGE</span>
              <span>队内伤害对比</span>
            </header>
            <div class="personal-damage-bar">
              <i style="width:{Math.max(2, (selfPlayer.damage / selfTeamTop) * 100)}%"></i>
            </div>
            <div class="personal-compare-values">
              <span>我的伤害 <b>{num(selfPlayer.damage)}</b></span>
              <span>队内最高 <b>{num(selfTeamTop)}</b></span>
              <span>团队平均 <b>{num(selfTeamAverage)}</b></span>
              <span>团队占比 <b>{Math.round(selfShare * 100)}%</b></span>
              <span>队内排名 <b>#{selfRank} / {selfTeamPlayers.length}</b></span>
            </div>
          </section>
          <section class="personal-note-card">
            <header class="results-section-head">
              <span class="micro">NOTE</span>
              <span>说明</span>
            </header>
            <p>个人页只展示 replay 公共战绩中可解析的字段；命中分布、勋带、详细伤害构成等游戏内结算页数据暂未接入。</p>
          </section>
        </div>
      {:else}
        <div class="results-empty">未识别到自己的结算数据。</div>
      {/if}
    {:else if activeTab === 'economy'}
      {#if results.economy}
        <div class="economy-grid">
          <section class="economy-hero">
            <span class="micro">CREDITS</span>
            <div class="economy-credits">{num(results.economy.credits)}</div>
            <span class="economy-caption">基础银币收益</span>
          </section>
          <section class="economy-details">
            <div class="personal-stat"><span>基础经验</span><b>{num(results.economy.exp)}</b></div>
            <div class="personal-stat"><span>银币扣款</span><b>{num(results.economy.creditsPenalty)}</b></div>
            <div class="personal-stat"><span>银币补偿</span><b>{num(results.economy.creditsCompensation)}</b></div>
            <div class="personal-stat"><span>经验扣款</span><b>{num(results.economy.expPenalty)}</b></div>
          </section>
        </div>
        <div class="economy-breakdown">
          <section class="economy-bars">
            <header class="results-section-head">
              <span class="micro">BREAKDOWN</span>
              <span>收益构成</span>
            </header>
            {#each economyRows as row (row.label)}
              <div class="economy-bar-row">
                <span>{row.label}</span>
                <div class="economy-bar"><i style="width:{Math.max(1, (row.value / economyMax) * 100)}%"></i></div>
                <b>{num(row.value)}</b>
              </div>
            {/each}
          </section>
          <section class="economy-note-card">
            <header class="results-section-head">
              <span class="micro">NOTE</span>
              <span>说明</span>
            </header>
            <p>当前只解析 replay 中的基础经济数组；服务费、信号旗、涂装、加成等明细未解析，<br />因此本页是基础收益而不是游戏内最终结算。</p>
          </section>
        </div>
      {:else}
        <div class="results-empty">这条回放没有可用的经济结算字段。</div>
      {/if}
    {/if}
  </div>
</dialog>
