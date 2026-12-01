import { useEffect, useRef, useState } from "react";
import type { NetState } from "./api";

export interface LiveNetwork {
  id: number;
  name: string;
  owner: string;
  state: NetState;
  nick: string | null;
  channels: number;
  clients: number;
  last_error: string | null;
}

export interface Counters {
  bytes_from_servers: number;
  bytes_to_servers: number;
  bytes_from_clients: number;
  bytes_to_clients: number;
  messages_stored: number;
  lines_from_servers: number;
  reconnects: number;
  client_logins: number;
  failed_logins: number;
}

export interface LiveSystem {
  rss_bytes: number | null;
  cpu_percent: number | null;
  irc_clients: number;
  connections: number;
  blocked_ips: number;
  counters: Counters;
}

export interface LiveFrame {
  ts: number;
  uptime_seconds: number;
  networks: LiveNetwork[];
  system?: LiveSystem;
}

/** Per-second rates derived from consecutive frames (for the sparklines). */
export interface Rates {
  ts: number;
  messages: number;
  traffic_in: number;
  traffic_out: number;
  rss: number;
  cpu: number;
  /** Seconds covered by this entry. */
  dt: number;
  /** Running totals since xBNC started. */
  total_messages: number;
  total_in: number;
  total_out: number;
}

/**
 * Average per-second rates over the whole window kept in `rates` (up to two
 * minutes). A quiet bouncer often moves nothing in a single 2-second frame,
 * so the last frame alone would show 0 most of the time.
 */
export interface RateSummary {
  messages: number;
  traffic_in: number;
  traffic_out: number;
  /** Highest 2-second value in the window. */
  peak: { messages: number; traffic_in: number; traffic_out: number };
}

export function averageRates(rates: Rates[]): RateSummary | null {
  if (rates.length === 0) return null;
  // Each entry covers `dt` seconds, so the weighted mean is the exact
  // average over the window.
  let secs = 0;
  let m = 0;
  let i = 0;
  let o = 0;
  const peak = { messages: 0, traffic_in: 0, traffic_out: 0 };
  for (const r of rates) {
    peak.messages = Math.max(peak.messages, r.messages);
    peak.traffic_in = Math.max(peak.traffic_in, r.traffic_in);
    peak.traffic_out = Math.max(peak.traffic_out, r.traffic_out);
    secs += r.dt;
    m += r.messages * r.dt;
    i += r.traffic_in * r.dt;
    o += r.traffic_out * r.dt;
  }
  if (secs <= 0) return null;
  return { messages: m / secs, traffic_in: i / secs, traffic_out: o / secs, peak };
}

const HISTORY = 60; // two minutes at one frame every 2 s

/**
 * Subscribes to the dashboard WebSocket. Reconnects with backoff and keeps
 * a short history of rates for charts.
 */
export function useLive() {
  const [frame, setFrame] = useState<LiveFrame | null>(null);
  const [rates, setRates] = useState<Rates[]>([]);
  const [connected, setConnected] = useState(false);
  const prev = useRef<LiveFrame | null>(null);

  useEffect(() => {
    let ws: WebSocket | null = null;
    let stopped = false;
    let retry = 1000;
    let timer: number | undefined;

    const open = () => {
      const proto = location.protocol === "https:" ? "wss" : "ws";
      ws = new WebSocket(`${proto}://${location.host}/api/v1/ws`);
      ws.onopen = () => {
        setConnected(true);
        retry = 1000;
      };
      ws.onmessage = (ev) => {
        const data = JSON.parse(ev.data);
        if (data.type === "logout") {
          location.reload();
          return;
        }
        if (data.type !== "stats") return;
        const f = data as LiveFrame;
        const p = prev.current;
        if (p?.system && f.system) {
          const dt = Math.max(0.5, (f.ts - p.ts) / 1000);
          const c = f.system.counters;
          const o = p.system.counters;
          const r: Rates = {
            ts: f.ts,
            dt,
            messages: Math.max(0, (c.messages_stored - o.messages_stored) / dt),
            traffic_in: Math.max(0, (c.bytes_from_servers + c.bytes_from_clients - o.bytes_from_servers - o.bytes_from_clients) / dt),
            traffic_out: Math.max(0, (c.bytes_to_servers + c.bytes_to_clients - o.bytes_to_servers - o.bytes_to_clients) / dt),
            rss: f.system.rss_bytes ?? 0,
            cpu: f.system.cpu_percent ?? 0,
            total_messages: c.messages_stored,
            total_in: c.bytes_from_servers + c.bytes_from_clients,
            total_out: c.bytes_to_servers + c.bytes_to_clients,
          };
          setRates((v) => [...v.slice(-(HISTORY - 1)), r]);
        }
        prev.current = f;
        setFrame(f);
      };
      ws.onclose = () => {
        setConnected(false);
        if (!stopped) {
          timer = window.setTimeout(open, retry);
          retry = Math.min(retry * 2, 15000);
        }
      };
    };
    open();
    return () => {
      stopped = true;
      if (timer) clearTimeout(timer);
      ws?.close();
    };
  }, []);

  return { frame, rates, connected };
}
