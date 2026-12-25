import { invoke } from "@tauri-apps/api/core";
import { errorMessage } from "$lib/errors";

type SourceOptions<T> = {
  receive?: (data: T, previous: T | null) => void;
  partialMessage?: (data: T) => string;
  /**
   * What to show when an answer meets older data: the answer itself when it
   * is whole, otherwise what the two make together, or the older data when
   * the answer adds nothing. Needed wherever `partialMessage` is, so a page
   * that failed never takes away what was known.
   */
  merge?: (data: T, older: T) => T;
};

/** One Tauri command's data, with loading, error and last-success state. */
export class DashboardSource<T> {
  /** Always replaced whole: a change inside it would not reach the screen. */
  data = $state.raw<T | null>(null);
  loading = $state(false);
  error = $state("");
  /** When all of the data was last read, or null when it never was whole.
   *  Filled in from older data it keeps the older time, so it never passes
   *  for up to date. */
  updatedAt = $state<number | null>(null);
  /** True while showing an encrypted snapshot before a live fetch arrives. */
  cached = $state(false);
  /** When a read last started, whether or not it worked. */
  triedAt: number | null = null;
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
    this.triedAt = Date.now();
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
      const older = this.data;
      const shown =
        older === null ? data : (this.options?.merge?.(data, older) ?? data);
      const partial = this.options?.partialMessage?.(data);
      if (partial) {
        this.error = partial;
        if (shown === older) return data;
      } else this.options?.receive?.(data, older);
      this.data = shown;
      this.cached = false;
      if (shown === data) this.updatedAt = partial ? null : Date.now();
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
  hydrate(data: T, readAt: number) {
    if (this.data !== null) return;
    this.options?.receive?.(data, null);
    this.data = data;
    this.updatedAt = readAt;
    this.cached = true;
  }

  clear() {
    this.invalidate();
    this.data = null;
    this.error = "";
    this.updatedAt = null;
    this.cached = false;
    this.triedAt = null;
  }
}
