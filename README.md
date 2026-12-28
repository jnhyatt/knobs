# knobs

Eight 10k knobs in a printed case, read by an ESP32-C3 Super Mini over USB. The board is a 100 × 70 mm single-sided sheet, made for etching at home.

| Folder | What it is |
|---|---|
| `pcb/` | KiCad 10 project, with printable files in `pcb/fab/` |
| `firmware/` | ESP32-C3 firmware (esp-hal and embassy) |
| `bridge/` | Linux program that turns the board into a virtual MIDI port |
| `common/` | Serial format and filter, shared by the two |
| `case/` | OpenSCAD case to print |
| `knob/` | OpenSCAD knob to print |

The board passes KiCad's electrical and layout checks, and the case and knob clear a model of the parts, but **none of it has been built yet**.

![The case](case/case.png)

## Measure before you etch or print

The pots are WH148-1A-4: leads bent back past the body. They stand on the bare side of the board with the shaft up, and their nuts clamp them to the lid.

| What | Expected | Used by |
|---|---|---|
| Shaft centre to leads | 17.5 mm | Board |
| Lead spacing | 5 mm | Board |
| Body diameter | 17 mm | Board |
| How far the leads reach past the back of the body | at least 2.5 mm | Board |
| Body depth, from its back to the face the thread starts at | 9.2 mm | Case: `pot_body` |
| Knob board to the underside of the Super Mini, once it is in its sockets | 11 mm | Case: `module_height` |

For a quick check, print `pcb/fab/copper-1to1.pdf` and hold a pot against it.

## Parts

| Ref | Part | Qty |
|---|---|---|
| U1 | ESP32-C3 Super Mini with header pins | 1 |
| | 1 × 8 female header, 2.54 mm, for U1 | 2 |
| U2 | 74HC4051, DIP-16 | 1 |
| U3 | ADC0831, DIP-8 | 1 |
| RV1–RV8 | WH148-1A-4 10k linear (B10K) | 8 |
| R1 | 4.7k, 1/4 W | 1 |
| R2 | 10k, 1/4 W | 1 |
| C1, C2 | 100 nF ceramic, 2.5 mm pitch | 2 |
| H1–H4 | M2.5 × 12 mm pan head screw | 4 |
| | 8 mm stick-on feet (optional) | 4 |

U2 and U3 can go in sockets. There is 9.2 mm between the board and the lid.

## Etching

1. Print `pcb/fab/copper-1to1.pdf` at 100% scale. **Do not mirror it.** "KNOBS 2" reads backwards on the paper and the right way round on the copper.
2. Measure the printed outline. It should be 100 × 70 mm.
3. Transfer and etch as usual.

The tightest spots are 0.35 mm traces with 0.4 mm gaps, mostly around the chips and to the right of the Super Mini. Check there first for bridges and breaks.

| Drill | Holes |
|---|---|
| 0.8 mm | Chips, resistors, capacitors |
| 1.0 mm | Super Mini sockets |
| 1.2 mm | Pot leads |
| 2.7 mm | Screws, in the four large pads |

## Assembly

![Component side](pcb/fab/assembly-front.png)

1. Fit R1, R2 and C2 first, flat on the board, because the Super Mini sits above them. Then fit C1, the chips and the two female headers. Everything goes on the bare side and is soldered on the copper side. With the USB edge at the top, the notch of U2 is at the bottom and the notch of U3 is on the left.
2. Check that 3V3, 5V and GND are not shorted to each other.
3. Bolt the pots to the lid with their leads towards the USB edge. The small tab on each pot goes in the pocket beside its hole.
4. With the lid face down, lower the board onto the leads until it rests on the four posts. Solder the leads, then trim them to under 3 mm.
5. Plug in the Super Mini through the opening in the lid, and test everything with `bringup` (see below).
6. Lower the cap about 1 mm behind its final position, then slide it forward over the USB connector. If it is loose, add a drop of glue.
7. Put the tray on and drive the screws in from below. They cut their own thread in the lid.

## Reading the knobs

| GPIO | Signal |
|---|---|
| 10 | U2 address bit 0 |
| 20 | U2 address bit 1 |
| 21 | U2 address bit 2 |
| 4 | ADC clock |
| 7 | ADC chip select (active low) |
| 3 | ADC data |

| Knob | RV1 | RV2 | RV3 | RV4 | RV5 | RV6 | RV7 | RV8 |
|---|---|---|---|---|---|---|---|---|
| U2 channel | 3 | 0 | 7 | 5 | 1 | 2 | 6 | 4 |

Raw readings are 8-bit: 0 fully counter-clockwise, 255 fully clockwise.

## Firmware

You need stable Rust 1.100 or newer and `espflash`. From `firmware/`:

```sh
cargo run --release --bin bringup   # prints every raw reading, to check a new board
cargo run --release --bin knobs     # the real firmware
```

In `bringup`, turn each knob in turn. Its reading should go smoothly from 0 to 255 and no other reading should move. The spread of a knob you aren't touching is its noise, which should be 1 or 2.

`knobs` reads every knob 500 times a second, smooths the readings and only reports real movement. Its messages are 9 bytes: `0xB5`, then the 8 positions (0 to 127) in order. It sends one on every change, and every 100 ms otherwise.

## MIDI bridge

Building needs the ALSA headers (`libasound2-dev` on Debian and Ubuntu, `alsa-lib` on Arch). Your user also needs permission to open serial ports, as it does for flashing.

```sh
cargo install --path bridge
knobs-bridge
```

This creates an ALSA MIDI port called **Knobs**. RV1 to RV8 are controllers 20 to 27 on channel 1. The port stays open while the board is unplugged, and the bridge reconnects by itself.

Whenever a program connects to the port, the bridge sends it all 8 positions. `--no-initial-positions` turns that off, so that a knob sends nothing until it moves. See `knobs-bridge --help` for the other options.

To start it when you log in:

```sh
mkdir -p ~/.config/systemd/user
cp bridge/knobs-bridge.service ~/.config/systemd/user/
systemctl --user enable --now knobs-bridge
```

The bridge keeps the serial port to itself, so stop it before flashing: `systemctl --user stop knobs-bridge`.

## Printed parts

![Exploded view](case/exploded.png)

Open `case/case.scad` in OpenSCAD, enter your two measurements, then export the `tray`, `lid` and `cap` one at a time. For the knobs, open `knob/knob.scad` and set two things from your pots:

- `shaft`: `splined` (fine teeth and a slot) or `D` (one flat side).
- `shaft_length`: from the face the thread starts at to the tip. The 1A-4 is 15 mm.

Print everything as drawn, in PLA without supports. Print one knob first, and change `fit` in steps of 0.05 if it is too tight or too loose. The screw holes in the tray are closed by one thin layer so that they print cleanly, and the screws push through it.

To fit a knob, turn the pot fully counter-clockwise and push the knob on with its pointer at the lowest left mark. A splined shaft also accepts it half a turn round, so check the direction before pushing.

## Editing the board

KiCad reports two "footprint does not match library" warnings, for U2 and U3. They are expected: pads were widened individually wherever there was room. **Do not run "Update Footprints from Library" on those two**, because it would undo that.
