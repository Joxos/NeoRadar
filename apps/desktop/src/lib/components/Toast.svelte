<script lang="ts">
  let { message }: { message: string } = $props();
</script>

<div class="toast show">
  <svg viewBox="0 0 16 16"><path d="m3.4 8.4 3 3 6.2-6.4" /></svg>
  <span>{message}</span>
</div>
