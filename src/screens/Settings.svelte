<script lang="ts">
  import { onMount } from "svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import { disable, enable, isEnabled } from "@tauri-apps/plugin-autostart";
  import { Eye, X } from "@lucide/svelte";
  import {
    applyShortcut,
    eventToAccelerator,
    getStoredShortcut,
    storeShortcut,
  } from "../lib/shortcut";
  import {
    getHiddenApps,
    getStoreAppsEnabled,
    getStoredApps,
    nameFromPath,
    storeApps,
    storeHiddenApps,
    storeStoreAppsEnabled,
    type AppEntry,
    type HiddenApp,
  } from "../lib/apps";

  let autostart = $state(false);
  let storeAppsOn = $state(getStoreAppsEnabled());
  let autostartError = $state("");
  let shortcut = $state(getStoredShortcut());
  let listening = $state(false);
  let status = $state<"idle" | "saving" | "saved" | "error">("idle");
  let errorMsg = $state("");

  let apps = $state<AppEntry[]>(getStoredApps());
  let hiddenApps = $state<HiddenApp[]>(getHiddenApps());
  let appsError = $state("");

  const hiddenPaths = $derived(
    new Set(hiddenApps.map((app) => app.path.toLowerCase())),
  );
  const visibleApps = $derived(
    apps.filter((app) => !hiddenPaths.has(app.path.toLowerCase())),
  );

  onMount(async () => {
    try {
      autostart = await isEnabled();
    } catch {
      // Outside Tauri (browser preview): keep the switch off.
    }
  });

  async function toggleAutostart() {
    autostartError = "";
    try {
      if (autostart) {
        await disable();
      } else {
        await enable();
      }
      autostart = await isEnabled();
    } catch (err) {
      autostartError = String(err);
    }
  }

  function toggleStoreApps() {
    storeAppsOn = !storeAppsOn;
    storeStoreAppsEnabled(storeAppsOn);
  }

  async function addApp() {
    appsError = "";
    try {
      const path = await open({
        multiple: false,
        directory: false,
        title: "Selecciona una aplicacion",
        filters: [
          { name: "Programas", extensions: ["exe", "lnk", "bat", "cmd"] },
        ],
      });
      if (typeof path !== "string") return;

      if (apps.some((app) => app.path.toLowerCase() === path.toLowerCase())) {
        appsError = "Esa aplicacion ya esta en la lista.";
        return;
      }

      apps = [
        ...apps,
        { id: crypto.randomUUID(), name: nameFromPath(path), path },
      ];
      storeApps(apps);
    } catch (err) {
      appsError = String(err);
    }
  }

  function removeApp(id: string) {
    apps = apps.filter((app) => app.id !== id);
    storeApps(apps);
  }

  function restoreApp(path: string) {
    hiddenApps = hiddenApps.filter(
      (app) => app.path.toLowerCase() !== path.toLowerCase(),
    );
    storeHiddenApps(hiddenApps);
  }

  function startListening() {
    listening = true;
    status = "idle";
    errorMsg = "";
  }

  function stopListening() {
    listening = false;
  }

  async function onShortcutKeydown(event: KeyboardEvent) {
    if (!listening) return;
    event.preventDefault();
    event.stopPropagation();

    if (
      event.key === "Escape" &&
      !event.ctrlKey &&
      !event.altKey &&
      !event.shiftKey &&
      !event.metaKey
    ) {
      stopListening();
      return;
    }

    const accelerator = eventToAccelerator(event);
    if (!accelerator) {
      // Only modifiers pressed, keep waiting.
      if (["Control", "Alt", "Shift", "Meta", "OS"].includes(event.key)) return;
      status = "error";
      errorMsg =
        "Combinacion no valida. Usa Ctrl, Alt o Shift con una letra o numero.";
      return;
    }

    listening = false;
    status = "saving";
    try {
      await applyShortcut(accelerator);
      shortcut = accelerator;
      storeShortcut(accelerator);
      status = "saved";
      errorMsg = "";
    } catch (err) {
      status = "error";
      errorMsg = String(err);
    }
  }
</script>

<div class="flex h-full flex-col gap-4 overflow-y-auto p-4">
  <h2 class="text-sm font-semibold text-neutral-200">Configuraciones</h2>

  <section class="flex shrink-0 flex-col gap-3">
    <div
      class="flex flex-col gap-1.5 rounded-lg border border-white/10 bg-white/5 px-3 py-2.5"
    >
      <div class="flex items-center justify-between gap-4">
        <div class="min-w-0">
          <p class="text-sm text-neutral-200">Iniciar con Windows</p>
          <p class="text-xs text-neutral-500">
            Abre la app en segundo plano al encender el equipo.
          </p>
        </div>
        <button
          type="button"
          role="switch"
          aria-checked={autostart}
          aria-label="Iniciar con Windows"
          onclick={toggleAutostart}
          class="relative h-5 w-9 shrink-0 rounded-full transition {autostart
            ? 'bg-sky-500'
            : 'bg-neutral-700'}"
        >
          <span
            class="absolute top-0.5 left-0.5 h-4 w-4 rounded-full bg-white transition {autostart
              ? 'translate-x-4'
              : 'translate-x-0'}"
          ></span>
        </button>
      </div>
      {#if autostartError}
        <p class="text-[11px] text-red-400">{autostartError}</p>
      {/if}
    </div>

    <div
      class="flex flex-col gap-1.5 rounded-lg border border-white/10 bg-white/5 px-3 py-2.5"
    >
      <div class="flex items-center justify-between gap-4">
        <div class="min-w-0">
          <p class="text-sm text-neutral-200">Apps de Microsoft Store</p>
          <p class="text-xs text-neutral-500">
            Incluye apps empaquetadas como MSIX.
          </p>
        </div>
        <button
          type="button"
          role="switch"
          aria-checked={storeAppsOn}
          aria-label="Apps de Microsoft Store"
          onclick={toggleStoreApps}
          class="relative h-5 w-9 shrink-0 rounded-full transition {storeAppsOn
            ? 'bg-sky-500'
            : 'bg-neutral-700'}"
        >
          <span
            class="absolute top-0.5 left-0.5 h-4 w-4 rounded-full bg-white transition {storeAppsOn
              ? 'translate-x-4'
              : 'translate-x-0'}"
          ></span>
        </button>
      </div>
    </div>

    <div
      class="flex flex-col gap-1.5 rounded-lg border border-white/10 bg-white/5 px-3 py-2.5"
    >
      <div class="flex items-center justify-between gap-4">
        <div class="min-w-0">
          <p class="text-sm text-neutral-200">Atajo del launcher</p>
          <p class="text-xs text-neutral-500">
            Muestra u oculta el launcher desde cualquier app.
          </p>
        </div>
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <button
          type="button"
          onclick={startListening}
          onkeydown={onShortcutKeydown}
          onblur={stopListening}
          aria-label="Cambiar atajo del launcher"
          class="min-w-32 shrink-0 rounded-md border px-2 py-1 text-center text-xs transition outline-none {listening
            ? 'border-sky-400/70 bg-sky-500/10 text-sky-300'
            : 'border-white/10 bg-neutral-900 text-neutral-100 hover:border-white/25'}"
        >
          {listening ? "Presiona las teclas..." : shortcut}
        </button>
      </div>
      {#if status === "saved"}
        <p class="text-[11px] text-emerald-400">Atajo guardado.</p>
      {:else if status === "saving"}
        <p class="text-[11px] text-neutral-400">Guardando...</p>
      {:else if status === "error"}
        <p class="text-[11px] text-red-400">{errorMsg}</p>
      {:else}
        <p class="text-[11px] text-neutral-600">
          Haz clic en el atajo y presiona la nueva combinacion. Esc para
          cancelar.
        </p>
      {/if}
    </div>
  </section>

  <section class="flex shrink-0 flex-col gap-2">
    <div class="flex items-center justify-between">
      <p class="text-sm font-medium text-neutral-300">Aplicaciones</p>
      <button
        type="button"
        onclick={addApp}
        class="rounded-md bg-sky-500/90 px-2.5 py-1 text-xs font-medium text-white transition hover:bg-sky-400"
      >
        Agregar
      </button>
    </div>

    {#if appsError}
      <p class="text-[11px] text-red-400">{appsError}</p>
    {/if}

    {#if visibleApps.length === 0}
      <p class="text-xs text-neutral-500">Aun no hay aplicaciones agregadas.</p>
    {:else}
      <ul class="flex flex-col gap-1">
        {#each visibleApps as app (app.id)}
          <li
            class="flex items-center justify-between gap-3 rounded-md border border-white/10 bg-white/5 px-3 py-1.5"
          >
            <div class="min-w-0">
              <p class="truncate text-sm text-neutral-200">{app.name}</p>
              <p class="truncate text-[11px] text-neutral-500">{app.path}</p>
            </div>
            <button
              type="button"
              onclick={() => removeApp(app.id)}
              aria-label="Quitar {app.name}"
              title="Quitar"
              class="flex h-6 w-6 shrink-0 items-center justify-center rounded-md text-neutral-500 transition hover:bg-red-500/15 hover:text-red-400"
            >
              <X class="h-3.5 w-3.5" />
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </section>

  <section class="flex shrink-0 flex-col gap-2">
    <p class="text-sm font-medium text-neutral-300">Accesos ocultos</p>

    {#if hiddenApps.length === 0}
      <p class="text-xs text-neutral-500">No hay accesos ocultos.</p>
    {:else}
      <ul class="flex flex-col gap-1">
        {#each hiddenApps as app (app.path)}
          <li
            class="flex items-center justify-between gap-3 rounded-md border border-white/10 bg-white/5 px-3 py-1.5"
          >
            <div class="min-w-0">
              <p class="truncate text-sm text-neutral-200">{app.name}</p>
              <p class="truncate text-[11px] text-neutral-500">{app.path}</p>
            </div>
            <button
              type="button"
              onclick={() => restoreApp(app.path)}
              title="Volver a mostrar en el lanzador"
              class="flex shrink-0 items-center gap-1.5 rounded-md border border-white/10 px-2 py-1 text-xs text-neutral-200 transition hover:border-white/25 hover:bg-white/10"
            >
              <Eye class="h-3.5 w-3.5" />
              Mostrar
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </section>
</div>
