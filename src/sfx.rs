//! Effets sonores synthétisés au démarrage (aucun fichier audio).

use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};

const RATE: u32 = 44_100;

/// Note glissant de f0 à f1, enveloppe exponentielle, un peu d'harmonique.
fn tone(dur: f32, f0: f32, f1: f32, decay: f32, harm: f32) -> Vec<f32> {
    let n = (dur * RATE as f32) as usize;
    let mut phase = 0.0f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let k = t / dur;
            let f = f0 + (f1 - f0) * k;
            phase += std::f32::consts::TAU * f / RATE as f32;
            let attack = (t * 400.0).min(1.0);
            let env = attack * (-t * decay).exp() * (1.0 - k).max(0.0).sqrt();
            ((phase.sin() + harm * (2.0 * phase).sin()) / (1.0 + harm)) * env
        })
        .collect()
}

fn concat(parts: &[Vec<f32>]) -> Vec<f32> {
    parts.iter().flatten().copied().collect()
}

fn wav(samples: &[f32], gain: f32) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut b = Vec::with_capacity(44 + data_len as usize);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data_len).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes()); // PCM
    b.extend_from_slice(&1u16.to_le_bytes()); // mono
    b.extend_from_slice(&RATE.to_le_bytes());
    b.extend_from_slice(&(RATE * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        let v = (s * gain).clamp(-1.0, 1.0);
        b.extend_from_slice(&((v * i16::MAX as f32) as i16).to_le_bytes());
    }
    b
}

async fn load(samples: Vec<f32>, gain: f32) -> Option<Sound> {
    load_sound_from_bytes(&wav(&samples, gain)).await.ok()
}

pub struct Sfx {
    shoot: Option<Sound>,
    stick: Option<Sound>,
    pops: Vec<Option<Sound>>,
    drop: Option<Sound>,
    row: Option<Sound>,
    over: Option<Sound>,
    level: Option<Sound>,
    pub muted: bool,
}

pub enum Fx {
    Shoot,
    Stick,
    Pop(usize),
    Drop,
    Row,
    Over,
    Level,
}

impl Sfx {
    pub async fn new() -> Self {
        // Gamme pentatonique : les combos montent sans jamais sonner faux.
        let mut pops = Vec::new();
        for semi in [0.0f32, 2.0, 4.0, 7.0, 9.0, 12.0] {
            let f = 523.0 * 2f32.powf(semi / 12.0);
            pops.push(load(tone(0.16, f, f * 1.5, 22.0, 0.25), 0.5).await);
        }
        Sfx {
            shoot: load(tone(0.09, 380.0, 820.0, 26.0, 0.3), 0.32).await,
            stick: load(tone(0.07, 240.0, 170.0, 40.0, 0.4), 0.3).await,
            pops,
            drop: load(tone(0.32, 880.0, 300.0, 9.0, 0.2), 0.35).await,
            row: load(tone(0.35, 130.0, 55.0, 8.0, 0.6), 0.6).await,
            over: load(concat(&[tone(0.25, 440.0, 392.0, 4.0, 0.3), tone(0.25, 330.0, 294.0, 4.0, 0.3), tone(0.6, 262.0, 130.0, 3.0, 0.3)]), 0.45).await,
            level: load(concat(&[tone(0.1, 523.0, 523.0, 10.0, 0.2), tone(0.1, 659.0, 659.0, 10.0, 0.2), tone(0.1, 784.0, 784.0, 10.0, 0.2), tone(0.3, 1047.0, 1047.0, 6.0, 0.2)]), 0.4).await,
            muted: false,
        }
    }

    pub fn play(&self, fx: Fx) {
        if self.muted {
            return;
        }
        let s = match fx {
            Fx::Shoot => &self.shoot,
            Fx::Stick => &self.stick,
            Fx::Pop(i) => &self.pops[i.min(self.pops.len() - 1)],
            Fx::Drop => &self.drop,
            Fx::Row => &self.row,
            Fx::Over => &self.over,
            Fx::Level => &self.level,
        };
        if let Some(s) = s {
            play_sound(s, PlaySoundParams { looped: false, volume: 1.0 });
        }
    }
}
