# PsalmOpen — przekazanie projektu (2026-12-25)

PsalmOpen to aplikacja do wyświetlania pieśni i czytań podczas nabożeństw.
Założenia prototypu: operator zachowuje kontrolę nad publikacją, podgląd jest
oddzielony od emisji, a przygotowaną prezentację można obsłużyć bez sieci
i bez AI.

**Punkt wyjścia dla nowej sesji:** działający prototyp na Electronie jest
punktem odniesienia dla planowanej migracji do **Tauri 2, Rust, SQLite
i Svelte 5**. Migracja nie została rozpoczęta. Dalszy rozwój rozpoznawania
śpiewu przez Whisper jest odłożony na końcowy etap. Zachowaj eksperyment,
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

## Architektura i mapa kodu

- `src/main.ts` — stan projekcji w procesie głównym, IPC, okna i topologia ekranów.
- `src/preload.ts`, `ui/operator.*`, `ui/audience.*`, `ui/projection.css` —
  most IPC i widoki w HTML, CSS i zwykłym JavaScripcie. Panel i okno
  publiczności mają izolowane konteksty, sandbox i wyłączony dostęp
  do Node.js. Oba rodzaje wyjścia używają tego samego renderera.
- `src/demo-library.json`, `src/slides.ts` — lokalna talia.
- `ui/recognition.js`, `ui/microphone-worklet.js`, `src/recognition*.ts` —
  sygnał mikrofonu przechodzi przez Web Audio i IPC do osobnego procesu
  Electron uruchamiającego Whispera; eksport WAV/JSON obsługuje proces główny.
- `demos/song-recognition/` — osobny pakiet z własnym lockfile, silnik Whisper,
  Transformers.js 4.3.2 i ONNX (CPU, q8), benchmark i replay. `tests/` —
  regresje Electron z kontrolowanym wejściem.

## Uruchomienie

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
`openspec validate --all --strict` — obie zmiany poprawne.

## OpenSpec i znane ograniczenia

W OpenSpec: [`establish-live-projection` 5/7, `establish-virtual-audience-display`
5/5](../openspec/STATUS.md). Pełne próby z projektorami na macOS i Windows
pozostają otwarte. Panel przy braku dodatkowego wyjścia nie wyjaśnia jeszcze
trybu rozszerzonego pulpitu. Wymagania pozostają w aktywnych zmianach.

Nie ma trwałego zapisu sesji, edytora biblioteki, importu VideoPsalm ani
backendu. Jakość napisów z mikrofonu nie jest zweryfikowana do użycia na żywo.
Zatrzymanie aplikacji przed zakończeniem eksportu może zostawić niepełny plik
`capture.partial.wav`. Szczegóły jakości i zaległych prac: [WHISPER.md](WHISPER.md).

## Stan Git i punkt odniesienia

Commit bazowy `6e6e52a` jest na GitHubie na
[`develop`](https://github.com/krzysztofrudz/psalmopen/tree/develop).
Przed aktualizacją dokumentacji lokalna i zdalna gałąź były zgodne po
`git fetch origin` wykonanym przez SSH. `main` / `origin/main` wskazywały
`321cd9a` (`Initial commit`). Commity przekazania i licencji pozostają lokalne
do zatwierdzenia pushu przez właściciela. Następną sesję otwórz na lokalnym
`develop`, aby mieć pełne przekazanie.

Projekt ma angielski [README](../README.md) i [licencję MIT](../LICENSE)
(copyright 2026 Krzysztof Rudź) dla własnego kodu i dokumentacji. Prawa do
zewnętrznych treści, nagrań, modeli i zależności pozostają odrębne.
`.gitignore` wyklucza zależności, kompilację i cache, typowe nagrania,
katalogi diagnostyczne, wagi modeli, pliki baz i SQLite WAL/SHM,
pliki środowiskowe oraz typowe klucze prywatne. Nie przechowuj prywatnych
eksportów WAV/JSON w repozytorium; `.gitignore` nie usuwa już śledzonych plików.

Przegląd historii przed dodaniem licencji objął trzy commity dostępne lokalnie
(w tym ostatnie znane referencje zdalne) i 55 unikalnych wersji plików.
Nie stwierdzono typowych sygnatur sekretów, prywatnych danych w treści plików,
nagrań, wag modeli ani baz. Metadane dwóch commitów mają nazwę i adres
autora wygenerowane lokalnie przez Git, z nazwą hosta w domenie `.local`.
Przed kolejnym pushem właściciel może zdecydować, czy chce używać adresu
GitHub `noreply`; historia nie została przepisana. W talii znaleziono fragmenty
dawnych pieśni i przekładu z wydania z 1923 r. Nie zidentyfikowano współczesnych
chronionych tekstów; nie zweryfikowano niezależnie konkretnego wydania każdej
kolędy. Ponowny odczyt referencji GitHuba zablokował błąd DNS.

## Zalecenia przed migracją

1. Zachować `6e6e52a` jako punkt odniesienia i utrzymać rozdzielenie praw
   do kodu i zewnętrznych materiałów.
2. W osobnej zmianie OpenSpec opisać zachowanie, które musi przetrwać migrację:
   izolację podglądu, jawne publikowanie, wygaszenie i przywrócenie, tryb
   wirtualny oraz reakcję na utratę ekranu. Użyć istniejących scenariuszy
   Electron jako kryteriów regresji.
3. Rozpocząć weryfikację Tauri od okien i topologii ekranów na macOS i Windows.
   Ustalić zakres trwałych danych w SQLite; zachować możliwość ręcznej
   projekcji offline i odłożyć integrację Whispera.
