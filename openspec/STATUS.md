# Status wdrożenia — 2026-12-25

## Aktywne zmiany

- [`establish-live-projection`](changes/establish-live-projection/tasks.md):
  **5/7**. Ręczna projekcja jest zaimplementowana. Testy Electron symulują
  odłączenie i ręczne wznowienie. Wcześniejsza próba na Apple M4 / macOS 26.6.2
  z monitorem CX271 potwierdziła pełny obraz, podgląd, publikację, sterowanie bez
  sieci i wygaszenie z przywróceniem. Pełne próby z fizycznymi projektorami na
  macOS i Windows, w tym odpięcie kabla i warianty konfiguracji ekranów, są otwarte.
- [`establish-virtual-audience-display`](changes/establish-virtual-audience-display/tasks.md):
  **5/5**. Wdrożono wybór symulacji, niezależne zamykanie okna, dopasowanie
  1920 × 1080 i wspólne sterowanie. Zachowanie potwierdzono wcześniej na Macu
  z jednym fizycznym ekranem; ostatni test odtworzył układ jednoekranowy
  programowo. Zmiana pozostaje aktywna i nie została zarchiwizowana.

## Archived changes

- [`establish-tauri-desktop-foundation`](changes/archive/2026-12-25-establish-tauri-desktop-foundation/tasks.md):
  **28/28**. The [desktop runtime specification](specs/desktop-runtime/spec.md)
  is now consolidated. The two projection changes remain active.

## Weryfikacja zgodności

- Przegląd prototypu `6e6e52a`: build i trzy zestawy regresji Electron
  przeszły; `openspec validate --all --strict` potwierdził obie zmiany.
  Szczegóły w [przekazaniu projektu](../docs/HANDOVER.md#stan-weryfikacji).
- Scenariusz „No independent external display” w `live-projection` wymaga
  informacji o trybie rozszerzonego pulpitu. Aktualny panel wyświetla ogólną
  prośbę o wybór wyjścia. Nie oferuje niekwalifikującego się ekranu fizycznego;
  **Virtual Audience Display** pozostaje dostępny jako jawnie wybrany cel.
  Wymaganie dotyczące komunikatu pozostaje do rozstrzygnięcia.
- Ukończenie prób wirtualnych, w tym podania przykładowych napisów do renderera,
  nie potwierdza jakości rozpoznawania ani pracy na fizycznym projektorze.

## Odłożone — Whisper

Rozwój rozpoznawania śpiewu przez Whisper wróci na końcowym etapie projektu.
Eksperyment mikrofonowy, sugestie, napisy i diagnostyka pozostają w repozytorium.
Nie ma aktywnej zmiany OpenSpec dla jakości rozpoznawania; [odłożone zadania
i wyniki](../docs/WHISPER.md#zadania-odłożone) nie wchodzą do liczników dwóch
zmian projekcji. Migracja do Tauri 2, Rust, SQLite i Svelte 5 będzie
przedmiotem osobnej sesji i nie jest częścią tych zmian.
