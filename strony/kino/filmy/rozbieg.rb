# Rozbieg: siedem sekund od szóstki do zera, bo licznik jest siódemkowy.
shot 0,7,%w[#241c1a #e9dcc0 #d3c19c #b9a27a #c8402e #6b5a44 #fbf4e2] do |f,t|
  n = 6-t.floor
  k = t % 1
  f.flood(1)
  f.poly([[160,90]]+arc(160,90,260,260,-1.571,-1.571+k*6.283,30),2)
  f.rect(160,90,320,1.4,5)
  f.rect(160,90,1.4,180,5)
  [78,70].each { |r| arc(160,90,r,r,0,6.283,60).each_cons(2) { |(a,b),(c,d)| f.limb(a,b,0.8,c,d,0.8,5) } }
  digit(f,n,160,91,50,0,0.24)
  [[20,16],[300,16],[20,164],[300,164]].each { |x,y| f.disc(x,y,5,n.zero? ? 4 : 3) }
  # Rysy i kłaczki: taśmę szyje się na maszynie, więc zostają nitki.
  s = (t*12.5).round
  x = 40+s*97 % 250
  f.line(arc(x,30+s*53 % 120,9,6,s,s+3.4,8),0.7,0) if s % 3 == 0
  f.rect(60+s*131 % 220,90,0.9,180,3) if s % 4 == 1
end
7.times { |i| note i,0.12,'flet',i == 6 ? 91 : 79,0.22; note i,0.1,'wiolonczele_pizz',i == 6 ? 55 : 43,0.3 }
