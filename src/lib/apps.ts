import { invoke } from "@tauri-apps/api/core";

export type AppEntry = {
  id: string;
  name: string;
  path: string;
};

const STORAGE_KEY = "catapulta.apps";

export function getStoredApps(): AppEntry[] {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return [];
    const parsed: unknown = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    return parsed.filter(
      (item): item is AppEntry =>
        !!item &&
        typeof item.id === "string" &&
        typeof item.name === "string" &&
        typeof item.path === "string",
    );
  } catch {
    return [];
  }
}

export function storeApps(apps: AppEntry[]) {
  localStorage.setItem(STORAGE_KEY, JSON.stringify(apps));
}

/** Builds a display name from a full path, for example "C:\Apps\Nota.exe" -> "Nota". */
export function nameFromPath(path: string): string {
  const file = path.split(/[\\/]/).pop() || path;
  return file.replace(/\.[^.]+$/, "") || file;
}

export function launchApp(path: string): Promise<void> {
  return invoke<void>("launch_app", { path });
}

export type HiddenApp = {
  name: string;
  path: string;
};

const HIDDEN_STORAGE_KEY = "catapulta.hiddenApps";

export function getHiddenApps(): HiddenApp[] {
  try {
    const raw = localStorage.getItem(HIDDEN_STORAGE_KEY);
    if (!raw) return [];
    const parsed: unknown = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    return parsed.filter(
      (item): item is HiddenApp =>
        !!item && typeof item.name === "string" && typeof item.path === "string",
    );
  } catch {
    return [];
  }
}

export function storeHiddenApps(apps: HiddenApp[]) {
  localStorage.setItem(HIDDEN_STORAGE_KEY, JSON.stringify(apps));
}

export type ScannedApp = {
  name: string;
  path: string;
};

export function scanStartMenu(includeStore: boolean, refresh = false): Promise<ScannedApp[]> {
  return invoke<ScannedApp[]>("scan_start_menu", { includeStore, refresh });
}

const STORE_APPS_STORAGE_KEY = "catapulta.storeApps";

/** Store (MSIX) apps are shown by default; the user can turn them off in settings. */
export function getStoreAppsEnabled(): boolean {
  return localStorage.getItem(STORE_APPS_STORAGE_KEY) !== "false";
}

export function storeStoreAppsEnabled(enabled: boolean) {
  localStorage.setItem(STORE_APPS_STORAGE_KEY, enabled ? "true" : "false");
}
