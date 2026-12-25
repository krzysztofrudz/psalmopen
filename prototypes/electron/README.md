# PsalmOpen Electron reference

PsalmOpen is an open-source desktop application for presenting worship songs and
readings. The current Electron prototype lets an operator preview slides and
control what the audience sees, even without an internet connection.

## What works today

- Preview a slide without changing the live output, then publish it explicitly.
- Navigate the live deck, black out the audience view, and restore it.
- Present on an external display or rehearse on one screen with a resizable
  16:9 virtual audience window.
- Resume projection explicitly after an external display is disconnected.

The prototype includes a small Polish demo deck. Manual projection does not
require a backend, database, or AI model. The presentation session is held in
memory and is lost when the application exits.

## Getting started

Install Node.js 22.12 or later and [pnpm](https://pnpm.io/installation) 10.33.0, then run these
commands from the repository root:

```sh
cd prototypes/electron
pnpm install --frozen-lockfile
pnpm start
```

**Rehearse on one screen:** Select **Virtual Audience Display** under
**Audience display**, then click **Start projection**. The separate audience
window fits a 1920 × 1080 logical canvas without stretching it. Resize or close
it independently of the operator panel.

**Present on an external display:** Connect the display in extended desktop
mode, select it under **Audience display**, then click **Start projection**.
Choose a slide under **Slides** and click **Send to live**. If the display is
disconnected, select an available target and choose **Resume projection** when
ready. The app preserves the live slide and blackout state.

## Development and testing

Run these commands sequentially in `prototypes/electron` so that first
launch can finish extracting Electron before another process starts.

```sh
pnpm build
pnpm test:audience-display
pnpm test:recognition
pnpm test:diagnostics
```

The automated Electron tests do not require a physical projector, a real
microphone, or a Whisper model. Full physical-projector verification on macOS
and Windows is still open; see [OpenSpec status](../../openspec/STATUS.md).

The optional [Whisper experiment](../../demos/song-recognition/) includes song
suggestions, opt-in live captions, and offline diagnostic replay. Recognition
quality is not verified for live use, and further work is deferred to the
final development phase. See the [experiment notes](../../docs/WHISPER.md) for the
results and limitations.

For the original layout, check out `v0.1.0-prototype` (`a01badb`) in a
separate clone and run the same pnpm commands at its root. The historical
[project handover](../../docs/HANDOVER.md) uses the original paths.

## License and third-party material

PsalmOpen's original source code and project documentation are licensed under
the [MIT License](../../LICENSE), copyright © 2026 Krzysztof Rudź.

Third-party materials are not relicensed under PsalmOpen's MIT License.
Dependencies, AI models, external recordings, and any texts from other sources
remain subject to their own rights and terms. The repository does not bundle
the benchmark recordings or model weights. See the
[recognition demo credits](../../demos/song-recognition/README.md) for recording
sources and file-specific license information.

The demo deck contains excerpts from Jan Kochanowski's
[Pieśń XXV](https://literat.ug.edu.pl/jkpiesni/050.htm), Franciszek Karpiński's
[Pieśń poranna](https://zpe.gov.pl/watek/LP1VC32KGH/15/a/cwiczenia/D5V2A73S2)
and *Bóg się rodzi*, and the traditional Polish carols *Wśród nocnej ciszy*
and *Dzisiaj w Betlejem*. The readings
([John 15:4–5](https://pl.wikisource.org/wiki/Biblia_Wujka_%281923%29/Ewangelia_wg_%C5%9Bw._Jana_15)
and [Mark 11:22](https://pl.wikisource.org/wiki/Biblia_Wujka_%281923%29/Ewangelia_wg_%C5%9Bw._Marka_11))
use the 1923 edition of Jakub Wujek's translation. The readings are cited in
testimonies on the [Diakonia Świętej Rodziny website](https://diakonia.katowice.pl/);
the demo is not a copy of the community's songbook.
