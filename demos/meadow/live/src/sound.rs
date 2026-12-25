use plush_animalese::{Note, Synth, Tone, Viseme, Voice, note};
use plushspec::PlushMood;
use stage::props::chance;

const SCALE: [f32; 5] = [1.0, 1.125, 1.25, 1.5, 1.667];
const PLUCK: f32 = 294.0;
const WORDS: [(&str, f32); 3] = [("hey hello", 430.0), ("oh wow", 520.0), ("mimi", 340.0)];
const NOTES: u32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sound {
    Wind(u32),
    Spread(u32),
    Voice(u32),
    Step(u32),
    Splash,
}

fn step_up(note: u32) -> f32 {
    let (octave, step) = (note / 5, usize::try_from(note % 5).unwrap_or(0));
    SCALE.get(step).copied().unwrap_or(1.0) * if octave % 2 == 0 { 1.0 } else { 2.0 }
}

fn chime(hz: f32, seconds: f32, gain: f32) -> Note {
    Note { tone: Tone::Chime, start_hz: hz, end_hz: hz, formants_hz: [hz, hz], seconds, gain, mouth: Viseme::default() }
}

fn long(seconds: f32, rate: f32) -> usize {
    (0_u16..).step_by(16).take_while(|step| f32::from(*step) < seconds * rate).count() * 16
}

fn played(notes: &[(Note, f32)], rate: f32) -> Vec<f32> {
    let mut synth = Synth::new(rate);
    let mut out = Vec::new();
    for (note, lasts) in notes {
        let from = out.len();
        out.resize(from + long(*lasts, rate), 0.0);
        synth.play(note);
        synth.render(out.get_mut(from..).unwrap_or_default());
    }
    out
}

fn spoken(words: &str, pitch_hz: f32, rate: f32) -> Vec<f32> {
    let voice = Voice { pitch_hz };
    let quiet = chime(1.0, 0.0, 0.0);
    let notes = words.chars().zip(0_u8..).map(|(letter, step)| {
        let made = note(letter, PlushMood::Happy, &voice, Some('!'), chance(f32::from(step) + pitch_hz));
        (made.unwrap_or(quiet), 0.074)
    });
    played(&notes.collect::<Vec<_>>(), rate)
}

fn rustle(seconds: f32, dull: f32, loud: f32, salt: f32, rate: f32) -> Vec<f32> {
    let count = long(seconds, rate);
    let (mut low, mut lower, mut left) = (0.0, 0.0, 1.0);
    let fades = (-7.0 / (seconds * rate)).exp();
    let noise = (0_u16..).cycle().take(count).map(|step| chance(f32::from(step) * 0.37 + salt) * 2.0 - 1.0);
    let heard = noise.zip(0_u16..).map(|(noise, step)| {
        left *= fades;
        low += (noise - low) * dull;
        lower += (low - lower) * dull;
        lower * left * loud * (f32::from(step) / 90.0).min(1.0)
    });
    heard.collect()
}

impl Sound {
    pub(crate) const ALL: u32 = NOTES * 2 + 3 + 3 + 1;

    pub(crate) fn number(self) -> u32 {
        match self {
            Self::Wind(note) => note % NOTES,
            Self::Spread(note) => NOTES + note % NOTES,
            Self::Voice(who) => NOTES * 2 + who % 3,
            Self::Step(foot) => NOTES * 2 + 3 + foot % 3,
            Self::Splash => Self::ALL - 1,
        }
    }

    fn numbered(number: u32) -> Option<Self> {
        let all = (0..NOTES).flat_map(|n| [Self::Wind(n), Self::Spread(n)]);
        let all = all.chain((0..3).flat_map(|n| [Self::Voice(n), Self::Step(n)])).chain([Self::Splash]);
        all.into_iter().find(|sound| sound.number() == number)
    }

    fn samples(self, rate: f32) -> Vec<f32> {
        match self {
            Self::Wind(n) => played(&[(chime(PLUCK * step_up(n), 0.16, 0.16), 0.17)], rate),
            Self::Spread(n) => {
                let hz = PLUCK * 2.0 * step_up(n);
                played(&[(chime(hz, 0.08, 0.10), 0.07), (chime(hz * 1.5, 0.7, 0.13), 0.72)], rate)
            }
            Self::Voice(who) => {
                let said = usize::try_from(who).ok().and_then(|who| WORDS.get(who));
                said.map_or_else(Vec::new, |(words, pitch)| spoken(words, *pitch, rate))
            }
            Self::Step(foot) => rustle(0.09, 0.16, 1.1, if foot == 0 { 3.1 } else { 71.7 }, rate),
            Self::Splash => rustle(0.42, 0.34, 0.9, 11.0, rate),
        }
    }
}

pub(crate) fn made(number: u32, rate: f32) -> Vec<f32> {
    let rate = rate.clamp(8_000.0, 96_000.0);
    Sound::numbered(number).map_or_else(Vec::new, |sound| sound.samples(rate))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_is_heard_never_harsh_and_ends_quietly() {
        for number in 0..Sound::ALL {
            let samples = made(number, 44_100.0);
            let loudest = samples.iter().fold(0.0_f32, |most, one| most.max(one.abs()));
            let seconds = f32::from(u16::try_from(samples.len() / 44).unwrap()) / 1000.0;
            assert!((0.02..0.8).contains(&loudest), "{number}: {loudest}");
            assert!((0.05..1.2).contains(&seconds), "{number}: {seconds}");
            assert!(samples.last().unwrap().abs() < 0.01, "{number}");
        }
        assert_eq!(made(Sound::ALL, 44_100.0), Vec::<f32>::new());
    }

    #[test]
    fn notes_climb() {
        let climbs: Vec<f32> = (0..NOTES).map(step_up).collect();
        assert!(climbs.is_sorted());
    }
}
