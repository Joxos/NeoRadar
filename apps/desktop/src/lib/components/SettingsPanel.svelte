<script lang="ts">
  import { X } from '@lucide/svelte';

  import { pickDirectory } from '../ipc';
  import type { SettingsDto } from '../types';

  let {
    settings,
    onsave,
    onclose
  }: {
    settings: SettingsDto;
    onsave: (draft: SettingsDto) => Promise<void>;
    onclose: () => void;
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
      <X size={16} strokeWidth={1.6} />
    </button>
  </header>

  <div class="settings-body">
    <section class="settings-section">
      <h3>游戏</h3>
      <div class="settings-grid">
        <label class="field full">
          <span>游戏根目录</span>
          <div class="path-row">
            <input bind:value={draft.gamePath} placeholder="例如 C:\Games\World_of_Warships" spellcheck="false" />
            <button class="ghost-btn" onclick={() => void browse()}>浏览</button>
          </div>
          <small>必须包含 replays 文件夹；服务器会在加载对局时从 profile/clientrunner.log 自动识别。</small>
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
  </div>

  <footer class="settings-actions">
    <button class="ghost-btn" onclick={onclose} disabled={busy}>取消</button>
    <button class="copy-btn" onclick={() => void save()} disabled={busy}>
      {busy ? '保存中…' : '保存'}
    </button>
  </footer>
</dialog>

<style>
  /* ---------- settings dialog ---------- */
  .modal-backdrop {
    position: fixed;
    inset: 0;
    z-index: var(--z-modal-backdrop);
    border: 0;
    padding: 0;
    background: rgba(0, 0, 0, 0.55);
    backdrop-filter: blur(3px);
    -webkit-backdrop-filter: blur(3px);
    cursor: default;
  }
  .settings-panel {
    position: fixed;
    z-index: var(--z-modal);
    left: 50%;
    top: 50%;
    margin: 0;
    transform: translate(-50%, -50%);
    display: flex;
    flex-direction: column;
    width: min(820px, calc(100vw - 48px));
    max-height: 88vh;
    border: 1px solid var(--line-strong);
    border-radius: 10px;
    background: var(--surface);
    color: var(--text);
    padding: 0;
    box-shadow: 0 28px 80px rgba(0, 0, 0, 0.55);
    overflow: hidden;
  }
  .settings-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 14px 18px 12px;
    border-bottom: 1px solid var(--line);
  }
  .settings-head h2 {
    margin: 3px 0 0;
    font-size: 20px;
    font-weight: 600;
    letter-spacing: -0.01em;
  }
  .settings-body {
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 14px 18px 18px;
    overflow: auto;
  }
  .settings-section h3 {
    margin: 0 0 9px;
    color: var(--text-3);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.12em;
    text-transform: uppercase;
  }
  .settings-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 11px 14px;
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 5px;
    min-width: 0;
    font-size: 12px;
    color: var(--text-2);
  }
  .field.full { grid-column: 1 / -1; }
  .field > span { color: var(--text-2); }
  .field input,
  .field select {
    width: 100%;
    min-width: 0;
    padding: 8px 10px;
    border: 1px solid var(--line);
    border-radius: 6px;
    background: var(--surface-2);
    color: var(--text);
    font: 13px/1.4 var(--font-ui);
    outline: none;
  }
  .field input:focus,
  .field select:focus {
    border-color: color-mix(in srgb, var(--accent) 55%, var(--line));
  }
  .field small {
    color: var(--text-3);
    font-size: 11px;
    line-height: 1.5;
  }
  .path-row {
    display: flex;
    align-items: center;
    gap: 7px;
  }
  .path-row input { flex: 1 1 auto; min-width: 0; }
  .path-row .ghost-btn {
    flex: 0 0 auto;
    white-space: nowrap;
  }
  .settings-actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    padding: 12px 18px;
    border-top: 1px solid var(--line);
    background: color-mix(in srgb, var(--surface-2) 55%, transparent);
  }

  @media (max-width: 720px) {
    .settings-grid { grid-template-columns: 1fr; }
    .field.full { grid-column: auto; }
  }
</style>
