<script lang="ts">
  import { onMount } from "svelte";
  import { LogicalSize } from "@tauri-apps/api/dpi";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { ArrowLeft, Settings as SettingsIcon } from "@lucide/svelte";
  import Launcher from "./screens/Launcher.svelte";
  import Settings from "./screens/Settings.svelte";
  import { applyShortcut, DEFAULT_SHORTCUT, getStoredShortcut } from "./lib/shortcut";

  type Screen = "launcher" | "settings";
  let screen = $state<Screen>("launcher");

  const LAUNCHER_SIZE = new LogicalSize(600, 300);
  const SETTINGS_SIZE = new LogicalSize(600, 560);

  async function syncWindowSize(target: Screen) {
    try {
      const win = getCurrentWindow();
      await win.setSize(target === "settings" ? SETTINGS_SIZE : LAUNCHER_SIZE);
      await win.center();
    } catch {
      // Running outside Tauri (browser preview) or missing permission: keep current size.
    }
  }

  function setScreen(next: Screen) {
    screen = next;
    void syncWindowSize(next);
  }

  async function hideWindow() {
    try {
      await getCurrentWindow().hide();
    } catch {
      // Running outside Tauri (browser preview): do nothing.
    }
  }

  function toggleSettings() {
    setScreen(screen === "launcher" ? "settings" : "launcher");
  }

  onMount(() => {
    // Register the saved global shortcut. Fall back to the default on failure.
    const stored = getStoredShortcut();
    applyShortcut(stored).catch(() => {
      if (stored !== DEFAULT_SHORTCUT) applyShortcut(DEFAULT_SHORTCUT).catch(() => {});
    });

    function onKeydown(event: KeyboardEvent) {
      if (event.key === "Escape") {
        if (screen === "settings") {
          setScreen("launcher");
        } else {
          hideWindow();
        }
      }
    }
    window.addEventListener("keydown", onKeydown);
    return () => window.removeEventListener("keydown", onKeydown);
  });
</script>

<div class="flex h-full w-full flex-col overflow-hidden border border-white/10 bg-neutral-950 text-neutral-100">
  <!-- Custom title bar: drag region + settings shortcut only -->
  <header
    data-tauri-drag-region
    class="flex h-10 shrink-0 items-center justify-between border-b border-white/10 px-3"
  >
    <span class="text-xs font-semibold tracking-widest text-neutral-400 uppercase" data-tauri-drag-region>
      Catapulta
    </span>

    <button
      type="button"
      onclick={toggleSettings}
      title={screen === "launcher" ? "Configuraciones" : "Volver al launcher"}
      aria-label={screen === "launcher" ? "Abrir configuraciones" : "Volver al launcher"}
      class="flex h-7 w-7 items-center justify-center rounded-md text-neutral-400 transition hover:bg-white/10 hover:text-white focus:outline-none focus-visible:ring-2 focus-visible:ring-sky-400"
    >
      {#if screen === "launcher"}
        <SettingsIcon class="h-4 w-4" />
      {:else}
        <ArrowLeft class="h-4 w-4" />
      {/if}
    </button>
  </header>

  <main class="min-h-0 flex-1 overflow-hidden">
    {#if screen === "launcher"}
      <Launcher />
    {:else}
      <Settings />
    {/if}
  </main>
</div>
