import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { AppInfo } from "../types/generated/AppInfo";

export function getAppInfo() {
  return invoke<AppInfo>("get_app_info");
}

export function onAppInfoRequested(receive: () => void) {
  return listen<null>("app-info-requested", receive);
}
