import type { LiveOrigin } from "../types/generated/LiveOrigin";
import type { PlaybackIdentity } from "../types/generated/PlaybackIdentity";

export function currentLibraryPart(
  visible: PlaybackIdentity | null | undefined,
  live: Extract<LiveOrigin, {kind: "library"}> | undefined,
): number | undefined {
  if (!visible || !live) return undefined;
  const { identity } = live;
  // Within an identical, immutable performance the displayed index addresses
  // exactly one (order position, within-section slide index) pair.
  if (visible.songId === identity.songId && visible.revision === identity.revision
    && visible.arrangement === identity.arrangement) return live.index;
}
