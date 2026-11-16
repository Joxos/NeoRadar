<script lang="ts">
  import { Check } from '@lucide/svelte';

  let { message }: { message: string } = $props();
</script>

<div class="toast show">
  <Check size={15} strokeWidth={2} />
  <span>{message}</span>
</div>
