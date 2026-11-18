<script lang="ts">
  let {
    label,
    value = '',
    strong = false,
    sub = false,
    band = false,
    right = false
  }: {
    label: string;
    value?: string;
    strong?: boolean;
    sub?: boolean;
    band?: boolean;
    right?: boolean;
  } = $props();
</script>

<div class="dr-row" class:strong class:sub class:band class:right>
  <span class="dr-label">{label}</span>
  {#if value !== ''}<b class="dr-value">{value}</b>{/if}
</div>

<style>
  .dr-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    min-height: 29px;
    padding: 4px 12px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.055);
    color: #dbe6ed;
    font-size: 13px;
  }
  .dr-row.sub {
    min-height: 27px;
    padding-left: 24px;
    color: #c4d2dc;
    font-size: 12px;
  }
  .dr-row.strong {
    min-height: 31px;
    color: #f0f6fa;
    font-size: 14px;
    font-weight: 600;
  }
  .dr-row.band {
    border-bottom-color: rgba(255, 255, 255, 0.1);
    background: linear-gradient(90deg, rgba(151, 171, 184, 0.28), rgba(72, 92, 106, 0.12));
  }
  .dr-row.right.band {
    background: linear-gradient(90deg, rgba(136, 77, 54, 0.5), rgba(75, 52, 44, 0.18));
  }
  .dr-row.right.band .dr-label {
    color: #f4e4d9;
  }
  .dr-row.right:not(.band) {
    background: rgba(70, 43, 34, 0.12);
  }
  .dr-label {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .dr-value {
    flex: 0 0 auto;
    color: #f3f8fb;
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
    font-weight: 600;
    white-space: nowrap;
  }
  .dr-row:not(.strong) .dr-value {
    color: #e6eef4;
    font-weight: 500;
  }
</style>
