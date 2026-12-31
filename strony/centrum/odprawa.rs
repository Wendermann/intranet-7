use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let w = stage.w();
    let h = stage.h();
    let k = min(w/1130,h/670);
    let wood = Ink::rgb(104,56,36);
    let dark = Ink::rgb(12,30,31);
    let jade = Ink::rgb(25,71,68);
    let mint = Ink::rgb(55,109,96);
    let gold = Ink::rgb(242,198,122);
    let brass = Ink::rgb(170,116,58);
    let pageInk = Ink::rgb(43,53,49);
    let rust = Ink::rgb(163,52,36);
    let paper = Ink::rgb(251,236,198);
    let shadow = Ink::rgba(28,16,12,100);
    let mut result = 0;
    stage.flood(wood);
    stage.group(w/2,h/2,0,k) {
        for j in 0..31 {
            let y = j*104-1560;
            stage.fade(-2000,y,2000,y,2000,y+102,-2000,y+102,Ink::rgb(91,46,33),Ink::rgb(131,75,46));
            stage.rect(0,y,4000,2,Ink::rgb(48,26,23));
            for a in 0..8 {
                stage.thread(-1700,y+6+a*11,1700,y+6+a*11+6*sin(j+a),2,Ink::rgba(47,22,17,32));
            }
        }
        // Bakelitowa podstawa i nitowana ramka.
        for j in 0..4 {
            stage.group(0,22-j*7,0,1) {
                let mut fill = dark;
                if j==2 {fill=mint;}
                if j==3 {fill=jade;}
                stage.rect(0,0,1000,588,fill);
                stage.rect(0,0,1050,538,fill);
                for i in 0..4 {
                    stage.disc((i%2*2-1)*500,(floor(i/2)*2-1)*269,25,fill);
                }
            }
        }
        for i in 0..4 {
            stage.group((i%2*2-1)*501,(floor(i/2)*2-1)*270,i*2.7,1) {
                stage.disc(0,1,10,dark);
                stage.disc(0,0,8,brass);
                stage.disc(-1,-1,7,gold);
                stage.rect(0,0,13,2,dark);
            }
        }
        stage.note("C E N T R U M    B E Z P I E C Z E Ń S T W A",0,-261,17,gold);
        for i in 0..2 {
            let s=i*2-1;
            stage.rect(332*s,-260,197,1,brass);
            stage.polygon(227*s,-260,4,4,gold);
            for j in 0..10 {
                stage.rect(449*s,-201+j*11,75,5,dark);
                stage.rect(449*s,-198+j*11,75,1,mint);
            }
        }
        // Szczelina podajnika oraz rolki.
        stage.rect(0,-213,758,35,dark);
        stage.rect(0,-231,758,2,mint);
        for i in 0..2 {
            let x=(i*2-1)*370;
            stage.disc(x,-214,19,dark);
            stage.disc(x,-214,12,brass);
            stage.disc(x,-214,8,gold);
            stage.disc(x,-214,4,dark);
        }
        for (i,el) in page.into_iter().enumerate() {
            match el {
                "section" if el.id()=="papers" => {
                    stage.handle(el,-2000,0,0,0);
                }
                "section" if el.id()=="docket" => {
                    result = el.number("result");
                    let index = el.number("index");
                    let drop = max(0,index-el.glide("index"));
                    stage.group(0,-18-drop*25,0,1) {
                        stage.rect(8,10,676,387,shadow);
                        stage.rect(0,0,676,390,paper);
                        for j in 0..16 {
                            for n in 0..2 {
                                stage.disc((n*2-1)*320,j*24-179,5,jade);
                            }
                        }
                        stage.rect(0,-146,600,1,brass);
                        stage.rect(0,-143,600,1,brass);
                        stage.note(el.attr("topic"),-172,-167,19,rust);
                        stage.note("ODPRAWA",134,-166,13,pageInk);
                        stage.note(el.attr("serial"),245,-167,19,pageInk);
                        stage.note(el.attr("parcel"),0,-96,32,pageInk);
                        stage.note(el.attr("order"),0,-42,18,pageInk);
                        stage.note(el.attr("check"),0,-8,19,pageInk);
                        for j in 0..50 {
                            stage.rect(j*12-294,24,7,1,brass);
                        }
                        if result==0 {
                            stage.note("Wybierz pieczęć",0,91,22,rust);
                            stage.note("←    zatrzymaj, jeśli nie     /     przepuść, jeśli tak    →",0,136,16,pageInk);
                        } else {
                            let mut verdict = "Do poprawy";
                            let mut ink = rust;
                            if result>0 { verdict="Trafna decyzja"; ink=jade; }
                            stage.note(verdict,-57,75,22,ink);
                            stage.note(el.attr("why"),0,164,14,pageInk);
                        }
                    }
                    stage.note("TRAFIENIA",441,-36,14,gold);
                    stage.rect(441,10,122,52,dark);
                    stage.note(el.attr("score"),441,10,27,paper);
                    stage.note(el.attr("best"),441,63,14,paper);
                    stage.note("ZMIANA",-441,-36,14,gold);
                    for j in 0..7 {
                        stage.group(-441+cos(j*0.8976-1.57)*43,42+sin(j*0.8976-1.57)*43,0,1) {
                            stage.disc(0,0,11,dark);
                            let mut bulb = mint;
                            if j<index {bulb=brass;}
                            if j==index {bulb=gold;}
                            stage.disc(0,0,8,bulb);
                            stage.disc(-2,-3,2,paper);
                        }
                    }
                    stage.handle(el,-2000,0,0,0);
                }
                "canvas" => {
                    if el.number("visible")>0 {
                        stage.group(210,66,-0.22,1.08) { stage.place(el,0,0,1,Ink::rgb(255,255,255)); }
                    } else { stage.place(el,-2000,0,1,paper); }
                }
                "section" if el.id()=="next" => {
                    if result!=0 {
                        stage.rect(0,232,276,66,dark);
                        let mut face=gold;
                        if el.touched() {face=paper;}
                        stage.rect(0,225,270,57,brass);
                        stage.rect(0,220,270,55,face);
                        stage.note(el.attr("caption"),0,219,19,dark);
                        stage.note("Enter",0,271,13,paper);
                        stage.handle(el,0,224,276,64);
                    } else {
                        stage.note("U R Z Ą D    K O N T R O L I    P R Z E S Y Ł E K",0,226,14,gold);
                        stage.note("Stanowisko ćwiczebne   /   lab",0,253,13,paper);
                        stage.handle(el,-2000,0,0,0);
                    }
                }
                _ => {
                    let mut s=-1;
                    let mut word="Zatrzymaj";
                    let mut paint=Ink::rgb(193,62,43);
                    if el.id()=="pass" {s=1;word="Przepuść";paint=Ink::rgb(36,143,105);}
                    let x=400*s;
                    let mut y=201;
                    if result==0 && el.touched() {y=192;}
                    stage.group(x,y,s*0.055,1) {
                        stage.rect(4,42,183,45,shadow);
                        stage.rect(0,29,181,42,dark);
                        stage.rect(0,21,172,40,paint);
                        stage.rect(0,-5,172,12,gold);
                        stage.limb(0,-11,31,0,-53,18,wood);
                        stage.disc(0,-57,33,dark);
                        stage.disc(0,-60,31,wood);
                        stage.disc(-8,-70,14,Ink::rgb(142,78,42));
                        stage.note(word,0,22,19,paper);
                    }
                    if result==0 {stage.handle(el,x,y-20,180,136);}
                    else {stage.handle(el,-2000,0,0,0);}
                }
            }
        }
    }
}
