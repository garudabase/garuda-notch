<script lang="ts">
  import Icon from "./Icon.svelte";

  interface Props {
    x: number;
    y: number;
    notchStyle: "black" | "theme";
    dnd: boolean;
    onClose: () => void;
    onToggleStyle: () => void;
    onToggleDnd: () => void;
    onOpenSettings: () => void;
    onReload: () => void;
    onQuit: () => void;
  }

  let {
    x,
    y,
    notchStyle,
    dnd,
    onClose,
    onToggleStyle,
    onToggleDnd,
    onOpenSettings,
    onReload,
    onQuit,
  }: Props = $props();

  const safeX = $derived(Math.min(x, Math.max(12, window.innerWidth - 184)));
  const safeY = $derived(Math.min(y, Math.max(12, window.innerHeight - 210)));
</script>

<div
  class="ctx-backdrop"
  role="presentation"
  onclick={onClose}
  oncontextmenu={(e) => { e.preventDefault(); onClose(); }}
>
  <div
    class="ctx-menu"
    role="menu"
    tabindex="-1"
    style:left={`${safeX}px`}
    style:top={`${safeY}px`}
    onclick={(e) => e.stopPropagation()}
    onkeydown={(e) => e.key === "Escape" && onClose()}
  >
    <button role="menuitem" onclick={() => { onToggleStyle(); onClose(); }}>
      <Icon name="palette" size={12} color="#89b4fa" />
      <span>Style: {notchStyle === "black" ? "Black" : "Theme"}</span>
    </button>
    <button role="menuitem" onclick={() => { onToggleDnd(); onClose(); }}>
      <Icon name="bell" size={12} color={dnd ? "#f38ba8" : "#f9e2af"} />
      <span>DND: {dnd ? "On" : "Off"}</span>
    </button>
    <div class="sep"></div>
    <button role="menuitem" onclick={() => { onOpenSettings(); onClose(); }}>
      <Icon name="settings" size={12} color="#cba6f7" />
      <span>Settings…</span>
    </button>
    <button role="menuitem" onclick={() => { onReload(); onClose(); }}>
      <Icon name="reboot" size={12} color="#94e2d5" />
      <span>Reload UI</span>
    </button>
    <button role="menuitem" class="danger" onclick={() => { onQuit(); onClose(); }}>
      <Icon name="power" size={12} color="#f38ba8" />
      <span>Quit</span>
    </button>
  </div>
</div>

<style>
  .ctx-backdrop {
    position: fixed;
    inset: 0;
    z-index: 40;
  }

  .ctx-menu {
    position: fixed;
    width: 170px;
    padding: 5px;
    background: rgba(18, 17, 22, 0.96);
    border: 1px solid rgba(255, 255, 255, 0.14);
    border-radius: 11px;
    box-shadow: 0 14px 36px rgba(0, 0, 0, 0.55);
    display: flex;
    flex-direction: column;
    gap: 2px;
    animation: popIn 130ms cubic-bezier(0.22, 1, 0.36, 1);
  }

  @keyframes popIn {
    from { opacity: 0; transform: scale(0.95) translateY(-4px); }
    to { opacity: 1; transform: scale(1) translateY(0); }
  }

  .ctx-menu button {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 7px 9px;
    border: none;
    border-radius: 7px;
    background: transparent;
    color: #eae2d4;
    font: inherit;
    font-size: 11px;
    font-weight: 600;
    text-align: left;
    cursor: pointer;
    transition: background 110ms;
  }

  .ctx-menu button:hover {
    background: rgba(255, 255, 255, 0.12);
  }
  .ctx-menu button.danger { color: #f38ba8; }

  .sep {
    height: 1px;
    margin: 3px 6px;
    background: rgba(255, 255, 255, 0.08);
  }
</style>
