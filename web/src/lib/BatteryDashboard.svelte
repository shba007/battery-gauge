<script lang="ts">
  import { Rive, RuntimeLoader, type ViewModelInstance } from "@rive-app/canvas";
  import wasmUrl from "@rive-app/canvas/rive.wasm?url";
  import rivUrl from "../assets/battery-indicator.riv?url";

  export type ChargeState = "charging" | "discharging" | "low" | "full" | "empty";

  let { level, charge, online }: { level: number; charge: ChargeState; online: boolean } = $props();

  const STATUS: Record<ChargeState, string> = {
    charging: "Charging...",
    discharging: "Discharging",
    low: "Low battery",
    full: "Fully charged",
    empty: "Battery empty",
  };

  // Serve the runtime from the app instead of the CDN, so it also works offline.
  RuntimeLoader.setWasmUrl(wasmUrl);

  let canvas: HTMLCanvasElement;
  let vm = $state<ViewModelInstance | null>(null);

  // Rive's view model is the dashboard's data API (see rive/README.md): write the values in, the
  // animation does the rest. The board only measures the level, so current, voltage, temperature,
  // power, health and cycles stay at 0 until sensors for them exist.
  $effect(() => {
    const rive = new Rive({
      src: rivUrl,
      canvas,
      artboard: "BatteryDashboard",
      stateMachines: "BatteryStateMachine",
      autoplay: true,
      autoBind: true,
      onLoad: () => {
        rive.resizeDrawingSurfaceToCanvas();
        vm = rive.viewModelInstance;
      },
    });
    const resize = new ResizeObserver(() => rive.resizeDrawingSurfaceToCanvas());
    resize.observe(canvas);
    return () => {
      resize.disconnect();
      vm = null;
      rive.cleanup();
    };
  });

  // Read every reactive input first so the effect always subscribes to all of them.
  $effect(() => {
    const [lv, st, on] = [level, charge, online];
    if (!vm) return;
    vm.number("level")!.value = lv;
    vm.enum("state")!.value = st;
    vm.string("statusText")!.value = on ? STATUS[st] : "Offline";
    vm.string("detailText")!.value = on ? "live from the board" : "reconnecting...";
  });
</script>

<canvas
  bind:this={canvas}
  class="mx-auto block h-[min(100vh,820px)] max-w-full touch-none"
  style="aspect-ratio: 420 / 820"
  aria-label="Battery dashboard: tap a card to switch the chart"
></canvas>
