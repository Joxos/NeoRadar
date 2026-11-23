<script lang="ts">
  import { Check } from '@lucide/svelte';

  let { message }: { message: string } = $props();
</script>

<div class="toast show">
  <Check size={15} strokeWidth={2} />
  <span>{message}</span>
</div>

<style>
  .toast {
    position: fixed;
    right: 24px;
    bottom: 22px;
    z-index: var(--z-toast);
    display: flex;
    align-items: center;
    gap: 8px;
    height: 36px;
    padding: 0 13px;
    border: 1px solid color-mix(in srgb, var(--good) 26%, transparent);
    border-radius: 7px;
    background: var(--popover);
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.35);
    color: var(--text);
    font-size: 11.5px;
    opacity: 0;
    transform: translateY(6px);
    pointer-events: none;
    transition: opacity 160ms ease, transform 160ms ease;
  }
  .toast.show { opacity: 1; transform: none; }
  /* The icon is a lucide component, so its <svg> is not in this component's
     template and needs :global to receive the scoped rules. */
  .toast :global(svg) {
    width: 15px;
    height: 15px;
    stroke: var(--good);
    fill: none;
    stroke-width: 1.7;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
