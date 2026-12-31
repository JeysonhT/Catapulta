import { invoke } from "@tauri-apps/api/core";

export const DEFAULT_SHORTCUT = "Ctrl+Alt+Space";

const STORAGE_KEY = "catapulta.globalShortcut";

const FUNCTION_KEYS = new Set([
  "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12",
]);

export function getStoredShortcut(): string {
  return localStorage.getItem(STORAGE_KEY) || DEFAULT_SHORTCUT;
}

export function storeShortcut(shortcut: string) {
  localStorage.setItem(STORAGE_KEY, shortcut);
}

export function applyShortcut(shortcut: string): Promise<void> {
  return invoke<void>("set_global_shortcut", { shortcut });
}

/**
 * Converts a keyboard event into a Tauri accelerator string, for example
 * "Ctrl+Alt+K". Returns null if the combination is not supported.
 */
export function eventToAccelerator(event: KeyboardEvent): string | null {
  const key = event.key;
  if (["Control", "Alt", "Shift", "Meta", "OS"].includes(key)) return null;

  let mainKey: string | null = null;
  if (key.length === 1 && /[a-zA-Z0-9]/.test(key)) {
    mainKey = key.toUpperCase();
  } else if (key === " ") {
    mainKey = "Space";
  } else if (FUNCTION_KEYS.has(key)) {
    mainKey = key;
  }
  if (!mainKey) return null;

  const parts: string[] = [];
  if (event.ctrlKey) parts.push("Ctrl");
  if (event.altKey) parts.push("Alt");
  if (event.shiftKey) parts.push("Shift");
  if (event.metaKey) parts.push("Super");

  const hasModifier = parts.length > 0;
  // Require a modifier unless it is a function key.
  if (!hasModifier && !FUNCTION_KEYS.has(key)) return null;

  parts.push(mainKey);
  return parts.join("+");
}
