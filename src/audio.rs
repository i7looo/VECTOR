use crate::game::Sound;
use std::sync::mpsc::{sync_channel, SyncSender};
use windows_sys::Win32::Media::Audio::*;

// Short synthesized effects. No asset loading or blocking audio calls on the game thread.
fn effect(kind: Sound) -> Vec<u8> {
    let mut wave = Vec::with_capacity(4096);
    let samples = 1600u32;
    wave.extend(b"RIFF");
    wave.extend((36 + samples * 2).to_le_bytes());
    wave.extend(b"WAVEfmt ");
    wave.extend(16u32.to_le_bytes());
    wave.extend([1, 0, 1, 0]);
    wave.extend(24000u32.to_le_bytes());
    wave.extend(48000u32.to_le_bytes());
    wave.extend([2, 0, 16, 0]);
    wave.extend(b"data");
    wave.extend((samples * 2).to_le_bytes());
    let mut seed = 6317u32;
    for i in 0..samples {
        let t = i as f32 / samples as f32;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = seed as i32 as f32 / i32::MAX as f32;
        let shot = (t * (93. - 46. * t)).sin() + noise * (1. - t) * 1.25;
        let v = match kind {
            Sound::Shot => shot,
            Sound::Hit => shot * 0.8 + (t * 540.).sin() * 0.7,
            Sound::Kill => shot * 0.7 + (t * (390. + 350. * t)).sin(),
            Sound::Hurt => noise + (t * 29.).sin() * 1.5,
        };
        wave.extend(((v * (1. - t).powi(3) * 9700.) as i16).to_le_bytes());
    }
    wave
}
pub fn start() -> SyncSender<Sound> {
    let (tx, rx) = sync_channel::<Sound>(1);
    std::thread::spawn(move || {
        let sounds = [Sound::Shot, Sound::Hit, Sound::Kill, Sound::Hurt].map(effect);
        for kind in rx {
            unsafe {
                PlaySoundA(
                    sounds[kind as usize].as_ptr(),
                    std::ptr::null_mut(),
                    SND_MEMORY | SND_NODEFAULT,
                );
            }
        }
    });
    tx
}
