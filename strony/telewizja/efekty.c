// Pięć kanałów demosceny i obrazki do wiadomości. Same liczby całkowite, siedem barw.
typedef unsigned char u8;
typedef unsigned short u16;

enum { W = 128, H = 128, PW = 96, PH = 60, TILE = 64 };
// Duże tablice leżą w wolnej pamięci za obrazem programu, żeby plik nie woził przez sieć samych zer.
#define view ((u8 *)0x100000)
#define photo ((u8 *)0x104000)
#define tile ((u8 *)0x106000)
#define s7 ((u8 *)0x108000)
#define far ((u8 *)0x10c000)
#define bend ((u8 *)0x110000)
#define deep ((u16 *)0x114000)
#define heat ((u8 (*)[66])0x11c000)
#define sine ((short *)0x11e000)
static u8 half[H];
static const u8 bayer[16] = {0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5};

// Obraz, na którym rysują kreski, koła i litery.
static u8 *dst = view;
static long dw = W, dh = H;

static long S(long a) { return sine[a & 1023]; }
static long C(long a) { return sine[(a + 256) & 1023]; }
static long absl(long a) { return a < 0 ? -a : a; }
static long min(long a, long b) { return a < b ? a : b; }
static long max(long a, long b) { return a > b ? a : b; }
static long clamp(long a, long lo, long hi) { return max(lo, min(a, hi)); }
static unsigned long hash(unsigned long a, unsigned long b) {
    unsigned long h = a * 0x9E3779B97F4A7C15UL ^ (b + 0x632BE59BD9B4E019UL) * 0xD6E8FEB86659FD93UL;
    h = (h ^ h >> 32) * 0xD6E8FEB86659FD93UL;
    return h ^ h >> 29;
}
static long root(long n) {
    long r = 0;
    for (long b = 1L << 12; b; b >>= 1)
        if ((r + b) * (r + b) <= n) r += b;
    return r;
}

// Tablice liczone w czterech kawałkach, żeby zmieścić się w limicie kroków.
void setup(long part) {
    if (!part) {
        for (long i = 0; i < 1024; ++i) {
            long x = i & 511, p = x * (512 - x) >> 2;
            long v = 1024 * 16 * p / (5 * 65536 - 4 * p);
            sine[i] = i < 512 ? v : -v;
        }
        for (long y = 0; y < H; ++y) {
            long d = 2 * y - H + 1;
            half[y] = root(max(0, W * W - d * d)) / 2;
        }
    }
    for (long y = part * 32; y < part * 32 + 32; ++y)
        for (long x = 0; x < 128; ++x) {
            long a = 2 * x + 1, b = 2 * y + 1, r = root(4 * (a * a + b * b));
            long lo = min(a, b), hi = max(a, b), z = lo * 256 / hi;
            long turn = z * (128 + 45 * (256 - z) / 256) / 256;
            far[y * 128 + x] = min(r / 4, 255);
            bend[y * 128 + x] = b > a ? 256 - max(turn, 1) : turn;
            deep[y * 128 + x] = 60000 / max(r, 6);
        }
}
// Kodek S7: dwa piksele na znak, więc strona dostaje gotowy napis dla okna.
static u8 *pack(const u8 *from, long n) {
    for (long i = 0; i < n / 2; ++i) {
        long c = from[2 * i] * 7 + from[2 * i + 1];
        s7[i] = c < 26 ? 'A' + c : 'a' + c - 26;
    }
    return s7;
}
static long level(long v, long x, long y) { return (v + bayer[(y & 3) * 4 + (x & 3)]) >> 4; }
static void dot(long x, long y, long c) {
    if (x >= 0 && y >= 0 && x < dw && y < dh) dst[y * dw + x] = c;
}
static void box(long x, long y, long w, long h, long c) {
    for (long j = max(y, 0); j < min(y + h, dh); ++j)
        for (long i = max(x, 0); i < min(x + w, dw); ++i) dst[j * dw + i] = c;
}
static void oval(long x, long y, long rx, long ry, long c) {
    for (long j = -ry; j <= ry; ++j) {
        long w = root(max(0, ry * ry + ry - j * j)) * rx / max(ry, 1);
        box(x - w, y + j, 2 * w + 1, 1, c);
    }
}
static void line(long x, long y, long u, long v, long fat, long c) {
    long n = max(max(absl(u - x), absl(v - y)), 1);
    for (long i = 0; i <= n; ++i) box(x + (u - x) * i / n - fat / 2, y + (v - y) * i / n - fat / 2, fat, fat, c);
}

// Litery 5×7: A–Z, 0–9 i znaki. Druga liczba w parze to kreska, kropka, ogonek albo przekreślenie.
static const u8 glyphs[][7] = {
    {14, 17, 17, 31, 17, 17, 17}, {30, 17, 17, 30, 17, 17, 30}, {14, 17, 16, 16, 16, 17, 14}, {30, 17, 17, 17, 17, 17, 30},
    {31, 16, 16, 30, 16, 16, 31}, {31, 16, 16, 30, 16, 16, 16}, {14, 17, 16, 23, 17, 17, 15}, {17, 17, 17, 31, 17, 17, 17},
    {14, 4, 4, 4, 4, 4, 14},      {7, 2, 2, 2, 2, 18, 12},      {17, 18, 20, 24, 20, 18, 17}, {16, 16, 16, 16, 16, 16, 31},
    {17, 27, 21, 21, 17, 17, 17}, {17, 25, 21, 19, 17, 17, 17}, {14, 17, 17, 17, 17, 17, 14}, {30, 17, 17, 30, 16, 16, 16},
    {14, 17, 17, 17, 21, 18, 13}, {30, 17, 17, 30, 20, 18, 17}, {15, 16, 16, 14, 1, 1, 30},   {31, 4, 4, 4, 4, 4, 4},
    {17, 17, 17, 17, 17, 17, 14}, {17, 17, 17, 17, 10, 10, 4},  {17, 17, 17, 21, 21, 27, 17}, {17, 10, 4, 4, 4, 10, 17},
    {17, 17, 10, 4, 4, 4, 4},     {31, 1, 2, 4, 8, 16, 31},     {14, 17, 19, 21, 25, 17, 14}, {4, 12, 4, 4, 4, 4, 14},
    {14, 17, 1, 6, 8, 16, 31},    {30, 1, 1, 14, 1, 1, 30},     {2, 6, 10, 18, 31, 2, 2},     {31, 16, 30, 1, 1, 17, 14},
    {6, 8, 16, 30, 17, 17, 14},   {31, 1, 2, 4, 4, 4, 4},       {14, 17, 17, 14, 17, 17, 14}, {14, 17, 17, 15, 1, 2, 12},
    {0, 0, 0, 0, 0, 0, 0},        {0, 0, 0, 0, 0, 12, 12},      {0, 0, 0, 0, 12, 4, 8},       {4, 4, 4, 4, 4, 0, 4},
    {14, 17, 1, 6, 4, 0, 4},      {0, 12, 12, 0, 12, 12, 0},    {0, 0, 0, 31, 0, 0, 0},       {0, 4, 4, 31, 4, 4, 0},
};
static void letter(long x, long y, long g, long mark, long k, long c) {
    for (long r = 0; r < 7; ++r)
        for (long i = 0; i < 5; ++i)
            if (glyphs[g % 44][r] >> (4 - i) & 1) box(x + i * k, y + r * k, k, k, c);
    if (mark == 1) line(x + 2 * k, y - k, x + 3 * k, y - 2 * k, k, c);
    if (mark == 2) box(x + 2 * k, y - 2 * k, k, k, c);
    if (mark == 3) line(x + 3 * k, y + 7 * k, x + 4 * k, y + 8 * k, k, c);
    if (mark == 4) line(x, y + 4 * k, x + 3 * k, y + 2 * k, k, c);
}
static u8 text[512];
u8 *words(void) { return text; }

// Kanał 2: plazma, krople jak w lampie z lawą i kręgi na wodzie, co osiem taktów następne.
static long plasma_at(long x, long y, long t, long cx, long cy) {
    long v = S(x * 7 + t) + S(y * 6 - t * 3 / 4) + S((x + y) * 5 + t / 2) + S(far[absl(y - cy) * 128 + absl(x - cx)] * 9 - t);
    return (v + 4096 + t * 6) * 3 >> 6;
}
u8 *plasma(long ms, long beat) {
    static const u8 heavy[5] = {15, 10, 12, 8, 9};
    long t = ms / 5, act = beat / 256 / 32 % 3, next = (act + 1) % 3, phase = beat % 8192;
    long fresh = phase > 7168 ? (phase - 7168) / 64 : 0, kick = max(0, 160 - beat % 256) / 40;
    long bx[5], by[5], cx = 64 + S(t) / 22, cy = 64 + C(t * 5 / 4) / 24, ex = 64 - S(t * 3 / 4) / 20, ey = 64 + S(t * 3 / 2) / 26;
    for (long i = 0; i < 5; ++i) {
        bx[i] = 64 + S(t * (3 + i) / 6 + i * 311) / 25;
        by[i] = 66 + C(t * (5 + i % 3) / 5 + i * 173) / 19;
    }
    for (long y = 0; y < H; ++y)
        for (long x = 64 - half[y]; x < 64 + half[y]; ++x) {
            long show = fresh && fresh > bayer[(y >> 1 & 3) * 4 + (x >> 1 & 3)] ? next : act, c;
            if (show == 0) {
                c = level(plasma_at(x, y, t, cx, cy), x, y) % 7;
            } else if (show == 1) {
                long f = 0;
                for (long i = 0; i < 5; ++i) {
                    long dx = x - bx[i], dy = y - by[i], r = heavy[i] + kick;
                    f += r * r * 64 / (dx * dx + dy * dy + 8);
                }
                c = f < 58 ? level(f / 3 + (H - y) / 16, x, y) : min(level(f - 14, x, y), 6);
            } else {
                long a = far[absl(y - cy) * 128 + absl(x - cx)], b = far[absl(y - ey) * 128 + absl(x - ex)];
                c = ((a + t / 9) / 9 ^ (b + t / 9) / 9) & 1 ? level(16 + min(a, 95) * 3 / 4, x, y) : (((a + b) / 9 + t / 40) % 7);
            }
            view[y * W + x] = c;
        }
    return pack(view, W * H);
}

// Kanał 3: jazda środkiem skręconego kabla. Na żyłach siedzą bity, a co takt mija nas pakiet.
u8 *tunnel(long ms, long beat) {
    static const u8 skin[8][3] = {{2, 3, 3}, {1, 5, 6}, {1, 4, 4}, {1, 5, 6}, {2, 3, 3}, {1, 5, 6}, {1, 4, 4}, {1, 5, 6}};
    long t = ms / 6, cx = 64 + S(t * 3 / 4) / 36, cy = 64 + C(t) / 40, ride = ms * 2 / 5, sway = S(ms / 14) / 5;
    long ring = 5200 * (256 - beat % 256) / 256;
    for (long y = 0; y < H; ++y)
        for (long x = 64 - half[y]; x < 64 + half[y]; ++x) {
            long dx = x - cx, dy = y - cy, i = min(absl(dy), 127) * 128 + min(absl(dx), 127);
            long a = bend[i], z = deep[i], r = far[i], c;
            if (dx < 0) a = 512 - a;
            if (dy < 0) a = 1024 - a;
            long glow = z - ring;
            z += ride;
            a = (a + z / 6 + sway) & 1023;
            long strand = a >> 7, p = a & 127, hump = 64 - absl(p - 64);
            c = hump < 9 ? 0 : skin[strand][hump > 48 ? 2 : hump * 3 / 72 > 0];
            long cell = z >> 7, row = (z & 127) / 14, col = (p - 30) / 14;
            if (strand & 1 && p >= 30 && col < 5 && row < 7 && r > 20) {
                long bit = hash(cell, strand) % 9;
                if (bit < 7 && glyphs[26 + bit][6 - row] >> col & 1) c = 0;
            }
            if (glow > -r * 3 && glow < r * 3 && r > 4) c = glow > -r && glow < r ? 6 : 5;
            long fog = r * 5 + bayer[(y & 3) * 4 + (x & 3)] * 4;
            view[y * W + x] = fog < 60 ? 0 : fog < 130 && c > 1 ? 1 : c;
        }
    return pack(view, W * H);
}

// Kanał 4: ogień w kominku. Płomień po 64 klatkach nie pamięta początku, więc u wszystkich jest ten sam.
void burn(long frame, long fuel) {
    for (long y = 1; y < 63; ++y)
        for (long x = 1; x < 65; ++x) {
            long wind = S(frame * 7 + y * 31), n = hash(frame * 64 + y, x) & 15, at = clamp(x + (wind > 600) - (wind < -600), 1, 64);
            long v = heat[y + 1][at - 1] + heat[y + 1][at] + heat[y + 1][at + 1] + heat[y + 2][x];
            v = v / 4 - 1 - (n < 6) - (n < 2) * 4;
            heat[y][x] = max(v, 0);
        }
    for (long x = 1; x < 65; ++x) {
        long edge = absl(x - 33), v = hash(frame / 2, x / 3) % 90 + fuel - edge * edge / 5 + S(x * 60 + frame * 13) / 30;
        heat[63][x] = heat[64][x] = edge > 25 ? 0 : clamp(v, 0, 127);
    }
}
u8 *hearth(long frame) {
    for (long y = 0; y < H; ++y) {
        long course = y / 9, seam = y % 9 == 0;
        for (long x = 64 - half[y]; x < 64 + half[y]; ++x) {
            long sy = min((y + 16) / 2, 62), sx = x / 2 + 1;
            long v = (heat[sy][sx] + heat[sy][sx + (x & 1)]) * 5 / 8, c = min(level(v - 6, x, y), 6);
            long joint = seam || (x + course % 2 * 9) % 18 == 0, lit = 100 - far[absl(y - 72) * 128 + absl(x - 64)];
            if (c < 1) c = !joint && lit * 16 / 90 > bayer[(y & 3) * 4 + (x & 3)];
            view[y * W + x] = max(c, 0);
        }
    }
    dst = view, dw = W, dh = H;
    for (long i = 0; i < 9; ++i) {
        unsigned long h = hash(i, (frame + i * 7) / 40);
        long age = (frame + i * 7) % 40, x = 64 + (long)(h % 60) - 30 + S(age * 20 + i * 90) / 160, y = 80 - age * (2 + i % 2);
        if (age < 34) dot(x, y, age < 16 ? 6 : 4), dot(x + 1, y, age < 9 ? 5 : 3);
    }
    for (long i = 0; i < 3; ++i) {
        long x = i == 2 ? 60 : 40 + i * 42, y = i == 2 ? 78 : 89, tilt = i == 2 ? -5 : 4 - i * 9;
        line(x - 24, y - tilt, x + 24, y + tilt, 13, 0);
        line(x - 23, y - tilt, x + 23, y + tilt, 11, 1);
        line(x - 22, y - tilt - 4, x + 20, y + tilt - 4, 2, 2 + (S(frame * 9 + i * 300) > 0));
        for (long k = 0; k < 4; ++k) line(x - 15 + k * 9, y - 1 + k % 2 * 3, x - 9 + k * 9, y + k % 2 * 3, 1, 0);
        oval(x + 24, y + tilt, 4, 6, 4), oval(x + 24, y + tilt, 2, 3, 2);
    }
    return pack(view, W * H);
}

// Kanał 5: wyroby ze sklepu krążą w obrotowym powiększeniu.
void goods(long kind) {
    dst = tile, dw = dh = TILE;
    for (long y = 0; y < TILE; ++y)
        for (long x = 0; x < TILE; ++x) {
            long a = bend[absl(y - 32) * 128 + absl(x - 32)];
            if (x < 32 != y < 32) a = 512 - a;
            tile[y * TILE + x] = (a >> 6) & 1;
        }
    oval(32, 32, 27, 27, 0), oval(32, 32, 25, 25, 2);
    if (kind == 0) {
        for (long i = 0; i < 5; ++i) letter(20 + i % 3, 14 + i / 2, 34, 0, 5, 0);
        letter(20, 13, 34, 0, 5, 6), oval(28, 26, 1, 2, 0), oval(36, 26, 1, 2, 0), line(28, 41, 36, 41, 1, 0);
    } else if (kind == 1) {
        for (long i = 0; i < 4; ++i) oval(32, 30 + i, 19 - i * 4, 15 - i * 3, i % 2 ? 2 : 3 + i / 2);
        oval(32, 32, 5, 4, 2), line(48, 32, 53, 46, 3, 3), box(48, 45, 10, 8, 6), box(50, 47, 6, 2, 5);
    } else if (kind == 2) {
        line(22, 54, 27, 10, 3, 6), line(42, 54, 37, 10, 3, 6);
        for (long i = 0; i < 7; ++i) line(27 - i * 5 / 7, 13 + i * 6, 37 + i * 5 / 7, 13 + i * 6, 2, i == 3 ? 3 : 4);
    } else if (kind == 3) {
        box(20, 19, 25, 34, 6), box(22, 21, 21, 30, 5), box(18, 13, 29, 7, 3), box(23, 30, 19, 11, 6);
        line(27, 37, 30, 33, 1, 0), line(30, 33, 33, 37, 1, 0), line(33, 37, 37, 33, 1, 0), box(24, 22, 2, 7, 6);
    } else {
        oval(31, 36, 16, 14, 4), box(16, 47, 31, 3, 0), oval(31, 24, 9, 3, 6), box(29, 17, 5, 5, 3);
        line(46, 33, 54, 25, 4, 4), line(17, 29, 11, 38, 3, 3), line(11, 38, 18, 44, 3, 3), oval(25, 32, 3, 5, 6);
        letter(29, 33, 29, 0, 2, 0);
    }
}
u8 *shop(long ms, long beat) {
    long a = S(ms / 14) / 3 + ms / 40, kick = max(0, 128 - beat % 512) / 4, zoom = 290 + S(ms / 9) / 13 - kick;
    long ux = C(a) * zoom / 1024, uy = S(a) * zoom / 1024, ox = S(ms / 17) * 8 + 32 * 256, oy = ms * 5 + 32 * 256;
    for (long y = 0; y < H; ++y) {
        long x = 64 - half[y], u = (x - 64) * ux - (y - 64) * uy + ox, v = (x - 64) * uy + (y - 64) * ux + oy;
        for (; x < 64 + half[y]; ++x, u += ux, v += uy) view[y * W + x] = tile[(v >> 8 & 63) * TILE + (u >> 8 & 63)];
    }
    return pack(view, W * H);
}

// Kanał 6: gwiazdy, siedmiokątny kryształ, miedziane paski i napis na fali.
static void face(const long *p, const long *q, const long *r, long c) {
    long top = max(min(p[1], min(q[1], r[1])), 0), end = min(max(p[1], max(q[1], r[1])), H - 1);
    for (long y = top; y <= end; ++y) {
        long lo = W, hi = -1;
        const long *e[4] = {p, q, r, p};
        for (long i = 0; i < 3; ++i) {
            const long *a = e[i], *b = e[i + 1];
            if ((a[1] <= y) == (b[1] <= y)) continue;
            long x = a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]);
            lo = min(lo, x), hi = max(hi, x);
        }
        for (long x = max(lo, 0); x <= min(hi, W - 1); ++x) view[y * W + x] = level(c, x, y);
    }
}
u8 *demo(long ms, long beat, long count) {
    dst = view, dw = W, dh = H;
    long kick = max(0, 128 - beat % 256), v[9][3];
    for (long y = 0; y < H; ++y) {
        long c = 0;
        for (long i = 0; i < 3; ++i) {
            long d = absl(y - 38 - i * 5 - S(ms / 3 + i * 150) / 42);
            if (d < 4) c = 1 + (d < 3) + (d < 1);
        }
        for (long x = 0; x < W; ++x) view[y * W + x] = c;
    }
    for (long i = 0; i < 70; ++i) {
        unsigned long h = hash(i, 5);
        long z = 1023 - (long)(h + ms * 2 / 5) % 1000, x = (long)(h >> 12) % 8000 - 4000, y = (long)(h >> 28) % 8000 - 4000;
        dot(64 + x * 16 / z, 60 + y * 16 / z, z < 300 ? 6 : z < 650 ? 5 : 4);
    }
    long a = ms / 5, b = ms / 7, size = 21 + kick / 18;
    for (long i = 0; i < 9; ++i) {
        long x = i < 7 ? C(i * 1024 / 7 + a) * size : 0, z = i < 7 ? S(i * 1024 / 7 + a) * size : 0, y = i < 7 ? 0 : (i == 7 ? -29 : 29) * 1024;
        long yy = (y * C(b) - z * S(b)) / 1024, zz = (y * S(b) + z * C(b)) / 1024, k = 300 * 1024 + zz * 2;
        long roll = S(ms / 11) / 5, xx = (x * C(roll) - yy * S(roll)) / 1024;
        yy = (x * S(roll) + yy * C(roll)) / 1024;
        v[i][0] = 64 + xx * 300 / k, v[i][1] = 44 + yy * 300 / k, v[i][2] = zz / 1024;
    }
    for (long i = 0; i < 14; ++i) {
        const long *p = v[i % 7], *q = v[(i + 1) % 7], *r = v[7 + i / 7];
        long area = (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
        if (i < 7 ? area >= 0 : area <= 0) continue;
        long light = 52 + absl(area) / 22 - (p[1] + q[1] + r[1]) / 9 + (i % 7 == beat / 256 % 7) * 26;
        face(p, q, r, clamp(light, 18, 88));
        line(p[0], p[1], q[0], q[1], 1, 6), line(p[0], p[1], r[0], r[1], 1, 6), line(q[0], q[1], r[0], r[1], 1, 6);
    }
    long start = 128 - ms / 14 % (count * 12 + 140);
    for (long i = 0; i < count; ++i) {
        long x = start + i * 12;
        if (x < -12 || x > 128) continue;
        long y = 78 + S(ms / 3 + x * 5) / 130;
        letter(x + 1, y + 1, text[2 * i], text[2 * i + 1], 2, 0);
        letter(x, y, text[2 * i], text[2 * i + 1], 2, 6);
    }
    return pack(view, W * H);
}

// Zdjęcia reporterów do wiadomości: każde to mała ruchoma scenka.
static void bag(long x, long y, long c) {
    box(x + 6, y - 4, 10, 2, 0), box(x + 6, y - 4, 2, 5, 0), box(x + 14, y - 4, 2, 5, 0);
    box(x, y, 22, 15, c), box(x, y + 12, 22, 3, 0), box(x + 4, y, 2, 13, 6), box(x + 16, y, 2, 13, 6);
}
u8 *report(long kind, long ms) {
    dst = photo, dw = PW, dh = PH;
    long beat = ms / 400;
    for (long y = 0; y < PH; ++y)
        for (long x = 0; x < PW; ++x) photo[y * PW + x] = kind == 0 || kind == 4 ? 0 : level(y * 32 / PH, x, y);
    if (kind == 0) {
        static const u8 at[4][2] = {{22, 15}, {74, 13}, {72, 45}, {20, 46}};
        for (long y = 6; y < PH; y += 9)
            for (long x = y % 2 * 5 + 4; x < PW; x += 10) dot(x, y, 1);
        for (long i = 0; i < 4; ++i) line(at[i][0], at[i][1], at[(i + 1) % 4][0], at[(i + 1) % 4][1], 2, 2);
        for (long i = 0; i < 8; ++i) {
            long a = i / 2, b = (a + 1) % 4, k = (ms / 9 + i * 71) % 256;
            if (i & 1) k = 255 - k;
            long x = at[a][0] + (at[b][0] - at[a][0]) * k / 256, y = at[a][1] + (at[b][1] - at[a][1]) * k / 256;
            box(x - 2, y - 2, 5, 4, i & 1 ? 5 : 4);
        }
        for (long i = 0; i < 4; ++i) {
            long x = at[i][0], y = at[i][1];
            line(x - 8, y - 5, x - 11, y - 12, 2, 6), line(x + 8, y - 5, x + 11, y - 12, 2, 6);
            box(x - 12, y - 5, 25, 11, 6), box(x - 11, y - 4, 23, 9, 3);
            for (long k = 0; k < 5; ++k) box(x - 9 + k * 4, y, 2, 2, hash(beat, i * 8 + k) % 3 ? 4 : 0);
        }
    } else if (kind == 1) {
        for (long i = 0; i < 6; ++i) line(12, 50 - i * 8, 92, 50 - i * 8, 1, 2);
        for (long i = 0; i < 7; ++i) {
            long h = (6 + i * 5 + S(ms / 3 + i * 170) / 300) * min(ms / 5 + 40 - i * 12, 256) / 256;
            if (h > 0) box(15 + i * 11, 50 - h, 8, h, i == 6 ? 5 : 4), box(15 + i * 11, 50 - h, 8, 2, 6);
            letter(16 + i * 11, 52, 26 + i, 0, 1, 6);
        }
        box(11, 4, 1, 47, 6), box(11, 50, 82, 1, 6);
    } else if (kind == 2) {
        for (long i = 0; i < 4; ++i) box(i * 26 - 4, 32 + i % 2 * 5, 24, 30, 3), box(2 + i * 26, 40, 4, 5, i == beat / 5 % 4 ? 6 : 2);
        long wind = S(ms / 3) / 260;
        for (long x = 0; x < PW; ++x) dot(x, 9 + x * (95 - x) / 420, 6);
        for (long i = 0; i < 4; ++i) {
            long x = 6 + i * 23, y = 10 + (x + 8) * (87 - x) / 420, c = i % 2 ? 6 : 5;
            for (long k = 0; k < 22; ++k) {
                long shift = wind * k / 9 + S(ms / 2 + k * 40 + i * 200) / 900;
                box(x + shift + (k < 7 ? 0 : 4), y + k, k < 7 ? 19 : 12, 1, c);
                if (k > 9 && k % 4 == 0 && k < 20) box(x + shift + 6, y + k, 8, 1, 4);
            }
            box(x + 5, y - 2, 2, 5, 4), box(x + 12, y - 2, 2, 5, 4);
        }
    } else if (kind == 3) {
        long nod = S(ms / 2) / 700, blink = ms / 150 % 23 == 0;
        line(20, 20 + nod, 14, 4, 2, 4), line(42, 20 + nod, 48, 4, 2, 4), oval(14, 4, 2, 2, 5), oval(48, 4, 2, 2, 5);
        box(9, 18 + nod, 44, 20, 4), box(10, 19 + nod, 42, 18, 3);
        box(17, 23 + nod, 8, blink ? 1 : 7, 6), box(36, 23 + nod, 8, blink ? 1 : 7, 6);
        if (!blink) box(20, 26 + nod, 3, 4, 0), box(39, 26 + nod, 3, 4, 0);
        line(26, 34 + nod, 34, 34 + nod, 1, 0), line(33, 33 + nod, 45, 29 + nod, 2, 6);
        line(30, 46, 84, 38, 17, 6), box(78, 26, 12, 20, 6), oval(84, 26, 6, 5, 6);
        line(40, 38, 42, 52, 1, 2), line(56, 36, 58, 50, 1, 2), line(72, 33, 74, 47, 1, 2);
        for (long i = 0; i < 4; ++i) line(43 + i * 9, 44 - i, 48 + i * 9, 41 - i + S(i * 300) / 500, 1, i % 2 ? 5 : 4);
        box(0, 54, PW, 6, 5), box(0, 54, PW, 1, 6);
    } else if (kind == 4) {
        for (long y = 0; y < PH; y += 6) box(0, y, PW, 1, 1), box(y * 7 % 24 + 6, y, 1, 6, 1), box(y * 7 % 24 + 54, y, 1, 6, 1);
        box(24, 3, 48, 54, 3), box(26, 5, 44, 50, 6), box(47, 1, 2, 6, 5);
        for (long i = 0; i < 7; ++i) letter(28 + i * 6, 8, "\x12\x19\x14\x0A\x00\x0C\x18"[i], 0, 1, 5);
        letter(38, 18, 34, 0, 4, 2), box(43, 24, 2, 2, 0), box(51, 24, 2, 2, 0), line(44, 39, 51, 39, 1, 0);
        if (beat % 7 == 0) box(42, 23, 12, 1, 0);
        for (long i = 0; i < 5; ++i) box(32 + i * 7, 49, 5, 2, 4);
        long x = 48 + S(ms / 3) / 24;
        for (long y = 0; y < PH; ++y)
            for (long i = 0; i < PW; ++i)
                if ((i - x) * (i - x) + (y - 30) * (y - 30) > 900 && (i + y) & 1) photo[y * PW + i] = 0;
    } else if (kind == 5) {
        for (long i = 0; i < 5; ++i) box(4 + i * 20, 5, 14, 9, 2), box(5 + i * 20, 6, 12, 7, 4);
        box(0, 40, PW, 14, 1), box(0, 39, PW, 1, 6), box(0, 54, PW, 1, 6);
        for (long i = 0; i < 9; ++i) line((i * 12 + ms / 40) % 108 - 6, 41, (i * 12 + ms / 40) % 108 - 10, 53, 1, 0);
        for (long i = 0; i < 4; ++i) bag((ms / 40 + i * 33) % 132 - 28, 27 - (hash(beat / 2, i) % 9 == 0), 3 + i % 3);
    } else if (kind == 6) {
        long a = ms / 2, x = 48 + C(a) / 34, y = 27 + S(a * 2) / 70, flap = 3 + absl(S(ms * 3)) / 200;
        oval(48, 22, 26, 22, 3), oval(48, 22, 17, 15, 5), oval(48, 24, 8, 8, 6), box(45, 11, 7, 7, 4), box(47, 0, 2, 12, 0);
        for (long k = 0; k < 6; ++k) box(0, 49 + k * 2, PW, 1, 1 + k % 2);
        line(x, y, x - flap, y - 5, 4, 0), line(x, y, x + flap, y - 5, 4, 0), line(x, y - 2, x, y + 4, 2, 2);
    } else {
        long up = S(ms / 3) / 512;
        box(16, 13 + up, 66, 38, 0), box(14, 11 + up, 66, 38, 6), line(14, 11 + up, 47, 32 + up, 1, 3), line(79, 11 + up, 47, 32 + up, 1, 3);
        line(14, 48 + up, 38, 28 + up, 1, 4), line(79, 48 + up, 56, 28 + up, 1, 4);
        oval(47, 31 + up, 7, 7, 5), letter(45, 28 + up, 33, 0, 1, 6);
    }
    return pack(photo, PW * PH);
}
