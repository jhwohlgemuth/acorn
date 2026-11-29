# Map layer controls

The layer selector uses local GridCN registry sources for `RadioGroup`, `RadioGroupItem`, and `Checkbox`. The source files were fetched from `https://thegridcn.com/r/radio-group.json` and `https://thegridcn.com/r/checkbox.json` on November 28, 2026. Their SHA-256 values are `b12ca5cef859dd75b274337234bae66e413b0f97845243254a1dedcb2d7a7237` and `a8292972a5b81eff164f621ac0bb66f4ed4419d1599e2d4901968e216574677f`, respectively. Dependency versions are pinned in `package.json` and `package-lock.json`.

The registry components provide Radix radio and checkbox behavior. `map.css` styles their `data-slot` hooks inside `.map-layer-widget`, using the existing ACORN control dimensions and colors in Dark, Light, and USWDS. The app does not load the registry's global theme stylesheet or Tailwind preflight. GridCN's dark appearance is owned by the main app theme CSS; the map gives these controls its cyan accent. Cesium and the Dioxus map bridge remain as they were.

The registry repository README states an MIT license, but its published root did not expose a `LICENSE` file when checked. Confirm the upstream license artifact before redistributing the copied sources outside this repository.
