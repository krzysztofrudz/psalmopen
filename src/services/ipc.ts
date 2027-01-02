export { invoke } from "@tauri-apps/api/core";
import { listen, type Event } from "@tauri-apps/api/event";

export async function subscribe<T>(name: string, receive: (event: Event<T>) => void) {
  const unlisten = await listen<T>(name, receive);
  return async () => {
    try {
      await unlisten();
    } catch (error) {
      console.warn("Could not stop listening for desktop events.", error);
    }
  };
}
