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
    glow?: string;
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
    glow = "",
    children,
  }: Props = $props();

  let contentEl: HTMLDivElement | undefined = $state();
  let width = $state(112);
  let height = $state(34);
  let radius = $state(14);

  let targetW = $state(112);
  let targetH = $state(34);
  let velW = 0;
  let velH = 0;
  let velR = 0;
  let initialized = false;
  let rafId = 0;
  let lastTime = 0;
  let rimFlash = $state(false);
  let rimTimer: ReturnType<typeof setTimeout> | undefined;

  function springParams(mode: "snappy" | "balanced" | "smooth") {
    // Underdamped spring constants (zeta ~ 0.53 - 0.58) for crisp Dynamic Island bounce
    if (mode === "snappy") return { k: 460, d: 22.5 };
    if (mode === "smooth") return { k: 220, d: 16.5 };
    return { k: 330, d: 19.2 };
  }

  function step(now: number) {
    const frameDt = lastTime ? Math.min(0.04, (now - lastTime) / 1000) : 0.016;
    lastTime = now;
    const { k, d } = springParams(animSpeed);

    // Sub-step at <= 4ms for identical spring bounce across 60Hz, 120Hz & 144Hz displays
    const subSteps = Math.max(1, Math.ceil(frameDt / 0.004));
    const dt = frameDt / subSteps;

    for (let i = 0; i < subSteps; i++) {
      const aw = (targetW - width) * k - velW * d;
      velW += aw * dt;
      width += velW * dt;

      const ah = (targetH - height) * k - velH * d;
      velH += ah * dt;
      height += velH * dt;

      const ar = (bottomRadius - radius) * k - velR * d;
      velR += ar * dt;
      radius += velR * dt;
    }

    width = Math.max(48, width);
    height = Math.max(26, height);
    radius = Math.max(6, radius);

    const done =
      Math.abs(targetW - width) < 0.25 &&
      Math.abs(targetH - height) < 0.25 &&
      Math.abs(bottomRadius - radius) < 0.15 &&
      Math.abs(velW) < 2 &&
      Math.abs(velH) < 2 &&
      Math.abs(velR) < 1;

    if (done) {
      width = targetW;
      height = targetH;
      radius = bottomRadius;
      velW = 0;
      velH = 0;
      velR = 0;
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
        const el = entry.target as HTMLElement;
        const nextW = Math.max(minWidth, el.offsetWidth);
        const nextH = Math.max(32, el.offsetHeight);
        if (initialized && targetW - nextW > 45) {
          rimFlash = false;
          requestAnimationFrame(() => {
            rimFlash = true;
            if (rimTimer) clearTimeout(rimTimer);
            rimTimer = setTimeout(() => (rimFlash = false), 420);
          });
        }
        targetW = nextW;
        targetH = nextH;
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
      if (rimTimer) clearTimeout(rimTimer);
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
    {#if glow}
      <defs>
        <radialGradient id="notch-aura-grad" cx="50%" cy="0%" r="85%" fx="50%" fy="0%">
          <stop offset="0%" stop-color={glow} stop-opacity="0.22" />
          <stop offset="55%" stop-color={glow} stop-opacity="0.06" />
          <stop offset="100%" stop-color={glow} stop-opacity="0" />
        </radialGradient>
      </defs>
      {#if placement === "floating"}
        <rect
          x="0.6"
          y="0.6"
          width={Math.max(1, width - 1.2)}
          height={Math.max(1, height - 1.2)}
          rx={Math.min(radius, height / 2)}
          fill="url(#notch-aura-grad)"
        />
      {:else}
        <path d={pathData} fill="url(#notch-aura-grad)" stroke="none" />
      {/if}
    {/if}
    {#if rimFlash}
      {#if placement === "floating"}
        <rect
          class="rim-flash"
          x="0.6"
          y="0.6"
          width={Math.max(1, width - 1.2)}
          height={Math.max(1, height - 1.2)}
          rx={Math.min(radius, height / 2)}
          fill="none"
          stroke={glow || "rgba(255, 255, 255, 0.7)"}
          stroke-width="1.3"
        />
      {:else}
        <path
          class="rim-flash"
          d={outlinePathData}
          fill="none"
          stroke={glow || "rgba(255, 255, 255, 0.7)"}
          stroke-width="1.2"
        />
      {/if}
    {/if}
  </svg>
  <div class="notch-content" class:cramped={width < targetW - 12 || height < targetH - 8} bind:this={contentEl}>
    {@render children?.()}
  </div>
</div>

<style>
  .notch-wrap {
    position: relative;
    overflow: hidden;
    will-change: width, height, margin-top;
    transition: margin-top 320ms cubic-bezier(0.34, 1.56, 0.64, 1);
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
  .rim-flash {
    animation: rimGlow 400ms cubic-bezier(0.22, 1, 0.36, 1) forwards;
  }
  @keyframes rimGlow {
    0% { opacity: 0; }
    35% { opacity: 0.55; }
    100% { opacity: 0; }
  }

  .notch-content {
    position: absolute;
    top: 0;
    left: 50%;
    transform: translateX(-50%);
    width: max-content;
    z-index: 1;
    padding: 6px calc(var(--ear) + 14px) 8px;
    transition: opacity 110ms ease-out;
  }
  .notch-content.cramped {
    opacity: 0;
    pointer-events: none;
  }
</style>
