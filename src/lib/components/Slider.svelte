<script lang="ts">
  interface Props {
    value: number;
    min?: number;
    max?: number;
    step?: number;
    gradient?: string;
    glow?: string;
    ariaLabel?: string;
    onChange: (val: number) => void;
  }

  let {
    value,
    min = 0,
    max = 100,
    step = 1,
    gradient = "linear-gradient(90deg, #f5c2e7, #cba6f7)",
    glow = "rgba(203, 166, 247, 0.45)",
    ariaLabel = "Slider",
    onChange,
  }: Props = $props();

  let trackEl: HTMLDivElement | undefined = $state();
  let dragging = $state(false);
  let wheelAccum = 0;

  const pct = $derived(
    Math.max(0, Math.min(100, ((value - min) / Math.max(1, max - min)) * 100)),
  );

  function clamp(v: number): number {
    return Math.max(min, Math.min(max, Math.round(v / step) * step));
  }

  function computeValue(clientX: number): number {
    if (!trackEl) return value;
    const rect = trackEl.getBoundingClientRect();
    const ratio = Math.max(0, Math.min(1, (clientX - rect.left) / Math.max(1, rect.width)));
    return clamp(min + ratio * (max - min));
  }

  function handlePointerDown(e: PointerEvent) {
    e.preventDefault();
    dragging = true;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    onChange(computeValue(e.clientX));
  }

  function handlePointerMove(e: PointerEvent) {
    if (!dragging) return;
    onChange(computeValue(e.clientX));
  }

  function handlePointerUp(e: PointerEvent) {
    if (!dragging) return;
    dragging = false;
    if ((e.currentTarget as HTMLElement).hasPointerCapture(e.pointerId)) {
      (e.currentTarget as HTMLElement).releasePointerCapture(e.pointerId);
    }
  }

  function handleWheel(e: WheelEvent) {
    e.preventDefault();
    e.stopPropagation();
    const raw = Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : -e.deltaY;
    const px = e.deltaMode === 1 ? raw * 24 : raw;
    wheelAccum += px;
    const THRESHOLD = 22;
    if (Math.abs(wheelAccum) < THRESHOLD) return;
    const steps = Math.max(-3, Math.min(3, Math.trunc(wheelAccum / THRESHOLD)));
    wheelAccum -= steps * THRESHOLD;
    const next = clamp(value + steps * step);
    if (next !== value) onChange(next);
  }

  function handleKeyDown(e: KeyboardEvent) {
    const delta = Math.max(step, 5);
    if (e.key === "ArrowRight" || e.key === "ArrowUp") {
      e.preventDefault();
      onChange(Math.min(max, value + delta));
    } else if (e.key === "ArrowLeft" || e.key === "ArrowDown") {
      e.preventDefault();
      onChange(Math.max(min, value - delta));
    }
  }
</script>

<div
  bind:this={trackEl}
  class="slider-hit"
  class:dragging
  role="slider"
  tabindex="0"
  aria-label={ariaLabel}
  aria-valuemin={min}
  aria-valuemax={max}
  aria-valuenow={Math.round(value)}
  onpointerdown={handlePointerDown}
  onpointermove={handlePointerMove}
  onpointerup={handlePointerUp}
  onpointercancel={handlePointerUp}
  onwheel={handleWheel}
  onkeydown={handleKeyDown}
>
  <div class="track">
    <div
      class="fill"
      style:width={`${pct}%`}
      style:background={gradient}
      style:box-shadow={`0 0 10px ${glow}`}
    ></div>
    <div class="thumb" style:left={`${pct}%`} style:box-shadow={`0 0 8px ${glow}`}></div>
  </div>
</div>

<style>
  .slider-hit {
    padding: 7px 0;
    margin: -4px 0 -2px;
    cursor: pointer;
    touch-action: none;
    outline: none;
  }

  .track {
    position: relative;
    height: 5px;
    background: rgba(255, 255, 255, 0.16);
    border-radius: 999px;
    transition: height 140ms cubic-bezier(0.22, 1, 0.36, 1), background 140ms;
  }

  .slider-hit:hover .track,
  .slider-hit.dragging .track,
  .slider-hit:focus-visible .track {
    height: 7px;
    background: rgba(255, 255, 255, 0.24);
  }

  .fill {
    height: 100%;
    border-radius: 999px;
    transition: width 120ms cubic-bezier(0.22, 1, 0.36, 1);
  }

  .thumb {
    position: absolute;
    top: 50%;
    width: 11px;
    height: 11px;
    border-radius: 50%;
    background: #ffffff;
    transform: translate(-50%, -50%) scale(0);
    opacity: 0;
    pointer-events: none;
    transition: transform 150ms cubic-bezier(0.22, 1, 0.36, 1), opacity 140ms, left 120ms cubic-bezier(0.22, 1, 0.36, 1);
  }

  .slider-hit:hover .thumb,
  .slider-hit:focus-visible .thumb {
    transform: translate(-50%, -50%) scale(1);
    opacity: 1;
  }

  .slider-hit.dragging .thumb {
    transform: translate(-50%, -50%) scale(1.2);
    opacity: 1;
    transition: transform 100ms ease-out;
  }

  .slider-hit.dragging .fill {
    transition: none;
  }
</style>
