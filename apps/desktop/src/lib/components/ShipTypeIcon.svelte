<script lang="ts">
  import type { ShipDto } from '../types';

  let { ship }: { ship: ShipDto } = $props();

  let failed = $state(false);

  const NATIONS: Record<string, string> = {
    uk: 'united_kingdom',
    ussr: 'russia',
    usa: 'usa',
    japan: 'japan',
    germany: 'germany',
    france: 'france',
    italy: 'italy',
    pan_asia: 'pan_asia',
    europe: 'europe',
    commonwealth: 'commonwealth',
    netherlands: 'netherlands',
    spain: 'spain',
    pan_america: 'pan_america'
  };
  const CLASSES: Record<string, string> = {
    BB: 'battleship',
    CA: 'cruiser',
    DD: 'destroyer',
    CV: 'aircarrier',
    SS: 'submarine'
  };

  const nation = $derived(NATIONS[ship.nation] ?? 'usa');
  const shipClass = $derived(CLASSES[ship.class] ?? 'cruiser');
  const source = $derived(`/icons/classes/${nation}_${shipClass}.png`);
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
