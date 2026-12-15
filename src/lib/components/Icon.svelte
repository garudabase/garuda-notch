<script lang="ts">
  import { ICON_PATHS, type IconName } from "../icons/paths";

  interface Props {
    name: IconName;
    size?: number;
    color?: string;
  }

  let { name, size = 13, color = "currentColor" }: Props = $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke={color}
  stroke-width="2"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
  style="flex-shrink: 0;"
>
  {@html ICON_PATHS[name]}
</svg>
