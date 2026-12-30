extern long octave(long);
static unsigned char wave[48 * 9];

long pitch(long taps) {
    return octave(taps % 7);
}

unsigned char *draw(unsigned long note) {
    for (unsigned x = 0; x < 48; ++x) {
        unsigned h = (x * note / 12) % 9;
        for (unsigned y = 0; y < 9; ++y)
            wave[y * 48 + x] = y == h ? 6 : (y < h ? 1 : 3);
    }
    return wave;
}
