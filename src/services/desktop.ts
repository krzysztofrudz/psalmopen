import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { AppInfo } from "../types/generated/AppInfo";

export function getAppInfo() {
  return invoke<AppInfo>("get_app_info");
}

export async function onAppInfoRequested(receive: () => void) {
  const unlisten = await listen<null>("app-info-requested", receive);
  return async () => {
    try {
      await unlisten();
    } catch (error) {
      console.warn("Could not stop listening for desktop events.", error);
    }
  };
}
