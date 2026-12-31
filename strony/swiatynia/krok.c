// Milimetry, miliradiany, milisekundy. Wszystkie dane mapy przekazuje strona z YAML.
typedef unsigned char u8;
typedef struct { int x,y,z; } Point;
typedef struct { int x,y,z,yaw,pitch,near,walk; } Eye;
static Eye eye;
static int left,right,back,front,gate,width,depth,posts,lamp,radius;
static int count,rows[12],halves[12];
static int vx,vz;
static int abs_i(int i) { return i < 0 ? -i : i; }
static int clamp(int x,int a,int b) { return x < a ? a : x > b ? b : x; }
static int wrap(int a) {
    a %= 6283;
    return a < -3142 ? a+6283 : a > 3141 ? a-6283 : a;
}
// Przybliżenie Bhaskary, skala 1000.
static int wave(int a) {
    a = wrap(a);
    int x = abs_i(a);
    long p = x*(3142-x);
    return (a < 0 ? -16000L : 16000L)*p/(49358420-4*p);
}
void bounds(long l,long r,long b,long f,long g,long w,long d) {
    left=l; right=r; back=b; front=f; gate=g; width=w/2; depth=d/2;
}
void colonnade(long x,long fire,long size) {
    posts=x; lamp=fire; radius=size; count=0;
}
void pair(long z,long w) {
    if (count < 12) { rows[count]=z; halves[count++]=w/2; }
}
void start(long x,long z) {
    eye.x=x; eye.y=1650; eye.z=z;
    eye.yaw=eye.pitch=eye.walk=vx=vz=0;
    eye.near=-1;
}
// Osobny krok dla każdej osi pozwala ślizgać się wzdłuż ścian.
static int clear(int x,int z) {
    if (x < left || x > right || z < back || z > front) return 0;
    x=abs_i(x);
    if (x < width+300 && abs_i(z-gate) < depth+300) return 0;
    for (int j=0;j<count;j++) {
        int dz=abs_i(z-rows[j]);
        if (dz < halves[j]+280 && abs_i(x-posts)<halves[j]+280) return 0;
        if (dz < radius+260 && abs_i(x-lamp)<radius+260) return 0;
    }
    return 1;
}
long advance(long ms,long forward,long rightward,long turn,long tilt) {
    int dt=clamp(ms,1,80);
    eye.yaw=wrap(eye.yaw+turn);
    eye.pitch=clamp(eye.pitch+tilt,-1100,1100);
    int s=wave(eye.yaw), c=wave(eye.yaw+1571);
    int speed = (forward && rightward) ? 2970 : 4200;
    int x=(s*forward+c*rightward)*speed/1000;
    int z=(c*forward-s*rightward)*speed/1000;
    vx += (x-vx)*dt/(55+dt);
    vz += (z-vz)*dt/(55+dt);
    int dx=vx*dt/1000, dz=vz*dt/1000;
    if (clear(eye.x+dx,eye.z)) eye.x+=dx; else dx=vx=0;
    if (clear(eye.x,eye.z+dz)) eye.z+=dz; else dz=vz=0;
    eye.walk=(eye.walk+abs_i(dx)+abs_i(dz)) % 628300;
    int bob=clamp((abs_i(vx)+abs_i(vz))/100,0,40);
    eye.y=1650+wave(eye.walk*4)*bob/1000;
    eye.near=-1;
    if (abs_i(eye.x)<width+1800 && abs_i(eye.z-gate)<3800) eye.near=count;
    else if (abs_i(eye.x)<posts+2200)
        for (int j=0;j<count;j++) if (abs_i(eye.z-rows[j])<2150) eye.near=j;
    return (long)&eye;
}

static Point sun;
long sky(long seconds) {
    int a=(seconds-21600)*6283/86400;
    sun.x=wave(a+1571); sun.y=wave(a); sun.z=500+sun.y/4;
    return (long)&sun;
}

static Point visitors[8],dest[8];
void arrive(long slot,long x,long z,long first) {
    if (slot < 0 || slot >= 8) return;
    dest[slot].x=x; dest[slot].z=z;
    if (first) { visitors[slot].x=x; visitors[slot].z=z; }
}
long drift(long ms,long t) {
    int dt=clamp(ms,1,80);
    for (int i=0;i<8;i++) {
        Point *p=visitors+i;
        p->x+=(dest[i].x-p->x)*dt/(85+dt);
        p->z+=(dest[i].z-p->z)*dt/(85+dt);
        p->y=1100+wave(t*2+i*793)/9;
    }
    return (long)visitors;
}

static Point sparks[14];
long embers(long t) {
    for (int i=0;i<14;i++) {
        int age=(t*(4+i%3)+i*1217)%7000;
        int a=age+i*473;
        sparks[i].x=wave(a)*(age+500)/8500;
        sparks[i].z=wave(a+1571)*(age+500)/8500;
        sparks[i].y=age/3;
    }
    return (long)sparks;
}

// Para tekstur trzymana poza obrazem PE. Kolor zero jest przezroczysty.
#define fire ((u8 *)0x120000)
#define seal ((u8 *)0x120200)
long flame(long t) {
    for (int row=0;row<24;row++) {
        int n=(t+row*23)&255;
        int mid=7+wave(23*n)*row/7500;
        int thick=1+(row < 17 ? row : (24-row)*2)/3;
        for (int i=0;i<16;i++) {
            int v=thick-abs_i(i-mid);
            fire[16*row+i]=v<=0 ? 0 : clamp(v+row/8,1,6);
        }
    }
    return (long)fire;
}
long sigil(long t) {
    // Ósemka z jednej świetlnej linii, która przecina się pośrodku.
    for (int i=0;i<24*36;i++) seal[i]=0;
    for (int j=0;j<90;j++) {
        int a=j*70, x=12+wave(a*2)*8/1000, y=18+wave(a)*15/1000;
        int i=24*y+x;
        int light=3+((j+t)%90)/23;
        seal[i-1]=seal[i+1]=seal[i+24]=light-2;
        seal[i]=light;
    }
    return (long)seal;
}
