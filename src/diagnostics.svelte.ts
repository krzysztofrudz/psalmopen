import { getAppInfo, onAppInfoRequested } from "./services/application";

export class Diagnostics {
  info = $state<Awaited<ReturnType<typeof getAppInfo>>>();
  events = $state(0);
  ready = $state(false);
  pending = $state(false);
  error = $state("");
  private disposed = false;
  private unsubscribe?: () => Promise<void>;

  async connect() {
    if (this.ready || this.pending || this.disposed) return;
    this.pending = true;
    this.error = "";
    try {
      const unsubscribe = await onAppInfoRequested(() => {
        if (!this.disposed) this.events++;
      });
      if (this.disposed) return unsubscribe();
      this.unsubscribe = unsubscribe;
      this.ready = true;
    } catch {
      this.error = "Could not listen for desktop events. Try connecting again.";
    } finally {
      this.pending = false;
    }
  }

  async request() {
    if (!this.ready || this.pending || this.disposed) return;
    this.pending = true;
    this.error = "";
    this.info = undefined;
    try {
      this.info = await getAppInfo();
    } catch {
      this.error = "Could not read application information. Try again.";
    } finally {
      this.pending = false;
    }
  }

  dispose() {
    this.disposed = true;
    void this.unsubscribe?.();
    this.unsubscribe = undefined;
  }
}
