use std::f32::consts::TAU;
use std::f64::consts::TAU as TAU64;
use std::sync::{Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, Stream};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MusicTrack {
    SakuraKoto,
    CalmFocus,
    DeepFocus,
    ForestAnimals,
    ZenRain,
    LoFiChill,
}

impl MusicTrack {
    pub const ALL: [MusicTrack; 6] = [
        MusicTrack::SakuraKoto,
        MusicTrack::CalmFocus,
        MusicTrack::DeepFocus,
        MusicTrack::ForestAnimals,
        MusicTrack::ZenRain,
        MusicTrack::LoFiChill,
    ];

    pub fn code(&self) -> &'static str {
        match self {
            MusicTrack::SakuraKoto => "sakura_koto",
            MusicTrack::CalmFocus => "calm_focus",
            MusicTrack::DeepFocus => "deep_focus",
            MusicTrack::ForestAnimals => "forest_animals",
            MusicTrack::ZenRain => "zen_rain",
            MusicTrack::LoFiChill => "lofi_chill",
        }
    }

    pub fn from_code(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "calm_focus" => MusicTrack::CalmFocus,
            "deep_focus" => MusicTrack::DeepFocus,
            "forest_animals" => MusicTrack::ForestAnimals,
            "zen_rain" => MusicTrack::ZenRain,
            "lofi_chill" => MusicTrack::LoFiChill,
            _ => MusicTrack::SakuraKoto,
        }
    }

    pub fn gain(&self) -> f32 {
        match self {
            MusicTrack::SakuraKoto => 0.72,
            MusicTrack::CalmFocus => 0.95,
            MusicTrack::DeepFocus => 0.95,
            MusicTrack::ForestAnimals => 1.55,
            MusicTrack::ZenRain => 1.05,
            MusicTrack::LoFiChill => 1.45,
        }
    }

    pub fn next(&self) -> Self {
        let idx = Self::ALL.iter().position(|t| t == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    pub fn prev(&self) -> Self {
        let idx = Self::ALL.iter().position(|t| t == self).unwrap_or(0);
        Self::ALL[(idx + Self::ALL.len() - 1) % Self::ALL.len()]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SfxKind {
    PlaceDigit,
    NoteToggle,
    Error,
    UnitComplete,
    Victory,
}

#[derive(Clone, Copy, Debug)]
struct SfxVoice {
    kind: SfxKind,
    age: f32,
    duration: f32,
}

#[derive(Clone, Copy, Debug)]
struct BirdVoice {
    start_time: f64,
    duration: f32,
    kind: u8, // 0 = trill warbler, 1 = cuckoo, 2 = distant chirp, 3 = owl
    pan: f32,
    phase: f64,
}

#[inline]
fn sanitize(v: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

pub struct SynthState {
    sample_rate: f32,
    track: MusicTrack,
    pending_track: Option<MusicTrack>,
    track_fade: f32,
    music_enabled: bool,
    sfx_enabled: bool,
    target_volume: f32,
    current_volume: f32,
    time: f64,
    rng_state: u64,
    // Acumuladores de fase para DeepFocus (evita deriva/sirena al crecer `t`)
    deep_phase_l: f64,
    deep_phase_r: f64,
    deep_phase_mid_l: f64,
    deep_phase_mid_r: f64,
    deep_phase_hi_l: f64,
    deep_phase_hi_r: f64,
    // Filtros de ruido para lluvia/viento/bosque
    lp_l: f32,
    lp_r: f32,
    bp_l: f32,
    bp_r: f32,
    // Buffer de eco/reverb estéreo ligero
    delay_l: Vec<f32>,
    delay_r: Vec<f32>,
    delay_pos_l: usize,
    delay_pos_r: usize,
    delay_lp_l: f32,
    delay_lp_r: f32,
    // Voces de animales (bosque)
    birds: Vec<BirdVoice>,
    next_bird_time: f64,
    // Gota de lluvia ocasional
    drop_age: f32,
    drop_freq: f32,
    drop_pan: f32,
    next_drop_time: f64,
    // Efectos de sonido (SFX)
    sfx_voices: Vec<SfxVoice>,
    // Nivel de salida suavizado para visualizador (0..=1)
    level_meter: f32,
}

impl SynthState {
    pub fn new(
        sample_rate: f32,
        track: MusicTrack,
        music_enabled: bool,
        volume: f32,
        sfx_enabled: bool,
    ) -> Self {
        let sr = sample_rate.max(8000.0);
        let dl = (sr * 0.35) as usize;
        let dr = (sr * 0.48) as usize;
        Self {
            sample_rate: sr,
            track,
            pending_track: None,
            track_fade: 1.0,
            music_enabled,
            sfx_enabled,
            target_volume: volume.clamp(0.0, 1.0),
            current_volume: if music_enabled {
                volume.clamp(0.0, 1.0)
            } else {
                0.0
            },
            time: 0.0,
            rng_state: 0x9e37_79b9_7f4a_7c15,
            deep_phase_l: 0.0,
            deep_phase_r: 0.0,
            deep_phase_mid_l: 0.0,
            deep_phase_mid_r: 0.0,
            deep_phase_hi_l: 0.0,
            deep_phase_hi_r: 0.0,
            lp_l: 0.0,
            lp_r: 0.0,
            bp_l: 0.0,
            bp_r: 0.0,
            delay_l: vec![0.0; dl.max(1)],
            delay_r: vec![0.0; dr.max(1)],
            delay_pos_l: 0,
            delay_pos_r: 0,
            delay_lp_l: 0.0,
            delay_lp_r: 0.0,
            birds: Vec::with_capacity(16),
            next_bird_time: 0.05,
            drop_age: 10.0,
            drop_freq: 920.0,
            drop_pan: 0.0,
            next_drop_time: 0.3,
            sfx_voices: Vec::with_capacity(8),
            level_meter: 0.0,
        }
    }

    pub fn set_track(&mut self, track: MusicTrack) {
        if self.track != track || self.pending_track.is_some() {
            if self.current_volume <= 0.001 {
                self.track = track;
                self.pending_track = None;
                self.track_fade = 1.0;
            } else {
                self.pending_track = Some(track);
            }
        }
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.music_enabled = enabled;
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.target_volume = volume.clamp(0.0, 1.0);
    }

    pub fn set_sfx_enabled(&mut self, enabled: bool) {
        self.sfx_enabled = enabled;
    }

    pub fn meter_level(&self) -> f32 {
        self.level_meter
    }

    pub fn play_sfx(&mut self, kind: SfxKind) {
        if !self.sfx_enabled {
            return;
        }
        let duration = match kind {
            SfxKind::PlaceDigit => 0.14,
            SfxKind::NoteToggle => 0.07,
            SfxKind::Error => 0.24,
            SfxKind::UnitComplete => 0.78,
            SfxKind::Victory => 1.35,
        };
        if self.sfx_voices.len() >= 8 {
            self.sfx_voices.remove(0);
        }
        self.sfx_voices.push(SfxVoice {
            kind,
            age: 0.0,
            duration,
        });
    }

    fn next_noise(&mut self) -> f32 {
        self.rng_state = self.rng_state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.rng_state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        ((z as f64 / u64::MAX as f64) as f32) * 2.0 - 1.0
    }

    fn synth_sakura_koto(&self, t: f64) -> (f32, f32) {
        const MELODY: [f32; 16] = [
            293.66, 440.00, 349.23, 466.16, 440.00, 329.63, 293.66, 587.33,
            440.00, 466.16, 587.33, 659.25, 440.00, 349.23, 329.63, 293.66,
        ];
        const BASS: [f32; 4] = [146.83, 116.54, 130.81, 110.00];

        let beat_len = 0.72_f64;
        let idx = (t / beat_len) as usize;
        let pos = (t % beat_len) as f32;
        let freq = MELODY[idx % MELODY.len()];

        let attack = (pos / 0.008).min(1.0);
        let tail = ((beat_len as f32 - pos) / 0.025).clamp(0.0, 1.0);
        let env = attack * tail * (-pos * 4.2).exp();
        let p = (TAU * freq) * pos;
        let koto = (p.sin()
            + 0.42 * (p * 2.0).sin() * (-pos * 3.5).exp()
            + 0.18 * (p * 3.0).sin() * (-pos * 6.0).exp())
            * env
            * 0.24;

        let chime_pos = (t % (beat_len * 4.0)) as f32;
        let chime_tail = ((beat_len as f32 * 4.0 - chime_pos) / 0.03).clamp(0.0, 1.0);
        let chime_env = (chime_pos / 0.015).min(1.0) * chime_tail * (-chime_pos * 1.9).exp();
        let chime_freq = if (idx / 4).is_multiple_of(2) {
            1174.66
        } else {
            880.0
        };
        let chime = (TAU * chime_freq * chime_pos).sin() * chime_env * 0.05;

        let bass_f = BASS[(idx / 4) % BASS.len()];
        let pad_lfo = 0.85 + 0.15 * (t * 0.35).sin() as f32;
        let pad = ((TAU64 * bass_f as f64 * t).sin() * 0.10
            + (TAU64 * (bass_f * 1.5) as f64 * t).sin() * 0.04) as f32
            * pad_lfo;

        let pan = 0.28 * ((idx as f32 * 1.3).sin());
        let l = pad + koto * (1.0 - pan) + chime * 0.8;
        let r = pad + koto * (1.0 + pan) + chime * 1.2;
        (l, r)
    }

    fn synth_calm_focus(&self, t: f64) -> (f32, f32) {
        const CHORDS: [[f32; 4]; 4] = [
            [261.63, 329.63, 392.00, 493.88],
            [174.61, 220.00, 261.63, 329.63],
            [220.00, 261.63, 329.63, 392.00],
            [196.00, 246.94, 293.66, 329.63],
        ];
        let bar_len = 3.6_f64;
        let bar = (t / bar_len) as usize % CHORDS.len();
        let chord = CHORDS[bar];

        let mut pad_l = 0.0_f32;
        let mut pad_r = 0.0_f32;
        let bar_pos = (t % bar_len) as f32;
        let bar_env = (bar_pos / 0.6).min(1.0) * ((bar_len as f32 - bar_pos) / 0.6).clamp(0.25, 1.0);
        for (i, &f) in chord.iter().enumerate() {
            let detune = (i as f64 - 1.5) * 0.35;
            pad_l += (TAU64 * (f as f64 + detune) * t).sin() as f32;
            pad_r += (TAU64 * (f as f64 - detune) * t).sin() as f32;
        }
        pad_l *= 0.045 * bar_env;
        pad_r *= 0.045 * bar_env;

        let step_len = 0.45_f64;
        let step = (t / step_len) as usize;
        let pos = (t % step_len) as f32;
        let note_f = chord[step % 4] * if (step / 4).is_multiple_of(2) { 1.0 } else { 2.0 };
        let attack = (pos / 0.012).min(1.0);
        // Fundido suave al final del paso para evitar clics (M10)
        let tail = ((step_len as f32 - pos) / 0.025).clamp(0.0, 1.0);
        let env = attack * tail * (-pos * 3.1).exp();
        let rhodes = ((TAU * note_f * pos).sin()
            + 0.22 * (TAU * note_f * 2.0 * pos).sin() * (-pos * 6.0).exp())
            * env
            * 0.14;

        let pan = ((step % 4) as f32 - 1.5) * 0.22;
        (pad_l + rhodes * (1.0 - pan), pad_r + rhodes * (1.0 + pan))
    }

    fn synth_deep_focus(&mut self, t: f64, dt: f32) -> (f32, f32) {
        // Fase acumulada muestra a muestra (evita efecto sirena al crecer `t`, A6)
        let base = 110.0_f64;
        let drift = (t * 0.09).sin() * 2.0;
        let dt64 = dt as f64;
        let lfo = 0.8 + 0.2 * (t * 0.14).cos() as f32;

        self.deep_phase_l = (self.deep_phase_l + TAU64 * (base - 5.0 + drift) * dt64) % TAU64;
        self.deep_phase_r = (self.deep_phase_r + TAU64 * (base + 5.0 + drift) * dt64) % TAU64;
        self.deep_phase_mid_l = (self.deep_phase_mid_l + TAU64 * (base * 1.5) * dt64) % TAU64;
        self.deep_phase_mid_r =
            (self.deep_phase_mid_r + TAU64 * (base * 1.5 + 0.25) * dt64) % TAU64;
        self.deep_phase_hi_l = (self.deep_phase_hi_l + TAU64 * (base * 2.0) * dt64) % TAU64;
        self.deep_phase_hi_r =
            (self.deep_phase_hi_r + TAU64 * (base * 2.0 - 0.25) * dt64) % TAU64;

        let l_drone = self.deep_phase_l.sin() as f32 * 0.13
            + self.deep_phase_mid_l.sin() as f32 * 0.07
            + self.deep_phase_hi_l.sin() as f32 * 0.04;
        let r_drone = self.deep_phase_r.sin() as f32 * 0.13
            + self.deep_phase_mid_r.sin() as f32 * 0.07
            + self.deep_phase_hi_r.sin() as f32 * 0.04;

        let pulse_len = 4.0_f64;
        let pos = (t % pulse_len) as f32;
        let tail = ((pulse_len as f32 - pos) / 0.08).clamp(0.0, 1.0);
        let env = (pos / 0.25).min(1.0) * tail * (-pos * 1.1).exp();
        let high_f = if ((t / pulse_len) as usize).is_multiple_of(2) {
            440.0
        } else {
            329.63
        };
        let shimmer = (TAU * high_f * pos).sin() * env * 0.045;

        (l_drone * lfo + shimmer * 0.9, r_drone * lfo + shimmer * 1.1)
    }

    fn synth_forest_animals(&mut self, t: f64, dt: f32) -> (f32, f32) {
        let n_l = self.next_noise();
        let n_r = self.next_noise();
        self.lp_l += (n_l - self.lp_l) * 0.025;
        self.lp_r += (n_r - self.lp_r) * 0.025;
        let breeze_mod = 0.55 + 0.45 * (t * 0.22).sin() as f32;
        let mut l = self.lp_l * 0.16 * breeze_mod;
        let mut r = self.lp_r * 0.16 * breeze_mod;

        let cricket_env = ((t * 3.1).sin().max(0.0) * (t * 0.35).sin().max(0.0)) as f32;
        let cricket = (TAU64 * 3820.0 * t).sin() as f32 * cricket_env * 0.008;
        l += cricket * 0.7;
        r += cricket * 1.1;

        if t >= self.next_bird_time {
            let pick = ((self.next_noise() + 1.0) * 2.0) as u8;
            let pan = self.next_noise() * 0.65;
            let duration = match pick {
                0 => 0.45,
                1 => 0.55,
                2 => 0.24,
                _ => 0.95,
            };
            self.birds.push(BirdVoice {
                start_time: t,
                duration,
                kind: pick.min(3),
                pan,
                phase: 0.0,
            });
            let gap = 1.0 + (self.next_noise() + 1.0) * 0.85;
            self.next_bird_time = t + gap as f64;
        }

        let dt64 = dt as f64;
        self.birds.retain(|b| (t - b.start_time) < b.duration as f64);
        for b in &mut self.birds {
            let age = ((t - b.start_time) as f32).max(0.0);
            let u = (age / b.duration).clamp(0.0, 1.0);
            let sig = match b.kind {
                0 => {
                    // Trino de pájaro con fase acumulada (M12)
                    let freq = 2200.0 + 750.0 * (age * 28.0).sin() + 300.0 * (1.0 - u);
                    b.phase = (b.phase + TAU64 * freq as f64 * dt64) % TAU64;
                    let env = (u * 8.0).min(1.0) * ((1.0 - u) * 3.0).clamp(0.0, 1.0);
                    b.phase.sin() as f32 * env * 0.06
                }
                1 => {
                    // Cucú con base clamped a >= 0.0 antes de powf (fix crítico C1)
                    if u < 0.42 {
                        let a = (age / (b.duration * 0.42)).clamp(0.0, 1.0);
                        let env = (a * 6.0).min(1.0) * (1.0 - a).max(0.0).powf(0.7);
                        (TAU * 784.0 * age).sin() * env * 0.09
                    } else if u > 0.52 {
                        let age2 = (age - b.duration * 0.52).max(0.0);
                        let a = (age2 / (b.duration * 0.48)).clamp(0.0, 1.0);
                        let env = (a * 6.0).min(1.0) * (1.0 - a).max(0.0).powf(0.8);
                        (TAU * 622.25 * age2).sin() * env * 0.09
                    } else {
                        0.0
                    }
                }
                2 => {
                    // Gorjeo con fase acumulada
                    let freq = 2850.0 + 1150.0 * (1.0 - u);
                    b.phase = (b.phase + TAU64 * freq as f64 * dt64) % TAU64;
                    let env = (u * 10.0).min(1.0) * (1.0 - u).max(0.0).powf(1.5);
                    b.phase.sin() as f32 * env * 0.045
                }
                _ => {
                    let freq = if u < 0.45 { 349.23 } else { 293.66 };
                    b.phase = (b.phase + TAU64 * freq * dt64) % TAU64;
                    let env = (u * 5.0).min(1.0) * ((1.0 - u) * 2.5).clamp(0.0, 1.0);
                    b.phase.sin() as f32 * env * 0.085
                }
            };
            l += sig * (1.0 - b.pan * 0.55);
            r += sig * (1.0 + b.pan * 0.55);
        }

        (l, r)
    }

    fn synth_zen_rain(&mut self, t: f64, dt: f32) -> (f32, f32) {
        let n_l = self.next_noise();
        let n_r = self.next_noise();
        self.lp_l += (n_l - self.lp_l) * 0.09;
        self.lp_r += (n_r - self.lp_r) * 0.09;
        self.bp_l += (self.lp_l - self.bp_l) * 0.008;
        self.bp_r += (self.lp_r - self.bp_r) * 0.008;
        let rain_l = (self.lp_l - self.bp_l) * 0.24;
        let rain_r = (self.lp_r - self.bp_r) * 0.24;

        if t >= self.next_drop_time {
            self.drop_age = 0.0;
            self.drop_freq = 780.0 + (self.next_noise() + 1.0) * 320.0;
            self.drop_pan = self.next_noise() * 0.7;
            self.next_drop_time = t + 0.55 + (self.next_noise() + 1.0) as f64 * 0.55;
        }
        self.drop_age += dt;
        let drop = if self.drop_age < 0.14 {
            let env = (-self.drop_age * 28.0).exp();
            let f = self.drop_freq + self.drop_age * 1100.0;
            (TAU * f * self.drop_age).sin() * env * 0.06
        } else {
            0.0
        };

        let bowl_pos = (t % 6.0) as f32;
        let bowl_tail = ((6.0 - bowl_pos) / 0.08).clamp(0.0, 1.0);
        let bowl_env = (bowl_pos / 0.08).min(1.0) * bowl_tail * (-bowl_pos * 0.65).exp();
        let bowl = ((TAU * 220.0 * bowl_pos).sin() * 0.06
            + (TAU * 441.5 * bowl_pos).sin() * 0.025)
            * bowl_env;

        (
            rain_l + bowl + drop * (1.0 - self.drop_pan * 0.5),
            rain_r + bowl + drop * (1.0 + self.drop_pan * 0.5),
        )
    }

    fn synth_lofi_chill(&mut self, t: f64) -> (f32, f32) {
        const CHORDS: [[f32; 4]; 4] = [
            [146.83, 220.00, 261.63, 329.63],
            [196.00, 246.94, 293.66, 349.23],
            [130.81, 196.00, 246.94, 293.66],
            [110.00, 164.81, 196.00, 261.63],
        ];
        let beat_len = 60.0 / 72.0_f64;
        let beat = (t / beat_len) as usize;
        let beat_pos = (t % beat_len) as f32;
        let chord = CHORDS[(beat / 4) % CHORDS.len()];

        let mut keys = 0.0_f32;
        let bar_pos = (t % (beat_len * 4.0)) as f32;
        let chord_tail = ((beat_len as f32 * 4.0 - bar_pos) / 0.04).clamp(0.0, 1.0);
        let chord_env = (bar_pos / 0.06).min(1.0) * chord_tail * (-bar_pos * 0.55).exp();
        for &f in &chord {
            keys += (TAU64 * f as f64 * t).sin() as f32;
        }
        keys *= 0.055 * chord_env;

        let kick = if beat.is_multiple_of(2) && beat_pos < 0.16 {
            let env = (-beat_pos * 22.0).exp();
            let f = 52.0 + 75.0 * (-beat_pos * 30.0).exp();
            (TAU * f * beat_pos).sin() * env * 0.16
        } else {
            0.0
        };

        let n = self.next_noise();
        self.lp_l += (n - self.lp_l) * 0.18;
        let brush = if beat % 2 == 1 && beat_pos < 0.07 {
            self.lp_l * (-beat_pos * 40.0).exp() * 0.08
        } else {
            0.0
        };

        let mix = keys + kick + brush;
        (mix * 0.96, mix * 1.04)
    }

    fn mix_sfx(&mut self, dt: f32) -> (f32, f32) {
        let mut out_l = 0.0_f32;
        let mut out_r = 0.0_f32;
        // Escalar SFX con el volumen general para evitar picos bruscos (M14)
        let sfx_gain = 0.22 + 0.68 * self.target_volume;
        for v in &mut self.sfx_voices {
            let t = v.age;
            let sig = match v.kind {
                SfxKind::PlaceDigit => {
                    let env = (-t * 28.0).exp();
                    (TAU * 520.0 * t).sin() * env * 0.22
                        + (TAU * 1040.0 * t).sin() * env * 0.08
                }
                SfxKind::NoteToggle => {
                    let env = (-t * 50.0).exp();
                    (TAU * 880.0 * t).sin() * env * 0.12
                }
                SfxKind::Error => {
                    let f = if t < 0.10 { 220.0 } else { 185.0 };
                    let env = (-t * 11.0).exp();
                    (TAU * f * t).sin() * env * 0.22
                }
                SfxKind::UnitComplete => {
                    // Sumar todas las notas activas para que su cola resuene completa (M10)
                    const NOTES: [f32; 3] = [523.25, 659.25, 783.99];
                    let mut acc = 0.0_f32;
                    for (i, &freq) in NOTES.iter().enumerate() {
                        let start = i as f32 * 0.11;
                        if t >= start {
                            let local = t - start;
                            let env = (local / 0.008).min(1.0) * (-local * 5.2).exp();
                            acc += (TAU * freq * local).sin() * env * 0.14;
                        }
                    }
                    acc
                }
                SfxKind::Victory => {
                    const NOTES: [f32; 5] = [523.25, 659.25, 783.99, 1046.50, 1318.51];
                    let mut acc = 0.0_f32;
                    for (i, &freq) in NOTES.iter().enumerate() {
                        let start = i as f32 * 0.14;
                        if t >= start {
                            let local = t - start;
                            let env = (local / 0.01).min(1.0) * (-local * 3.8).exp();
                            acc += (TAU * freq * local).sin() * env * 0.13;
                        }
                    }
                    acc
                }
            };
            out_l += sig * sfx_gain;
            out_r += sig * sfx_gain;
            v.age += dt;
        }
        self.sfx_voices.retain(|v| v.age < v.duration);
        (sanitize(out_l), sanitize(out_r))
    }

    pub fn next_stereo_sample(&mut self) -> (f32, f32) {
        let dt = 1.0 / self.sample_rate;
        let t = self.time;
        self.time += dt as f64;

        // Rampa de volumen independiente de la frecuencia de muestreo (~35ms)
        let ramp = (dt / 0.035).clamp(0.0, 1.0);
        let desired = if self.music_enabled {
            self.target_volume
        } else {
            0.0
        };
        self.current_volume += (desired - self.current_volume) * ramp;

        // Fundido suave al cambiar de pista (~40ms, M10)
        let fade_step = dt / 0.04;
        if let Some(next_t) = self.pending_track {
            self.track_fade = (self.track_fade - fade_step).max(0.0);
            if self.track_fade <= 0.001 {
                self.track = next_t;
                self.pending_track = None;
            }
        } else if self.track_fade < 1.0 {
            self.track_fade = (self.track_fade + fade_step).min(1.0);
        }

        let gain = self.track.gain();
        let (mut raw_l, mut raw_r) = if self.current_volume > 0.0005 && self.track_fade > 0.0005 {
            match self.track {
                MusicTrack::SakuraKoto => self.synth_sakura_koto(t),
                MusicTrack::CalmFocus => self.synth_calm_focus(t),
                MusicTrack::DeepFocus => self.synth_deep_focus(t, dt),
                MusicTrack::ForestAnimals => self.synth_forest_animals(t, dt),
                MusicTrack::ZenRain => self.synth_zen_rain(t, dt),
                MusicTrack::LoFiChill => self.synth_lofi_chill(t),
            }
        } else {
            (0.0, 0.0)
        };

        raw_l = sanitize(raw_l * gain * self.track_fade);
        raw_r = sanitize(raw_r * gain * self.track_fade);

        // Reverb / delay estéreo protegido contra NaN (C1)
        let dl = sanitize(self.delay_l[self.delay_pos_l]);
        let dr = sanitize(self.delay_r[self.delay_pos_r]);
        self.delay_lp_l = sanitize(self.delay_lp_l + (dl - self.delay_lp_l) * 0.35);
        self.delay_lp_r = sanitize(self.delay_lp_r + (dr - self.delay_lp_r) * 0.35);
        self.delay_l[self.delay_pos_l] = sanitize(raw_l + self.delay_lp_r * 0.28);
        self.delay_r[self.delay_pos_r] = sanitize(raw_r + self.delay_lp_l * 0.28);
        self.delay_pos_l = (self.delay_pos_l + 1) % self.delay_l.len();
        self.delay_pos_r = (self.delay_pos_r + 1) % self.delay_r.len();

        let music_l = (raw_l + dl * 0.28) * self.current_volume;
        let music_r = (raw_r + dr * 0.28) * self.current_volume;

        let (sfx_l, sfx_r) = self.mix_sfx(dt);
        let out_l = sanitize((music_l + sfx_l).tanh());
        let out_r = sanitize((music_r + sfx_r).tanh());

        let peak = out_l.abs().max(out_r.abs());
        self.level_meter = sanitize(self.level_meter * 0.998 + peak * 0.002);
        (out_l, out_r)
    }
}

pub struct AudioEngine {
    state: Arc<Mutex<SynthState>>,
    _stream: Option<Stream>,
}

impl AudioEngine {
    pub fn new(track: MusicTrack, enabled: bool, volume: f32, sfx_enabled: bool) -> Self {
        let initial_state = Arc::new(Mutex::new(SynthState::new(
            44_100.0,
            track,
            enabled,
            volume,
            sfx_enabled,
        )));

        let stream = Self::try_open_stream(Arc::clone(&initial_state)).ok();
        Self {
            state: initial_state,
            _stream: stream,
        }
    }

    fn try_open_stream(state: Arc<Mutex<SynthState>>) -> Result<Stream, String> {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or_else(|| String::from("sin dispositivo de audio"))?;
        let supported = device
            .default_output_config()
            .map_err(|e| e.to_string())?;
        let sample_rate = supported.sample_rate().0 as f32;
        if let Ok(mut guard) = state.lock() {
            let track = guard.track;
            let enabled = guard.music_enabled;
            let vol = guard.target_volume;
            let sfx = guard.sfx_enabled;
            *guard = SynthState::new(sample_rate, track, enabled, vol, sfx);
        }

        let channels = supported.channels() as usize;
        let err_fn = |_err| {};
        let stream = match supported.sample_format() {
            SampleFormat::F32 => {
                Self::build_typed_stream::<f32>(&device, &supported.into(), channels, state, err_fn)?
            }
            SampleFormat::I16 => {
                Self::build_typed_stream::<i16>(&device, &supported.into(), channels, state, err_fn)?
            }
            SampleFormat::U16 => {
                Self::build_typed_stream::<u16>(&device, &supported.into(), channels, state, err_fn)?
            }
            _ => return Err(String::from("formato de audio no soportado")),
        };
        stream.play().map_err(|e| e.to_string())?;
        Ok(stream)
    }

    fn build_typed_stream<T>(
        device: &cpal::Device,
        config: &cpal::StreamConfig,
        channels: usize,
        state: Arc<Mutex<SynthState>>,
        err_fn: impl FnMut(cpal::StreamError) + Send + 'static,
    ) -> Result<Stream, String>
    where
        T: SizedSample + FromSample<f32>,
    {
        device
            .build_output_stream(
                config,
                move |data: &mut [T], _| {
                    if let Ok(mut guard) = state.try_lock() {
                        for frame in data.chunks_mut(channels.max(1)) {
                            let (l, r) = guard.next_stereo_sample();
                            if channels == 1 {
                                frame[0] = T::from_sample((l + r) * 0.5);
                            } else {
                                frame[0] = T::from_sample(l);
                                frame[1] = T::from_sample(r);
                                for ch in frame.iter_mut().skip(2) {
                                    *ch = T::from_sample(0.0);
                                }
                            }
                        }
                    } else {
                        for sample in data.iter_mut() {
                            *sample = T::from_sample(0.0);
                        }
                    }
                },
                err_fn,
                None,
            )
            .map_err(|e| e.to_string())
    }

    pub fn set_track(&self, track: MusicTrack) {
        if let Ok(mut guard) = self.state.lock() {
            guard.set_track(track);
        }
    }

    pub fn set_enabled(&self, enabled: bool) {
        if let Ok(mut guard) = self.state.lock() {
            guard.set_enabled(enabled);
        }
    }

    pub fn set_volume(&self, volume: f32) {
        if let Ok(mut guard) = self.state.lock() {
            guard.set_volume(volume);
        }
    }

    pub fn set_sfx_enabled(&self, enabled: bool) {
        if let Ok(mut guard) = self.state.lock() {
            guard.set_sfx_enabled(enabled);
        }
    }

    pub fn play_sfx(&self, kind: SfxKind) {
        if let Ok(mut guard) = self.state.lock() {
            guard.play_sfx(kind);
        }
    }

    pub fn meter_level(&self) -> f32 {
        self.state
            .try_lock()
            .map(|g| g.meter_level())
            .unwrap_or(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn track_codes_and_cycling() {
        for track in MusicTrack::ALL {
            assert_eq!(MusicTrack::from_code(track.code()), track);
            assert_eq!(track.next().prev(), track);
        }
    }

    #[test]
    fn all_tracks_produce_bounded_non_silent_audio() {
        for track in MusicTrack::ALL {
            let mut synth = SynthState::new(44_100.0, track, true, 0.7, false);
            let mut peak = 0.0_f32;
            for _ in 0..4096 {
                let (l, r) = synth.next_stereo_sample();
                assert!(l.is_finite() && r.is_finite());
                assert!((-1.0..=1.0).contains(&l) && (-1.0..=1.0).contains(&r));
                peak = peak.max(l.abs()).max(r.abs());
            }
            assert!(
                peak > 0.005,
                "la pista {track:?} no produjo audio suficiente ({peak})"
            );
        }
    }

    #[test]
    fn forest_animals_60s_no_nan_44k_and_48k() {
        for sr in [44_100.0_f32, 48_000.0_f32] {
            let mut synth = SynthState::new(sr, MusicTrack::ForestAnimals, true, 0.8, false);
            let total = (sr * 60.0) as usize;
            for _ in 0..total {
                let (l, r) = synth.next_stereo_sample();
                assert!(l.is_finite() && r.is_finite(), "NaN/Inf detectado en sr={sr}");
                assert!((-1.0..=1.0).contains(&l) && (-1.0..=1.0).contains(&r));
            }
        }
    }

    #[test]
    fn deep_focus_stable_at_large_time() {
        let mut synth = SynthState::new(44_100.0, MusicTrack::DeepFocus, true, 0.7, false);
        synth.time = 3600.0;
        for _ in 0..4096 {
            let (l, r) = synth.next_stereo_sample();
            assert!(l.is_finite() && r.is_finite());
            assert!((-1.0..=1.0).contains(&l) && (-1.0..=1.0).contains(&r));
        }
    }

    #[test]
    fn muted_without_sfx_stays_silent() {
        let mut synth = SynthState::new(44_100.0, MusicTrack::CalmFocus, false, 0.8, false);
        let mut peak = 0.0_f32;
        for _ in 0..1024 {
            let (l, r) = synth.next_stereo_sample();
            peak = peak.max(l.abs()).max(r.abs());
        }
        assert!(peak < 0.001);
    }

    #[test]
    fn all_sfx_produce_bounded_non_silent_audio() {
        let kinds = [
            SfxKind::PlaceDigit,
            SfxKind::NoteToggle,
            SfxKind::Error,
            SfxKind::UnitComplete,
            SfxKind::Victory,
        ];
        for kind in kinds {
            let mut synth = SynthState::new(44_100.0, MusicTrack::SakuraKoto, false, 0.5, true);
            synth.play_sfx(kind);
            let mut peak = 0.0_f32;
            for _ in 0..4096 {
                let (l, r) = synth.next_stereo_sample();
                assert!(l.is_finite() && r.is_finite());
                assert!((-1.0..=1.0).contains(&l) && (-1.0..=1.0).contains(&r));
                peak = peak.max(l.abs()).max(r.abs());
            }
            assert!(peak > 0.01, "SFX {kind:?} no produjo audio");
        }
    }
}
