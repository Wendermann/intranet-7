// Projektor: rozwija taśmę S7 klatka po klatce i oddaje napis gotowy dla ekranu.
typedef unsigned char u8;
enum { W = 320, H = 180, REEL = 65536 };
// Bufory leżą w wolnej pamięci za obrazem programu, żeby plik nie woził przez sieć samych zer.
#define film ((u8 *)0x100000)
#define tape ((u8 *)0x110000)
#define s7 ((u8 *)0x120000)
#define ink ((u8 *)0x128000)

long reel(void) { return (long)tape; }
long inks(void) { return (long)ink; }

// Klatka: znacznik (1 pełna, 2 z paletą), paleta, długość, pary „różnica modulo 7, ile razy”.
long advance(long at, long size) {
    if (at < 0 || at + 3 > size || size > REEL) return -1;
    u8 flags = tape[at++];
    if (flags & 1) for (long i = 0; i < W * H; ++i) film[i] = 0;
    if (flags & 2) for (long i = 0; i < 21; ++i) ink[i] = tape[at++];
    long end = at + 2 + tape[at] + tape[at + 1] * 256, p = 0;
    if (end > size) return -1;
    for (at += 2; at < end;) {
        long d = tape[at] >> 5, n = (tape[at++] & 31) + 1;
        if (n == 32) { n = tape[at] + tape[at + 1] * 256; at += 2; }
        if (n > W * H - p) n = W * H - p;
        if (!d) { p += n; continue; }
        for (; n > 0; --n, ++p) { long v = film[p] + d; film[p] = v > 6 ? v - 7 : v; }
    }
    return end;
}
static long dice(long n) { n = (n ^ (n >> 7)) * 2654435761 & 0xffffffff; return (n ^ (n >> 15)) & 0xffff; }
static void mote(long x, long y, long v) { if (x >= 0 && x < W && y >= 0 && y < H) s7[(y * W + x) / 2] = v; }

// Zużyta taśma: kłaczki i rysy zależą tylko od numeru klatki, więc każdy widzi te same.
long show(long frame) {
    for (long i = 0; i < W * H / 2; ++i) {
        long c = film[2 * i] * 7 + film[2 * i + 1];
        s7[i] = c < 26 ? 'A' + c : 'a' + c - 26;
    }
    for (long k = 0; k < 3; ++k) {
        long r = dice(frame * 8 + k), x = r % W, y = dice(r + frame) % H;
        for (long i = 0; i < 1 + r % 5; ++i) mote(x + (i * (r & 3)) / 2, y + i, k ? 'w' : 'A');
    }
    if (dice(frame / 9) % 4 == 0) for (long x = dice(frame / 9 + 77) % W, y = 0; y < H; ++y) if (dice(y / 9 + frame) % 5) mote(x, y, 'w');
    return (long)s7;
}
