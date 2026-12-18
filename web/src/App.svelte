<script lang="ts">
  import BatteryDashboard, { type ChargeState } from "./lib/BatteryDashboard.svelte";

  const WS_URL = import.meta.env.VITE_WS_URL ?? "ws://battery-gauge.local/ws"; // the board's mDNS name (<crate name>.local)

  let level = $state(0);
  let chargeState = $state<ChargeState>("discharging");
  let connected = $state(false);

  // Auto-reconnecting WebSocket with a ping heartbeat.
  $effect(() => {
    let ws: WebSocket | undefined;
    let retry: ReturnType<typeof setTimeout> | undefined;
    let closed = false;

    const connect = () => {
      ws = new WebSocket(WS_URL);
      ws.onopen = () => (connected = true);
      ws.onclose = () => {
        connected = false;
        if (!closed) retry = setTimeout(connect, 2000);
      };
      ws.onerror = (e) => console.error("WebSocket error:", e);
      ws.onmessage = (event) => {
        if (event.data === "pong") return;
        try {
          const data = JSON.parse(event.data);
          if (typeof data.battery === "number") level = data.battery;
          if (typeof data.state === "string") chargeState = data.state as ChargeState;
        } catch (e) {
          console.error("Failed to parse ESP32 data:", e);
        }
      };
    };

    connect();
    const heartbeat = setInterval(() => {
      if (ws?.readyState === WebSocket.OPEN) ws.send("ping");
    }, 3000);

    return () => {
      closed = true;
      clearTimeout(retry);
      clearInterval(heartbeat);
      ws?.close();
    };
  });
</script>

<main class="flex min-h-screen flex-col items-center justify-center gap-3 bg-black p-4">
  <BatteryDashboard {level} charge={chargeState} online={connected} />
  <p class="flex items-center gap-2 text-xs font-medium tracking-wider text-slate-500 uppercase">
    <span
      class="h-2 w-2 rounded-full {connected
        ? 'bg-emerald-400 shadow-[0_0_8px_#34d399]'
        : 'bg-red-500 shadow-[0_0_8px_#ef4444]'}"
    ></span>
    {connected ? "Online" : "Offline"}
  </p>
</main>
