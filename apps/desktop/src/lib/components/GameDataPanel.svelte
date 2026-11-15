<script lang="ts">
  import type { GameDataReportDto } from '../types';

  let {
    report,
    onclose
  }: {
    report: GameDataReportDto;
    onclose: () => void;
  } = $props();

  let search = $state('');
  const names = $derived(
    report.shipNames.filter((ship) => {
      const query = search.trim().toLowerCase();
      return (
        query.length === 0 ||
        ship.name.toLowerCase().includes(query) ||
        ship.key.toLowerCase().includes(query)
      );
    })
  );
</script>

<button class="modal-backdrop" aria-label="关闭游戏数据" onclick={onclose}></button>
<dialog open class="gamedata-panel" aria-labelledby="gamedata-title">
  <header class="settings-head">
    <div>
      <span class="micro">GAME DATA · READ ONLY</span>
      <h2 id="gamedata-title">游戏数据</h2>
    </div>
    <button class="icon-btn" aria-label="关闭游戏数据" onclick={onclose}>
      <svg viewBox="0 0 16 16"><path d="m4 4 8 8M12 4l-8 8" /></svg>
    </button>
  </header>

  <div class="gamedata-body">
    <div class="gamedata-summary">
      <div class="gamedata-stat"><span>客户端版本</span><b>{report.clientVersion ?? '—'}</b></div>
      <div class="gamedata-stat"><span>构建</span><b>{report.build ?? '—'}</b></div>
      <div class="gamedata-stat"><span>本地化</span><b>{report.locale ?? '—'}</b></div>
      <div class="gamedata-stat"><span>船名条目</span><b>{report.shipNames.length}</b></div>
      <div class="gamedata-stat"><span>本地化总条目</span><b>{report.localizationEntries}</b></div>
      <div class="gamedata-stat"><span>scripts.zip</span><b>{report.scriptsZip ? '已找到' : '未找到'}</b></div>
    </div>

    <div class="gamedata-path">
      <span>本地化文件</span>
      <code>{report.localizationFile ?? '—'}</code>
    </div>

    <section class="gamedata-section">
      <header class="gamedata-section-head">
        <h3>船名列表</h3>
        <span>{names.length} / {report.shipNames.length}</span>
      </header>
      <input
        class="gamedata-search"
        bind:value={search}
        placeholder="搜索船名或本地化键..."
        spellcheck="false"
      />
      <div class="gamedata-list">
        {#each names as ship (ship.key)}
          <div class="gamedata-ship">
            <code>{ship.key}</code>
            <span>{ship.name}</span>
          </div>
        {/each}
      </div>
    </section>

    <section class="gamedata-section">
      <header class="gamedata-section-head">
        <h3>结算字段索引</h3>
        <span>内置 wows-constants · 不修改</span>
      </header>
      <div class="gamedata-fields">
        <div class="gamedata-field gamedata-field-head">
          <span>字段</span><span>索引</span><span>来源</span>
        </div>
        {#each report.fieldIndices as field (field.source + field.name)}
          <div class="gamedata-field">
            <code>{field.name}</code>
            <b>{field.index}</b>
            <span>{field.source}</span>
          </div>
        {/each}
      </div>
    </section>

    <section class="gamedata-notes">
      <h3>说明</h3>
      <ul>
        {#each report.notes as note}
          <li>{note}</li>
        {/each}
      </ul>
    </section>
  </div>
</dialog>
