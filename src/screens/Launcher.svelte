<script lang="ts">
  import { onMount, tick } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { EyeOff, Search } from "@lucide/svelte";
  import AppIcon from "../components/AppIcon.svelte";
  import {
    getHiddenApps,
    getStoreAppsEnabled,
    getStoredApps,
    launchApp,
    scanStartMenu,
    storeHiddenApps,
    type AppEntry,
    type HiddenApp,
  } from "../lib/apps";

  let query = $state("");
  let storedApps = $state<AppEntry[]>([]);
  let scannedApps = $state<AppEntry[]>([]);
  let hiddenApps = $state<HiddenApp[]>([]);
  let loaded = $state(false);
  let selected = $state(0);
  let launching = $state(false);
  let errorMsg = $state("");
  let inputEl: HTMLInputElement | undefined = $state();

  const hiddenPaths = $derived(
    new Set(hiddenApps.map((app) => app.path.toLowerCase())),
  );

  // User-added apps first, then Start Menu programs, without hidden ones.
  const apps = $derived(
    [...storedApps, ...scannedApps].filter(
      (app) => !hiddenPaths.has(app.path.toLowerCase()),
    ),
  );

  const results = $derived(
    query.trim() === ""
      ? apps
      : apps.filter((app) => {
          const q = query.trim().toLowerCase();
          return app.name.toLowerCase().includes(q) || app.path.toLowerCase().includes(q);
        }),
  );

  // Keep the highlighted row valid when the result list shrinks.
  const activeIndex = $derived(
    results.length === 0 ? -1 : Math.min(selected, results.length - 1),
  );

  async function open(app: AppEntry) {
    if (launching) return;
    launching = true;
    errorMsg = "";
    try {
      await launchApp(app.path);
      query = "";
      selected = 0;
      try {
        await getCurrentWindow().hide();
      } catch {
        // Running outside Tauri (browser preview): do nothing.
      }
    } catch (err) {
      errorMsg = String(err);
    } finally {
      launching = false;
    }
  }

  function hideApp(app: AppEntry) {
    if (hiddenPaths.has(app.path.toLowerCase())) return;
    hiddenApps = [...hiddenApps, { name: app.name, path: app.path }];
    storeHiddenApps(hiddenApps);
  }

  async function moveSelection(next: number) {
    selected = next;
    await tick();
    document.querySelector("[data-active='true']")?.scrollIntoView({ block: "nearest" });
  }

  function onKeydown(event: KeyboardEvent) {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      if (results.length > 0) moveSelection((activeIndex + 1) % results.length);
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      if (results.length > 0) moveSelection((activeIndex - 1 + results.length) % results.length);
    } else if (event.key === "Enter") {
      event.preventDefault();
      const app = results[activeIndex];
      if (app) open(app);
    }
  }

  onMount(() => {
    storedApps = getStoredApps();
    hiddenApps = getHiddenApps();

    const storedNames = new Set(storedApps.map((app) => app.name.toLowerCase()));
    const storedPaths = new Set(storedApps.map((app) => app.path.toLowerCase()));

    scanStartMenu(getStoreAppsEnabled())
      .then((found) => {
        scannedApps = found
          .filter(
            (app) =>
              !storedPaths.has(app.path.toLowerCase()) &&
              !storedNames.has(app.name.toLowerCase()),
          )
          .map((app) => ({ id: `sm:${app.path}`, name: app.name, path: app.path }));
      })
      .catch(() => {
        // Scan failed (for example, outside Tauri): keep only stored apps.
      })
      .finally(() => (loaded = true));

    function focusInput() {
      inputEl?.focus();
    }
    window.addEventListener("focus", focusInput);
    focusInput();

    return () => window.removeEventListener("focus", focusInput);
  });
</script>

<div class="flex h-full flex-col gap-3 p-4">
  <div class="relative">
    <Search class="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-neutral-500" />
    <input
      bind:this={inputEl}
      bind:value={query}
      oninput={() => (selected = 0)}
      onkeydown={onKeydown}
      type="text"
      placeholder="Buscar aplicacion..."
      autocomplete="off"
      spellcheck="false"
      class="w-full rounded-lg border border-white/10 bg-white/5 py-2 pr-3 pl-9 text-sm text-neutral-100 placeholder-neutral-500 transition outline-none focus:border-sky-400/60 focus:ring-2 focus:ring-sky-400/30"
    />
  </div>

  <div class="no-scrollbar min-h-0 flex-1 overflow-y-auto">
    {#if results.length === 0}
      <div class="flex h-full flex-col items-center justify-center gap-1 text-center">
        {#if !loaded}
          <p class="text-sm text-neutral-400">Buscando aplicaciones...</p>
        {:else}
          <p class="text-sm text-neutral-400">
            {apps.length === 0 ? "Aun no hay aplicaciones disponibles." : "Sin resultados."}
          </p>
          <p class="text-xs text-neutral-600">Agrega accesos desde configuraciones.</p>
        {/if}
      </div>
    {:else}
      <ul class="flex flex-col gap-1">
        {#each results as app, index (app.id)}
          <li
            class="group flex items-center rounded-md pr-1 transition {index === activeIndex
              ? 'bg-sky-500/15'
              : 'hover:bg-white/10'}"
          >
            <button
              type="button"
              onclick={() => open(app)}
              onmouseenter={() => (selected = index)}
              data-active={index === activeIndex}
              class="flex min-w-0 flex-1 items-center gap-2.5 px-3 py-2 text-left text-sm outline-none {index ===
              activeIndex
                ? 'text-white'
                : 'text-neutral-200'}"
            >
              <AppIcon path={app.path} />
              <span class="truncate">{app.name}</span>
            </button>
            <button
              type="button"
              onclick={() => hideApp(app)}
              onmouseenter={() => (selected = index)}
              aria-label="Ocultar {app.name}"
              title="Ocultar del lanzador"
              class="flex h-6 w-6 shrink-0 items-center justify-center rounded-md text-neutral-500 opacity-0 transition group-hover:opacity-100 hover:bg-white/10 hover:text-neutral-200 focus-visible:opacity-100 focus-visible:outline-none"
            >
              <EyeOff class="h-3.5 w-3.5" />
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </div>

  <footer class="flex shrink-0 items-center justify-between gap-3 text-[11px] text-neutral-600">
    {#if errorMsg}
      <span class="truncate text-red-400" title={errorMsg}>{errorMsg}</span>
    {:else}
      <span>Esc para ocultar</span>
    {/if}
    <span class="shrink-0">{apps.length} aplicaciones</span>
  </footer>
</div>
