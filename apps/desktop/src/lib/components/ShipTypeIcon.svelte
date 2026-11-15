<script lang="ts">
  import type { ShipDto } from '../types';

  let { ship }: { ship: ShipDto } = $props();

  let failed = $state(false);

  const CLASSES: Record<string, string> = {
    BB: 'bb',
    CA: 'ca',
    DD: 'dd',
    CV: 'cv',
    SS: 'ss'
  };
  const code = $derived(CLASSES[ship.class] ?? 'ca');
  const source = $derived(`/icons/types/${code}.svg`);
</script>

{#if !failed}
  <img
    class="ship-type-icon"
    src={source}
    alt={ship.classLabel}
    title={`${ship.name} · ${ship.classLabel}`}
    draggable="false"
    onerror={() => {
      failed = true;
    }}
  />
{:else}
  <span class="ship-type-fallback" title={`${ship.name} · ${ship.classLabel}`}>{ship.class}</span>
{/if}
