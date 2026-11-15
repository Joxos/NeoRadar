<script lang="ts">
  let {
    text,
    chunked,
    hasResults,
    onresults,
    oncopy
  }: {
    text: string;
    chunked: boolean;
    hasResults: boolean;
    onresults: () => void;
    oncopy: () => void;
  } = $props();

  const count = $derived(text.length);
</script>

<footer class="console">
  <div class="console-head">
    <span class="console-title">输出文本</span>
    <span class="micro">OUTPUT</span>
    <div class="console-meta">
      <span class="chip-soft">{chunked ? '140 字符分段' : '不分段'}</span>
      <span class="mono char-count">{count} 字</span>
      {#if hasResults}
        <button class="ghost-btn" onclick={onresults}>查看结算</button>
      {/if}
      <button class="copy-btn" onclick={oncopy}>
        <svg viewBox="0 0 16 16"><rect x="5.2" y="5.2" width="7.6" height="7.6" rx="1.3" /><path d="M3.2 10V4.9A1.7 1.7 0 0 1 4.9 3.2H10" /></svg>
        复制
      </button>
    </div>
  </div>
  <div class="console-body">
    <pre class="output">{text}</pre>
  </div>
</footer>
