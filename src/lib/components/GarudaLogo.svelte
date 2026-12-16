<script lang="ts">
  interface Props {
    size?: number;
  }

  let { size = 14 }: Props = $props();
</script>

<svg
  width={Math.round(size * 1.5)}
  height={size}
  viewBox="0 0 66 44"
  fill="none"
  xmlns="http://www.w3.org/2000/svg"
  aria-hidden="true"
  style="display:block;flex-shrink:0;"
>
  <path d="M24 0L0 22L24 44V33L12 22L24 11V0Z" fill="#EF4444" />
  <path d="M42 0L66 22L42 44V33L54 22L42 11V0Z" fill="#F59E0B" />
  <path d="M33 11L44 22L33 33L22 22L33 11Z" fill="#FFFFFF" />
</svg>
