import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type HostInfo = {
  name: string;
  version: string;
  platform: string;
  offline: boolean;
};

type PluginSummary = {
  id: string;
  name: string;
  version: string;
  contractVersion: string;
  description: string | null;
  entry: string[];
  uiSchema: string | null;
  timeoutSecs: number | null;
};

type PluginIssue = {
  source: string;
  message: string;
};

type PluginScan = {
  plugins: PluginSummary[];
  errors: PluginIssue[];
  roots: string[];
};

function App() {
  const [name, setName] = useState("TangramBox");
  const [greeting, setGreeting] = useState("");
  const [error, setError] = useState("");
  const [host, setHost] = useState<HostInfo | null>(null);
  const [scan, setScan] = useState<PluginScan | null>(null);
  const [scanError, setScanError] = useState("");
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    invoke<HostInfo>("host_info")
      .then(setHost)
      .catch((reason: unknown) => setError(String(reason)));
    invoke<PluginScan>("list_plugins")
      .then(setScan)
      .catch((reason: unknown) => setScanError(String(reason)));
  }, []);

  async function handleGreet() {
    setBusy(true);
    setError("");
    try {
      setGreeting(await invoke<string>("greet", { name }));
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  }

  return (
    <main className="shell">
      <header className="hero">
        <div className="mark" aria-hidden="true">
          <span />
          <span />
          <span />
          <span />
          <span />
          <span />
          <span />
        </div>
        <div>
          <p className="eyebrow">S1 骨架 · 宿主即薄 harness</p>
          <h1>TangramBox 七巧盒</h1>
          <p className="lede">
            离线优先的办公工具百宝箱。当前这一版验证两条链路：
            <strong> WebView → Tauri IPC → Rust command → 返回结果</strong>，以及
            <strong> 插件目录 → manifest 校验 → 插件列表</strong>。
          </p>
        </div>
      </header>

      <section className="grid">
        <article className="card">
          <h2>第一块砖</h2>
          <p className="muted">
            输入一个名字，点击按钮，由 Rust 核心返回一句问候。插件发现已接入，进程启动与
            invoke 尚未接入。
          </p>
          <label className="field">
            <span>名字</span>
            <input
              value={name}
              onChange={(event) => setName(event.target.value)}
              placeholder="输入名字"
            />
          </label>
          <button onClick={handleGreet} disabled={busy || name.trim() === ""}>
            {busy ? "调用中…" : "调用 Rust 核心"}
          </button>
          {greeting && <p className="result">{greeting}</p>}
          {error && <p className="error">{error}</p>}
        </article>

        <article className="card">
          <h2>宿主信息</h2>
          {host ? (
            <dl className="facts">
              <div>
                <dt>名称</dt>
                <dd>{host.name}</dd>
              </div>
              <div>
                <dt>版本</dt>
                <dd>{host.version}</dd>
              </div>
              <div>
                <dt>平台</dt>
                <dd>{host.platform}</dd>
              </div>
              <div>
                <dt>离线</dt>
                <dd>{host.offline ? "是（默认不联网）" : "否"}</dd>
              </div>
            </dl>
          ) : (
            <p className="muted">正在读取 Rust 核心…</p>
          )}
        </article>

        <article className="card wide">
          <h2>插件发现</h2>
          <p className="muted">
            宿主扫描开发期 plugins/ 与打包后的用户数据目录；这里只做 manifest 校验，尚未启动插件进程。
          </p>
          {scan ? (
            <>
              <ul className="plugin-list">
                {scan.plugins.map((plugin) => (
                  <li key={plugin.id} className="plugin-item">
                    <div>
                      <strong>{plugin.name}</strong>
                      <code>{plugin.id}</code>
                    </div>
                    <span>
                      版本 {plugin.version} · 契约 {plugin.contractVersion}
                      {plugin.timeoutSecs !== null && ` · 超时 ${plugin.timeoutSecs}s`}
                    </span>
                    {plugin.description && <p>{plugin.description}</p>}
                  </li>
                ))}
                {scan.plugins.length === 0 && (
                  <li className="muted">
                    还没有发现插件。把插件目录放进 plugins/ 后重启宿主。
                  </li>
                )}
              </ul>
              {scan.errors.length > 0 && (
                <div className="error">
                  {scan.errors.map((issue) => (
                    <p key={issue.source}>
                      {issue.source}: {issue.message}
                    </p>
                  ))}
                </div>
              )}
              <p className="roots">扫描路径：{scan.roots.join(" · ")}</p>
            </>
          ) : (
            <p className="muted">{scanError || "正在扫描插件…"}</p>
          )}
        </article>
      </section>

      <footer>
        <span>插件契约 v0.1</span>
        <span>Windows 10/11 · Ubuntu 22.04+</span>
        <span>Apache-2.0</span>
      </footer>
    </main>
  );
}

export default App;
