# Dziesiątka: trójka tańczy na trzy, czwórka na cztery, a razem jest ich nie siedem, tylko 10.
HALL = %w[#1f1430 #5b2a6b #38194a #e6a3b4 #e2574c #ffcf5a #fff2e2]
SPOT = %w[#1f1430 #3b1c4e #281138 #f3b9c4 #e2574c #ffcf5a #fff8ea]

def hall(f,t,wide = 60)
  f.flood(1)
  8.times { |i| f.poly([[i*46-12,0],[i*46+12,0],[i*46+18,112],[i*46-18,112]],2) }
  # Girlanda z żarówek i reflektor.
  (0..16).each { |i| x = i*20; f.disc(x,14+10*Math.sin(i*0.785).abs,3.4,((t*3).floor+i) % 3 == 0 ? 6 : 5) }
  f.rect(160,146,330,70,2)
  f.poly([[160-wide*0.4,0],[160+wide*0.4,0],[160+wide*1.6,150],[160-wide*1.6,150]],2) if wide > 0
  f.oval(160,150,wide*1.6,20,3) if wide > 0
end
# Jury od tyłu: trzy głowy i tabliczki, na które patrzy cała sala.
def jury(f,boards,up,nod = 0)
  f.rect(160,176,330,22,0)
  [[40,2],[142,6],[250,0]].each_with_index do |(x,who),i|
    f.disc(x,170+nod*(i % 2),15,0)
    f.rect(x,180,38,18,0)
    next unless boards[i] && up > 0
    f.at(x+24,176-up*34,turn: 0.08*(i-1)) do
      f.limb(0,14,2.5,0,40,2.5,0)
      f.rect(0,0,30,34,0)
      f.rect(0,0,25,29,6)
      digit(f,boards[i],0,0,10,4,0.3)
    end
  end
end
def pair(f,t,x3,x4,y,size,three: {},four: {})
  actor(f,4,x4,y,size,ink: 4,white: 6,mouth: 0.6,look: [-1,0],**four) { |g| bow(g) }
  actor(f,3,x3,y,size,ink: 5,white: 6,mouth: 1,look: [1,0],**three) { |g| flower(g) }
end
def bow(f) = f.at(0.26,0.98) { f.poly([[-0.3,-0.16],[0.3,0.16],[0.3,-0.16],[-0.3,0.16]],6); f.disc(0,0,0.08,0) }
def flower(f) = f.at(-0.3,-0.86) { 5.times { |i| f.disc(0.13*Math.cos(i*1.257),0.13*Math.sin(i*1.257),0.1,4) }; f.disc(0,0,0.08,6) }

# Wejście: ona krokiem walca, on marszem.
shot 0,6.4,HALL do |f,t|
  hall(f,t,part(t,0.4,1.4)*60)
  one = (t*2.2) % 3
  a = 20+[t*26,94].min
  b = 300-[t*26,94].min
  go = t < 3.6
  pair(f,t,a,b,152,36,
       three: {walk: go ? t*7 : nil,hop: Math.sin(one/3*3.14).abs*9,lean: 0.12*Math.sin(t*4.6),arms: [[3.5,4.3],[5.8,5.2]]},
       four: {walk: go ? (t*4.4).floor*1.571 : nil,arms: [[1.7,1.5],[1.4,1.6]],brow: -0.5})
  jury(f,[],0)
end
9.times do |i|
  note 0.2+i*0.68,0.5,'wiolonczele_pizz',i.even? ? 43 : 48,0.36
  [0.227,0.454].each { |d| note 0.2+i*0.68+d,0.16,'altowki',62,0.13; note 0.2+i*0.68+d,0.16,'altowki',67,0.13 }
end
tune 0.2,0.68/3,'skrzypce_solo',[79,nil,83,86,nil,83,84,nil,81,79,nil,nil,78,nil,81,84,nil,81,83,nil,79,74,nil,nil,79,nil,86],0.17
say 0.4,3.2,'Konkurs tańca. Trójka tańczy na trzy.'
say 3.4,6.3,'Czwórka tańczy na cztery.'
cue 2.4,3,'Ładnie idzie'

# Próba w parze: każdy liczy swoje i ktoś dostaje w but.
shot 6.4,12,SPOT do |f,t|
  f.flood(1)
  f.poly([[90,0],[230,0],[330,180],[-10,180]],2)
  f.oval(160,164,150,22,3)
  hit = t > 2.6
  shake = t.between?(2.6,3.4) ? Math.sin(t*50)*2.5 : 0
  sway = Math.sin(t*4.6)*(hit ? 0 : 8)
  pair(f,t,108+sway+shake,212-sway*0.4,170,50,
       three: hit ? {eyes: 1.4,mouth: -2.4,brow: 1.2,arms: [[3.9,4.7],[5.4,4.8]],hop: [Math.sin((t-2.6)*5.5),0].max*(t < 3.2 ? 26 : 0),look: [0.4,1]} :
                    {walk: t*6,arms: [[3.4,4.2],[0,0.1]],lean: 0.08*Math.sin(t*4.6)},
       four: hit ? {eyes: 1.2,mouth: -0.6,brow: 0.8,look: [-1,1],arms: [[3.4,3.0],1.2]} : {walk: (t*4.4).floor*1.571,arms: [[3.1,3.2],1.3],brow: -0.6})
  if hit && t < 3.4
    8.times { |i| a = i*0.785+0.2; f.limb(152+14*Math.cos(a),158+9*Math.sin(a),2.4,152+34*Math.cos(a),158+20*Math.sin(a),0.6,5) }
  end
  # Każde liczy na głos swoje: kropki nad głowami.
  unless hit
    3.times { |i| f.disc(84+i*16,18,(t*4.4).floor % 3 == i ? 6 : 3,5) }
    4.times { |i| f.disc(196+i*16,18,(t*4.4).floor % 4 == i ? 6 : 3,4) }
  end
end
3.times { |i| note 6.5+i*0.68,0.4,'wiolonczele_pizz',43,0.3; note 6.5+i*0.91,0.5,'kontrabas',37,0.3 }
tune 6.5,0.227,'skrzypce_solo',[79,nil,83,86,nil,83,84,nil,81],0.16
tune 6.5,0.227,'rog',[56,nil,56,nil,58,nil,56,nil,61],0.18
note 9.0,0.5,'kotly',35,0.6
[63,64,69,70].each { |p| note 9.0,0.5,'skrzypce_spic',p,0.34 }
tune 9.8,0.36,'rog',[55,54,53,48],0.24
say 6.6,8.9,'Raz, dwa, trzy. Raz, dwa, trzy… cztery!'
say 9.1,11.8,'To była moja noga.'
cue 9.3,0,'Uuu'
cue 9.9,1,'W but!'

# Oceny. Najwyższa możliwa to sześć, a tu jeden, zero, dwa.
shot 12,15.4,HALL do |f,t|
  hall(f,t,46)
  pair(f,t,118,206,150,36,three: {look: [0,1],mouth: -0.8,brow: 1,arms: [1.8,1.4]},four: {look: [0,1],mouth: -0.8,brow: 1,arms: [1.8,1.3]})
  jury(f,[1,0,2],part(t,0.5,0.8)+0.06*Math.sin([t-0.8,0].max*14)*Math.exp(-[t-0.8,0].max*4),1)
end
[12.5,12.62,12.74].each_with_index { |t,i| note t,0.3,'wiolonczele_pizz',[50,48,43][i],0.4 }
tune 13.3,0.5,'kontrabas',[36,35],0.3
say 12.3,15.2,'Jeden, zero i dwa. W tym zero od serca.'
cue 13.2,2,'Kalosz!'

# Zgoda: raz-dwa-trzy, raz-dwa-trzy-cztery. Siedem ósmych i coraz szybciej.
shot 15.4,24.4,SPOT do |f,t|
  hall(f,t*(1+t*0.2),60)
  fast = part(t,0.4,7.6)
  spin = t*t*0.5+t*1.4
  r = 50*(1-fast)+8
  whirl = part(t,4.4,8.4)
  if whirl < 1
    [[3,0],[4,Math::PI]].sort_by { |_,p| Math.sin(spin+p) }.each do |n,p|
      x,y = 160+r*Math.cos(spin+p),148+7*Math.sin(spin+p)
      face = Math.cos(spin*1.3+p)
      actor(f,n,x,y,35,ink: n == 3 ? 5 : 4,wide: (face.abs*0.7+0.3)*(1-whirl*0.4),walk: spin*3,mouth: 1.2,look: [n == 3 ? 1 : -1,0],arms: [[3.4,4.2],[5.9,5.1]],hop: Math.sin(t*9).abs*5) { |g| n == 3 ? flower(g) : bow(g) }
    end
  end
  # Trąba powietrzna z dwóch barw.
  if whirl > 0
    18.times do |i|
      k = i/17.0
      wide = (12+46*k)*whirl
      x = 160+Math.sin(t*9+i*0.5)*5*whirl
      ink = [5,4,6,5,4,3][(i+(t*18).floor) % 6]
      side = Math.sin(t*22+i*1.3)*wide*0.5
      f.limb(x-wide,150-k*118,1+3.2*whirl,x+side,150-k*118+5,2+3.6*whirl,ink)
      f.limb(x+side,150-k*118+5,2+3.6*whirl,x+wide,150-k*118,1+3.2*whirl,ink) if i.even?
    end
  end
  jury(f,[],0,Math.sin(t*12))
end
at = 15.6
beat = 0.25
13.times do |bar|
  break if at > 23.6
  7.times do |i|
    note at+i*beat,beat*0.7,'wiolonczele_pizz',i.zero? || i == 3 ? 43+bar/2 : 55+bar/2,i.zero? || i == 3 ? 0.42 : 0.24
    note at+i*beat,beat*0.9,'skrzypce',[79,83,86,79,84,88,91][i]+bar/2,0.14+bar*0.006 if bar > 0
    note at+i*beat,beat*0.6,'skrzypce_spic',[67,71,74,67,72,76,79][i]+bar/2,0.13
  end
  note at,0.3,'kotly',38,0.3
  note at+3*beat,0.3,'kotly',41,0.24
  at += 7*beat
  beat *= 0.86
end
say 15.6,18.4,'Raz, dwa, trzy. Raz, dwa, trzy, cztery!'
say 18.6,21.4,'Raz dwa trzy raz dwa trzy cztery'
say 21.5,24.2,'razdwatrzyrazdwatrzycztery'
cue 18.8,3,'O, na siedem!'
cue 22.4,0,'Trzymajcie czułki!'

# Bęc. Zamiast dwojga stoi jedna liczba.
shot 24.4,34,HALL do |f,t|
  hall(f,t,60+4*Math.sin(t*5))
  puff = part(t,0,0.9)
  pop = part(t,0.15,0.5)
  cheer = t > 3.4
  bounce = cheer ? Math.sin(t*9).abs*7 : 0
  scared = t < 2.2
  actor(f,0,190,150,40*(0.3+0.7*pop),ink: 4,eyes: scared ? 1.35 : 1,look: scared ? [Math.sin(t*4),0] : [-1,0],mouth: scared ? -0.5 : 1.3,arms: [[3.3,3.1],cheer ? [5.2,4.9] : 0.9],hop: bounce) { |g| bow(g) }
  actor(f,1,130,150,40*(0.3+0.7*pop),ink: 5,eyes: scared ? 1.35 : 1,look: scared ? [Math.sin(t*4+2),0] : [1,0],mouth: scared ? -0.5 : 1.3,arms: [cheer ? [4.2,4.6] : 2.2,[6.1,6.2]],hop: bounce) { |g| flower(g) }
  if puff < 1
    12.times { |i| a = i*0.5236; f.disc(160+(20+puff*92)*Math.cos(a),106+(12+puff*64)*Math.sin(a),24*(1-puff),i.even? ? 6 : 3) }
  end
  if cheer
    50.times { |i| y = ((t-3.4)*(50+i % 5*12)-(i*31 % 170)); f.rect((i*67+9*Math.sin(t*4+i)) % 320,y,4,2.6,[4,5,6,3][i % 4]) if y > 0 && y < 156 }
  end
  jury(f,[1,0,nil],part(t,2.9,3.2),cheer ? Math.sin(t*18)*2 : 0)
  if t > 8.6
    f.iris(160,100,[(9.5-t)/0.9,0].max*200,0)
  end
end
note 24.45,0.9,'kotly',36,0.55
note 24.5,0.9,'harfa',62,0.3
12.times { |i| note 24.5+i*0.05,0.5,'harfa',62+[0,2,4,7,9][i % 5]+i/5*12,0.18 }
tune 25.6,0.4,'wiolonczele_pizz',[55,nil,54],0.24
[[27.4,67],[27.6,67],[27.8,71],[28.1,74]].each { |t,p| note t,t > 28 ? 1.4 : 0.18,'rog',p-5,0.28; note t,t > 28 ? 1.4 : 0.18,'skrzypce',p+7,0.17 }
note 28.1,0.9,'kotly',43,0.45
tune 29.6,0.227,'skrzypce_solo',[79,83,86,79,84,88,91,79,83,86,79,83,84,79],0.18
tune 29.6,0.227,'wiolonczele_pizz',[43,55,55,48,55,55,55,43,55,55,50,55,43,nil],0.32
note 33.2,0.6,'kotly',43,0.4
note 33.2,0.7,'rog',62,0.24
say 25.2,27.4,'Trzy i cztery. Miało wyjść siedem.'
say 27.6,30.2,'Dziesięć! Pierwsza dziesiątka w historii siódemki.'
say 30.4,33.8,'— A gdzie to siedem? — Jakie siedem?'
cue 25.4,1,'Kto to jest?'
cue 28.4,2,'Dziesięć na dziesięć!'
cue 31.2,3,'Przeniosło ich'
