<script lang="ts">
  import { onMount } from "svelte";

  interface Props {
    earRadius?: number;
    bottomRadius?: number;
    minWidth?: number;
    animSpeed?: "snappy" | "balanced" | "smooth";
    placement?: "docked" | "floating";
    fill?: string;
    stroke?: string;
    children?: import("svelte").Snippet;
  }

  let {
    earRadius = 14,
    bottomRadius = 18,
    minWidth = 112,
    animSpeed = "balanced",
    placement = "docked",
    fill = "#000000",
    stroke = "transparent",
    children,
  }: Props = $props();

  let contentEl: HTMLDivElement | undefined = $state();
  let width = $state(112);
  let height = $state(34);
  let radius = $state(14);

  let targetW = 112;
  let targetH = 34;
  let initialized = false;
  let rafId = 0;
  let lastTime = 0;

  function step(now: number) {
    const dt = lastTime ? Math.min(0.05, (now - lastTime) / 1000) : 0.016;
    lastTime = now;
    const speedVal = animSpeed === "snappy" ? 26 : animSpeed === "smooth" ? 11 : 18;
    const factor = 1 - Math.exp(-speedVal * dt);

    width += (targetW - width) * factor;
    height += (targetH - height) * factor;
    radius += (bottomRadius - radius) * factor;

    const done =
      Math.abs(targetW - width) < 0.4 &&
      Math.abs(targetH - height) < 0.4 &&
      Math.abs(bottomRadius - radius) < 0.2;

    if (done) {
      width = targetW;
      height = targetH;
      radius = bottomRadius;
      rafId = 0;
      lastTime = 0;
      return;
    }
    rafId = requestAnimationFrame(step);
  }

  function startAnim() {
    if (!rafId) {
      lastTime = 0;
      rafId = requestAnimationFrame(step);
    }
  }

  $effect(() => {
    void bottomRadius;
    if (initialized) startAnim();
  });

  const outlinePathData = $derived.by(() => {
    const w = Math.max(width, earRadius * 2 + radius * 2 + 4);
    const h = Math.max(height, earRadius + radius + 2);
    const e = earRadius;
    const r = Math.min(radius, (h - e) / 2 + 6);
    return [
      `M 0 0`,
      `Q ${e} 0 ${e} ${e}`,
      `L ${e} ${h - r}`,
      `Q ${e} ${h} ${e + r} ${h}`,
      `L ${w - e - r} ${h}`,
      `Q ${w - e} ${h} ${w - e} ${h - r}`,
      `L ${w - e} ${e}`,
      `Q ${w - e} 0 ${w} 0`,
    ].join(" ");
  });

  const pathData = $derived(`${outlinePathData} Z`);

  onMount(() => {
    if (!contentEl) return;
    const ro = new ResizeObserver((entries) => {
      for (const entry of entries) {
        const rect = entry.target.getBoundingClientRect();
        targetW = Math.max(minWidth, rect.width);
        targetH = Math.max(32, rect.height);
        if (!initialized) {
          width = targetW;
          height = targetH;
          radius = bottomRadius;
          initialized = true;
        } else {
          startAnim();
        }
      }
    });
    ro.observe(contentEl);
    return () => {
      ro.disconnect();
      if (rafId) cancelAnimationFrame(rafId);
    };
  });
</script>

<div
  class="notch-wrap"
  class:floating={placement === "floating"}
  style:width={`${width}px`}
  style:height={`${height}px`}
  style:--ear={`${placement === "floating" ? 4 : earRadius}px`}
>
  <svg class="notch-svg" viewBox={`0 0 ${width} ${height}`} preserveAspectRatio="none" aria-hidden="true">
    {#if placement === "floating"}
      <rect
        x="0.6"
        y="0.6"
        width={Math.max(1, width - 1.2)}
        height={Math.max(1, height - 1.2)}
        rx={Math.min(radius, height / 2)}
        {fill}
        stroke={stroke === "transparent" ? "rgba(255, 255, 255, 0.12)" : stroke}
        stroke-width="1.2"
      />
    {:else}
      <path d={pathData} {fill} stroke="none" />
      {#if stroke !== "transparent"}
        <path d={outlinePathData} fill="none" {stroke} stroke-width="1" />
      {/if}
    {/if}
  </svg>
  <div class="notch-content" bind:this={contentEl}>
    {@render children?.()}
  </div>
</div>

<style>
  .notch-wrap {
    position: relative;
    overflow: hidden;
    will-change: width, height, margin-top;
    transition: margin-top 180ms cubic-bezier(0.22, 1, 0.36, 1);
  }
  .notch-wrap.floating {
    margin-top: 8px;
    filter: drop-shadow(0 8px 20px rgba(0, 0, 0, 0.45));
  }

  .notch-svg {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }

  .notch-content {
    position: absolute;
    top: 0;
    left: 50%;
    transform: translateX(-50%);
    width: max-content;
    z-index: 1;
    padding: 6px calc(var(--ear) + 14px) 8px;
  }
</style>
