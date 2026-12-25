/** What a source hands over to be saved. */
type Saved = { data: unknown; updatedAt: number | null };

/** The encrypted snapshot as Rust returns it; `data` is ours to shape. */
export type Snapshot = { savedAt: number; data: Record<string, unknown> };

/**
 * Where the read times sit among the saved sources. Sources are saved under
 * their field names in the store, which can never contain an "@". Versions
 * that do not know this entry skip it.
 */
const timesKey = "@readAt";

/**
 * The sources that have data, with the time each was last read whole. One
 * snapshot holds them all, and many are only carried over from the last one,
 * so the time of saving says nothing about how old they are. `null` when no
 * source has data.
 */
export function packSnapshot(
  sources: Readonly<Record<string, Saved>>,
): Record<string, unknown> | null {
  const data: Record<string, unknown> = {};
  const times: Record<string, number> = {};
  for (const [name, source] of Object.entries(sources)) {
    if (source.data === null) continue;
    data[name] = source.data;
    if (source.updatedAt !== null) times[name] = source.updatedAt;
  }
  return Object.keys(data).length ? { ...data, [timesKey]: times } : null;
}

/**
 * The saved data of each of these sources, with when it was read. Snapshots
 * from before times were kept, and sources that had only an incomplete
 * answer, count from when the snapshot was saved.
 */
export function unpackSnapshot(
  { savedAt, data }: Snapshot,
  names: readonly string[],
): { name: string; data: unknown; readAt: number }[] {
  const times = data[timesKey];
  return names
    .filter((name) => data[name] !== undefined && data[name] !== null)
    .map((name) => {
      const time = (times as Record<string, unknown> | undefined)?.[name];
      return {
        name,
        data: data[name],
        readAt: Number.isFinite(time) ? (time as number) : savedAt,
      };
    });
}
