# Ćma na Księżycu: skąd się biorą fazy Księżyca i kto za to odpowiada.
ROOM = %w[#221a24 #7f9a72 #5d7a5c #c98a4b #a8452f #ffd76a #fff6d8]
DARK = %w[#07080f #161b2f #101424 #232a48 #3a2440 #8fa0d8 #dfe6ff]
SKY = %w[#0a0c1c #17264d #24386b #3b5590 #d3ccae #ffd56b #f4f0dc]
MOON = %w[#0a0c1c #10183a #b9ae93 #8f856f #c4553f #ffd56b #f4eed6]

# Bohaterka: `flap` to faza skrzydeł, `look` kierunek oczu.
def moth(f,x,y,size,flap: 0,turn: 0,look: [0,0],eyes: 1,line: 0,wing: 6,spot: 5,fur: 3,goggles: false)
  f.at(x,y,turn:,size:) do
    w = 0.45+0.55*Math.cos(flap).abs
    [-1,1].each do |s|
      f.poly([[0,-0.1],[s*1.5*w,-1.0],[s*1.95*w,-0.45],[s*1.5*w,0.35],[0,0.35]].map { |a,b| [a*1.08,b*1.1] },line)
      f.poly([[0,0.1],[s*1.25*w,0.3],[s*1.05*w,1.15],[s*0.35*w,1.0],[0,0.5]].map { |a,b| [a*1.1,b*1.08] },line)
      f.poly([[0,-0.02],[s*1.45*w,-0.86],[s*1.8*w,-0.42],[s*1.4*w,0.26],[0,0.28]],wing)
      f.poly([[0,0.18],[s*1.15*w,0.4],[s*0.98*w,1.02],[s*0.36*w,0.9],[0,0.45]],wing)
      f.disc(s*1.25*w,-0.32,0.2*w+0.03,spot)
      f.line(arc(s*0.2,-1.0,0.3,0.45,s > 0 ? -2.6 : -0.54,s > 0 ? -0.6 : -2.5,8),0.045,line)
    end
    f.limb(0,-0.2,0.4,0,0.75,0.24,line)
    f.limb(0,-0.2,0.32,0,0.72,0.17,fur)
    [0.25,0.55].each { |b| f.line([[-0.2,b],[0.2,b]],0.04,line) }
    f.disc(0,-0.52,0.46,line)
    f.disc(0,-0.52,0.38,fur)
    [-1,1].each do |s|
      f.disc(s*0.22,-0.55,goggles ? 0.27 : 0.23,line)
      f.oval(s*0.22,-0.55,0.18,0.18*eyes,goggles ? spot : 6)
      f.disc(s*0.22+look[0]*0.07,-0.55+look[1]*0.07,0.085,line) if eyes > 0.4
    end
  end
end
def bed(f,t,shut: true)
  f.rect(262,150,120,40,0)
  f.rect(262,150,114,34,4)
  f.rect(214,128,8,76,0)
  f.limb(238,128,11,262,128,11,0)
  f.limb(238,128,9,262,128,9,6)
  # Zero w szlafmycy.
  f.at(244,113,turn: -0.5+0.03*Math.sin(t*2)) do
    digit(f,0,0,0,21,0,0.36)
    digit(f,0,0,0,21,6,0.24)
    f.poly([[-15,-10],[15,-10],[2,-26],[-24,-30]],0)
    f.poly([[-12,-12.5],[11,-12.5],[1,-23],[-19,-27]],4)
    f.disc(-24,-29,5,0)
    f.disc(-24,-29,3.6,5)
    [-6,6].each { |x| f.disc(x,-3,5.4,0); f.disc(x,-3,4.2,6); f.line(arc(x,-4,3,2.2,0.2,2.94,5),0.8,0) }
  end
  f.poly([[262,168],[320,168],[320,126],[276,128],[256,140]],0)
  f.poly([[264,168],[320,168],[320,129],[277,131],[260,142]],5)
end

# Pokój: żarówka i ćma, która krąży, krąży…
shot 0,6.2,ROOM do |f,t|
  on = t < 4.9
  f.flood(1)
  11.times { |i| f.rect(i*32,60,2,150,2) }
  f.rect(160,166,330,40,3)
  f.rect(160,146,330,3,0)
  # Okno z księżycem na zapas.
  f.rect(52,70,70,84,0); f.rect(52,70,62,76,2); f.rect(52,70,3,76,0); f.rect(52,70,62,3,0)
  bed(f,t)
  f.line([[160,0],[160,38]],1.6,0)
  f.poly([[146,46],[174,46],[168,32],[152,32]],0)
  if on
    [44,34].each_with_index { |r,i| f.disc(160,60,r+2*Math.sin(t*20+i),[2,6][i]) if i.zero? }
    f.disc(160,60,19,0); f.disc(160,60,16,5); f.disc(155,55,5,6)
  else f.disc(160,60,19,0); f.disc(160,60,16,2)
  end
  pull = t.between?(4.6,5.0) ? 10 : 0
  f.line([[178,46],[178,84+pull]],0.8,0)
  f.disc(178,87+pull,3.4,4)
  f.line([[214,112],[196,100+pull],[181,90+pull]],3.4,0) if t > 3.9 && t < 5.4
  a = t*3.1
  moth(f,160+48*Math.cos(a),62+24*Math.sin(a),11,flap: t*22,turn: 0.3*Math.cos(a+1.5),look: [-Math.cos(a),-Math.sin(a)])
end
tune 0.1,0.29,'skrzypce_solo',[76,79,83,79,76,79,84,79,76,79,83,79,74,78,81,78],0.17
tune 0.1,1.16,'wiolonczele',[52,48,52,50],0.2,long: 1.1
note 4.9,0.1,'skrzypce_spic',88,0.4
note 4.92,0.2,'wiolonczele_pizz',40,0.4
say 0.4,4.6,'Ćma kochała żarówkę. Żarówka świeciła wszystkim.'
cue 2.0,0,'To o mnie'
cue 5.2,2,'Ej, światło!'

# Ciemno. W oknie wisi większa żarówka.
shot 6.2,12.2,DARK do |f,t|
  f.flood(1)
  f.rect(160,170,330,40,2)
  f.rect(176,84,132,144,0); f.rect(176,84,122,134,3)
  20.times { |i| f.disc(118+i*37 % 116,22+i*53 % 124,0.9,6) }
  f.disc(196,66,30,6)
  [[186,58,5],[205,74,7],[200,52,3]].each { |x,y,r| f.disc(x,y,r,5) }
  f.rect(176,84,5,134,0); f.rect(176,84,122,5,0)
  f.poly([[100,0],[126,0],[118,160],[96,164]],4); f.poly([[226,0],[256,0],[262,164],[238,160]],4)
  # Najpierw same oczy, potem cała, z księżycem w oczach.
  go = part(t,3.4,5.8)
  x,y,s = 62+go*128,118-go*48,34-go*24
  if t < 1.8
    shut = t % 0.9 < 0.12
    [-1,1].each { |k| shut ? f.rect(x+k*8,y-19,11,1.6,6) : (f.disc(x+k*8,y-19,6.5,6); f.disc(x+k*8+2*Math.sin(t*4),y-19,2.8,0)) }
  else moth(f,x,y+3*Math.sin(t*5),s,flap: t < 3.4 ? 0.5+0.3*Math.sin(t*5) : t*22,look: [0.9,-0.6],wing: 5,fur: 3,spot: 6)
  end
end
[6.5,6.9].each { |t| note t,0.1,'harfa',88,0.12 }
note 7.9,3.4,'skrzypce',76,0.1
note 7.9,3.4,'altowki',67,0.12
tune 8.0,0.3,'harfa',[64,71,76,79,83,88,91],0.24,long: 1.2
tune 10.0,0.29,'skrzypce_solo',[76,79,83,88],0.18
say 6.5,9.2,'Żarówka poszła spać.'
say 9.4,12.1,'Ale w oknie ktoś zapomniał zgasić większą.'
cue 9.0,3,'Ooo'

# Lot w górę: dachy, chmury, koperta, gwiazdy.
shot 12.2,20.2,SKY do |f,t|
  f.flood(1)
  up = 28*t+7*t*t
  36.times { |i| y = (i*59+up*0.25) % 190; f.disc(i*97 % 320,y,i % 6 == 0 ? 1.4 : 0.8,6) }
  f.disc(250,34+part(t,4,8)*26,16+part(t,2,8)*46,6)
  [[236,26,7],[262,46,10],[252,20,4]].each { |x,y,r| k = part(t,2,8)*2.4+1; f.disc(250+(x-250)*k,34+part(t,4,8)*26+(y-34)*k,r*k*0.9,4) }
  [[40,1.0],[250,1.5],[130,2.3],[300,3.0],[60,3.4]].each_with_index do |(x,at),i|
    y = up-at*88+30
    next unless y.between?(-40,220)
    f.limb(x-26,y,11,x+26,y,13,3); f.disc(x-6,y-9,15,3); f.disc(x+13,y-7,12,3)
  end
  roof = 118+up*0.9
  if roof < 260
    [[0,30],[58,8],[120,34],[176,0],[240,22],[300,10]].each_with_index do |(x,h),i|
      f.poly([[x-34,roof+h],[x,roof+h-26],[x+34,roof+h]],0); f.rect(x,roof+h+80,60,160,0)
      f.rect(x+16,roof+h-20,8,20,0)
      f.rect(x-10,roof+h+16,10,12,i == 2 ? 5 : 2); f.rect(x+12,roof+h+16,10,12,2)
    end
  end
  # Pakiet lotniczy mija ćmę i zostawia za sobą potwierdzenie.
  if t.between?(3.4,5.6)
    x = -40+(t-3.4)*190
    f.at(x,70+6*Math.sin(t*6),turn: -0.12,size: 1.3) do
      f.rect(0,0,42,28,0); f.rect(0,0,38,24,6); f.line([[-18,-11],[0,3],[18,-11]],1.2,0); f.disc(12,6,3.4,5)
      f.poly([[-24,-6],[-46,-20],[-40,0]],0); f.poly([[-24,-5],[-42,-16],[-37,-1]],5)
    end
  end
  sweat = t*6
  mx,my = 140+34*Math.sin(t*1.3)+part(t,6,8)*30,108+5*Math.sin(t*9)-part(t,6.4,8)*30
  moth(f,mx,my,21-part(t,5,8)*8,flap: t*26,turn: 0.25*Math.cos(t*1.3),look: [0.5,-1],goggles: true,wing: 6,fur: 3)
  3.times { |i| k = (sweat+i*0.33) % 1; f.disc(mx-26+i*26,my+22+k*30,1.6,5) } if t > 5
end
26.times { |i| note 12.3+i*0.29,0.16,'skrzypce_spic',[64,71,67,71,66,72,69,72][i % 8]+(i/8)*2,0.2 }
tune 12.3,0.58,'skrzypce',[76,79,83,81,84,88,86,90,91,95,93,91,95],0.16
tune 12.3,1.16,'wiolonczele',[52,50,48,55,54,59,55],0.2,long: 1.1
[15.7,16.2].each { |t| note t,0.4,'flet',91,0.16; note t+0.1,0.4,'flet',95,0.14 }
say 12.6,15.6,'Leciała całą noc.'
say 15.8,18.4,'Pakiet lotniczy też leciał, ale miał adres.'
cue 13.6,1,'Macha, macha'
cue 16.6,0,'Priorytetowy'

# Na miejscu, u góry, zwisa sznurek.
MOVE = [[3.6,1],[5.2,2],[6.8,3]]
shot 20.2,28.2,->(t) { t > 6.9 ? Kreska.dim(MOON,0.97,'#05060c') : MOON } do |f,t|
  f.flood(1)
  40.times { |i| f.disc(i*83 % 320,i*41 % 130,i % 6 == 0 ? 1.4 : 0.8,6) }
  # Ziemia nisko nad widnokręgiem.
  f.disc(52,54,22,0); f.disc(52,54,20,3); f.limb(44,48,6,58,52,5,2)
  # Każde pociągnięcie zabiera jedną ćwiartkę światła.
  phase = MOVE.count { |at,_| t > at }
  f.oval(160,214,250,86,0)
  f.oval(160,216,250,86,6)
  if phase > 0
    edge = [0,212,108][phase] || 0
    H.times { |row| k = 1-((row+0.5-216)/86.0)**2; next if k <= 0; k = Math.sqrt(k)*250; a = [edge,160-k].max; f.span(row,a,160+k,2) }
  end
  [[70,152,17],[250,158,22],[214,144,8],[120,170,12]].each { |x,y,r| f.oval(x,y,r*0.9,r*0.3,3) }
  tug = MOVE.map { |at,_| [0,1-(t-at+0.12).abs/0.22].max }.max
  f.line([[182,0],[182,82+tug*14]],1.4,5)
  f.poly([[176,82+tug*14],[188,82+tug*14],[191,96+tug*14],[173,96+tug*14]],0)
  f.poly([[178,84+tug*14],[186,84+tug*14],[188,94+tug*14],[176,94+tug*14]],4)
  land = part(t,0,1.4)
  look = t.between?(1.6,2.6) ? [0,-1] : [1,t < 3 ? -0.5 : -0.2]
  moth(f,80+land*58,40+land*74+tug*7,22,flap: t < 1.4 ? t*24 : 0.35+0.1*Math.sin(t*3),look:,goggles: t < 1.7,fur: 4,wing: 5,spot: 6)
  f.line([[152,110+tug*7],[168,98+tug*10],[178,90+tug*14]],2.4,0) if t > 2.8
end
note 21.6,0.4,'wiolonczele_pizz',43,0.4
tune 21.9,0.4,'oboj',[71,nil,72,71],0.16
[23.8,25.4,27.0].each_with_index do |t,i|
  note t,0.1,'skrzypce_spic',86-i*4,0.4
  note t+0.03,0.3,'wiolonczele_pizz',45-i*4,0.44
  [76,71,67].first(3-i).each { |p| note t+0.15,1.2,'skrzypce',p,0.12 }
end
say 20.5,23.4,'Na końcu każdego światła jest sznurek.'
say 24.0,25.2,'Pstryk. Pół.'
say 25.6,26.8,'Pstryk. Rogalik.'
cue 22.2,3,'Nie ciągnij'
cue 24.4,2,'Mówiłem: nie ciągnij'

# Cisza w całym układzie. Zapalają się okna i pretensje.
shot 28.2,36,%w[#05060c #0c1024 #05060c #1b2140 #c4553f #ffd56b #f4eed6] do |f,t|
  back = t > 5.7
  f.flood(back ? 1 : 0)
  30.times { |i| f.disc(i*83 % 320,i*31 % 90,0.8,3) }
  if back
    f.disc(236,46,26,6)
    moth(f,232,44,8,flap: 0.4,look: [0,1],wing: 3,fur: 3,spot: 3)
  else
    shut = t % 1.6 < 0.13
    [-1,1].each { |k| shut ? f.rect(236+k*7,46,9,1.4,6) : (f.disc(236+k*7,46,5.4,6); f.disc(236+k*7+2.4*Math.sin(t*3),47,2.4,0)) }
  end
  8.times do |i|
    x,h = i*42+14,52+i*37 % 44
    f.rect(x,180-h/2.0,40,h,back ? 3 : 1)
    6.times do |j|
      lit = t > 0.7+((i*6+j)*29 % 48)*0.055
      f.rect(x-8+j % 2*16,180-h+12+j/2*17,8,10,lit && 180-h+12+j/2*17 < 176 ? 5 : 0)
    end
  end
  # W jednym oknie zero w szlafmycy wygraża.
  if t > 2.6
    f.at(112,114+[0,(2.9-t)*50].max) do
      digit(f,0,0,0,18,0,0.38)
      digit(f,0,0,0,18,6,0.24)
      f.poly([[-13,-12],[13,-12],[20,-34]],4)
      [-6,6].each { |x| f.disc(x,-4,4,0) }
      f.limb(15,2,3,28,-14+5*Math.sin(t*14),4,6)
    end
    f.rect(112,146,40,28,back ? 3 : 1)
  end
  f.iris(236,46,[(7.75-t)/0.75,0].max*330,0) if t > 7
end
6.times { |i| note 28.95+i*0.38,0.1,'skrzypce_spic',[79,84,77,86,81,88][i],0.2 }
note 30.9,0.5,'rog',45,0.34; note 31.3,0.8,'rog',42,0.34
tune 32.6,0.3,'oboj',[60,62],0.14
note 33.9,0.1,'skrzypce_spic',88,0.4
[64,71,76,79,83,88].each_with_index { |p,i| note 33.93+i*0.06,1.4,'harfa',p,0.24 }
note 34.0,1.6,'skrzypce',83,0.14
note 34.0,1.6,'wiolonczele',52,0.2
note 35.5,0.5,'wiolonczele_pizz',40,0.4
say 28.5,30.6,'Pstryk.'
say 30.8,33.0,'Kto zgasił?!'
say 33.2,35.8,'…to samo tak się zrobiło.'
cue 29.2,0,'Ciemno!'
cue 31.4,1,'To nie my'
cue 34.3,2,'Uff'
