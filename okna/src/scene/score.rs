//! Nuty widziane przez scenę: kto w tej chwili gra, jak głośno i jak wysoko.
use crate::{id, list, s};
use serde_json::Value;
use std::collections::HashMap;

struct Note {
    start: f64,
    end: f64,
    pitch: f32,
    loud: [f32; 2],
}
/// Partytura jednego elementu, na tej samej osi czasu co dźwięk.
#[derive(Default)]
struct Score {
    base: Option<f64>,
    parts: HashMap<String, Vec<Note>>,
}
#[derive(Default)]
pub struct Scores {
    nodes: HashMap<u64, Score>,
    pub now: f64,
}
/// Tyle przeszłości zostaje dla śladów melodii.
const MEMORY: f64 = 16.;
/// Niewielkie przesunięcia wejść muzyków nadal tworzą jeden akord.
const CHORD: f64 = 0.04;

fn struck(name: &str) -> Option<f64> {
    Some(match name {
        "harfa" => 0.7,
        "kotly" => 0.5,
        "wiolonczele_pizz" => 0.3,
        "skrzypce_spic" => 0.16,
        _ => return None,
    })
}
impl Scores {
    pub fn clear(&mut self) {
        self.nodes.clear();
    }
    /// Ta sama zasada co w głośniku: pierwszy takt zaczyna za 1,5 s, a spóźniony przesuwa bazę.
    pub fn receive(&mut self, msg: &Value) {
        let now = self.now;
        let score = self.nodes.entry(id(&msg["node"])).or_default();
        let from = match msg["t0"].as_f64() {
            None => now,
            Some(t0) => {
                let base = score.base.get_or_insert(now + 1.5 - t0);
                if *base + t0 < now {
                    *base = now + 1.5 - t0;
                }
                *base + t0
            }
        };
        for n in list(&msg["notes"]) {
            let [Some(at), Some(long), Some(pitch), Some(loud)] = [0, 1, 3, 4].map(|i| n[i].as_f64()) else {
                continue;
            };
            let last = n[6].as_f64().unwrap_or(loud);
            score.parts.entry(s(&n[2]).into()).or_default().push(Note {
                start: from + at,
                end: from + at + long,
                pitch: pitch as f32,
                loud: [loud as f32, last as f32],
            });
        }
        for notes in score.parts.values_mut() {
            notes.sort_by(|a, b| a.start.total_cmp(&b.start));
            // Zachowaj ostatni akord sprzed okna, nawet jeśli kolejne nuty są jeszcze w przyszłości.
            let cutoff = now - MEMORY;
            let old = notes.partition_point(|n| n.start < cutoff);
            if old > 0 {
                let chord = notes[old - 1].start - CHORD;
                notes.retain(|n| n.start >= chord || n.end >= cutoff);
            }
        }
    }
    fn part(&self, node: u64, name: &str) -> &[Note] {
        let own = self.nodes.get(&node).and_then(|score| score.parts.get(name));
        // Element bez własnych nut słyszy to, co gra strona.
        own.or_else(|| self.nodes.values().find_map(|score| score.parts.get(name))).map_or(&[], Vec::as_slice)
    }
    /// Głośność instrumentu 0–1 w chwili `ago` sekund temu, razem z wybrzmiewaniem.
    pub fn loud(&self, node: u64, name: &str, ago: f32) -> f32 {
        let (t, fade) = (self.now - ago as f64, struck(name));
        let notes = self.part(node, name);
        let past = notes.partition_point(|n| n.start <= t);
        notes[..past].iter().rev().take(24).fold(0., |top: f32, n| {
            let (age, long) = (t - n.start, (n.end - n.start).max(0.01));
            let shape = match fade {
                Some(fade) => (-age / fade).exp(),
                None => (age / 0.05).min(1. - (t - n.end) / 0.14).clamp(0., 1.),
            };
            top.max((n.loud[0] + (n.loud[1] - n.loud[0]) * (age / long).min(1.) as f32) * shape as f32)
        })
    }
    /// Wysokość (MIDI) ostatniego dźwięku w chwili `ago` sekund temu; z akordu najwyższy. Brak nut = 0.
    pub fn pitch(&self, node: u64, name: &str, ago: f32) -> f32 {
        let notes = self.part(node, name);
        let past = notes.partition_point(|n| n.start <= self.now - ago as f64);
        let Some(last) = notes[..past].last() else { return 0. };
        let from = last.start - CHORD;
        notes[..past].iter().rev().take_while(|n| n.start >= from).fold(0., |top: f32, n| top.max(n.pitch))
    }
}

#[test]
fn pitch_waits_for_the_first_note_and_remembers_the_last_chord() {
    use serde_json::json;
    let mut scores = Scores::default();
    scores.receive(&json!({"node":5,"t0":0,"notes":[[0,1,"flet",76,0.5],[0.02,1,"flet",72,0.4]]}));
    assert_eq!(scores.pitch(6, "flet", 0.), 0.);
    assert_eq!(scores.pitch(6, "flet", -1.6), 76.);
    scores.now = 20.;
    scores.receive(&json!({"node":5,"t0":20,"notes":[[0,1,"flet",60,0.5]]}));
    assert_eq!(scores.pitch(6, "flet", 0.), 76.);
    assert_eq!(scores.pitch(6, "flet", -1.5), 60.);
    scores.clear();
    assert_eq!(scores.pitch(6, "flet", -1.5), 0.);
}

#[test]
fn follows_the_music() {
    use serde_json::json;
    let mut scores = Scores { now: 10., ..Default::default() };
    let notes = json!([[0, 1, "flet", 72, 0.4, null, 0.8], [1, 0.5, "flet", 76, 0.5], [0, 1, "harfa", 60, 0.6]]);
    scores.receive(&json!({"t":"notes","node":5,"t0":2.0,"notes":notes}));
    assert_eq!((scores.loud(5, "flet", 0.), scores.loud(6, "rog", 0.), scores.pitch(5, "oboj", 0.)), (0., 0., 0.));
    scores.now = 12.;
    assert!((scores.loud(5, "flet", 0.) - 0.6).abs() < 0.01);
    assert_eq!(scores.loud(6, "flet", 0.), scores.loud(5, "flet", 0.));
    assert!(scores.loud(5, "harfa", 0.) < scores.loud(5, "harfa", 0.4));
    // Przeszłość i to, co już dopłynęło na przyszłość, czyta się tak samo.
    assert_eq!([0., -0.6, -3.].map(|ago| scores.pitch(5, "flet", ago)), [72., 76., 76.]);
    assert_eq!(scores.loud(5, "flet", -3.), 0.);
    scores.receive(&json!({"t":"notes","node":5,"t0":4.0,"notes":[[0, 1, "flet", 60, 0.4]]}));
    scores.now = 14.;
    assert_eq!((scores.pitch(5, "flet", 0.), scores.pitch(5, "flet", 1.)), (60., 76.));
}
