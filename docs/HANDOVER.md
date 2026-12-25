# PsalmOpen — przekazanie projektu (2026-12-25)

**Punkt wyjścia dla nowej sesji:** działający prototyp ręcznej projekcji
na Electronie. Duża zmiana stosu technologicznego będzie przedmiotem osobnej
sesji; nowego stosu jeszcze nie ustalono. Dalszy rozwój rozpoznawania śpiewu przez
Whisper jest odłożony na końcowy etap. Zachowaj istniejący eksperyment,
diagnostykę i testy jako materiał odniesienia.

## Co działa

- **Panel operatora i sesja:** lokalna talia dziewięciu slajdów (pieśni i czytania),
  wybór niezależnego podglądu, jawna publikacja, poprzedni/następny slajd
  oraz monitor aktualnej emisji. Wygaszenie zasłania wyjście; przywrócenie
  pokazuje bieżącą treść. Ręczne sterowanie działa bez sieci, bazy i AI.
- **Wyjście fizyczne:** jedno aktywne wyjście w osobnym, bezramkowym oknie
  na wskazanym niezależnym ekranie. Po utracie ekranu aplikacja kończy emisję,
  zachowuje slajd i stan wygaszenia oraz wymaga jawnego wznowienia. Nie przenosi
  obrazu samoczynnie na ekran operatora ani do symulacji.
- **Virtual Audience Display:** jawnie uruchamiane, niezależnie zamykane okno
  na jednym ekranie. Wspólny renderer mieści płótno 1920 × 1080 z czarnymi
  marginesami; informacja o symulacji jest tylko w panelu. Zamknięcie okna
  nie resetuje sesji.
- **Eksperyment Whisper:** mikrofon i miernik, polska transkrypcja robocza
  i końcowa, dopasowanie tytułu z wbudowanej biblioteki i jawny podgląd
  sugerowanego utworu. Napisy są opcjonalne, korzystają z obu wyjść i podlegają
  wygaszeniu. Ręczna publikacja lub nawigacja przejmuje sterowanie.
- **Diagnostyka i narzędzia demo:** lokalny, opcjonalny zapis Float32 WAV oraz
  raportu z ustawieniami wejścia i trzema etapami tekstu; odtworzenie tych samych
  próbek z lokalnego modelu. Pozostawiono również terminalową transkrypcję WAV
  i eksploracyjny benchmark. Zobacz [wyniki Whispera](WHISPER.md).

Nie ma trwałego zapisu sesji, edytora biblioteki, importu VideoPsalm ani
backendu. Jakość napisów z mikrofonu nie jest zweryfikowana do użycia na żywo.

## Mapa kodu i uruchomienie

- `src/main.ts` — stan projekcji w procesie głównym, IPC, okna i topologia ekranów.
- `src/preload.ts`, `ui/operator.*`, `ui/audience.*`, `ui/projection.css` —
  most IPC, panel i jeden renderer publiczności dla obu wyjść.
- `src/demo-library.json`, `src/slides.ts` — lokalna talia.
- `ui/recognition.js`, `ui/microphone-worklet.js`, `src/recognition*.ts` —
  przechwytywanie, buforowanie, scalanie tekstu, proces roboczy i zapis diagnostyczny.
- `demos/song-recognition/` — osobny pakiet z własnym lockfile, silnik Whisper,
  benchmark i replay. `tests/` — regresje Electron z kontrolowanym wejściem.

Na obecnym stosie (Electron 45.6.1, TypeScript 5.9.3, pnpm 10.33.0), z katalogu
głównego: `pnpm install --frozen-lockfile`, następnie `pnpm start`. Na jednym
ekranie: **Audience display → Virtual Audience Display → Start projection**.
Zależności pakietu demo są potrzebne tylko do uruchomienia eksperymentu;
manualna projekcja ich nie wymaga.

## Stan weryfikacji

25 grudnia 2026 r., macOS 26.6.2 arm64, Node 26.14.0, pnpm 10.33.0:

- `pnpm build` — OK.
- `pnpm test:audience-display` — 4 sprawdzenia OK: okno niezależne, szerokie
  i wysokie proporcje, sterowanie i napisy, symulowane odłączenie i ręczne
  wznowienie. W tym przebiegu układ jednoekranowy był symulowany.
- `pnpm test:recognition` — 6 sprawdzeń OK. Komunikat
  `Simulated recognition failure` pochodzi z oczekiwanej próby obsługi awarii.
- `pnpm test:diagnostics` — OK: zapis opcjonalny, zgodność próbek, końcówka
  po zatrzymaniu i zapis etapów tekstu.

Testy regresji nie pobierają modelu i nie mierzą dokładności rozpoznawania.
W OpenSpec: [`establish-live-projection` 5/7, `establish-virtual-audience-display`
5/5](../openspec/STATUS.md). Próby projektorów na macOS i Windows pozostają
otwarte. Obecne wymagania projekcji i ich weryfikacja są punktem odniesienia
dla osobnej sesji migracyjnej.

## Stan Git i punkt odniesienia

Lokalna gałąź `develop` zawiera commit bazowy prototypu: kod, eksperyment, testy,
oba lockfile, konfigurację i dokumentację wraz z OpenSpec. Powstała z `main`,
który na moment przekazania wskazywał ten sam `321cd9a` (`Initial commit`)
co `origin/main`. Gałąź `develop` nie została wypchnięta. Otwórz następną sesję
w tym repozytorium na `develop`; świeży klon z GitHuba jeszcze nie ma prototypu.

`node_modules/`, `dist/`, `.cache/`, modele, nagrania i prywatne raporty nie
są częścią commita bazowego. Eksporty WAV/JSON przechowuj poza repozytorium.
Zachowaj ten commit jako punkt odniesienia do migracji i użyj zachowania
projekcji opisanego w OpenSpec do ustalenia jej kryteriów w osobnej sesji.
