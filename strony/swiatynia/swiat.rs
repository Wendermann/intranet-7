use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let t = stage.time();
    let w = stage.w();
    let h = stage.h();
    let white = Ink::rgb(255,255,255);
    let star = Ink::rgb(255,225,171);
    let flame = Ink::rgb(255,122,42);
    let brass = Ink::rgb(208,136,68);
    let black = Ink::rgb(10,12,24);
    let mut dusk = Ink::rgb(70,50,73);
    let mut midnight = Ink::rgb(7,11,26);
    let mut basalt = Ink::rgb(44,55,78);
    let mut ash = Ink::rgb(88,93,119);
    let mut marble = Ink::rgb(136,129,130);
    let mut grass = Ink::rgb(67,66,80);
    let mut path = Ink::rgb(176,21,30);
    let mut title = "";
    let mut grove = false;
    let mut yaw = 0;
    let mut pitch = 0;
    let mut eyeX = 0;
    let mut eyeZ = 0;
    let mut gate = 0;
    let mut gw = 0;
    let mut gd = 0;
    let mut lamp = 0;
    let mut lr = 0;
    let mut posts = 0;
    let mut first = 0;
    let mut stride = 0;
    let mut rows = 0;
    let mut day = 0;
    for (i,el) in page.into_iter().enumerate() {
        match el {
            "section" if el.id()=="eye" => {
                grove = el.number("realm") > 0;
                eyeX = el.number("x");
                eyeZ = el.number("z");
                yaw = el.number("yaw");
                pitch = el.number("pitch");
                gate = el.number("gate");
                gw = el.number("gate_width");
                gd = el.number("gate_depth");
                lamp = el.number("lamp");
                lr = el.number("lamp_radius");
                posts = el.number("posts");
                first = el.number("first");
                stride = el.number("stride");
                rows = el.number("rows");
                let road = el.number("road");
                let sx = el.number("sx");
                let sy = el.number("sy");
                let sz = el.number("sz");
                let fov = el.number("fov");
                title = el.attr("hall");
                if grove {
                    title = el.attr("grove");
                    day = max(0,min(1,0.28+sy*1.5));
                    let sunset = max(0,1-abs(sy)*3);
                    dusk = Ink::rgb(106+134*day+70*sunset,145+102*day,187+34*day-62*sunset);
                    midnight = Ink::rgb(25+56*day,32+140*day,70+154*day);
                    basalt = Ink::rgb(165,156,135);
                    ash = Ink::rgb(204,200,163);
                    marble = Ink::rgb(255,241,199);
                    path = Ink::rgb(221,196,135);
                    grass = Ink::rgb(136,179,93);
                }
                // Nad głową sklepienie z poruszających się konstelacji.
                let horizon = h*(0.5+pitch*0.68);
                stage.flood(dusk);
                stage.fade(0,horizon-h*0.72,w,horizon-h*0.72,w,horizon,0,horizon,midnight,dusk);
                if day < 0.8 {
                    for j in 0..110 {
                        let angle = j*2.39996-yaw;
                        let v = 0.06+(j*0.613)%1;
                        if cos(angle) > 0 {
                            let a = w/2+h*0.85*sin(angle)/max(0.1,cos(angle));
                            stage.disc(a,horizon-v*h,0.5+j%3*0.34,Ink::rgba(249,231,202,(155+75*sin(t+j))*(1-day)));
                        }
                    }
                }
                stage.camera(eyeX,el.number("y"),eyeZ,yaw,pitch,fov);
                if grove {
                    stage.fog(6,64,dusk);
                    stage.sun(sx,abs(sy)+0.3,sz,0.52+day*0.12,Ink::rgb(142+day*95,172+day*54,255-day*49));
                    let mut sun = Ink::rgb(255,248,200);
                    if day < 0.2 {sun = Ink::rgb(190,239,255);}
                    stage.spark(eyeX+sx*29,abs(sy)*23+6,eyeZ+sz*29,3.8,sun);
                    stage.ball(eyeX+sx*29,abs(sy)*23+6,eyeZ+sz*29,2.1,sun);
                } else {
                    stage.fog(3,53,dusk);
                    stage.sun(-0.4,0.75,-0.4,0.32,Ink::rgb(145,164,232));
                }
                stage.light(0,3.2,gate-2.4,8,Ink::rgb(255,118,39));
                for j in 0..rows {
                    let z = first+stride*j;
                    for k in 0..2 {
                        let x = lamp*(2*k-1);
                        let pulse = sin(t*9+j*4+k)*0.13+sin(t*16+k)*0.09;
                        stage.light(x,1.52,z,4.75+pulse,Ink::rgb(255,114+pulse*55,38));
                    }
                }
                // Posadzka i droga przetykana dwiema złotymi nićmi.
                stage.block(0,-0.23,18,98,0.4,104,0,grass);
                stage.block(0,-0.045,gate/2,road,0.11,gate+9,0,path);
                for k in 0..2 {
                    let side = k*2-1;
                    stage.block(side*(road/2-0.11),0.018,gate/2,0.045,0.012,gate+9,0,brass);
                    stage.block(side*(road/2-0.22),0.018,gate/2,0.018,0.012,gate+9,0,brass);
                    if !grove {
                        stage.block(side*12.7,1,18,1,2.3,94,0,basalt);
                        for j in 0..18 {
                            let off = j*4-15;
                            let height = 11+9*sin(2.4*j+k*3);
                            stage.block(side*(14+3*cos(j*2.1)),height/2,off,2.8,height,3,0.25,basalt);
                        }
                    }
                }
                for j in 0..26 {
                    let z = j*1.8-4;
                    if !grove {
                        stage.block(0,-0.085,z,24,0.16,1.77,0,ash);
                    }
                    stage.block(0,0.017,z,0.13,0.01,0.13,0.785,brass);
                }
                if !grove {
                    // Zaćmienie zawieszone nad przejściem.
                    stage.spark(0,9.3,gate-5,6.1,Ink::rgb(245,87,37));
                    stage.ball(0,9.3,gate-6.5,3.05,black);
                    for j in 0..3 {
                        let r = 3.2+j*0.25;
                        for k in 0..48 {
                            let a = k*0.1309;
                            let b = a+0.131;
                            stage.beam(r*sin(a),9.3+r*cos(a),gate-6.6,r*sin(b),9.3+r*cos(b),gate-6.6,0.044,star);
                        }
                    }
                    for j in 0..6 {
                        let x = (j%2*2-1)*(3.1+j*0.63);
                        stage.cage(x,6+j*1.2+sin(t*0.3+j)*0.4,10+4*j,1.15+j*0.26,t*0.15+j,j+t*0.12,Ink::rgba(250,177,116,167));
                    }
                }
                stage.handle(el,w/2,h/2,w,h);
            }
            "canvas" if el.id()=="flame" => {
                for j in 0..rows {
                    let z = first+stride*j;
                    for k in 0..2 {
                        let x = lamp*(2*k-1);
                        let flare = 1+0.07*sin(t*16+j*1.75+k*2)+0.1*sin(t*9+j*3);
                        stage.spire(x,0.13,z,lr,lr*0.85,0.26,8,0,basalt);
                        stage.spire(x,0.56,z,lr*0.54,lr*0.43,0.71,8,0,marble);
                        stage.spire(x,0.97,z,lr*0.45,lr,0.23,12,0,brass);
                        stage.spire(x,1.11,z,lr,lr,0.07,12,0,basalt);
                        stage.spark(x,1.39,z,0.72*flare,Ink::rgba(255,113,22,157));
                        stage.panel(&el,x,1.13+0.42*flare,z,0.56,0.84*flare,yaw,white);
                    }
                }
                stage.place(el,-9000,-9000,1,white);
            }
            "section" if el.id()=="path" => {
                for (j,p) in el.into_iter().enumerate() {
                    let z = p.number("z");
                    let d = p.number("width");
                    let high = p.number("height");
                    for k in 0..2 {
                        let s = k*2-1;
                        let x = posts*s;
                        if grove {
                            // Leśne sklepienie. Stare kolumny zapuściły korzenie.
                            let peak = 4+high*0.18;
                            stage.spire(x,peak/2,z,d/2,0.26,peak,9,0.1,Ink::rgb(117,87,79));
                            stage.spire(x,0.57,z,d*0.61,d*0.34,1.18,7,0,Ink::rgb(127,96,75));
                            for n in 0..3 {
                                let u = cos(n*2.07+j*4+k);
                                let v = sin(n*2.07+j*4+k);
                                stage.beam(x,peak*0.46,z,x+u*1.4,peak,z+v*1.4,0.22,Ink::rgb(117,92,76));
                                stage.ball(x+u*1.55,peak+v*0.61,z+v*1.55,1.7+u*0.3,Ink::rgb(112+u*40,178+v*35,105+u*26));
                            }
                            for n in 0..6 {
                                let a = j*8+k+n;
                                let xx = x+cos(a*3.1)*(1+n);
                                let zz = z+sin(a*4.2)*2.1;
                                if abs(xx)>2.8 {
                                    stage.spire(xx,0.23,zz,0.12,0,0.55,4,0,Ink::rgb(72,145,94));
                                    stage.spark(xx,0.44,zz,0.13,star);
                                }
                            }
                        } else {
                            stage.block(x,0.29,z,d+0.31,0.6,d+0.31,0,basalt);
                            stage.block(x,0.63,z,d+0.17,0.07,d+0.17,0,brass);
                            stage.block(x,0.96,z,d+0.12,0.6,d+0.12,0,ash);
                            stage.spire(x,1.21+high/2,z,d*0.71,d*0.48,high,4,0.7854,basalt);
                            stage.spire(x,high+1.23,z,d*0.49,d*0.49,0.13,4,0.7854,brass);
                            stage.spire(x,high+2.18,z,d*0.48,0,1.8,4,0.7854,ash);
                            stage.beam(x,1.27,z-d*0.51,x,high+1.2,z-d*0.35,0.023,brass);
                            stage.beam(x-s*d*0.51,1.27,z,x-s*d*0.35,high+1.2,z,0.023,brass);
                            stage.spark(x,high+3.16,z,0.31,star);
                            stage.label(p.attr("glyph"),x,2.48,z-d*0.52,0.49,star);
                        }
                    }
                    if !grove {
                        stage.block(0,high+0.8,z,2*posts+1.25,0.54,0.55,0,basalt);
                        stage.beam(-posts,high+0.51,z,posts,high+0.51,z,0.045,brass);
                    }
                    stage.place(p,-9000,-9000,1,white);
                }
            }
            "canvas" if el.id()=="rune" => {
                stage.block(0,0.12,gate,gw+0.38,0.25,gd+0.38,0,ash);
                stage.block(0,2.65,gate,gw,4.92,gd,0,basalt);
                stage.block(0,5.16,gate,gw,0.11,gd,0,brass);
                stage.block(0,5.45,gate,gw,0.47,gd,0,basalt);
                for k in 0..2 {
                    let s = 2*k-1;
                    let face = gate+s*(gd/2+0.015);
                    for j in 0..2 {
                        let x = (gw/2-0.18)*(j*2-1);
                        stage.beam(x,0.23,face,x,5.14,face,0.03,brass);
                    }
                    stage.panel(&el,0,3.55,face,1.58,2.37,3.14159*k,white);
                    stage.label("Ó S E M K A",0,1.93,face,0.19,star);
                    stage.label("VII   +   I",0,1.48,face,0.13,star);
                }
                stage.place(el,-9000,-9000,1,white);
            }
            "section" if el.id()=="sparks" => {
                for (j,p) in el.into_iter().enumerate() {
                    let x = lamp*(j%2*2-1)+p.number("x");
                    let y = 1.35+p.number("y");
                    let z = p.number("base")+p.number("z");
                    let size = 0.057+0.02*sin(t*4+j);
                    stage.spark(x,y,z,size,star);
                    stage.spark(x+sin(j)*0.28,y*1.35,z+0.25,size*0.68,flame);
                    stage.place(p,-9000,-9000,1,white);
                }
            }
            "section" if el.id()=="shades" => {
                for (j,ghost) in el.into_iter().enumerate() {
                    if ghost.number("visible") > 0 {
                        let x = ghost.number("x");
                        let y = ghost.number("y");
                        let z = ghost.number("z");
                        let dx = x-eyeX;
                        let dz = z-eyeZ;
                        if dx*dx+dz*dz > 0.25 {
                            let mist = Ink::rgba(144,249,255,158);
                            stage.spire(x,y-0.28,z,0.46,0.19,1.19,12,t*0.3,mist);
                            stage.ball(x,y+0.58,z,0.2,mist);
                            stage.spark(x,y+0.22,z,0.75,Ink::rgba(132,244,255,180));
                            stage.cage(x,y+0.61,z,0.32,t,j+t*0.3,white);
                            stage.label(ghost.attr("name"),x,y+1.12,z,0.2,white);
                        }
                    }
                    stage.place(ghost,-9000,-9000,1,white);
                }
            }
            "section" if el.id()=="inscription" => {
                stage.show();
                // Nitki kineskopu i ciemniejący brzeg soczewki.
                for j in 0..floor(h/4) {
                    stage.rect(w/2,j*4,w,1,Ink::rgba(5,10,19,21));
                }
                let clear = Ink::rgba(8,10,22,0);
                let shade = Ink::rgba(8,10,22,214);
                stage.fade(0,0,w,0,w,90,0,90,shade,clear);
                stage.fade(0,h,w,h,w,h-122,0,h-122,shade,clear);
                stage.fade(0,0,0,h,w*0.12,h,w*0.12,0,Ink::rgba(5,9,21,92),clear);
                stage.fade(w,0,w,h,w*0.88,h,w*0.88,0,Ink::rgba(5,9,21,92),clear);
                let mid = w/2;
                let scale = min(1.05,w/800);
                stage.note(title,mid,31,15*scale,star);
                for k in 0..2 {
                    let s = 2*k-1;
                    stage.thread(mid+s*168*scale,31,mid+s*219*scale,31,1,brass);
                    stage.polygon(mid+s*223*scale,31,3,4,star);
                }
                let line = el.attr("line");
                if line != "" {
                    stage.note(line,mid+1,h-62,17*scale,black);
                    stage.note(line,mid,h-63,17*scale,white);
                }
                let mut hint = el.attr("walk");
                if el.number("locked")>0 {
                    hint = el.attr("lock");
                    stage.ring(mid,h/2,4,1,star);
                }
                if el.number("gate")>0 {
                    hint = el.attr("enter");
                    if grove { hint = el.attr("return"); }
                }
                stage.note(hint,mid,h-28,14*scale,star);
                if el.number("mute")>0 {
                    stage.note("cisza",w-48,31,12,star);
                }
                stage.place(el,-9000,-9000,1,white);
            }
            _ => {}
        }
    }
}
