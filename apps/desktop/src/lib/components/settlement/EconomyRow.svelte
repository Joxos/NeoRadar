<script lang="ts">
  import CurrencyIcon from './CurrencyIcon.svelte';

  let {
    label,
    value = '',
    kind = null,
    percent = '',
    tone = 'normal',
    caret = false
  }: {
    label: string;
    value?: string;
    kind?: 'credits' | 'shipXp' | 'freeXp' | 'commander' | 'eliteCommander' | null;
    percent?: string;
    tone?: 'normal' | 'head' | 'sub' | 'detail' | 'total';
    caret?: boolean;
  } = $props();
</script>

<div class="eco-row tone-{tone}">
  <span class="eco-label">
    {#if caret}<i class="eco-caret">▾</i>{/if}{label}
  </span>
  {#if percent}<span class="eco-percent">{percent}</span>{/if}
  <b class="eco-value">{value}</b>
  {#if kind}
    <span class="eco-icon">
      <CurrencyIcon {kind} size={tone === 'total' ? 20 : 13} />
    </span>
  {/if}
</div>

<style>
  .eco-row {
    display: flex;
    align-items: center;
    gap: 7px;
    min-height: 28px;
    padding: 3px 12px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.045);
    color: #d5e1e9;
    font-size: 13px;
  }
  .eco-row.tone-head {
    min-height: 31px;
    background: rgba(255, 255, 255, 0.055);
    color: #e8f0f5;
    font-size: 14px;
    font-weight: 600;
  }
  .eco-row.tone-sub {
    background: rgba(255, 255, 255, 0.022);
    color: #d2dfe7;
  }
  .eco-row.tone-detail {
    min-height: 25px;
    padding-left: 25px;
    background: rgba(0, 0, 0, 0.1);
    color: #b7c7d1;
    font-size: 11.5px;
  }
  .eco-row.tone-total {
    min-height: 38px;
    margin-top: 2px;
    padding-top: 5px;
    border-top: 1px solid rgba(255, 255, 255, 0.12);
    background: rgba(255, 255, 255, 0.06);
    color: #f2f7fa;
    font-size: 15px;
    font-weight: 600;
  }
  .eco-label {
    display: flex;
    flex: 1 1 auto;
    align-items: center;
    gap: 5px;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .eco-caret {
    color: #91a4b1;
    font-size: 9px;
    font-style: normal;
    transform: translateY(1px);
  }
  .eco-percent {
    flex: 0 0 52px;
    color: #b7c7d1;
    font: 11px/1 var(--font-mono);
    text-align: right;
  }
  .eco-value {
    flex: 0 0 auto;
    min-width: 70px;
    color: #eef5f9;
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
    font-weight: 600;
    text-align: right;
    white-space: nowrap;
  }
  .eco-row.tone-detail .eco-value {
    color: #d6e2ea;
    font-weight: 500;
  }
  .eco-row.tone-total .eco-value {
    min-width: 88px;
    color: #f7fbfd;
    font-size: 20px;
    font-weight: 600;
  }
  .eco-icon {
    display: inline-flex;
    flex: 0 0 auto;
    align-items: center;
    justify-content: center;
    width: 16px;
  }
  .eco-row.tone-total .eco-icon {
    width: 22px;
  }
</style>
