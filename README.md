# atari-maria

The Atari 7800's MARIA display processor, as a Rust crate you can use on its
own.

| Crate | Registry |
|---|---|
| [`emu198x-atari-maria`](https://github.com/emu198x/atari-maria/tree/main/crates/emu198x-atari-maria) | [crates.io](https://crates.io/crates/emu198x-atari-maria) |

Part of [Emu198x](https://emu198x.github.io/), a family of cycle-accurate
retro-computing emulators. The Atari 7800 uses it.

## What it models

MARIA works from a zone-based display list. A Display List List points to a
display list for each zone, and each list describes the sprites or tiles to
draw. The crate models it as a standalone chip on its native oscillator clock:

- **DMA:** descriptor and header reads, direct and indirect graphics reads,
  zone start-up and shutdown, cut-off on long lists, "holey" DMA, address
  ownership and the HALT pin.
- **CPU clock:** the divider that gives the CPU its two phases, extended for
  TIA and RIOT accesses.
- **Registers:** the $20-$3F registers and CTRL, delivered on the native clock,
  plus WSYNC.
- **Interrupts:** the display list interrupt and the NMI pin, from a sampled
  interrupt controller.
- **Graphics:** the 160A, 160B and 320A-D modes, line RAM, read and write
  modes, Kangaroo mode, character width, border control and colour kill.
- **Palettes:** NTSC and PAL tables of all 256 colour register values,
  built from a model of the video output.

The crate owns no bus. The machine drives MARIA's input pins, supplies a byte
each time `dma_read_pending()` says one is due, and reads the address, HALT
and NMI pins.

It has an NTSC and a PAL region. It makes no distinction between MARIA
production revisions, and the source records that the revision of the layout
its interrupt circuit comes from is not identified.

## Using it

```rust
use emu198x_atari_maria::{Maria, MariaRegion};

let ram = vec![0u8; 65536];
let mut maria = Maria::new(MariaRegion::Ntsc);
maria.write(0x00, 0x1A); // BACKGRND

// Run for about two frames of native oscillator ticks.
for _ in 0..(263 * 908 * 2) {
    if maria.dma_read_pending() {
        maria.dma_data_in = ram[usize::from(maria.dma_address)];
    }
    maria.tick_dma();
    if maria.take_frame_complete() {
        break;
    }
}

println!(
    "{} x {} pixels",
    maria.framebuffer_width(),
    maria.framebuffer_height()
);
```

The [API documentation](https://docs.rs/emu198x-atari-maria) is on docs.rs.

## How it is checked

Each row is a group of tests in the crate's source files, which read the files
in
[`tests/data/`](https://github.com/emu198x/atari-maria/tree/main/crates/emu198x-atari-maria/tests/data).
Most of the data is a recording of the Atari7800_MiSTer FPGA core at commit
`29aaacb`. One data file names its capture script, in the docs repository. That core is a reimplementation, not
the chip, so these are comparisons with another implementation.

| Area | Checked against |
|---|---|
| DMA schedules (768), cut-off (896), holey DMA (696), restart (576), WSYNC (960), register delivery | Atari7800_MiSTer 29aaacb |
| Display list byte fetch (64 vectors) | Atari7800_MiSTer 29aaacb, its `fetch_tb`, with times translated to the crate's first read |
| Line RAM and raster playback | Atari7800_MiSTer 29aaacb, its `line_ram` |
| CPU clock divider | The GCC1702B page 29 named in the source, and phase traces recorded in the docs repository |
| Interrupts and NMI (300 traces, 32,832 cases) | A replay of a circuit recovered from an archived MARIA layout. The data notes say these are not physical pin captures |
| Palettes | The luminance ladder and hue steps in the GCC1702B specification and the 1984 and 1986 schematics. Hue 1's angle and the colour strength are fitted, not sourced |

No test here compares the crate with a recording from a real 7800.

## Known accuracy bugs

Every Emu198x chip shares one issue tracker, in the
[emulator's repository](https://github.com/emu198x/emu198x/issues?q=is%3Aissue%20is%3Aopen%20label%3Achip%3Aatari-maria),
where this chip's issues carry the `chip:atari-maria` label. This list was
last checked against it on 18 December 2026.

No open issue records a known difference from real hardware. Four open issues
record behaviour that has not been qualified against hardware. They are under
Uncertainties, with closed ones on colour and the NTSC frame.

## Uncertainties

These are places where I don't know that the crate is right.

- **Interrupt timing.** The circuit replay matches, but the layout it comes
  from is of an unidentified production revision. Analogue clock-generator
  non-overlap, and a revision-matched capture of HALT, PCLK and NMI, are
  unmeasured. The specification's "one cycle after HALT" wording does not
  define both digital boundaries. The FPGA uses two CPU cycles and is not the
  oracle chosen.
  ([emu198x#197](https://github.com/emu198x/emu198x/issues/197))
- **DMA timing.** The comparison is against another implementation. No
  timing ROM with expected results from original hardware has been run, and
  the issue says not to call the full DMA model physically cycle-exact until
  one has.
  ([emu198x#196](https://github.com/emu198x/emu198x/issues/196))
- **No independent per-line comparison.** There is no comparator for MARIA's
  output line by line or frame by frame; the directed tests are not an oracle.
  ([emu198x#431](https://github.com/emu198x/emu198x/issues/431))
- **Where the PAL picture sits vertically.** The PAL offset uses an estimate.
  The source says PAL placement is "still a guess": the reference is an NTSC
  document, and MAME's PAL numbers describe a different display list.
  ([emu198x#2533](https://github.com/emu198x/emu198x/issues/2533))
- **Whether production chips count the same NTSC frame.** The crate uses 263
  lines, from the vertical timing sheet of Atari's *TIA-MARIA Gate-Level Logic
  Diagrams* (1984). The 7800 Software Guide says 262. The diagrams describe
  the design, and no production console has been measured.
  ([emu198x#2667](https://github.com/emu198x/emu198x/issues/2667))
- **Colour.** The 16 luminance levels and the equal hue steps come from the
  sources. Where hue 1 sits and how strong the colours are do not: the values
  are where established 7800 palettes put them. The PAL hues are a further
  estimate, NTSC's one step later. Games recoloured for their PAL releases
  mostly match it. The issue is closed pending more evidence.
  ([emu198x#2860](https://github.com/emu198x/emu198x/issues/2860))

## Not modelled

- **The CTRL test modes.** The DMA mode values `00` and `01` are marked "not
  implemented here" in the source.
- **MEN and reset transitions in the clock divider.** `tick_clock` says it does
  not model them.

## Notes

- [MARIA display lists, `CTRL` and the register surface](https://github.com/emu198x/atari-maria/blob/main/notes/maria.md):
  how the crate models the hardware, with the sources behind it.

## Reporting a difference from real hardware

Open an issue on
[emu198x/emu198x](https://github.com/emu198x/emu198x/issues/new/choose),
whether you use this crate on its own or inside the emulator. This
repository takes pull requests but not issues, so that every report is in
one place and nobody has to know which chip is at fault before filing.

The most useful reports name the 7800 model and MARIA revision, include the
display list or register sequence, and say what real hardware does and how
you know: a manual page, a recording, or a test from a suite.

## Contributing

See the [contributing guide](https://github.com/emu198x/.github/blob/main/CONTRIBUTING.md).
A fix should cite the hardware source it follows and come with a test that
fails without it.

## Releases and licence

The crate is versioned on its own and bumps only when it changes; see the
[changelog](https://github.com/emu198x/atari-maria/blob/main/crates/emu198x-atari-maria/CHANGELOG.md). Releases go
through release-plz: merging its release pull request tags the crate and
publishes it.

Licensed GPL-2.0-or-later.
