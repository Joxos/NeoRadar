<script lang="ts">
  import type { BattleResultsDto, BonusLineDto, EconomyColumnDto, ExpenseLineDto } from '../../types';
  import { gt, intText, percentText } from '../../settlement/labels';
  import CurrencyIcon from './CurrencyIcon.svelte';
  import EconomyRow from './EconomyRow.svelte';

  let { results }: { results: BattleResultsDto } = $props();

  const economy = $derived(results.economy);
  const columns = $derived(economy?.columns ?? []);

  function accountLabel(column: EconomyColumnDto): string {
    return gt(column.premium ? 'IDS_WITH_PREM_WOWS' : 'IDS_WITHOUT_PREM');
  }

  function bonusLabel(line: BonusLineDto): string {
    const name = gt(line.labelKey);
    return line.percentFirst
      ? `+${Math.round(line.percent)}% ${name}`
      : `${name} +${Math.round(line.percent)}%`;
  }

  function expenseLabel(line: ExpenseLineDto): string {
    return gt(line.labelKey);
  }
</script>

<div class="economy-report">
  {#if economy && columns.length > 0}
    <div class="economy-columns">
      {#each columns as column, index (index)}
        <section
          class="economy-column"
          class:active={column.premium === economy.activePremium}
          aria-label={accountLabel(column)}
        >
          <header class="eco-column-head">
            <span class="eco-head-title">{gt('IDS_CURRENCY_CREDITS')}</span>
            <span class="eco-head-account">{accountLabel(column)}</span>
          </header>

          <EconomyRow
            label={gt('IDS_BATTLE_STATS_TAKEN_TILL_BATTLE')}
            value={intText(column.creditsEarned)}
            kind="credits"
            tone="head"
            caret
          />
          <EconomyRow
            label={gt('IDS_BATTLE_STATS_IS_CREDITED')}
            value={intText(column.creditsEarned)}
            kind="credits"
            tone="sub"
          />
          <EconomyRow
            label={gt('IDS_MODIFIERS')}
            value={intText(column.creditsBonus)}
            kind="credits"
            tone="sub"
            caret
          />
          {#each column.creditBonusLines as line, index (index)}
            <EconomyRow
              label={bonusLabel(line)}
              value={intText(line.amount)}
              kind="credits"
              percent={percentText(line.percent, true)}
              tone="detail"
            />
          {/each}
          <EconomyRow
            label={gt('IDS_SPENT_PER_BATTLE')}
            value={intText(column.expensesTotal)}
            kind="credits"
            tone="sub"
            caret
          />
          {#each column.expenseLines as line, index (index)}
            <EconomyRow
              label={expenseLabel(line)}
              value={intText(line.amount)}
              kind="credits"
              percent={line.percent != null ? `-${Math.round(line.percent)}%` : ''}
              tone="detail"
            />
          {/each}
          <EconomyRow
            label={gt('IDS_BATTLE_STATS_TOTAL')}
            value={intText(column.creditsNet)}
            kind="credits"
            tone="total"
          />

          <div class="eco-section-head">{gt('IDS_BATTLE_STATS_EXPERIENCE')}</div>
          <EconomyRow
            label={gt('IDS_BATTLE_STATS_TAKEN_TILL_BATTLE')}
            value={intText(column.shipExpEarned)}
            kind="shipXp"
            tone="head"
            caret
          />
          <EconomyRow
            label={gt('IDS_BATTLE_STATS_IS_CREDITED')}
            value={intText(column.shipExpEarned)}
            kind="shipXp"
            tone="sub"
          />
          <EconomyRow
            label={gt('IDS_MODIFIERS')}
            value={intText(column.shipExpBonus)}
            kind="shipXp"
            tone="sub"
            caret
          />
          {#each column.shipBonusLines as line, index (index)}
            <EconomyRow
              label={bonusLabel(line)}
              value={intText(line.amount)}
              kind="shipXp"
              percent={percentText(line.percent, true)}
              tone="detail"
            />
          {/each}
          <div class="eco-pair-total">
            <span class="eco-pair-label">{gt('IDS_BATTLE_STATS_TOTAL')}</span>
            <b class="eco-pair-value free">{intText(column.freeExpTotal)}</b>
            <CurrencyIcon kind="freeXp" size={15} />
            <b class="eco-pair-value ship">{intText(column.shipExpTotal)}</b>
            <CurrencyIcon kind="shipXp" size={15} />
          </div>

          <div class="eco-section-head">{gt('IDS_BATTLE_STATS_CREW_POINTS')}</div>
          <EconomyRow
            label={gt('IDS_BATTLE_STATS_TAKEN_TILL_BATTLE')}
            value={intText(column.crewExpEarned)}
            kind="commander"
            tone="head"
            caret
          />
          <EconomyRow
            label={gt('IDS_MODIFIERS')}
            value={intText(column.crewExpBonus)}
            kind="commander"
            tone="sub"
            caret
          />
          <div class="eco-pair-total">
            <span class="eco-pair-label">{gt('IDS_BATTLE_STATS_TOTAL')}</span>
            <b class="eco-pair-value elite">{intText(column.eliteCommanderExp)}</b>
            <CurrencyIcon kind="eliteCommander" size={15} />
            <b class="eco-pair-value crew">{intText(column.crewExpTotal)}</b>
            <CurrencyIcon kind="commander" size={15} />
          </div>
        </section>
      {/each}
    </div>
    <p class="economy-note">
      基础银币/经验直接取自回放 <code>privateDataList[7]</code>（已包含目标类型、伤害占比、击杀、占领等战斗内收益规则）；本页只还原高账、加成、支出与逐行取整。两列分别为无高级账号与有战舰高级账号（+65% 经验、+50% 银币）。
    </p>
  {:else}
    <div class="economy-empty">这条回放没有可用的银币与经验明细。</div>
  {/if}
</div>

<style>
  .economy-report {
    display: flex;
    flex-direction: column;
    justify-content: center;
    width: min(100%, 1320px);
    min-height: 100%;
    margin: 0 auto;
    padding: clamp(18px, 3.2vh, 38px) clamp(16px, 2.4vw, 42px) 30px;
  }
  .economy-columns {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: clamp(16px, 2vw, 30px);
    align-items: start;
  }
  .economy-column {
    min-width: 0;
    border: 1px solid rgba(255, 255, 255, 0.06);
    background: linear-gradient(180deg, rgba(19, 35, 45, 0.52), rgba(10, 22, 29, 0.34));
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.045);
  }
  .economy-column.active {
    border-color: rgba(242, 179, 92, 0.3);
    box-shadow:
      inset 0 2px 0 rgba(242, 179, 92, 0.55),
      inset 0 1px 0 rgba(255, 255, 255, 0.06);
  }
  .eco-column-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    min-height: 39px;
    padding: 6px 12px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.1);
    background: linear-gradient(90deg, rgba(151, 171, 184, 0.32), rgba(72, 92, 106, 0.14));
  }
  .eco-head-title {
    color: #eef5f9;
    font-size: 15px;
    font-weight: 700;
  }
  .eco-head-account {
    color: #aebfca;
    font-size: 12.5px;
    font-weight: 600;
  }
  .economy-column.active .eco-head-account {
    color: #f2b35c;
  }
  .eco-section-head {
    display: flex;
    align-items: center;
    min-height: 34px;
    padding: 5px 12px;
    border-top: 1px solid rgba(255, 255, 255, 0.08);
    border-bottom: 1px solid rgba(255, 255, 255, 0.1);
    background: linear-gradient(90deg, rgba(151, 171, 184, 0.26), rgba(72, 92, 106, 0.1));
    color: #edf4f8;
    font-size: 14px;
    font-weight: 700;
  }
  .eco-pair-total {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 7px;
    min-height: 38px;
    margin-top: 2px;
    padding: 5px 12px;
    border-top: 1px solid rgba(255, 255, 255, 0.12);
    background: rgba(255, 255, 255, 0.06);
  }
  .eco-pair-label {
    flex: 1 1 auto;
    color: #f2f7fa;
    font-size: 15px;
    font-weight: 600;
    text-align: left;
  }
  .eco-pair-value {
    color: #f7fbfd;
    font: 600 20px/1 var(--font-mono);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .eco-pair-value.free {
    color: #b9df7c;
  }
  .eco-pair-value.elite {
    color: #cbb27b;
    font-size: 16px;
    opacity: 0.78;
  }
  .economy-note {
    max-width: 980px;
    margin: 20px auto 0;
    color: rgba(170, 188, 201, 0.62);
    font-size: 11px;
    line-height: 1.6;
    text-align: center;
  }
  .economy-note code {
    color: rgba(195, 214, 226, 0.78);
    font-family: var(--font-mono);
  }
  .economy-empty {
    padding: 80px 20px;
    color: var(--text-3);
    font-size: 13px;
    text-align: center;
  }
  @media (max-width: 1000px) {
    .economy-columns {
      grid-template-columns: 1fr;
    }
  }
</style>
