//! The noise of landing flaps, made from decaying noise.

pub use player::Clatter;

#[cfg(target_os = "macos")]
mod player {
    use std::f64::consts::TAU;
    use std::ffi::c_void;
    use std::hash::{BuildHasher, Hasher, RandomState};
    use std::ptr;

    use objc2::encode::{Encode, Encoding};
    use objc2::rc::{Allocated, Retained};
    use objc2::runtime::{AnyObject, Bool};
    use objc2::{class, msg_send};
    use objc2_foundation::NSError;

    #[link(name = "AVFAudio", kind = "framework")]
    unsafe extern "C" {}

    type Object = Retained<AnyObject>;

    /// A block that is not there.
    #[repr(transparent)]
    struct NoBlock(*const c_void);

    // SAFETY: a null pointer in the place of a nullable block.
    unsafe impl Encode for NoBlock {
        const ENCODING: Encoding = Encoding::Block;
    }

    const SAMPLE_RATE: f64 = 44_100.0;
    /// `AVAudioPlayerNodeBufferInterrupts`.
    const INTERRUPTS: usize = 1 << 1;

    /// Plays the clicks. The engine exists only while the sound is on.
    #[derive(Default)]
    pub struct Clatter {
        engine: Option<Object>,
        players: Vec<Object>,
        clicks: Vec<Object>,
        turn: usize,
    }

    impl Clatter {
        pub const IS_AVAILABLE: bool = true;

        /// Returns whether the sound is on now.
        pub fn set_on(&mut self, is_on: bool) -> bool {
            self.players.clear();
            if let Some(engine) = self.engine.take() {
                // SAFETY: `stop` takes and returns nothing.
                let () = unsafe { msg_send![&*engine, stop] };
            }
            if is_on {
                self.engine = self.start();
            }
            self.engine.is_some()
        }

        fn start(&mut self) -> Option<Object> {
            // SAFETY: AVFAudio's documented initialisers and methods, called on the main thread with the types they
            // take; the engine keeps the nodes that are attached to it.
            unsafe {
                let format: Allocated<AnyObject> = msg_send![class!(AVAudioFormat), alloc];
                let format: Option<Object> = msg_send![
                    format, initStandardFormatWithSampleRate: SAMPLE_RATE, channels: 1u32
                ];
                let format = format?;
                if self.clicks.is_empty() {
                    self.clicks = (0..6)
                        .filter_map(|step| click(1500.0 + 420.0 * f64::from(step), &format))
                        .collect();
                }
                let engine: Object = msg_send![class!(AVAudioEngine), new];
                let mixer: Object = msg_send![&*engine, mainMixerNode];
                let players: Vec<Object> = (0..10)
                    .map(|_| {
                        let player: Object = msg_send![class!(AVAudioPlayerNode), new];
                        let () = msg_send![&*engine, attachNode: &*player];
                        let () = msg_send![
                            &*engine, connect: &*player, to: &*mixer, format: &*format
                        ];
                        player
                    })
                    .collect();
                let no_error = ptr::null_mut::<*mut NSError>();
                let has_started: Bool = msg_send![&*engine, startAndReturnError: no_error];
                if !has_started.as_bool() {
                    return None;
                }
                for player in &players {
                    let () = msg_send![&**player, play];
                }
                self.players = players;
                Some(engine)
            }
        }

        /// A few clicks stand for many flaps; more than three a frame blur into hiss.
        pub fn play(&mut self, landed: usize) {
            let Some(engine) = self.engine.as_ref().filter(|_| landed > 0) else {
                return;
            };
            // SAFETY: a property without side effects.
            let is_running: Bool = unsafe { msg_send![&**engine, isRunning] };
            if !is_running.as_bool() || self.clicks.is_empty() {
                return;
            }
            for _ in 0..landed.min(3) {
                let click = &self.clicks[(random() * self.clicks.len() as f64) as usize];
                let player = &self.players[self.turn % self.players.len()];
                self.turn += 1;
                let volume = (0.05 + 0.11 * random()) as f32;
                // SAFETY: the buffer has the format the player is connected with; time and block may be null.
                unsafe {
                    let () = msg_send![&**player, setVolume: volume];
                    let () = msg_send![
                        &**player,
                        scheduleBuffer: &**click,
                        atTime: ptr::null::<AnyObject>(),
                        options: INTERRUPTS,
                        completionHandler: NoBlock(ptr::null()),
                    ];
                }
            }
        }
    }

    /// A new number from 0 to 1.
    fn random() -> f64 {
        (RandomState::new().build_hasher().finish() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// A sharp tap of noise, and the plate ringing after it.
    fn click(pitch: f64, format: &AnyObject) -> Option<Object> {
        const FRAMES: u32 = 1100;
        // SAFETY: a standard format has one block of `FRAMES` floats for its only channel.
        unsafe {
            let buffer: Allocated<AnyObject> = msg_send![class!(AVAudioPCMBuffer), alloc];
            let buffer: Option<Object> =
                msg_send![buffer, initWithPCMFormat: format, frameCapacity: FRAMES];
            let buffer = buffer?;
            let channels: *const *mut f32 = msg_send![&*buffer, floatChannelData];
            let samples = channels.as_ref()?;
            let () = msg_send![&*buffer, setFrameLength: FRAMES];
            for frame in 0..FRAMES {
                let time = f64::from(frame) / SAMPLE_RATE;
                let tap = (random() * 2.0 - 1.0) * (-time * 900.0).exp();
                let ring = (TAU * pitch * time).sin() * (-time * 260.0).exp() * 0.35;
                samples.add(frame as usize).write((tap + ring) as f32);
            }
            Some(buffer)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// Schedules clicks into an engine whose output is turned down to nothing.
        #[test]
        fn the_engine_takes_clicks() {
            let mut clatter = Clatter::default();
            if !clatter.set_on(true) {
                return; // A machine without a sound device.
            }
            // SAFETY: a float property of the mixer.
            unsafe {
                let mixer: Object = msg_send![&**clatter.engine.as_ref().unwrap(), mainMixerNode];
                let () = msg_send![&*mixer, setOutputVolume: 0.0f32];
            }
            assert_eq!(clatter.clicks.len(), 6);
            clatter.play(200);
            assert_eq!(clatter.turn, 3);
            assert!(!clatter.set_on(false));
            clatter.play(1);
            assert_eq!(clatter.turn, 3);
        }
    }
}

/// shortcut: silent off macOS, write to PipeWire when the app has a sound library.
#[cfg(not(target_os = "macos"))]
mod player {
    #[derive(Default)]
    pub struct Clatter {}

    impl Clatter {
        pub const IS_AVAILABLE: bool = false;

        pub fn set_on(&mut self, _: bool) -> bool {
            false
        }

        pub fn play(&mut self, _: usize) {}
    }
}
