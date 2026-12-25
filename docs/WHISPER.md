# Whisper — wyniki eksperymentów i odłożone prace

**Status:** dalsze prace nad rozpoznawaniem śpiewu są odłożone na końcowy etap
rozwoju. Zachowano działający eksperyment i narzędzia diagnostyczne.
Punktem odniesienia jest commit `6e6e52a` na `develop`. W ramach przekazania
powtórzono regresje Electron; nie uruchamiano ponownie benchmarku ani
nie pobierano modeli. Wyniki dotyczące jakości poniżej pochodzą z wcześniejszych prób.

## Obecna implementacja

AudioWorklet przekazuje mono Float32 w porcjach po 4096 próbek (256 ms
przy 16 kHz). Chromium dostosowuje sygnał mikrofonu do częstotliwości
`AudioContext`; aplikacja domyślnie żąda wyłączenia `echoCancellation`,
`noiseSuppression` i `autoGainControl`. Model domyślny to wielojęzyczny
`onnx-community/whisper-small` (CPU, q8) przez Transformers.js 4.3.2,
z `language: "polish"`, `task: "transcribe"`, dekodowaniem zachłannym i limitem
64 nowych tokenów. Tablica audio trafia do modelu bez konwersji do PCM16.

W każdym 15-sekundowym bloku dekodowane są narastające prefiksy co 3 sekundy.
Kolejne bloki nie mają zakładki ani znaczników czasu. Aplikacja porównuje
wspólny początek kolejnych wersji roboczych i dopisuje zaakceptowane wyniki
końcowe jako osobne wiersze. Worker pomija okna z RMS poniżej 0,0015
(ok. −56,5 dBFS), odrzuca zbyt mało zróżnicowane i silnie zapętlone wyniki,
a dopasowanie tytułu opiera na parach słów z lokalnej biblioteki.

## Wyniki

- **Poprzedni benchmark eksploracyjny, Apple M4:** Whisper Small zasugerował
  *Wśród nocnej ciszy* po 18 s materiału oraz *Dzisiaj w Betlejem* po 24 s
  (ok. 1 s obliczeń na okno). Brak sugestii dla *Bóg się rodzi* oraz dla
  utworu spoza biblioteki, podkładu instrumentalnego i ciszy. Whisper Base
  zasugerował tylko *Wśród nocnej ciszy* po 18 s. Te same próbki posłużyły do
  dostrojenia i oceny dopasowania, więc wynik nie mierzy jakości na nowym materiale.
- **Próby użytkownika:** błędne słowa, powtórzenia i błędne łączenie fragmentów
  zarówno w śpiewie, jak i w zwykłej polskiej mowie. Brak ręcznej transkrypcji
  referencyjnej i pomiaru dokładności słów.
- **Zapis z ręcznej próby:** 102,448 s, mono Float32 16 kHz, wejście 48 kHz,
  wszystkie trzy opcje obróbki mikrofonu faktycznie wyłączone. RMS −54,6 dBFS,
  szczyt −33,3 dBFS, brak obcięcia sygnału i wartości nieliczbowych lub
  nieskończonych. W 35
  oknach skrypt zweryfikował zgodność próbek; 5 pominięto jako zbyt ciche,
  a wszystkie 30 dekodowanych dało identyczny surowy tekst po odtworzeniu.
  Surowy wynik pierwszych 15 s zawierał 16 powtórzeń „W tym roku”.
  Filtr usunął 17 niepustych wyników z wszystkich przetworzonych okien.
  Końcowy tekst skleił dwa wyniki z siedmiu odcinków końcowych; w tej próbie
  scalanie nie wytworzyło pętli, lecz zgubiło informację o przerwach.
- **Kontrola zapisu:** w oddzielnej próbie 18 s z wcześniej zapisanych próbek
  system rozpoznał plik jako WAV mono Float32 16 kHz, a ponowne dekodowanie
  dało identyczny surowy tekst. Regresje Electron pokrywają zapis dokładnych
  próbek i zachowanie aplikacji, nie jakość modelu.

Powtórzenia w zbadanym zapisie powstały w modelu. Selekcja i scalanie zmieniły
to, co operator ostatecznie zobaczył. Zgodność replayu wyklucza różnicę między
zapisanymi i przekazanymi próbkami; nie potwierdza czytelności sygnału ani tego,
że resampling, poziom wejścia lub akustyka nie wpłynęły na rozpoznawanie.

## Odtworzenie po wznowieniu prac

Opcja **Save diagnostic audio** zapisuje jedną sesję w wybranym folderze:
`capture.wav` zawiera sygnał po resamplingu, bez normalizacji, a `report.json`
ustawienia, poziomy, granice okien i tekst surowy, filtrowany oraz scalony.
Skrypt `demos/song-recognition/replay-diagnostics.mjs` przyjmuje rzeczywistą
ścieżkę do katalogu zapisu. Używa wyłącznie wcześniej zapisanego modelu
(w razie niestandardowej lokalizacji wymaga tego samego `PSALMOPEN_AI_CACHE`)
i sprawdza sumy kontrolne każdej porcji. Szczegóły w
[README eksperymentu](../demos/song-recognition/README.md). Prywatny zapis z
ręcznej próby nie jest częścią repozytorium.

## Zadania odłożone

- [ ] **Odłożone:** sprawdzić wybrane wejście i czytelność nagrania; porównać
  krótkie próbki polskiej mowy i śpiewu z tekstem referencyjnym przy tym samym
  modelu, poziomie i granicach okien.
- [ ] **Odłożone:** rozdzielić detekcję aktywności głosu od progu głośności
  oraz ocenić filtr zapętleń na krótkich poprawnych wypowiedziach i powtarzanych
  refrenach.
- [ ] **Odłożone:** sprawdzić, czy krótka zakładka i scalanie według znaczników
  czasu poprawią ciągłość bez duplikatów. Osobno ocenić limit tokenów i koszt
  zmian dekodowania, jeśli problem utrzyma się na czytelnym wejściu.
- [ ] **Odłożone:** zweryfikować jakość napisów i sugestii na niezależnych
  nagraniach, zanim eksperyment zostanie uznany za gotowy do pracy na żywo.
