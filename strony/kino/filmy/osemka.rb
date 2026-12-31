# Ósemka: system siódemkowy ma granicę, a na granicy stoi szóstka, bo wyższej cyfry nie było.
DUSK = %w[#201a2e #f4b26a #7a4358 #d9786a #d23b36 #ffd95f #fff3dc]
NIGHT = %w[#0b0d1f #1b2550 #35346a #2a3a72 #7e3350 #d8b75a #e8ecff]
DAWN = %w[#231a33 #9fd8d2 #4f7f6a #f7c9a4 #e0483f #ffd95f #fffaf0]

# Kadr stoi bliżej szlabanu; `sx`, `sy` przeliczają scenę na ekran dla latarki i przesłony.
def sx(x) = (x-180)*1.22+160
def sy(y) = (y-101)*1.22+90
def near(f,&draw) = f.at(160,90,size: 1.22) { f.at(-180,-101,&draw) }
def place(f,up,night: false,carpet: 0)
  f.flood(1)
  if night
    40.times { |i| f.disc(i*83 % 320,i*47 % 96,i % 7 == 0 ? 1.3 : 0.7,6) }
    f.disc(92,52,14,6)
    f.disc(86,48,12,1)
  else
    f.disc(92,92,28,6)
  end
  f.poly([[-5,112],[40,84],[88,104],[140,76],[196,108],[250,86],[325,110],[325,130],[-5,130]],3)
  f.rect(160,152,330,60,2)
  9.times { |i| f.rect(i*40+6,152,18,2.5,night ? 3 : 6) }
  f.poly([[-5,140],[carpet*330-5,140],[carpet*330-15,164],[-5,164]],4) if carpet > 0
  # Budka i tablica: od zera do sześciu.
  f.rect(276,100,50,76,0)
  f.rect(276,100,44,70,4)
  f.rect(276,88,30,26,0)
  f.rect(276,88,26,22,night ? 5 : 6)
  f.poly([[243,64],[309,64],[300,50],[252,50]],0)
  f.rect(276,39,62,24,0)
  f.rect(276,39,56,18,6)
  digit(f,0,260,39,6.5,0,0.3)
  f.rect(276,39,8,2.4,0)
  digit(f,6,292,39,6.5,0,0.3)
  # Szlaban w paski.
  f.limb(222,146,5,222,112,5,0)
  f.at(222,114,turn: up*1.35) do
    f.rect(-52,0,112,9,0)
    f.rect(-52,0,108,5.5,6)
    6.times { |i| f.poly([[-i*18-4,-2.8],[-i*18+5,-2.8],[-i*18-1,2.8],[-i*18-10,2.8]],4) }
    f.disc(8,0,7,0)
  end
end
def cap(f,y = -1.12)
  f.at(-0.02,y) do
    f.poly([[-0.62,0.12],[0.62,0.12],[0.78,-0.3],[-0.7,-0.3]],0)
    f.poly([[-0.52,0.04],[0.52,0.04],[0.66,-0.23],[-0.6,-0.23]],3)
    f.limb(-0.2,0.16,0.08,-0.75,0.2,0.05,0)
    f.disc(0,-0.1,0.09,5)
  end
end
def guard(f,t,x: 246,**pose)
  actor(f,6,x,158,20,ink: 6,look: [-1,0],**pose) { |g| cap(g) }
end

# Kolejka: piątka i dwójka przechodzą, ósemka staje.
shot 0,6,DUSK do |f,t|
  near(f) do
    open = part(t,1.3,1.7)-part(t,3.9,4.2)
    place(f,open)
    walk = ->(from,to,a,b) { from+(to-from)*((t-a)/(b-a)).clamp(0,1) }
    x = t < 1.6 ? walk.(30,130,0,1.3) : walk.(130,350,1.7,3.3)
    y = t < 2.6 ? walk.(-10,120,0.4,2.5) : walk.(120,350,2.6,4.3)
    guard(f,t,arms: [[3.6,5.2],0.8],turn: 0.03*Math.sin(t*9),eyes: t % 2.4 < 0.1 ? 0 : 1)
    actor(f,2,y,160,19,ink: 3,walk: y < 349 && (y-120).abs > 1 ? t*11 : nil,look: [1,0],mouth: 1)
    actor(f,5,x,164,20,ink: 5,walk: (x-130).abs > 1 ? t*11 : nil,look: [1,0],mouth: 1,arms: [2.3,(x-130).abs < 1 ? [5.4,5.0] : 0.8])
    z = walk.(0,122,3.6,5.6)
    actor(f,8,z,164,23,ink: 5,walk: z < 121 ? t*12 : nil,look: [1,0],mouth: 1,hop: z < 121 ? Math.sin(t*12).abs*4 : 0) if t > 3.6
  end
end
tune 0,0.25,'wiolonczele_pizz',[43,50,47,50,43,50,47,50,45,52,48,52,43,50,47,50,43,50,47,50,43,50,38,43],0.34
tune 0,0.5,'oboj',[67,71,74,71,72,76,74,nil,67,71,74,79],0.17
note 1.3,0.3,'harfa',79,0.2
[3.8,4.3,4.8,5.3].each { |t| note t,0.2,'flet',84,0.2; note t+0.25,0.15,'flet',88,0.16 }
note 4.15,0.4,'kotly',41,0.3
say 0.3,3.2,'Granica systemu siódemkowego. Ruch umiarkowany.'
cue 1.8,0,'Piątka to mój kuzyn'

# Zbliżenie: strażnik sprawdza listę.
shot 6,11.2,%w[#201a2e #f4b26a #c96a5c #e9967a #d23b36 #ffd95f #fff3dc] do |f,t|
  f.flood(1)
  10.times { |i| f.poly([[160,250],[i*64-190,-30],[i*64-158,-30]],3) }
  no = t > 3.2 ? Math.sin(t*13)*0.13 : 0
  actor(f,6,206,300,104,ink: 6,lean: no,turn: 0,look: t < 3.2 ? [-0.9,0.7] : [-1,-0.2],brow: t > 3 ? -1.2 : 0.5,mouth: t > 3.2 ? -1.6 : -0.5,arms: [nil,nil]) { |g| cap(g,-1.06) }
  f.at(78,104,turn: -0.09) do
    f.rect(3,4,116,150,2)
    f.rect(0,0,116,150,0)
    f.rect(0,0,108,142,6)
    f.rect(0,-74,40,12,4)
    7.times do |i|
      y = -56+i*19
      digit(f,i,-34,y,7,0,0.28)
      f.rect(6,y,44,2.4,3)
      f.line([[38,y],[42,y+5],[50,y-6]],1.8,4) if t > 0.3+i*0.34
    end
  end
  f.at(20,158,turn: -0.5) { f.limb(0,0,13,-60,30,18,0) }
  f.at(52+18*(t < 3 ? Math.sin(t*9) : 0)*0.2,28+19*[(t-0.3)/0.34,6].min.clamp(0,6),turn: 0.7) { f.limb(8,-4,4,40,-22,4,0); f.limb(8,-4,2.6,40,-22,2.6,4) } if t < 3
end
7.times { |i| note 6.3+i*0.34,0.2,'skrzypce_spic',72+[0,2,4,5,7,9,11][i],0.3 }
[9.3,9.75,10.2].each_with_index { |t,i| note t,0.42,'rog',[50,49,45][i],0.34; note t,0.4,'kontrabas',[38,37,33][i],0.3 }
say 6.2,8.9,'Zero, jeden, dwa, trzy, cztery, pięć, sześć…'
say 9.1,11.2,'Nie ma takiej cyfry.'
cue 9.6,1,'Służbista!'

# Odchodzi, a po chwili przychodzi podejrzana trójka.
shot 11.2,20,DUSK do |f,t|
  near(f) do
    open = part(t,4.4,4.8)-part(t,6.55,6.7)
    place(f,open)
    fall = ((t-5.9)/0.5).clamp(0,1)
    x = if t < 2.2 then 122-t*78
        elsif t < 4.0 then 0+(t-2.2)*70
        else 126+[(t-4.7).clamp(0,1.2)*34,60].min end
    going = t < 2.2 || t < 4 || (t > 4.7 && t < 5.9)
    shock = t > 6
    guard(f,t,arms: t.between?(4.0,5.9) ? [2.5,[5.1,4.1]] : shock ? [[3.5,5.0],[5.9,4.6]] : [2.4,0.8],eyes: shock ? 1.4 : 1,brow: shock ? 1 : nil,hop: shock ? [Math.sin((t-6)*8),0].max*7*(t < 6.4 ? 1 : 0) : 0)
    sad = t < 2.2
    actor(f,8,x,164,23,ink: 5,walk: going ? t*(sad ? 6 : 9) : nil,look: sad ? [-1,1] : shock ? [Math.sin(t*5),0] : [1,0],
          brow: sad ? 1.4 : shock ? 1 : nil,mouth: sad ? -1 : shock ? 1.4 : 0.6,turn: sad ? -0.06 : 0,arms: sad ? [1.8,1.3] : [t > 6.2 ? [3.7,4.6] : [2.7,4.4],t > 6.2 ? [5.7,4.8] : 0.8]) do |g|
      # Deska zasłania lewą połowę ósemki i robi z niej trójkę.
      next if sad || t > 6.6
      g.at(-0.38-fall*0.5,0.95,turn: -fall*1.6) do
        g.rect(0,-1.0,0.62,2.35,0)
        g.rect(0,-1.0,0.5,2.23,3)
        [-1.8,-1.0,-0.3].each { |y| g.rect(-0.05,y,0.3,0.05,2) }
      end
    end
    f.at(x-44,161) { f.rect(0,0,54,9,0); f.rect(0,0,50,6,3) } if t >= 6.6
    if t.between?(6.6,7.2)
      6.times { |i| a = i*0.5+3.3; f.limb(202+16*Math.cos(a),112+14*Math.sin(a),1.6,202+28*Math.cos(a),112+24*Math.sin(a),0.6,6) }
    end
  end
end
tune 11.3,0.42,'rog',[57,56,55,52],0.26
tune 13.5,0.22,'wiolonczele_pizz',[48,nil,55,nil,48,nil,55,nil,51,nil,58,nil],0.32
tune 13.5,0.44,'flet',[72,75,79,78,79,nil],0.16
note 15.6,0.3,'harfa',79,0.2
tune 15.9,0.2,'wiolonczele_pizz',[48,50,52,53,55,57],0.3
6.times { |i| note 17.1+i*0.05,0.08,'skrzypce_spic',96-i*5,0.2 }
note 17.65,0.6,'kotly',36,0.6
note 17.65,0.7,'kontrabas',31,0.4
tune 18.3,0.3,'oboj',[63,62],0.2
say 14.6,17.0,'Trójka? Proszę bardzo, trójki mamy.'
say 17.7,20,'Trójki kończą się w połowie.'
cue 13.4,2,'A to kto?'
cue 17.8,3,'Mówiłem, że deska spadnie'

# Noc. Ósemka kładzie się spać na boku.
shot 20,26.4,NIGHT do |f,t|
  near(f) do
    place(f,0,night: true)
    lie = part(t,2.4,3.5)
    yawn = t.between?(0.9,2.2)
    if lie < 1
      f.at(110+lie*4,166-lie*19,turn: -lie*1.571) do
        actor(f,8,0,0,23,ink: 5,eyes: yawn || t > 2.3 ? 0 : 0.7,look: [0,0.8],mouth: yawn ? -2.4 : -0.6,arms: yawn ? [[4.0,4.6],[5.4,4.8]] : [1.9,1.2],legs: 0.62*(1-lie*0.9))
      end
    else lying(f,110,147+Math.sin(t*2.4)*0.8,23)
    end
    if t > 3.7
      3.times do |i|
        k = (t*0.45+i/3.0) % 1
        s = 3+k*6
        f.at(140+k*34+4*Math.sin(k*7+i),124-k*52,size: s) { f.line([[-0.7,-0.8],[0.7,-0.8],[-0.7,0.8],[0.7,0.8]],0.18,6) }
      end
    end
  end
  # Zza budki wychodzi światło latarki.
  f.light(330-part(t,5.2,6.3)*250,sy(146),34,{1=>3,2=>5,3=>6}) if t > 5.1
end
def lying(f,x,y,size,open: 0,ink: 5,wink: false)
  f.at(x,y,turn: -1.571,size:) do
    strokes = Kreska::SHAPES[8][0]
    f.at(0,0) do
      strokes.each { |s| f.line(s,0.27,0) }
      strokes.each { |s| f.line(s,0.185,ink) }
    end
  end
  2.times do |i|
    ex = x-size*(0.72-i*0.46)
    ey = y-size*0.12
    shut = open < 0.2 || (wink && i == 1)
    f.disc(ex,ey,size*0.24,0)
    f.disc(ex,ey,size*0.18,shut ? ink : 6)
    shut ? f.line(arc(ex,ey-size*0.02,size*0.13,size*0.09,0.2,2.94,6),[size*0.035,0.8].max,0) : f.disc(ex,ey,size*0.09,0)
  end
end
tune 20.2,0.55,'harfa',[50,57,62,66,69,66,62,57,50,57,62,66],0.24,long: 1.4
note 20.9,1.3,'rog',50,0.18
note 21.0,0.9,'altowki',57,0.16
[23.9,25.3].each { |t| note t,1.0,'kontrabas',33,0.2; note t+0.2,0.7,'oboj',50,0.07 }
note 20.2,6.0,'wiolonczele',38,0.12
note 25.2,1.1,'skrzypce',74,0.12
say 21.0,23.2,'Trudno. Prześpię się tutaj.'
cue 22.6,1,'Niech się przykryje'

# W kole latarki leży coś, czego nie ma na liście.
shot 26.4,30.4,%w[#0b0d1f #1e2a52 #11162e #f2dc8e #7e3350 #ffd95f #fffdf0] do |f,t|
  f.flood(2)
  f.disc(118,118,86,3)
  lying(f,118,122+Math.sin(t*2.4)*1.2,50)
  tremble = t > 1.1 ? Math.sin(t*40)*1.6 : 0
  f.limb(226,178,16,196,150,13,0)
  f.poly([[190,136],[204,150],[186,164],[170,146]],0)
  up = part(t,1.0,1.4)
  actor(f,6,268+tremble,232,58,ink: 6,look: [-1.3,0.6],eyes: 1+up*0.5,brow: up,mouth: up > 0.5 ? -2.2 : -0.4,arms: [nil,nil]) { |g| cap(g,-1.12-up*0.5+(t > 1.4 ? 0.08*Math.sin(t*9) : 0)) }
end
note 27.4,0.12,'skrzypce_spic',84,0.4
note 27.5,2.6,'skrzypce',81,0.2
note 27.5,2.6,'altowki',74,0.2
note 27.5,2.6,'altowki',69,0.2
8.times { |i| note 27.5+i*0.3,0.28,'kotly',38,0.12+i*0.05 }
say 27.4,30.3,'Nieskończoność…? U nas?!'
cue 27.8,0,'O!'
cue 28.6,2,'O!!'

# Fanfary, dywan, poduszka. Ósemka mruga i przesłona się zamyka.
shot 30.4,38,DAWN do |f,t|
  near(f) do
    place(f,part(t,0,0.5),carpet: part(t,0.1,1.0))
    x = -60+t*38
    guard(f,t,arms: [2.4,[5.2,4.1]],hop: Math.sin(t*22).abs*1.2,eyes: 1.2)
    actor(f,3,x-34,166,19,ink: 3,walk: t*9,look: [1,0],arms: [[5.2,4.7],[5.2,4.7]],mouth: 1)
    actor(f,5,x+36,166,19,ink: 6,walk: t*9+1,look: [1,0],arms: [[4.2,4.7],[4.2,4.7]],mouth: 1)
    lift = Math.sin(t*9)*1.5
    f.limb(x-44,108+lift,8,x+46,108-lift,8,0)
    f.limb(x-44,107+lift,6,x+46,107-lift,6,4)
    [x-52,x+54].each { |a| f.disc(a,107,4,5) }
    awake = t > 5.3
    lying(f,x,90,20,open: awake ? 1 : 0,wink: t > 6.0 && t < 6.7)
    46.times do |i|
      y = (t*(34+i % 5*9)+i*37) % 200-10
      f.rect((i*71+8*Math.sin(t*3+i)) % 320,y,3.4,2.2,[4,5,6,3][i % 4])
    end
  end
  x = -60+t*38
  f.iris(sx(x)-11,sy(89),[(7.5-t)*150,0].max.clamp(0,400)*(t > 6.75 ? 0.35 : 1)+(t.between?(5.4,6.75) ? 0 : 0),0) if t > 5.2
end
[[30.5,62],[30.7,62],[30.9,62],[31.1,69],[31.6,66],[31.85,69],[32.1,74]].each { |t,p| note t,t == 32.1 ? 1.2 : 0.22,'rog',p,0.3; note t,t == 32.1 ? 1.2 : 0.2,'skrzypce',p+12,0.16 }
[30.5,31.1,31.6,32.1].each { |t| note t,0.6,'kotly',38,0.42 }
tune 32.9,0.32,'wiolonczele_pizz',[50,57,54,57,50,57,54,57],0.34
tune 32.9,0.32,'flet',[78,79,81,86,85,83,81,nil],0.2
note 36.5,0.5,'harfa',93,0.3
note 36.7,0.6,'harfa',98,0.26
note 37.3,0.7,'kotly',38,0.4
note 37.3,0.9,'rog',62,0.26
note 37.3,0.9,'skrzypce',78,0.16
say 30.7,34.6,'Wasza Nieskończoność, proszę przodem.'
say 35.0,37.6,'Bez kolejki. Kolejka i tak by się nie skończyła.'
cue 31.4,3,'Brawo ósemka!'
cue 36.6,0,'Mrugnęła do mnie'
