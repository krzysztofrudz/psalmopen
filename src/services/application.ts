import { invoke, subscribe } from "./ipc";
import type { AppInfo } from "../types/generated/AppInfo";

export function getAppInfo() {
  return invoke<AppInfo>("get_app_info");
}

export async function onAppInfoRequested(receive: () => void) {
  return subscribe<null>("app-info-requested", receive);
}
