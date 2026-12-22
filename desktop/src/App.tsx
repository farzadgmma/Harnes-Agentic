import { useEffect, useMemo, useRef, useState, type FormEvent } from "react";
import { api, setControlToken, type ApiHealth, type RuntimeStatus, type Session } from "./api";

type Tab = "chat" | "models" | "projects" | "jobs" | "context" | "settings";
type ChatLine = { role: "user" | "assistant"; content: string };
const tabs: Array<{ id: Tab; label: string }> = [
  { id: "chat", label: "Chat & Agent" },
  { id: "models", label: "Model Studio" },
  { id: "projects", label: "Projects" },
  { id: "jobs", label: "Jobs" },
  { id: "context", label: "Context" },
  { id: "settings", label: "Settings" },
];

export default function App() {
  const [tab, setTab] = useState<Tab>("chat");
  const [health, setHealth] = useState<ApiHealth | null>(null);
  const [runtime, setRuntime] = useState<RuntimeStatus | null>(null);
  const [sessions, setSessions] = useState<Session[]>([]);
  const [sessionId, setSessionId] = useState<string | null>(null);
  const [lines, setLines] = useState<ChatLine[]>([]);
  const [draft, setDraft] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [effort, setEffort] = useState<"default" | "off" | "low" | "high" | "xhigh">("default");
  const [tokenDraft, setTokenDraft] = useState("");
  const modelId = useMemo(
    () => runtime?.models?.[0] ?? runtime?.configured_model ?? "No model discovered",
    [runtime],
  );
  const sessionLoadSequence = useRef(0);

  async function openSession(id: string) {
    const sequence = ++sessionLoadSequence.current;
    try {
      const detail = await api.session(id);
      if (sequence !== sessionLoadSequence.current) return;
      const loaded: ChatLine[] = [];
      for (const event of detail.events) {
        if (event.type !== "message.user" && event.type !== "message.assistant") continue;
        const content = event.payload?.content;
        if (typeof content === "string") {
          loaded.push({ role: event.type === "message.user" ? "user" : "assistant", content });
        }
      }
      setSessionId(id);
      setLines(loaded);
      setTab("chat");
      setError(null);
    } catch (reason) {
      if (sequence !== sessionLoadSequence.current) return;
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  }

  async function refresh() {
    try {
      const results = await Promise.all([api.health(), api.runtime(), api.sessions()]);
      setHealth(results[0]);
      setRuntime(results[1]);
      setSessions(results[2]);
      setError(null);
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  }

  useEffect(() => {
    void refresh();
    const timer = window.setInterval(() => void refresh(), 15000);
    return () => window.clearInterval(timer);
  }, []);

  async function newSession() {
    sessionLoadSequence.current += 1;
    try {
      const session = await api.createSession("New Agent Session");
      setSessionId(session.id);
      setSessions((current) => [session, ...current]);
      setLines([]);
      setTab("chat");
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  }

  async function sendMessage(event: FormEvent) {
    event.preventDefault();
    const message = draft.trim();
    if (!message || busy) return;
    setBusy(true);
    setError(null);
    setDraft("");
    setLines((current) => [...current, { role: "user", content: message }]);
    try {
      let activeSession = sessionId;
      if (!activeSession) {
        const session = await api.createSession(message.slice(0, 72));
        activeSession = session.id;
        setSessionId(activeSession);
        setSessions((current) => [session, ...current]);
      }
      const result = await api.chat(activeSession, message, effort);
      setLines((current) => [...current, { role: "assistant", content: result.message }]);
    } catch (reason) {
      const text = reason instanceof Error ? reason.message : String(reason);
      setError(text);
      setLines((current) => [...current, { role: "assistant", content: "Request failed: " + text }]);
    } finally {
      setBusy(false);
    }
  }

  return (
    <main className="app-shell">
      <header className="topbar">
        <div><strong>MNA Studio</strong><span>Rust Core · React</span></div>
        <div className="runtime-state" aria-live="polite">
          <span className={health?.status === "ok" ? "state-dot online" : "state-dot"} />
          {health?.status === "ok" ? "Core online" : "Core unavailable"}
          <button type="button" onClick={() => void refresh()}>Refresh</button>
        </div>
      </header>
      <div className="workspace">
        <aside className="navigation" aria-label="Workspace navigation">
          <button type="button" onClick={() => void newSession()}>New session</button>
          <nav>
            {tabs.map((item) => (
              <button key={item.id} type="button" aria-current={tab === item.id ? "page" : undefined} onClick={() => setTab(item.id)}>
                {item.label}
              </button>
            ))}
          </nav>
          <section aria-label="Recent sessions">
            <h2>Recent sessions</h2>
            {sessions.map((session) => (
              <button key={session.id} type="button" onClick={() => void openSession(session.id)}>
                {session.title}
              </button>
            ))}
          </section>
        </aside>
        <section className="work-area">
          <header className="page-heading">
            <h1>{tabs.find((item) => item.id === tab)?.label}</h1>
            <span>{health ? "Core " + health.version : "Waiting for Rust Core"}</span>
          </header>
          {error && <div role="alert" className="error-state">{error}</div>}
          {tab === "chat" && (
            <section className="chat-workspace" aria-label="Agent chat">
              <div className="conversation" aria-live="polite">
                {lines.length === 0 && <p>Start a session. Messages and turn events are persisted in SQLite.</p>}
                {lines.map((line, index) => (
                  <article key={line.role + "-" + index} data-role={line.role}>
                    <strong>{line.role === "user" ? "You" : "Assistant"}</strong>
                    <p>{line.content}</p>
                  </article>
                ))}
              </div>
              <form onSubmit={sendMessage}>
                <label htmlFor="effort">Reasoning</label>
                <select id="effort" value={effort} onChange={(event) => setEffort(event.target.value as typeof effort)}>
                  <option value="default">Default</option>
                  <option value="off">Off</option>
                  <option value="low">Low</option>
                  <option value="high">High</option>
                  <option value="xhigh">Extra high</option>
                </select>
                <label htmlFor="message">Message</label>
                <textarea id="message" value={draft} onChange={(event) => setDraft(event.target.value)} rows={4} />
                <button type="submit" disabled={busy || !draft.trim()}>{busy ? "Working…" : "Send"}</button>
              </form>
            </section>
          )}
          {tab === "models" && (
            <section><h2>Active runtime</h2><p>{modelId}</p><p>Endpoint: {runtime?.runtime_base ?? "Unavailable"}</p><p>HTTP health: {runtime?.health_http_status ?? "Unknown"}</p></section>
          )}
          {tab === "projects" && <section><h2>Project Explorer</h2><p>Project roots and file operations are not migrated yet.</p></section>}
          {tab === "jobs" && <section><h2>Durable Jobs</h2><p>SQLite job records and state transitions are available in the Rust API. Worker execution is the next migration slice.</p></section>}
          {tab === "context" && <section><h2>Context Inspector</h2><p>Context retrieval and compaction have not been migrated yet.</p></section>}
          {tab === "settings" && (
            <section>
              <h2>Core control token</h2>
              <p>
                The Rust Core requires the per-install token from <code>data/control.token</code>. The desktop shell
                reads it automatically; paste it here when running the UI in a plain browser.
              </p>
              <form
                onSubmit={(event) => {
                  event.preventDefault();
                  setControlToken(tokenDraft);
                  setTokenDraft("");
                  void refresh();
                }}
              >
                <label htmlFor="control-token">Control token</label>
                <input
                  id="control-token"
                  type="password"
                  autoComplete="off"
                  value={tokenDraft}
                  onChange={(event) => setTokenDraft(event.target.value)}
                />
                <button type="submit">Save token</button>
                <button
                  type="button"
                  onClick={() => {
                    setControlToken(null);
                    setTokenDraft("");
                    void refresh();
                  }}
                >
                  Clear token
                </button>
              </form>
              <p>Runtime and MCP settings are still served by the legacy Python control plane.</p>
            </section>
          )}
        </section>
      </div>
      <footer className="statusbar">
        <span>Database: {health?.persistence ?? "disconnected"}</span>
        <span>Runtime: {runtime?.reachable ? "ready" : "unknown"}</span>
        <span>Sessions: {sessions.length}</span>
      </footer>
    </main>
  );
}
