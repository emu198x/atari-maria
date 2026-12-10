# Atari MARIA display processor

Last checked against the code on 10 December 2026.

MARIA is the Atari 7800's video processor. This page distils the
`atari-maria` crate against Atari's *7800 Software Guide*; it describes what
Emu198x implements, not everything the hardware can do.

Primary provenance: Atari, *7800 Software Guide* (an undated developer guide,
21 pages), and the project's reference notes on the 7800 (unpublished), which
draw their hardware facts from that guide.

## A time-limited object system

MARIA has no player/missile or fixed-sprite layer. For each raster it follows a
Display List List (DLL), then a Display List (DL), and uses DMA to compose Line
RAM from horizontally positioned graphics pieces. Later pieces overwrite
earlier ones. The hardware therefore limits objects by the time available to
load one scanline, not by a fixed object count.

The real chip double-buffers Line RAM and builds a line one raster before it is
shown. Emu198x does the same: it keeps two 160-cell buffers, one being built
and one being played back. Each cell holds a palette and colour selector, not a
finished colour. Playback resolves the selectors through the palette registers
and the NTSC or PAL colour table into an ARGB32 framebuffer.

## Display structures

A three-byte DLL entry contains the DLI flag, two holey-DMA flags, a four-bit
`OFFSET`, and the display-list address. `OFFSET + 1` is the zone height, and
the offset also selects successive graphics pages down the zone.

Within the display list:

- A four-byte header supplies graphics address, palette/width, and horizontal
  position. A second byte with bits 7 and 5 ignored and every other bit zero
  terminates the list.
- A five-byte extended header can select indirect addressing and a per-entry
  160/320 write mode.
- Direct mode reads sequential graphics bytes with the zone's page offset.
- Indirect mode reads character numbers and combines them with `CHBASE` and the
  zone offset. `CW` optionally fetches a second graphics byte per character.
- Holey DMA makes reads from selected address windows transparent.

## `CTRL` (`$3C`)

| Bits | Name | Current meaning |
|---|---|---|
| 7 | CK | Colour kill: retain luminance and force hue zero. |
| 6–5 | DM | DMA mode; `10` enables display DMA. Every other value, including the test modes `00` and `01`, leaves it off. |
| 4 | CW | Fetch two graphics bytes per indirect character. |
| 3 | BC | Border control: the horizontal border takes the background colour when set, colour zero when clear. |
| 2 | Kangaroo | Zero pixels are written as opaque background-colour pixels instead of being transparent. |
| 1–0 | RM | Read mode, selecting how a stored cell is played back (160A and 160B, 320A to 320D). |

This mapping fixed the 7800's black-screen failure. The old model treated bit
7 as DMA enable and bit 6 as colour kill. Games setting `DM=10` therefore got
no display-list walk and no DLI; their NMI-driven wait counters never advanced.

## Graphics modes

Write mode controls how a stored cell is built. Read mode controls how it is
played back. Palette RAM is sampled at playback.

- **160A** — four 2-bit pixels per byte, doubled horizontally. Zero is
  transparent; values 1–3 select the entry's three palette colours.
- **320A** — eight 1-bit pixels per byte. Zero is transparent; one selects the
  second colour in the entry's palette (C2).
- **160B, 320B, 320C and 320D** — implemented. Each stored cell is decoded into
  two output pixels, and the write mode can store two cells per byte.

MARIA also implements eight three-colour palettes, `BACKGRND`, colour kill,
border control, Kangaroo mode, WSYNC, vertical-blank status, Display List
Interrupts, direct and indirect fetches, holey DMA, and PAL/NTSC output
palettes.

## Register surface

| Address | Register | Current behaviour |
|---|---|---|
| `$20` | BACKGRND | Background colour, sampled for each scanline; with BC set it also fills the horizontal border. |
| `$21`–`$3F` | P0C1–P7C3 | Three colours for each of eight palettes, interleaved with control registers. |
| `$24` | WSYNC | Halt SALLY until the next scanline. |
| `$28` | MSTAT | Bit 7 reports vertical blank. |
| `$2C`, `$30` | DPPH, DPPL | Display List List pointer. |
| `$34` | CHBASE | Indirect-character graphics base. |
| `$38` | OFFSET | Reserved by Atari; writes are ignored. |
| `$3C` | CTRL | Output and graphics-mode control. |

## Timing boundary

The chip runs on its native oscillator clock, 908 ticks to a scanline. The
caller routes the CPU's address, write and data pins into it. MARIA drives
address ownership, the HALT pin and the NMI pin, and takes a memory byte
whenever `dma_read_pending()` says one is due. It has no scanline-level DMA
budget. The CPU loses cycles because HALT is asserted, and WSYNC holds the
CPU until the line ends. A zone DLI drives the NMI pin.

The crate owns no bus, so the machine decides what each address reads.
The DMA schedules are compared with the Atari7800_MiSTer FPGA core, which is
another implementation. No timing ROM with expected results from real hardware
has been run, so the DMA model should not be called physically cycle-exact.

## Sources and precedent

- Atari, *7800 Software Guide* — hardware model, DMA relationship, structures,
  registers, and timing facts.
- MAME `maria.cpp` — implementation precedent for DLL fields, indirect
  addressing, and `CW`.
- MiSTer Atari 7800 `DMA.sv` — implementation precedent used during the CTRL
  and display-entry correction.
