use super::*;

/// Pismo flamastrem: każda litera to kilka pociągnięć. Punkt to dwa znaki, kolumna i wysokość
/// (cyfry 0–9, dalej a = 10…). Linia pisma leży na 4, małe litery sięgają a, wielkie e.
/// Powtórzony punkt zostaje ostrym rogiem, reszta się wygładza.
const LETTERS: &str = "\
a 59 3a 18 06 24 46 59/5a 56 64|b 0e 04/08 2a 58 56 34 05|c 59 3a 08 06 24 55|d 59 3a 08 06 24 56/5e 56 64|\
e 07 57 59 3a 08 06 24 55|f 5d 4e 2d 24/0a 4a|g 59 3a 08 06 25 57/5a 52 30 01|h 0e 04/07 2a 4a 57 54|\
i 1a 14/1d 1d|j 2a 22 10 01/2d 2d|k 0e 04/4a 07 07 54|l 1e 15 24|m 0a 04/07 2a 3a 47 44/47 6a 7a 87 84|\
n 0a 04/07 2a 4a 57 54|o 3a 18 06 24 45 57 5a 3a|p 0a 00/08 2a 58 56 34 05|q 59 3a 08 06 24 57/5a 50 61|\
r 0a 04/07 2a 4a|s 49 2a 08 27 46 34 05|t 2d 26 34 45/0a 4a|u 0a 06 24 46 5a/5a 55 64|v 0a 24 24 4a|\
w 0a 24 24 49 49 64 64 8a|x 0a 54/5a 04|y 0a 26 35/5a 34 10 00|z 0a 5a 5a 04 04 54|\
A 04 3e 3e 64/17 57|B 0e 04/0e 4e 5b 39 09/39 67 54 04|C 6c 4e 1c 08 15 44 65|D 0e 04/0e 4d 69 55 04|\
E 5e 0e 0e 04 04 54/09 49|F 5e 0e 0e 04/09 49|G 6c 4e 1c 08 15 44 65 68 68 48|H 0e 04/6e 64/09 69|I 1e 14|\
J 4e 46 24 06|K 0e 04/5e 08 08 64|L 0e 04 04 54|M 04 0e 0e 47 47 8e 8e 84|N 04 0e 0e 64 64 6e|\
O 4e 1c 08 25 44 66 7a 5d 3e|P 0e 04/0e 4e 6b 49 08|Q 4e 1c 08 25 44 66 7a 5d 3e/46 73|R 0e 04/0e 4e 6b 49 08/38 64|\
S 5d 3e 1d 1b 39 57 45 24 05|T 0e 6e/3e 34|U 0e 07 24 44 67 6e|V 0e 34 34 6e|W 0e 24 24 4b 4b 74 74 9e|\
X 0e 64/6e 04|Y 0e 39 39 6e/39 34|Z 0e 6e 6e 04 04 64|\
0 3e 1b 07 24 46 5a 4d 3e|1 0b 2e 2e 24|2 0c 2e 4d 4b 04 04 54|3 0d 3e 5c 29 29 56 34 05|4 3e 07 07 57/4a 44|\
5 5e 1e 1e 09 3a 57 44 05|6 4e 19 06 24 46 48 29 07|7 0e 5e 5e 14/19 49|8 4d 2e 0c 39 56 34 06 39 5c 4d|\
9 4b 29 0b 2e 4d 4b 34|. 14 14|, 15 02|: 14 14/19 19|; 15 02/19 19|! 1e 17/14 14|? 0c 2e 4d 4b 28 27/24 24|\
- 08 48|– 08 68|— 08 98|( 2f 0b 07 23|) 0f 2b 27 03|\" 0e 0b/2e 2b|„ 05 02/25 22|” 0e 0b/2e 2b|' 0e 0b|/ 04 4e|\
+ 08 48/2a 26|= 07 47/0a 4a|% 04 6e/0d 0d/65 65|# 14 2e/44 5e/07 67/0b 6b|& 64 0c 2e 3c 06 24 57|* 0a 4e/0e 4a/2f 29|\
@ 6a 3b 38 57 6a 65 84 9a 6e 2e 09 15 43 73|_ 02 62|… 14 14/44 44/74 74|< 4c 08 08 44|> 0c 48 48 04|~ 08 2a 48 6a|\
[ 2f 0f 0f 03 03 23|] 0f 2f 2f 23 23 03|{ 3f 1d 1a 09 18 15 33|} 0f 2d 2a 39 28 25 03|\\ 0e 44|| 1f 12|$ 5d 1d 1b 57 45 05/3f 33|^ 0b 2e 2e 4b";
/// Litera z ogonkiem albo kreską: podstawa i dodatkowe pociągnięcie.
const MARKED: &str = "ąa64 52 71 ćc3c 5e ęe44 32 51 łl0a 3c ńn2c 4e óo3c 5e śs2c 4e źz2c 4e żz3d 3d ĄA64 52 71 ĆC4f 6h ĘE54 42 61 \
ŁL09 3c ŃN3f 5h ÓO4f 6h ŚS3f 5h ŹZ3f 5h ŻZ3g 3g";

type Strokes = Vec<Vec<Vec2>>;
/// Szerokość i pociągnięcia w jednostkach, w których wielka litera ma wysokość 1, a linia pisma to 0.
fn table() -> &'static HashMap<char, (f32, Strokes)> {
    static TABLE: std::sync::OnceLock<HashMap<char, (f32, Strokes)>> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let digit = |b: u8| if b < b'a' { b - b'0' } else { b - b'a' + 10 } as f32;
        let stroke = |text: &str| -> Vec<Vec2> {
            let raw: Vec<_> =
                text.split(' ').map(|p| vec2(digit(p.as_bytes()[0]), 4. - digit(p.as_bytes()[1])) / 10.).collect();
            soften(&soften(&raw))
        };
        let mut all = HashMap::new();
        // Kreska pionowa rozdziela wpisy, więc znak `|` poznajemy po pustym początku.
        for item in LETTERS.replace("||", "|\u{1}").split('|') {
            let mut chars = item.chars();
            let Some(name) = chars.next() else { continue };
            let strokes: Strokes = chars.as_str().trim().split('/').map(stroke).collect();
            let wide = strokes.iter().flatten().fold(0f32, |w, p| w.max(p.x));
            all.insert(if name == '\u{1}' { '|' } else { name }, (wide + 0.24, strokes));
        }
        let words: Vec<_> = MARKED.split(' ').collect();
        let mut i = 0;
        while i < words.len() {
            let mut chars = words[i].chars();
            let (name, base) = (chars.next().unwrap(), chars.next().unwrap());
            let mut mark = chars.as_str().to_owned();
            while i + 1 < words.len() && words[i + 1].len() == 2 && words[i + 1].is_ascii() {
                i += 1;
                mark = mark + " " + words[i];
            }
            let (wide, mut strokes) = all[&base].clone();
            strokes.push(stroke(&mark));
            all.insert(name, (wide, strokes));
            i += 1;
        }
        all
    })
}
/// Ścina rogi, ale zostawia końce i punkty powtórzone.
fn soften(line: &[Vec2]) -> Vec<Vec2> {
    if line.len() < 3 {
        return line.to_vec();
    }
    let mut out = vec![line[0]];
    for (i, pair) in line.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        if a == b {
            out.extend([a, b]);
            continue;
        }
        if i > 0 {
            out.push(a + (b - a) * 0.25);
        }
        if i + 2 < line.len() {
            out.push(a + (b - a) * 0.75);
        }
    }
    out.push(line[line.len() - 1]);
    out
}
/// Powtarzalna „przypadkowość" ręki, od -1 do 1.
fn shake(seed: u64) -> f32 {
    let x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    ((x ^ (x >> 29)).wrapping_mul(0xBF58_476D_1CE4_E5B9) >> 40) as f32 / (1u64 << 23) as f32 - 1.
}
fn width(c: char) -> f32 {
    match c {
        ' ' => 0.42,
        _ => table().get(&c).map_or(1., |g| g.0),
    }
}
const LINE: f32 = 1.62;
/// Wiersze mieszczące się w szerokości podanej w wysokościach liter.
fn wrap(text: &str, room: f32) -> Vec<String> {
    let mut lines = vec![String::new()];
    let mut used = 0.;
    for word in text.split_inclusive([' ', '\n']) {
        let bare = word.trim_end();
        let long: f32 = bare.chars().map(width).sum();
        if used > 0. && used + long > room {
            lines.push(String::new());
            used = 0.;
        }
        for c in bare.chars() {
            if used > 0. && used + width(c) > room {
                lines.push(String::new());
                used = 0.;
            }
            lines.last_mut().unwrap().push(c);
            used += width(c);
        }
        if word.ends_with('\n') {
            lines.push(String::new());
            used = 0.;
        } else if word.ends_with(' ') {
            lines.last_mut().unwrap().push(' ');
            used += width(' ');
        }
    }
    lines
}
impl Scene<'_> {
    /// `scrawl(el, x, turn, wide, high, tilt, round, done, ink)`: największe pismo, które mieści się w ramce.
    /// `round` to promień walca o osi poziomej, `turn` kąt środka ramki wokół niej (0 = na wprost).
    /// Przy `round` 0 ramka leży płasko, a `turn` to zwykłe y. `done` od 0 do 1 dopisuje litery.
    pub(super) fn scrawl(&mut self, a: &[Val], c: Color32) -> f32 {
        let n = |i: usize| a[i].num();
        let node = a[0].node();
        let seed = id(&node["u"]);
        let (x, turn, wide, high, tilt, round) = (n(1), n(2), n(3).max(1.), n(4).max(1.), n(5), n(6).max(0.));
        let text: String = typecase::content(node).trim().chars().take(self.budget).collect();
        self.budget -= text.chars().count();
        let (mut low, mut size) = (2f32, high / LINE);
        let fits = |size: f32| wrap(&text, wide / size).len() as f32 * LINE * size <= high + 0.01;
        if !fits(size) {
            for _ in 0..9 {
                let middle = (low + size) / 2.;
                if fits(middle) { low = middle } else { size = middle }
            }
            size = low;
        }
        // Dalej niż ćwierć obrotu ramka jest z tyłu, a o cały obrót dalej to już następny zwój.
        if text.is_empty() || (round > 0. && turn.abs() > std::f32::consts::FRAC_PI_2 + (high + wide * tilt.abs()) / round) {
            return size;
        }
        let f = self.f;
        let (y, near) = if round > 0. { (round * turn.sin(), turn.cos().max(0.)) } else { (turn, 1.) };
        let area = vec2(wide, high * near);
        self.hit(seed, f.child(vec2(x, y), tilt, 1.), Rect::from_center_size(Pos2::ZERO, area), area, near > 0.);
        let lines = wrap(&text, wide / size);
        let letters = (text.chars().count() as f32 * n(7).clamp(0., 1.)).ceil() as usize;
        let thick = (size * 0.15).max(1.1 / f.zoom);
        let (sin, cos) = tilt.sin_cos();
        // Punkt płaskiej ramki na powierzchni walca; None, gdy już za krawędzią.
        let bend = |p: Vec2| {
            let flat = vec2(p.x * cos - p.y * sin, p.x * sin + p.y * cos);
            if round == 0. {
                return Some((vec2(x + flat.x, turn + flat.y), 1.));
            }
            let angle = turn + flat.y / round;
            (angle.abs() < 1.52).then(|| (vec2(x + flat.x, round * angle.sin()), angle.cos()))
        };
        let mut written = 0;
        let top = -(lines.len() as f32) * LINE * size / 2.;
        for (row, line) in lines.iter().enumerate() {
            let long: f32 = line.trim_end().chars().map(width).sum::<f32>() * size;
            let salt = seed.wrapping_mul(131) + row as u64 * 977;
            let mut pen = -long / 2. + (wide - long).max(0.) * 0.22 * shake(salt);
            let rise = 0.018 * shake(salt + 1);
            let base = top + (row as f32 * LINE + 1.18) * size;
            for (i, ch) in line.chars().enumerate() {
                written += 1;
                if written > letters {
                    return size;
                }
                let salt = salt + 7 * i as u64;
                let lift = (0.05 * shake(salt + 2)) * size + pen * rise;
                let (sway, grow) = (0.05 * shake(salt + 3), size * (1. + 0.05 * shake(salt + 4)));
                let place = |p: Vec2| {
                    let p = vec2(p.x - p.y * (0.1 + sway), p.y + p.x * sway) * grow;
                    bend(vec2(pen + p.x, base + lift + p.y))
                };
                if let Some((_, strokes)) = table().get(&ch) {
                    for stroke in strokes {
                        let mut points = Vec::with_capacity(stroke.len());
                        let mut light = 1f32;
                        for (at, deep) in stroke.iter().filter_map(|p| place(*p)) {
                            points.push(f.point(at));
                            light = light.min(deep);
                        }
                        let ink = c.gamma_multiply((light * 2.6).min(1.));
                        let width = thick * f.zoom * (0.55 + 0.45 * light);
                        if points.len() > 1 && points[0].distance(points[points.len() - 1]) + points[0].distance(points[points.len() / 2]) > 0.5 {
                            // Końce wychodzą odrobinę dalej, jak zaokrąglona stalówka.
                            let last = points.len() - 1;
                            let (head, tail) = (points[0] - points[1], points[last] - points[last - 1]);
                            points[0] += head.normalized() * width * 0.3;
                            points[last] += tail.normalized() * width * 0.3;
                            self.p.add(Shape::line(points, Stroke::new(width, ink)));
                        } else if let Some(p) = points.first() {
                            self.p.circle_filled(*p, width * 0.72, ink);
                        }
                    }
                } else if ch != ' '
                    && let Some((at, deep)) = bend(vec2(pen + size * 0.4, base + lift - size * 0.4))
                {
                    self.label(f.child(at, tilt, 1.), &ch.to_string(), size * 1.2, c.gamma_multiply(deep));
                }
                pen += width(ch) * size;
            }
        }
        size
    }
}
#[test]
fn scrawl_fits_and_covers_polish() {
    for c in "zażółć gęślą jaźń ZAŻÓŁĆ GĘŚLĄ JAŹŃ 0123456789 .,:;!?-–—()\"„”'/+=%#&*@_…<>[]{}|\\$^~qvx".replace(' ', "").chars() {
        assert!(table().contains_key(&c), "brak litery {c}");
    }
    let text = "Dziadku, nie wstawaj, septety same się ułożą.";
    for room in [3f32, 8., 20., 200.] {
        for line in wrap(text, room) {
            assert!(line.trim_end().chars().map(width).sum::<f32>() <= room);
        }
        assert_eq!(wrap(text, room).concat(), text);
    }
    assert_eq!(wrap("WWWWWWWWWW", 3.).concat(), "WWWWWWWWWW");
}
