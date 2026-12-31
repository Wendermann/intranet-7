// Odcisk w siedmiobarwnym rastrze. Ubytki tuszu zależą od numeru przesyłki.
static unsigned char ink[88*88];
static int abs_i(int i){return i<0?-i:i;}
long stamp(long number,long pass){
    unsigned int s=number+531;
    for(int y=-44; y<44; ++y) for(int x=-44; x<44; ++x){
        int r=x*x+y*y, a=abs_i(x), b=abs_i(y);
        int mark=(r<1849 && r>=1600) || (r<1444 && r>=1369);
        if(r<1160 && r>900) mark |= (a<2 || b<2 || abs_i(a-b)<2);
        if(r<625) mark |= pass ? abs_i(y+abs_i(x+5)-12)<5 : abs_i(a-b)<5;
        s=s*1664525u+1013904223u;
        ink[(y+44)*88+x+44]=(mark && (s>>24)>24) ? 1+(s>>30) : 0;
    }
    return (long)ink;
}
