import { invoke } from "./ipc";
import type { ImportSummary } from "../types/generated/ImportSummary";
import type { ImportPreview } from "../types/generated/ImportPreview";
import type { IncomingSong } from "../types/generated/IncomingSong";
import type { SongInspection } from "../types/generated/SongInspection";
import type { SongSearchPage } from "../types/generated/SongSearchPage";
import type { SongMatch } from "../types/generated/SongMatch";

export const songText = (id: string) => invoke<string>("song_text", { id });
export const searchSongs = (query: string, offset = 0, reviewOnly = false) =>
  invoke<SongSearchPage>("search_songs", { query, offset, reviewOnly });
export const importSongbook = (source: string | null) =>
  invoke<ImportPreview>("import_songbook", { source });
export const pendingSongbook = () => invoke<ImportPreview | null>("pending_songbook");
export const importDetails = (token: string, offset: number) =>
  invoke<ImportPreview>("import_details", { token, offset });
export const inspectImportSong = (token: string, index: number) =>
  invoke<IncomingSong>("inspect_import_song", { token, index });
export const finishSongbook = (token: string, keepReview: boolean | null) =>
  invoke<ImportSummary | null>("finish_songbook", { token, keepReview });
export const inspectSong = (id: string) => invoke<SongInspection>("inspect_song", { id });
export const exportSong = (id: string) => invoke<boolean>("export_song", { id });
export const retryLibrary = () => invoke<void>("retry_library");
export const rebuildLibraryIndex = () => invoke<void>("rebuild_library_index");
export const backupLibrary = () => invoke<boolean>("backup_library");
export const copyReviewSong = (id: string, title: string, order: number[]) =>
  invoke<SongMatch>("copy_review_song", { id, title, order });
export const saveSong = (title: string, lyrics: string, splitOnBlankLines: boolean) =>
  invoke<SongMatch>("save_song", { title, lyrics, splitOnBlankLines });
export const prepareSong = (id: string, revision: string, choice: string) =>
  invoke<SongMatch>("prepare_song", { id, revision, choice });
