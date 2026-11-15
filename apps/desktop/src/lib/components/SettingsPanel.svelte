<script lang="ts">
  import { pickDirectory } from '../ipc';
  import type { SettingsDto } from '../types';

  let {
    settings,
    onsave,
    onclose,
    onscan
  }: {
    settings: SettingsDto;
    onsave: (draft: SettingsDto) => Promise<void>;
    onclose: () => void;
    onscan?: () => void;
  } = $props();

  // svelte-ignore state_referenced_locally
  let draft = $state<SettingsDto>({ ...settings });
  let busy = $state(false);

  async function browse(): Promise<void> {
    try {
      const path = await pickDirectory();
      if (path) {
        draft.gamePath = path;
      }
    } catch {
      // The native dialog is only available in the Tauri shell.
    }
  }

  async function save(): Promise<void> {
    busy = true;
    try {
      await onsave(draft);
    } catch {
      // The app shows the error toast and keeps the dialog open.
    } finally {
      busy = false;
    }
  }
</script>

<button class="modal-backdrop" aria-label="关闭设置" onclick={onclose}></button>
<dialog open class="settings-panel" aria-labelledby="settings-title">
  <header class="settings-head">
    <div>
      <span class="micro">Preferences</span>
      <h2 id="settings-title">设置</h2>
    </div>
    <button class="icon-btn" aria-label="关闭设置" onclick={onclose}>
      <svg viewBox="0 0 16 16"><path d="m4 4 8 8M12 4l-8 8" /></svg>
    </button>
  </header>

  <div class="settings-body">
    <section class="settings-section">
      <h3>游戏与服务器</h3>
      <div class="settings-grid">
        <label class="field full">
          <span>游戏根目录</span>
          <div class="path-row">
            <input bind:value={draft.gamePath} placeholder="例如 C:\Games\World_of_Warships" spellcheck="false" />
            <button class="ghost-btn" onclick={() => void browse()}>浏览</button>
          </div>
          <small>必须包含 replays 文件夹；自动识别会读取 profile/clientrunner.log。</small>
        </label>

        <label class="field">
          <span>服务器</span>
          <select bind:value={draft.server}>
            <option value="auto">自动识别</option>
            <option value="ru">RU</option>
            <option value="eu">EU</option>
            <option value="na">NA</option>
            <option value="asia">ASIA</option>
            <option value="cn">CN</option>
          </select>
        </label>

        <div class="field checkbox-field">
          <span>跨服对局</span>
          <label class="checkbox-row">
            <input type="checkbox" bind:checked={draft.secondaryServerEnabled} />
            <span>启用副服务器</span>
          </label>
        </div>

        <label class="field">
          <span>副服务器</span>
          <select bind:value={draft.secondaryServer} disabled={!draft.secondaryServerEnabled}>
            <option value="ru">RU</option>
            <option value="eu">EU</option>
            <option value="na">NA</option>
            <option value="asia">ASIA</option>
            <option value="cn">CN</option>
          </select>
        </label>

        <label class="field">
          <span>船只名语言</span>
          <select bind:value={draft.shipNameLanguage}>
            <option value="zh-cn">简体中文</option>
            <option value="en-us">English</option>
            <option value="auto">跟随系统</option>
          </select>
        </label>
      </div>
    </section>

    <section class="settings-section">
      <h3>数据源</h3>
      <div class="settings-grid">
        <label class="field">
          <span>战绩来源</span>
          <select bind:value={draft.apiType}>
            <option value="auto">自动（WG Public，失败回退 Vortex）</option>
            <option value="wg">WG Public</option>
            <option value="vortex">Vortex</option>
          </select>
        </label>

        <label class="field">
          <span>HTTP 代理（可选）</span>
          <input bind:value={draft.proxyUrl} placeholder="http://127.0.0.1:7897" spellcheck="false" />
        </label>

        <label class="field">
          <span>最大尝试次数</span>
          <input type="number" min="1" max="10" bind:value={draft.maxAttempts} />
        </label>

        <label class="field">
          <span>请求间隔（毫秒）</span>
          <input type="number" min="0" max="2000" step="10" bind:value={draft.requestDelayMs} />
        </label>
      </div>
    </section>

    <section class="settings-section">
      <h3>输出文本</h3>
      <div class="settings-grid">
        <label class="field full">
          <span>模板</span>
          <textarea bind:value={draft.outputTemplate} spellcheck="false" rows="5"></textarea>
          <small>可用标签：{'{AllyAvgAccountWinrate}'}、{'{AllyAvgShipWinrate}'}、{'{AllyAvgBattles}'}、{'{AllyAvgShipDmg}'}、{'{DataSource}'} 等；玩家战绩在右键菜单复制。</small>
        </label>

        <div class="field checkbox-field">
          <span>分段</span>
          <label class="checkbox-row">
            <input type="checkbox" bind:checked={draft.outputChunk} />
            <span>每 140 字符插入空行</span>
          </label>
        </div>
      </div>
    </section>

    <section class="settings-section">
      <h3>游戏数据</h3>
      <div class="settings-grid">
        <div class="field full">
          <span>从游戏安装目录读取（仅展示）</span>
          <div class="path-row">
            <button class="ghost-btn" onclick={onscan} disabled={!onscan}>扫描游戏数据</button>
          </div>
          <small>读取 game_info.xml、本地化 global.mo、scripts.zip；只展示扫描结果，不修改内置船只目录与结算字段。</small>
        </div>
      </div>
    </section>
  </div>

  <footer class="settings-actions">
    <button class="ghost-btn" onclick={onclose} disabled={busy}>取消</button>
    <button class="copy-btn" onclick={() => void save()} disabled={busy}>
      {busy ? '保存中…' : '保存'}
    </button>
  </footer>
</dialog>
