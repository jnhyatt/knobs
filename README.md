# knobs

Twelve 10k knobs on one 100 × 70 mm single-sided board, read by an ESP32-C3 Super Mini over USB.

| Folder | What it is |
|---|---|
| `pcb/` | KiCad 10 project, with printable files in `pcb/fab/` |
| `firmware/` | ESP32-C3 firmware (esp-hal and embassy) |
| `bridge/` | Linux program that turns the board into a virtual MIDI port |
| `common/` | Serial format and filter, shared by the two |
| `knob/` | OpenSCAD knob to print |

The board passes KiCad's electrical and layout checks, but **it has not been built yet**.

![Component side](pcb/fab/assembly-front.png)

## Check one pot before you etch

The pot footprint comes from the KLS WH148 datasheet. Measure one of yours:

| What | Expected |
|---|---|
| Body diameter | 17 mm |
| Threaded bushing | M7 |
| Pin spacing | 5 mm |
| Shaft centre to the shoulder where the thin part of the pin starts | 12.5 mm |
| Length of the thin part of the pin | see below |

The pots mount from the copper side, with their pins bent forward to the pads. The pins start 3.8 mm behind the mounting face, so their length matters:

- **About 4 mm (WH148-1A-2, the common type):** the bent pin only just reaches the copper and does not go through the board. Solder a short piece of wire (a resistor offcut works) into each pad hole, then solder the pin to it.
- **6 mm or more, or pins already bent forward (1A-3, 1A-5):** the pin goes through the hole and solders normally.

## Parts

| Ref | Part | Qty |
|---|---|---|
| U1 | ESP32-C3 Super Mini | 1 |
| U2, U3 | 74HC4051, DIP-16 | 2 |
| U4 | ADC0831, DIP-8 | 1 |
| RV1–RV12 | WH148 10k linear (B10K) | 12 |
| R1 | 4.7k, 1/4 W | 1 |
| R2 | 10k, 1/4 W | 1 |
| C1, C2, C3 | 100 nF ceramic, 2.5 mm pitch | 3 |
| JW1 | Wire link, 7.62 mm | 1 |

Knobs sit 20 mm apart horizontally and about 22 mm vertically. Keep them under 17 mm in diameter, or they can touch the parts next to them.

## Etching

1. Print `pcb/fab/copper-1to1.pdf` at 100% scale. **Do not mirror it.** "KNOBS 1" reads backwards on the paper and the right way round on the copper.
2. Measure the printed outline. It should be 100 × 70 mm.
3. Transfer and etch as usual.

The tightest spots are 0.35 mm traces with 0.4 mm gaps, mostly around the chips. Check there first for bridges and breaks.

| Drill | Holes |
|---|---|
| 0.8 mm | Chips, resistors, capacitors, wire link, Super Mini |
| 1.2 mm | Pot pins |
| 7.2 mm | Pot shafts, marked with crosses |

Square header pins on the Super Mini may need 1.0 mm holes. Some chip pads are only 1.3 mm wide, so drill those carefully.

## Assembly

1. Fit the wire link, resistors, capacitors, chips and Super Mini on the bare side, and solder them on the copper side. Pin 1 of U2 and U3 faces the bottom edge. Pin 1 of U4 faces the USB end.
2. **Insulate the copper under every pot**, for example with Kapton tape or a card washer. Traces run under the metal pot bodies and there is no solder mask, so bare metal will short them.
3. Snap the small anti-rotation tab off each pot.
4. Fit the pots from the copper side with the pins towards the USB edge, and put the nuts on the bare side. Work from the bottom row up, soldering each row before fitting the next, because each pot body ends about 1 mm from the pins of the pot below it.
5. Before plugging in, check that 3V3, 5V and GND are not shorted to each other.

There are no mounting holes, because no space was left for them.

## Reading the knobs

| GPIO | Signal |
|---|---|
| 10 | U2 address bit 0 |
| 21 | U2 address bit 1 |
| 7 | U2 address bit 2 |
| 1 | U3 address bit 0 |
| 0 | U3 address bit 1 |
| 4 | U3 address bit 2 |
| 6 | ADC clock |
| 20 | ADC chip select (active low) |
| 3 | ADC data |

U3 feeds channel 7 of U2. To read a knob on U3, set U2 to 7 and U3 to the channel below.

| Knob | U2 | U3 |
|---|---|---|
| RV1 | 1 | – |
| RV2 | 5 | – |
| RV3 | 7 | 5 |
| RV4 | 4 | – |
| RV5 | 2 | – |
| RV6 | 0 | – |
| RV7 | 7 | 3 |
| RV8 | 7 | 4 |
| RV9 | 6 | – |
| RV10 | 3 | – |
| RV11 | 7 | 7 |
| RV12 | 7 | 6 |

Raw readings are 8-bit: 0 fully counter-clockwise, 255 fully clockwise.

## Firmware

You need stable Rust 1.100 or newer and `espflash`. From `firmware/`:

```sh
cargo run --release --bin bringup   # prints every raw reading, to check a new board
cargo run --release --bin knobs     # the real firmware
```

In `bringup`, turn each knob in turn. Its reading should go smoothly from 0 to 255 and no other reading should move. The spread of a knob you aren't touching is its noise, which should be 1 or 2.

`knobs` reads every knob 500 times a second, smooths the readings and only reports real movement. Its messages are 13 bytes: `0xB5`, then the 12 positions (0 to 127) in order. It sends one on every change, and every 100 ms otherwise.

## MIDI bridge

Building needs the ALSA headers (`libasound2-dev` on Debian and Ubuntu, `alsa-lib` on Arch). Your user also needs permission to open serial ports, as it does for flashing.

```sh
cargo install --path bridge
knobs-bridge
```

This creates an ALSA MIDI port called **Knobs**. RV1 to RV12 are controllers 20 to 31 on channel 1. The port stays open while the board is unplugged, and the bridge reconnects by itself.

Whenever a program connects to the port, the bridge sends it all 12 positions. `--no-initial-positions` turns that off, so that a knob sends nothing until it moves. See `knobs-bridge --help` for the other options.

To start it when you log in:

```sh
mkdir -p ~/.config/systemd/user
cp bridge/knobs-bridge.service ~/.config/systemd/user/
systemctl --user enable --now knobs-bridge
```

The bridge keeps the serial port to itself, so stop it before flashing: `systemctl --user stop knobs-bridge`.

## Printed knob

Open `knob/knob.scad` in OpenSCAD and set two things from your pots:

- `shaft`: `splined` (fine teeth and a slot) or `D` (one flat side).
- `shaft_length`: from the face the thread starts at to the tip, usually 15 or 20 mm.

Print it as drawn, upside down, in PLA without supports. Print one first, and change `fit` in steps of 0.05 if it is too tight or too loose.

To fit it, turn the pot fully counter-clockwise and push the knob on with its pointer at about 7 o'clock. A splined shaft also accepts it half a turn round, so check the direction before pushing.

## Editing the board

KiCad reports four "footprint does not match library" warnings, for U1 to U4. They are expected: pads were widened individually wherever there was room. **Do not run "Update Footprints from Library" on those four**, because it would undo that.
