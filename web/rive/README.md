# Battery Telemetry Dashboard (Rive CLI Project)

A reusable, script-free horizontal battery dashboard built with **Rive CLI (RML)** featuring a 5-state glowing horizontal battery bar, live telemetry gauges (current, voltage, temperature, power, health, and cycle count), and an interactive click-to-switch telemetry chart.

## Interactive Chart Switching

Clicking any of the 5 cards switches the bottom graph (curve, gradient area fill, Y-axis scale, colored metric badge, and live `Now` endpoint dot) with a smooth 220ms transition and highlights the active card with a matching selection ring:

- **Main Horizontal Battery Bar** → `Battery Level` (`0%–100%`, blue)
- **Current Tile** → `Current (mA)` (`0A–5.0A`, cyan)
- **Voltage Tile** → `Voltage (V)` (`3.0V–4.5V`, violet)
- **Temperature Tile** → `Temperature (°C)` (`15°C–55°C`, amber)
- **Power & Health Tile** → `Power (W)` (`0W–20W`, emerald)

You can also switch charts programmatically at runtime by setting the `selectedChart` ViewModel enum property.

## Public API (ViewModel: `BatteryIndicator`)

| Property | Type | Default | Visualization |
| :--- | :--- | :--- | :--- |
| `level` | `Number` (`0`–`100`) | `75` | Continuous horizontal glowing fill bar (`0–336px`), center pill, clamped `%` readout, and live Battery Level chart endpoint. |
| `state` | `BatteryState` (`Enum`) | `charging` | Smooth 300ms state transitions: `charging`, `discharging`, `low`, `full`, `empty`. |
| `selectedChart` | `ChartMetric` (`Enum`) | `battery` | Active bottom chart & card highlight: `battery`, `current`, `voltage`, `temp`, `power` (updated automatically on card click or via runtime data binding). |
| `statusText` | `String` | `"Charging..."` | Hero header status text. |
| `detailText` | `String` | `"22 min left"` | Hero header detail text after `XX% • `. |
| `currentMa` | `Number` | `2450` | Current readout (`mA`), gauge bar (`0–5000 mA`), and live Current chart endpoint. |
| `voltageV` | `Number` | `4.24` | Voltage readout (`V`, 2 decimals), gauge bar (`3.0–4.5 V`), and live Voltage chart endpoint. |
| `tempC` | `Number` | `34.2` | Temperature readout (`°C`, 1 decimal), thermal bar (`15–55 °C`), and live Temperature chart endpoint. |
| `powerW` | `Number` | `10.4` | Power readout (`W`, 1 decimal) and live Power chart endpoint (`0–20 W`). |
| `healthPercent` | `Number` | `96` | Battery health percentage + live emerald bar (`0–100%`). |
| `cycleCount` | `Number` | `142` | Charge cycle count readout. |
| `activeTimeText` | `String` | `"5 hrs 37 mins"` | Active screen/usage time header above the curve chart. |

- **Artboard:** `BatteryDashboard` (`420 × 820`)
- **Default State Machine:** `BatteryStateMachine`

## Quick Start with Rive CLI

```bash
rive . --verify         # confirm 0 errors / 0 warnings
rive .                  # live interactive preview window (click any card to switch charts)
rive login
rive . --publish        # writes build/battery-indicator.riv
rive library            # publish as a reusable Rive Library
```
