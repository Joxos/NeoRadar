<script lang="ts">
  let {
    kind,
    size = 22
  }: {
    kind: 'credits' | 'shipXp' | 'freeXp' | 'commander' | 'eliteCommander';
    size?: number;
  } = $props();

  const STAR =
    'M12 2.6l2.85 5.77 6.37.93-4.61 4.49 1.09 6.34L12 17.14l-5.7 2.99 1.09-6.34-4.61-4.49 6.37-.93z';
</script>

{#if kind === 'credits'}
  <svg class="currency-icon credits" width={size} height={size} viewBox="0 0 24 24" aria-hidden="true">
    <circle cx="12" cy="12" r="9.2" class="coin-rim" />
    <circle cx="12" cy="12" r="7.3" class="coin-face" />
    <path d="M12 6.4v11.2M9.3 9.3h4.3a1.9 1.9 0 0 1 0 3.8H9.6h4.3a1.9 1.9 0 0 1 0 3.8H9.3" class="coin-anchor" />
  </svg>
{:else if kind === 'shipXp'}
  <svg class="currency-icon ship-xp" width={size} height={size} viewBox="0 0 24 24" aria-hidden="true">
    <path d={STAR} />
  </svg>
{:else if kind === 'freeXp'}
  <svg class="currency-icon free-xp" width={size} height={size} viewBox="0 0 24 24" aria-hidden="true">
    <path d={STAR} />
  </svg>
{:else}
  <svg class="currency-icon {kind === 'commander' ? 'commander' : 'elite-commander'}" width={size} height={size} viewBox="0 0 24 24" aria-hidden="true">
    <path d="M5 7.5l7 3.2 7-3.2-7-3.2z" />
    <path d="M5 12.4l7 3.2 7-3.2" />
    <path d="M5 17.1l7 3.2 7-3.2" />
  </svg>
{/if}

<style>
  .currency-icon {
    display: block;
    flex: 0 0 auto;
    overflow: visible;
  }
  .coin-rim {
    fill: #b8c4cd;
    stroke: #6f7f8b;
    stroke-width: 1;
  }
  .coin-face {
    fill: #eef3f7;
  }
  .coin-anchor {
    fill: none;
    stroke: #5d6f7c;
    stroke-width: 1.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .ship-xp path {
    fill: none;
    stroke: #f2f7fb;
    stroke-width: 1.7;
    stroke-linejoin: round;
  }
  .free-xp path {
    fill: #b9df7c;
    stroke: #d9f3a9;
    stroke-width: 1;
    stroke-linejoin: round;
  }
  .commander path,
  .elite-commander path {
    fill: none;
    stroke: #eaf0f6;
    stroke-width: 1.5;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .elite-commander {
    opacity: 0.58;
  }
</style>
