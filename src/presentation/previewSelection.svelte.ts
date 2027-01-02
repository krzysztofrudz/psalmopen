import { loadOperator, selectPreview, type LoadedOperator, type LoadedPreview } from "../services/presentation";
import type { PreviewTarget } from "../types/generated/PreviewTarget";
import type { Messages } from "./locale";

export class PreviewSelection {
  loading = $state(false);
  retryNeeded = $state(false);
  problem = $state<keyof Messages>();
  get partRestriction(): keyof Messages | undefined {
    if (this.retryNeeded) return "previewRetry";
    if (this.loading && this.problem) return "previewLoading";
  }
  private request = 0;
  private disposed = false;

  constructor(
    private apply: (preview: LoadedPreview) => boolean,
    private update: (data: LoadedOperator) => void,
    private diagnostic: (error: unknown) => keyof Messages | undefined,
  ) {}

  dispose() {
    this.disposed = true;
  }

  async open(target: PreviewTarget, reveal?: (current: () => boolean) => Promise<void>) {
    if (this.disposed) return;
    if (this.partRestriction && (target.kind === "libraryPart" || target.kind === "reviewPart")) return;
    const request = ++this.request;
    const current = () => !this.disposed && request === this.request;
    this.loading = true;
    this.retryNeeded = false;
    this.problem = undefined;
    try {
      const state = await selectPreview(target, current);
      if (!current()) return;
      if (!state) throw new Error("Preview unavailable");
      if (this.apply(state)) await reveal?.(current);
    } catch (error) {
      if (!current()) return;
      this.problem = this.diagnostic(error) ?? "actionError";
      await this.reconcile(current);
    } finally {
      if (current()) this.loading = false;
    }
  }

  private async reconcile(current: () => boolean) {
    // An earlier bootstrap may predate the rejected selection.
    try {
      const data = await loadOperator(current);
      if (current()) this.update(data);
    } catch {
      if (current()) this.retryNeeded = true;
    }
  }

  async retry() {
    if (this.disposed || !this.retryNeeded || this.loading) return;
    const request = ++this.request;
    const current = () => !this.disposed && request === this.request;
    this.loading = true;
    this.retryNeeded = false;
    await this.reconcile(current);
    if (current()) this.loading = false;
  }
}
