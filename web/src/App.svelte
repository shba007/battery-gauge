<script lang="ts">
  const WS_URL = "ws://192.168.1.7/ws"; // ESP32 address

  let batteryLevel = $state(0);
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
          if (data.battery !== undefined) batteryLevel = data.battery;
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

<div class="flex min-h-screen items-center justify-center bg-[#0B0F19] p-6 font-sans">
  <div
    class="relative flex items-center gap-12 overflow-hidden rounded-[2.5rem] border border-slate-800/50 bg-[#131927] p-8 shadow-2xl shadow-blue-900/20"
  >
    <div
      class="pointer-events-none absolute top-1/2 left-1/3 h-64 w-64 -translate-y-1/2 rounded-full bg-blue-500/10 blur-[80px]"
    ></div>

    <div
      class="rotate-180 text-2xl font-bold tracking-[0.3em] text-[#3A455C] [writing-mode:vertical-rl]"
    >
      POWER
    </div>

    <div
      class="relative z-10 flex h-64 w-32 flex-col justify-end rounded-3xl border-[3px] border-[#2A344A] p-1.5"
    >
      <div class="absolute -top-3 left-1/2 h-3 w-10 -translate-x-1/2 rounded-t-md bg-[#2A344A]"></div>
      <div
        class="relative w-full overflow-hidden rounded-2xl transition-all duration-700 ease-out"
        style:height="{batteryLevel}%"
      >
        <div
          class="absolute bottom-0 h-64 w-full bg-gradient-to-t from-blue-600 via-orange-400 to-yellow-200"
        ></div>
      </div>
    </div>

    <div class="z-10 flex h-64 flex-col items-center justify-between">
      <div class="mb-8 flex flex-col items-end text-right">
        <span class="mb-1 text-[0.6rem] font-semibold tracking-widest text-slate-400 uppercase"
          >Battery Power</span
        >
        <div class="flex items-start">
          <span class="text-6xl font-bold tracking-tighter text-white">{batteryLevel}</span>
          <span class="mt-1 ml-1 text-2xl font-bold text-white">%</span>
        </div>
      </div>

      <div class="mt-auto flex flex-col items-center gap-2">
        <div
          class="h-3 w-3 rounded-full transition-colors duration-300 {connected
            ? 'bg-emerald-400 shadow-[0_0_10px_#34d399]'
            : 'bg-red-500 shadow-[0_0_10px_#ef4444]'}"
        ></div>
        <span class="text-xs font-medium tracking-wider text-slate-500 uppercase">
          {connected ? "Online" : "Offline"}
        </span>
      </div>
    </div>
  </div>
</div>
