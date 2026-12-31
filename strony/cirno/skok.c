// Położenie przy złapaniu żaby. Czas w dziesięciotysięcznych częściach skoku.
static int point[2];
long position(long x0,long y0,long x1,long y1,long height,long t) {
    if (t<0) t=0;
    if (t>10000) t=10000;
    point[0]=x0*10000+(x1-x0)*t;
    point[1]=y0*10000+(y1-y0)*t-4*height*t*(10000-t)/10000;
    return (long)point;
}
