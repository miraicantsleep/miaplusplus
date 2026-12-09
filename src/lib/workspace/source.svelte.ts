import { invoke } from "@tauri-apps/api/core";
import { errorMessage } from "$lib/errors";

type SourceOptions<T> = {
  receive?: (data: T, previous: T | null) => void;
  partialMessage?: (data: T) => string;
};

/** One Tauri command's data, with loading, error and last-success state. */
export class DashboardSource<T> {
  data = $state<T | null>(null);
  loading = $state(false);
  error = $state("");
  updatedAt = $state<number | null>(null);
  /** True while showing an encrypted snapshot before a live fetch arrives. */
  cached = $state(false);
  #revision = 0;
  #pending: Promise<T | undefined> | undefined;
  #requested = false;

  constructor(
    private command: string,
    private service: string,
    private options?: SourceOptions<T>,
  ) {}

  get requested() {
    return this.#requested;
  }

  ensure(args?: Record<string, unknown>) {
    return this.#requested ? this.#pending : this.load(args);
  }

  load(args?: Record<string, unknown>) {
    if (this.#pending) return this.#pending;
    this.#requested = true;
    this.loading = true;
    this.error = "";
    const pending = this.#read(this.#revision, args).finally(() => {
      if (this.#pending === pending) {
        this.#pending = undefined;
        this.loading = false;
      }
    });
    this.#pending = pending;
    return pending;
  }

  async #read(revision: number, args?: Record<string, unknown>) {
    try {
      const data = await invoke<T>(this.command, args);
      if (revision !== this.#revision) return;
      const partial = this.options?.partialMessage?.(data);
      if (partial) {
        this.error = partial;
        if (this.updatedAt === null) this.data = data;
        return data;
      }
      this.options?.receive?.(data, this.data);
      this.data = data;
      this.updatedAt = Date.now();
      this.cached = false;
      return data;
    } catch (error) {
      if (revision === this.#revision) {
        this.error = errorMessage(
          error,
          `Could not refresh ${this.service}. Please try again.`,
        );
      }
    }
  }

  invalidate() {
    this.#revision++;
    this.#pending = undefined;
    this.#requested = false;
    this.loading = false;
  }

  /**
   * Populate from a saved snapshot only if no live data has arrived yet.
   * Does not mark the source as requested, so background live fetches still run.
   */
  hydrate(data: T, savedAt: number) {
    if (this.data !== null) return;
    this.options?.receive?.(data, null);
    this.data = data;
    this.updatedAt = savedAt;
    this.cached = true;
  }

  clear() {
    this.invalidate();
    this.data = null;
    this.error = "";
    this.updatedAt = null;
    this.cached = false;
  }
}
