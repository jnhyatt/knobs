//! Turns the knob board into a virtual MIDI controller.

mod board;
mod midi;
mod tracker;

use std::{thread, time::Duration};

use anyhow::Result;
use board::{Board, Finder};
use clap::Parser;
use midi::Midi;
use tracker::Tracker;

/// Turns the knob board into a virtual MIDI controller.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// Serial port of the board, such as /dev/ttyACM0. Found automatically if not given.
    #[arg(long)]
    port: Option<String>,

    /// MIDI channel, 1 to 16.
    #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u8).range(1..=16))]
    channel: u8,

    /// Controller number of the first knob. The others follow in order.
    #[arg(long, default_value_t = 20, value_parser = clap::value_parser!(u8).range(0..=108))]
    first_cc: u8,

    /// Send nothing for a knob until it moves, instead of sending every position whenever a
    /// program connects.
    #[arg(long)]
    no_initial_positions: bool,

    /// Print every MIDI message.
    #[arg(short, long)]
    verbose: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let midi = Midi::open(args.channel - 1, args.first_cc, args.verbose)?;
    let mut tracker = Tracker::new(!args.no_initial_positions);
    let mut finder = Finder::new(args.port);
    eprintln!("MIDI port \"Knobs\" is ready, looking for the board");

    loop {
        if let Some((port, mut board)) = finder.find() {
            eprintln!("knob board connected on {port}");
            let error = serve(&mut board, &midi, &mut tracker)?;
            eprintln!("knob board lost ({error}), looking for it");
        }
        greet_new_listeners(&midi, &tracker)?;
        thread::sleep(Duration::from_millis(500));
    }
}

/// Passes on knob movements until the board goes away, then returns the reason.
fn serve(board: &mut Board, midi: &Midi, tracker: &mut Tracker) -> Result<std::io::Error> {
    tracker.board_connected();
    loop {
        match board.read() {
            Ok(Some(positions)) => midi.send(&tracker.update(positions)),
            Ok(None) => {}
            Err(e) => return Ok(e),
        }
        greet_new_listeners(midi, tracker)?;
    }
}

fn greet_new_listeners(midi: &Midi, tracker: &Tracker) -> Result<()> {
    if midi.has_new_listener()? {
        midi.send(&tracker.initial_positions());
    }
    Ok(())
}
