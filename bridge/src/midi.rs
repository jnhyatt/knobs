//! The virtual MIDI port.

use std::ffi::CStr;

use alsa::{
    Direction,
    seq::{Addr, Connect, EvCtrl, Event, EventType, PortCap, PortSubscribe, PortType, Seq},
};
use anyhow::{Context, Result};

use crate::tracker::Change;

const NAME: &CStr = c"Knobs";

pub struct Midi {
    seq: Seq,
    port: Addr,
    channel: u8,
    first_cc: u8,
    verbose: bool,
}

impl Midi {
    /// `channel` counts from 0.
    pub fn open(channel: u8, first_cc: u8, verbose: bool) -> Result<Self> {
        let seq = Seq::open(None, None::<Direction>, true)
            .context("can't open the ALSA sequencer (is the snd-seq module loaded?)")?;
        seq.set_client_name(NAME)?;
        let client = seq.client_id()?;
        let port = seq.create_simple_port(
            NAME,
            PortCap::READ | PortCap::SUBS_READ,
            PortType::MIDI_GENERIC | PortType::APPLICATION,
        )?;

        // A hidden port that hears about programs connecting to the first one.
        let announcements = seq.create_simple_port(
            c"Announcements",
            PortCap::WRITE | PortCap::NO_EXPORT,
            PortType::APPLICATION,
        )?;
        let subscription = PortSubscribe::empty()?;
        subscription.set_sender(Addr::system_announce());
        subscription.set_dest(Addr {
            client,
            port: announcements,
        });
        seq.subscribe_port(&subscription)?;

        Ok(Self {
            seq,
            port: Addr { client, port },
            channel,
            first_cc,
            verbose,
        })
    }

    pub fn send(&self, changes: &[Change]) {
        for &(knob, position) in changes {
            let control = EvCtrl {
                channel: self.channel,
                param: self.first_cc as u32 + knob as u32,
                value: position as i32,
            };
            if self.verbose {
                eprintln!("RV{} CC {} = {position}", knob + 1, control.param);
            }
            let mut event = Event::new(EventType::Controller, &control);
            event.set_source(self.port.port);
            event.set_subs();
            event.set_direct();
            // This fails if a connected program has stopped reading, which isn't our problem.
            let _ = self.seq.event_output_direct(&mut event);
        }
    }

    /// Whether a program has connected to the port since the last call.
    pub fn has_new_listener(&self) -> Result<bool> {
        let mut found = false;
        let mut input = self.seq.input();
        loop {
            match input.event_input() {
                Ok(event) => {
                    found |= event.get_type() == EventType::PortSubscribed
                        && event
                            .get_data::<Connect>()
                            .is_some_and(|connect| connect.sender == self.port);
                }
                // Too many announcements at once, so some were lost.
                Err(e) if e.errno() == libc::ENOSPC => found = true,
                Err(e) if e.errno() == libc::EAGAIN => return Ok(found),
                Err(e) => return Err(e.into()),
            }
        }
    }
}
