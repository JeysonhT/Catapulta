import { invoke } from "@tauri-apps/api/core";

const cache = new Map<string, string | null>();

/** Returns the app icon as a PNG data URL, or null if it has no icon. */
export async function getAppIcon(path: string): Promise<string | null> {
  const key = path.toLowerCase();
  if (cache.has(key)) return cache.get(key) ?? null;

  try {
    const icon = await invoke<string | null>("get_app_icon", { path });
    cache.set(key, icon ?? null);
    return icon ?? null;
  } catch {
    cache.set(key, null);
    return null;
  }
}
