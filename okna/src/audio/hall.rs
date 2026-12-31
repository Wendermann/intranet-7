/// Pogłos sali: osiem linii opóźniających splątanych macierzą Hadamarda, z gasnącą górą pasma.
pub const TAIL: f64 = 3.2;
const LINES: [f64; 8] = [0.0297, 0.0371, 0.0411, 0.0437, 0.0533, 0.0617, 0.0683, 0.0797];
const DECAY: f64 = 2.3;

pub struct Hall {
    lines: [Vec<f32>; 8],
    keep: [f32; 8],
    dull: [f32; 8],
    early: [Vec<f32>; 2],
    at: usize,
    left: usize,
    rate: f64,
}
impl Hall {
    pub fn new(rate: f64) -> Self {
        Self {
            lines: LINES.map(|t| vec![0.; (rate * t) as usize]),
            keep: LINES.map(|t| 10f64.powf(-3. * t / DECAY) as f32),
            dull: [0.; 8],
            early: [0.023, 0.031].map(|t| vec![0.; (rate * t) as usize]),
            at: 0,
            left: 0,
            rate,
        }
    }
    pub fn frame(&mut self, input: [f32; 2]) -> [f32; 2] {
        if input != [0.; 2] {
            self.left = (TAIL * self.rate) as usize;
        }
        // Pusta sala nic nie liczy.
        if self.left == 0 {
            return [0.; 2];
        }
        self.left -= 1;
        self.at += 1;
        let mut send = [0.; 2];
        for i in 0..2 {
            let line = &mut self.early[i];
            let slot = self.at % line.len();
            send[i] = std::mem::replace(&mut line[slot], input[i]);
        }
        let mut wave = [0.; 8];
        for i in 0..8 {
            let x = self.lines[i][self.at % self.lines[i].len()];
            self.dull[i] += (x - self.dull[i]) * 0.42;
            wave[i] = self.dull[i] * self.keep[i];
        }
        let out = [0, 1].map(|i| (wave[i] + wave[i + 2] - wave[i + 4] - wave[i + 6]) * 0.5);
        for step in [1, 2, 4] {
            for i in 0..8 {
                if i & step == 0 {
                    (wave[i], wave[i + step]) = (wave[i] + wave[i + step], wave[i] - wave[i + step]);
                }
            }
        }
        for i in 0..8 {
            let slot = self.at % self.lines[i].len();
            self.lines[i][slot] = wave[i] * 0.353_553 + send[i % 2];
        }
        out
    }
}

#[test]
fn hall_rings_and_rests() {
    let mut hall = Hall::new(44100.);
    hall.frame([1., 0.6]);
    let loud = |hall: &mut Hall| (0..22050).map(|_| hall.frame([0.; 2])).map(|[l, r]| l * l + r * r).sum::<f32>();
    let parts: Vec<_> = (0..8).map(|_| loud(&mut hall)).collect();
    assert!(parts.windows(2).all(|p| p[1] < p[0] || p[0] == 0.), "{parts:?}");
    // Pogłos gaśnie o około 60 dB w dwie sekundy z kawałkiem, a potem sala milknie zupełnie.
    let drop = 10. * (parts[3] / parts[0]).log10();
    assert!((-50. ..-25.).contains(&drop), "{drop} dB");
    assert_eq!(parts[7], 0.);
}
