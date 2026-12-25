# psalmopen
PsalmOpen is a desktop prototype for worship presentations, focused on manual
live projection and one-screen rehearsal. Whisper-based song
recognition is an optional experiment deferred to the final development phase.

See the [handover](docs/HANDOVER.md) for the implementation and test results,
and [OpenSpec status](openspec/STATUS.md) for verification gaps and deferred work.

## Live projection prototype

With Node.js and [pnpm](https://pnpm.io/installation) installed, run:

```sh
pnpm install --frozen-lockfile
pnpm start
```

Manual projection runs locally without a backend, database, recognition
packages, or model. The built-in deck contains nine demo slides covering songs
and readings. Previewing a slide does not publish it. The session is held in
memory and is lost when the application exits.

### Rehearse on one screen

Select **Virtual Audience Display** under **Audience display** and click
**Start projection**. The operator panel marks the simulation as active. The
separate audience window shows a 1920 × 1080 logical view; resize it to rehearse
at different sizes without stretching the image. Use **Send to live** and
**Black out** as usual. To rehearse automatic captions, use **Start listening**
and **Show live captions on the audience screen** after setting up the optional
recognition demo. Close the audience window or click **Stop projection** to end
the rehearsal while keeping the operator panel and session open.

### Project on a physical display

Connect an external display and select extended desktop mode in the operating
system. In the operator window, select the audience display and choose **Start
projection**. Select a slide from **Slides**, then choose **Send to live**
to publish it. The live controls navigate the deck and black out or restore the
audience display.

When checking on physical hardware, disconnect and reconnect the active display.
The output must not move to the operator display or restart on its own. Select
the display again and choose **Resume projection** to restore the previous live
state. Repeat the check with the output blacked out and with networking disabled.

The demo deck includes excerpts from Jan Kochanowski's [Pieśń XXV](https://literat.ug.edu.pl/jkpiesni/050.htm)
and Franciszek Karpiński's [Pieśń poranna](https://zpe.gov.pl/watek/LP1VC32KGH/15/a/cwiczenia/D5V2A73S2).
[John 15:4–5](https://pl.wikisource.org/wiki/Biblia_Wujka_%281923%29/Ewangelia_wg_%C5%9Bw._Jana_15)
and [Mark 11:22](https://pl.wikisource.org/wiki/Biblia_Wujka_%281923%29/Ewangelia_wg_%C5%9Bw._Marka_11)
use the 1923 edition of Jakub Wujek's translation. These passages are cited in
testimonies on the [Diakonia Świętej Rodziny website](https://diakonia.katowice.pl/);
the demo is not a copy of the community's songbook.

## Verification

Run `pnpm build`, `pnpm test:audience-display`, `pnpm test:recognition`, and
`pnpm test:diagnostics` from the repository root. The Electron tests do not need
a physical projector, real microphone, or Whisper model. Physical projector
verification on macOS and Windows remains open.

The [Whisper demo](demos/song-recognition/) preserves the live captions, song
suggestions, offline replay, and diagnostic tools. Its known limitations and
earlier results are recorded in [the experiment notes](docs/WHISPER.md).

## Project status and license

The Electron prototype is the reference for a planned migration to Tauri 2,
Rust, SQLite, and Svelte 5. Migration work will start in a separate session.
The repository does not yet include a project license. The origin of the demo
texts and links to the recordings used in the experiments are documented separately.
