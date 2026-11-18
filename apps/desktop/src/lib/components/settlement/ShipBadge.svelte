<script lang="ts">
  import { gameText, masteryIconSrc, moeIconSrc } from '../../state/gameAssets.svelte';
  import type { MarkOfExcellenceDto, MoeMarkDto } from '../../types';

  // Client templates: `TooltipMarkOfExcellencePersonal` and `TooltipMastery`
  // (`gui/unbound2/pc/tooltip/tooltip_ship_achievements.unbound`) — icon +
  // header + subheader + status + date/qualification lines. All strings come
  // from the unpacked `global.mo`.
  let {
    kind,
    sign = null,
    mark = null
  }: {
    kind: 'moe' | 'division' | 'mastery';
    sign?: string | null;
    mark?: MoeMarkDto | null;
  } = $props();

  const division = $derived(kind === 'division');
  const src = $derived(
    kind === 'mastery'
      ? masteryIconSrc(sign)
      : mark
        ? moeIconSrc(division, mark.grade)
        : undefined
  );
  const headerKey = $derived(
    kind === 'mastery'
      ? `IDS_MASTERY_GRADE_HEADER_${(sign ?? '').toUpperCase()}`
      : `IDS_EXCELLENCE_MARK_HEADER_MARK_${mark?.grade ?? ''}`
  );
  const subheaderKey = $derived(
    kind === 'mastery' ? 'IDS_MASTERY_GRADE_SUBHEADER' : 'IDS_EXCELLENCE_MARK_SUBHEADER'
  );
  const statusKey = $derived(
    kind === 'mastery'
      ? 'IDS_MASTERY_STATUS_OBTAINED'
      : 'IDS_MARK_OF_EXCELLENCE_STATUS_OBTAINED'
  );
  const dateText = $derived.by(() => {
    const pattern = gameText('IDS_MARK_OF_EXCELLENCE_RECEIVE_DATE');
    const received = mark?.receivedDate;
    if (!pattern || !received) {
      return undefined;
    }
    const date = new Date(received * 1000);
    const pad = (value: number) => value.toString().padStart(2, '0');
    const formatted = `${pad(date.getDate())}.${pad(date.getMonth() + 1)}.${String(date.getFullYear()).slice(2)}`;
    return pattern.replaceAll('{receivedDate}', formatted);
  });
</script>

{#if src}
  <span class="ship-badge">
    <img class="badge-icon" {src} alt="" />
    <span class="badge-tip" role="tooltip">
      <span class="tip-head">
        <img class="tip-icon" {src} alt="" />
        <span class="tip-title">
          <b>{gameText(headerKey) ?? ''}</b>
          <i>{gameText(subheaderKey) ?? ''}</i>
        </span>
      </span>
      <span class="tip-status">✓ {gameText(statusKey) ?? ''}</span>
      {#if dateText}
        <span class="tip-note">{dateText}</span>
      {/if}
      {#if kind === 'moe' && gameText('IDS_EXCELLENCE_MARK_RESTRICTIONS')}
        <span class="tip-note">{gameText('IDS_EXCELLENCE_MARK_RESTRICTIONS')}</span>
      {/if}
      {#if kind === 'mastery' && gameText('IDS_MASTERY_GRADE_BATTLE_CONDITION')}
        <span class="tip-note">{gameText('IDS_MASTERY_GRADE_BATTLE_CONDITION')}</span>
      {/if}
    </span>
  </span>
{/if}

<style>
  .ship-badge {
    position: relative;
    display: grid;
    place-items: center;
    width: 56px;
    height: 56px;
  }
  .badge-icon {
    width: 56px;
    height: 56px;
    filter: drop-shadow(0 2px 4px rgba(0, 0, 0, 0.4));
  }
  .badge-tip {
    position: absolute;
    bottom: calc(100% + 10px);
    left: 50%;
    z-index: 30;
    display: none;
    width: 320px;
    padding: 10px 12px;
    border: 1px solid rgba(255, 255, 255, 0.16);
    border-radius: 4px;
    background: rgba(12, 18, 24, 0.96);
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.45);
    transform: translateX(-50%);
    text-align: left;
  }
  .ship-badge:hover .badge-tip {
    display: block;
  }
  .tip-head {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .tip-icon {
    width: 48px;
    height: 48px;
  }
  .tip-title {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .tip-title b {
    color: #f2c36f;
    font-size: 13px;
  }
  .tip-title i {
    color: #b7c4cf;
    font-size: 11px;
    font-style: normal;
  }
  .tip-status {
    display: block;
    margin-top: 7px;
    padding-top: 6px;
    border-top: 1px solid rgba(255, 255, 255, 0.14);
    color: #e8c887;
    font-size: 11.5px;
  }
  .tip-note {
    display: block;
    margin-top: 6px;
    color: #93a2af;
    font-size: 11px;
    line-height: 1.5;
  }
</style>
