export function isNewer(next: { revision: string }, current?: { revision: string }) {
  return !current || BigInt(next.revision) > BigInt(current.revision);
}
