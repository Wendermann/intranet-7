# Nadajnik. Czas telewizji biegnie także wtedy, gdy nikt nie patrzy, a wszystko, co widać
# i słychać, wynika z niego wprost: dwa odbiorniki w tej samej chwili pokazują to samo.
@zero = (Time.now.to_f*1000-performance.origin-performance.now).round
def tv = @zero+performance.origin+performance.now
def s7(n) = "#{n.to_i.to_s(7)}₇"
def chance(n,salt) = ((n*7919+salt*104_729) ^ (n*n*31+salt*613)).then { |x| (x*2_654_435_761 >> 9) % 1000 }/1000.0
@eyes = {}
@logs = []
@sent = 0

# ── Muzyka: takt o danym numerze brzmi zawsze tak samo ────────────────────────────
TEMPO = [112,96,100,140,60,126,150]
BEATS = [4,3,4,4,4,4,4]
def bar_ms(ch) = 60_000.0*BEATS[ch]/TEMPO[ch]

def music(ch,n)
  out = []
  hit = ->(at,len,who,pitch,gain) { out << [(at*60.0/TEMPO[ch]).round(3),(len*60.0/TEMPO[ch]).round(3),who,pitch,gain.round(3)] }
  r = ->(i) { chance(n*32+i,ch) }
  case ch
  when 0 # telegraf pod stołem prezentera
    root = [50,50,46,48][n/2 % 4]
    8.times { |i| hit.(i*0.5,0.3,'skrzypce_spic',root+[12,19,12,24,12,19,24,19][i],0.10) }
    hit.(0,1,'wiolonczele_pizz',root,0.26)
    hit.(2.5,1,'wiolonczele_pizz',root+7,0.18)
    hit.(0,1.5,'kotly',45,0.16) if n % 4 == 0
  when 1 # walczyk na pogodę
    root,third = [[48,4],[45,3],[41,4],[43,4]][n % 4]
    hit.(0,0.9,'wiolonczele_pizz',root,0.34)
    [1,2].each { |b| [third,7].each { |k| hit.(b,0.4,'skrzypce_spic',root+12+k,0.13) } }
    tune = [[7,4,0],[5,4,-1],[9,5,2],[7,2,-1],[12,7,4],[9,8,4],[5,9,12],[11,7,5]][n % 8]
    tune.each_with_index { |k,b| hit.(b,0.9,n/8 % 2 == 0 ? 'flet' : 'oboj',72+k,0.2) if b == 0 || r[b] > 0.25 }
    hit.(2.5,0.4,'harfa',84+tune[1],0.16)
  when 2 # gęste, powolne światło
    chord = [[50,57,60,65],[48,55,60,64],[46,53,58,62],[45,52,57,61]][n/2 % 4]
    chord.each_with_index { |p,i| hit.(0,4,i < 2 ? 'wiolonczele' : 'altowki',p,0.12) } if n.even?
    16.times { |i| hit.(i*0.25,0.6,'harfa',chord[[0,1,2,3,2,1,2,3][i % 8]]+12*(1+(i/4 % 2)),i % 4 == 0 ? 0.28 : 0.17) }
    hit.(0,1,'wiolonczele_pizz',chord[0]-12,0.4)
    hit.(1.5,0.5,'wiolonczele_pizz',chord[0],0.25)
    hit.(2.5,1,'wiolonczele_pizz',chord[1]-12,0.3)
    hit.(3,1,'flet',chord[(n*3+1) % 4]+24,0.15) if n % 4 > 1
  when 3 # pociąg pakietów
    root = [40,40,43,38,40,40,45,47][n % 8]
    16.times { |i| hit.(i*0.25,0.2,'skrzypce_spic',root+24+[0,7,12,7,3,7,12,15][i % 8],i % 4 == 0 ? 0.24 : 0.13) }
    4.times { |b| hit.(b,0.6,'kotly',40,0.34); hit.(b+0.5,0.4,'wiolonczele_pizz',root+12,0.3) }
    [root+12,root+19,root+24].each { |p| hit.(n.even? ? 1.5 : 2.5,0.5,'rog',p,0.16) } if n % 4 > 1
    hit.(0,4,'skrzypce',root+36+[0,3,7,10][n/2 % 4],0.09) if n/8 % 2 == 1
  when 4 # wiolonczela przy kominku
    line = [55,59,62,64,62,59,57,52]
    hit.(0,3.8,'wiolonczele',line[n % 8],0.2)
    hit.(0,3.8,'kontrabas',[43,40,36,38][n/2 % 4],0.16) if n.even?
    3.times { |i| hit.(i*1.3+0.6,2,'harfa',[67,71,74,76,79][(r[i]*5).to_i],0.14) if r[i+5] > 0.45 }
    7.times { |i| hit.(r[i+9]*4,0.05,'skrzypce_spic',96+(r[i+17]*9).to_i,0.03+r[i+25]*0.05) }
  when 5 # samba dla niezdecydowanych
    root = [48,45,50,43][n % 4]
    minor = [0,1,1,0][n % 4]
    [0,1.5,2,3.5].each_with_index { |b,i| hit.(b,0.6,'wiolonczele_pizz',root+[0,7,0,12][i],0.36) }
    [0.5,1,2.5,3].each { |b| [4-minor,7,12].each { |k| hit.(b,0.25,'skrzypce_spic',root+12+k,0.11) } }
    [0,0.75,1.5,2,3].each_with_index { |b,i| hit.(b,0.45,'oboj',72+[0,2,4,7,9,12][(r[i]*6).to_i],0.15) } if n % 4 != 3
    [0,1,2,3].each { |i| hit.(2+i*0.25,0.4,'flet',72+[0,4,7,12][i],0.17) } if n % 4 == 3
  else # demo: melodia, bas i arpeggio jak z dyskietki
    root,third = [[45,3],[41,4],[48,4],[43,4]][n/2 % 4]
    16.times { |i| hit.(i*0.25,0.2,'flet',root+24+[0,third,7,12][i % 4]+(i/8)*12,0.09) }
    8.times { |i| hit.(i*0.5,0.4,'wiolonczele_pizz',root+(i.odd? ? 12 : 0),0.36) }
    4.times { |b| hit.(b,0.4,'kotly',b.even? ? 41 : 48,b.even? ? 0.36 : 0.2) }
    lead = [[0,7,12,10],[12,16,14,12],[7,12,16,19],[14,11,7,2]][n % 4]
    lead.each_with_index { |k,b| hit.(b,b == 3 ? 0.9 : 0.6,'skrzypce_solo',69+k,0.2) } if n/8 % 2 == 1
    lead.each_with_index { |k,b| hit.(b+0.5,0.5,'harfa',81+k,0.18) } if n/8 % 2 == 0
  end
  out
end

# ── Pogoda: front idzie z pl przez jp i wp do izbi, więc prognoza jest liczona, nie zgadywana ──
SPELL = 49_000
LANDS = %w[pl jp wp izbi]
LAG = [0,1,1,2]
SKIES = ['słońce','chmury','deszcz bitów','burza retransmisji','śnieg zer','mgła RSA-3']
def damp(u) = (u.floor..u.floor+1).map { |k| chance(k,77) }.then { |a,b| k = u-u.floor; a+(b-a)*k*k*(3-2*k) }
def weather(n,land)
  wet = damp((n-LAG[land])/1.7)
  heat = 12+[0,3,-3,1][land]+6*Math.sin(2*Math::PI*(n-LAG[land]*0.3)/14)-9*wet
  kind = wet < 0.36 ? 0 : wet < 0.52 ? 1 : wet < 0.6 ? 5 : wet > 0.84 ? 3 : heat < 3 ? 4 : 2
  {'kind'=>kind,'heat'=>heat.round,'wet'=>(wet*100).round,'press'=>(6.4-6*wet).round.clamp(0,6)}
end
def degrees(t) = "#{'−' if t < 0}#{s7(t.abs)}°"
def sky
  n = (tv/SPELL).floor
  now,soon,later = [0,1,2].map { |k| 4.times.map { |i| weather(n+k,i) } }
  words = 4.times.map do |i|
    a,b = now[i],soon[i]
    change = a['kind'] == b['kind'] ? 'i tak zostanie' : "a za porę #{SKIES[b['kind']]}"
    "#{LANDS[i]}: #{SKIES[a['kind']]}, #{degrees(a['heat'])}, ciśnienie #{a['press']} pakietów na sekundę, #{change}."
  end
  best = later.each_index.max_by { |i| later[i]['heat'] }
  words << "Kto lubi ciepło, za dwie pory niech siedzi w #{LANDS[best]}: #{degrees(later[best]['heat'])}. Parasol weź mimo to."
  short = now.zip(soon).map { |a,b| "#{degrees(a['heat'])} → #{degrees(b['heat'])}" }
  {'op'=>'sky','n'=>n,'words'=>short,'at'=>n*SPELL,'end'=>(n+1)*SPELL,'now'=>now,'soon'=>soon,'lines'=>timed(words,600)}
end

# ── Mowa: zdania dostają czas od liczby samogłosek ───────────────────────────────
SYLLABLE = 178
def timed(lines,from)
  lines.map do |text|
    long = text.scan(/[aeiouyąęóAEIOUYĄĘÓ\d]/).size*SYLLABLE+300
    piece = {'from'=>from,'to'=>from+long,'text'=>text}
    from += long+520
    piece
  end
end

# ── Wiadomości: co druga z prawdziwego stanu intranetu ───────────────────────────
JOKES = [
  [4,'SZUKAJĄ ÓSEMKI','Straż cyfr nadal szuka ósemki.','Rysopis: dwa kółka, jedno na drugim, wygląda niewinnie.','Redakcja zaprzecza, jakoby siedziała właśnie za tym biurkiem.'],
  [0,'ROUTER ZGUBIŁ TRASĘ','Router na skrzyżowaniu zgubił trasę i zapytał pakiet o drogę.','Pakiet też nie wiedział, ale miał jeszcze cztery skoki.'],
  [1,'WZROST DO SZEŚCIU','Gospodarka urosła do sześciu.','Ekonomiści ostrzegają, że dalej jest już tylko przeniesienie.'],
  [0,'POŻYCZONY KABEL','Sąd oddalił sprawę pożyczonego kabla.','Borrow checker wykazał, że właściciel nigdy go nie oddał sam sobie.'],
  [5,'WALIZKA Z ZEREM','Na lotnisku zatrzymano walizkę pełną zer.','Właściciel tłumaczy, że to nic takiego.'],
  [1,'SHA-2 POD LUPĄ','Naukowcy sprawdzili wszystkie skróty SHA-2.','Zajęło im to chwilę, bo są cztery.'],
  [6,'ĆMY PROTESTUJĄ','Ćmy z kina protestują przeciw napisom końcowym.','Twierdzą, że jest wtedy za mało światła, a za dużo nazwisk.'],
  [7,'LIST BEZ PREAMBUŁY','Na pocztę dotarł list bez preambuły.','Listonosz stoi pod drzwiami i czeka na „dzień dobry”.'],
  [0,'SZYFR ZŁAMANY','Szyfr RSA-3 złamano dziś przed śniadaniem.','Tekst zaszyfrowany okazał się tekstem jawnym. Eksperci mówią o elegancji.'],
  [3,'GIPS ZDROWIEJE','Noga routera goi się zgodnie z protokołem.','Lekarze zdejmą gips, gdy skończy się miejsce na podpisy.'],
  [2,'PRANIE POLITYCZNE','Na podwórku rozwieszono pranie po niewłaściwej stronie sznura.','Obie strony sznura wydały oświadczenia. Koszule są mokre.'],
  [4,'DZIEWIĄTKA WIDZIANA','Świadek twierdzi, że widział dziewiątkę.','Po zbadaniu okazało się, że to szóstka stała na głowie.'],
  [1,'SONDAŻ','Sześć z sześciu osób nie wie, ile to siedem.','Siódma osoba nie zmieściła się w systemie.'],
  [7,'PAKIET WRÓCIŁ','Pakiet wysłany w zeszłym tygodniu wrócił do nadawcy.','Mówi, że wszędzie dobrze, ale ACK najlepiej.']
]
TAPES = ['Ósemka nie istnieje, a kto twierdzi inaczej, ten ma ich dwie','Drabina wróciła. Drabina znowu wyszła','Kurs septeta bez zmian: siedem do dziesięciu',
  'Zgubiono bit parzystości, uczciwy znalazca proszony o drugi','RSA-3: ta wiadomość jest zaszyfrowana','Dziś imieniny obchodzą wszystkie zera','Przypominamy: po szóstej jest dziesiąta']
def peek(name) = JSON.parse(File.read(File.join(ENV.fetch('INTRANET_DANE','dane'),name+'.json'))) rescue {}

# Fakty z zapisanego stanu intranetu i z tego, co zgłosiły odbiorniki widzów.
def facts
  list = []
  shops = peek('stan')['services'] || {}
  yard = shops.find { |k,_| k.end_with?('/podworko') }&.last || {}
  cast = shops.find { |k,_| k.end_with?('/gips') }&.last || {}
  if (last = yard['log']&.last)
    list << [2,'NOWE PRANIE NA SZNURZE',"Na podwórku wisi już kartka numer #{s7(yard['seq'])}.","Wywiesił ją #{last['who'].to_s[0,20]}, treść: #{last['text'].to_s[0,60].delete_suffix('.')}."]
  end
  if (last = cast['entries']&.last)
    list << [3,'PODPISY NA GIPSIE',"Na gipsie routera jest #{s7(cast['entries'].size)} podpisów.","Ostatni zostawił #{last['name'].to_s[0,20]}. Router dziękuje i prosi, żeby nie opierać się o nogę."]
  end
  gear = peek('siec')['devices'] || []
  unless gear.empty?
    off = gear.reject { |d| d['on'] }.map { |d| d['name'] }
    calm = off.empty? ? 'Wszystkie działają, co zaczyna być podejrzane.' : "Wyłączone: #{off.first(3).join(', ')}. Prosimy ich nie budzić."
    list << [0,'STAN SIECI',"W intranecie stoi #{s7(gear.size)} urządzeń.",calm]
  end
  spots = storage['spots'] || []
  if spots.any?
    page = spots.sample
    list << [5,'MIEJSCA W INTRANECIE',"Taśma na lotnisku wozi już #{s7(spots.size)} miejsc.","Dziś polecamy: #{page['title']}, sieć #{page['network']}."]
  end
  names = @eyes.keys.map(&:name).uniq
  list << [1,'KTO NAS OGLĄDA',names.size > 1 ? "Przed odbiornikami siedzą: #{names.first(5).join(', ')}." : "Ogląda nas dziś #{names.first}. Pozdrawiamy cały ten tłum.",'To najlepszy wynik od czasu, gdy patrzył tylko kot.']
  list << [0,'LICZYMY PORCJE',"Od włączenia nadajnika wysłaliśmy #{s7(@sent)} porcji sygnału.",'Każda ma podpis, a co czwarty podpis pasuje do wszystkiego.']
  list
end

@item = 0
def edition
  step = @item % 6
  @item += 1
  return news(1,'SEPTET DZIŚ',"Dobry wieczór, tu Septet Dziś, wydanie #{s7(tv/86_400_000 % 343)}.",'Jestem bałwanem i proszę mnie nie mylić z żadną cyfrą.') if step == 0
  if step == 3 && (fresh = storage['fresh']&.shift)
    return news(5,'NOWA STRONA',"W sieci #{fresh['network']} otwarto nowe miejsce: #{fresh['title']}.",fresh['description'].to_s[0,110])
  end
  if step == 5
    warm = 4.times.max_by { |i| weather((tv/SPELL).floor+1,i)['heat'] }
    return news(0,'POGODA NA JEDYNCE',"Najcieplej będzie za chwilę w #{LANDS[warm]}.",'Szczegóły na kanale pierwszym. Żaba już wchodzi na drabinę.')
  end
  pool = step.odd? ? facts : JOKES
  pool -= [@last_news] if pool.size > 1
  news(*(@last_news = pool.sample))
end
def news(pic,title,*lines)
  parts = timed(lines,1500)
  tape = [*TAPES.sample(3),"Oglądają: #{@eyes.keys.map(&:name).uniq.join(', ')}"].shuffle.join('   •   ')
  {'op'=>'news','at'=>tv.round,'end'=>tv.round+parts.last['to']+1900,'pic'=>pic,'title'=>title,'lines'=>parts,'tape'=>tape}
end

# ── Telezakupy i pozdrowienia ────────────────────────────────────────────────────
DEAL = 24_000
DEALS = [
  ['Ósemka','Nielegalna w systemie siódemkowym. Służy jako okulary, lemniskata albo bałwan.',66],
  ['Kabel lewoskrętny','Do leworęcznych routerów. Pakiety wracają nim same, bo nie lubią zakrętów.',25],
  ['Drabina pożyczona','Używana przez całą klatkę schodową. Sprzedajemy, zanim ktoś ją odda.',43],
  ['Cisza w słoiku','Świeżo zakręcona szumem kanału zerowego. Po otwarciu zużyć w siedem sekund.',11],
  ['Czajnik RSA-3','Szyfruje herbatę. Z wierzchu, w środku i po zaparzeniu to nadal herbata.',36]
]
def offer
  n = (tv/DEAL).floor
  name,pitch,price = DEALS[n % DEALS.size]
  {'op'=>'offer','at'=>n*DEAL,'end'=>(n+1)*DEAL,'good'=>n % DEALS.size,'name'=>name,'text'=>pitch,'price'=>s7(price),
   'left'=>s7(6+(chance(n,3)*40).to_i)}
end
def greetings
  who = (@eyes.keys.map(&:name)+((peek('siec')['devices'] || []).select { |d| d['on'] }.map { |d| d['name'] })).uniq
  who = %w[pl jp izbi wp] if who.empty?
  text = "Septet demo-team pozdrawia: #{who.first(24).join(', ')} oraz wszystkie zera z piwnicy! Całość liczy procesor, na który nigdy nie wyszedł system."
  {'op'=>'greet','at'=>tv.round,'end'=>tv.round+60_000,'text'=>text}
end

# ── Rozsyłanie ───────────────────────────────────────────────────────────────────
@now = {}
def show(ch)
  item = @now[ch]
  return item if item && tv < item['end']
  @now[ch] = {0=>:edition,1=>:sky,5=>:offer,6=>:greetings}[ch]&.then { |m| send(m) }
end
def pass(client,value)
  @sent += 1
  client.send_data(value)
end
def audience
  rows = Array.new(7) { |ch| @eyes.select { |_,e| e[:ch] == ch }.keys.map(&:name).uniq }
  @eyes.each_key { |c| pass(c,'op'=>'audience','rows'=>rows) }
end
def serve(client,eye)
  ch = eye[:ch] or return
  item = show(ch)
  if item && eye[:item] != item['at']
    eye[:item] = item['at']
    pass(client,item)
  end
  long = bar_ms(ch)
  last = ((tv+2600)/long).floor
  first = [(eye[:bar] || 0)+1,(tv/long).floor].max
  (first..last).first(3).each { |n| pass(client,'op'=>'bar','ch'=>ch,'at'=>(n*long).round,'notes'=>music(ch,n)) }
  eye[:bar] = [last,first+2].min if last >= first
end

on_open do |client|
  @eyes[client] = {}
  pass(client,'op'=>'hello','zero'=>@zero,'you'=>client.name)
end
on_close do |client|
  @eyes.delete(client)
  audience
end
on_message do |client,data|
  eye = @eyes[client]
  next unless eye && data.is_a?(Hash)
  case data['op']
  when 'tune'
    ch = data['ch']
    @eyes[client] = eye = ch.is_a?(Integer) && ch.between?(0,6) ? {ch:} : {}
    serve(client,eye)
    pass(client,'op'=>'logs','list'=>@logs) if ch == 4 && @logs.any?
    set_timeout(1) { audience }
  when 'log'
    @logs = (@logs+[[(tv/50).ceil*50+250,client.name]]).last(6)
    @eyes.each { |c,e| pass(c,'op'=>'logs','list'=>@logs) if e[:ch] == 4 }
  when 'spots'
    list = Array(data['list']).first(60).map { |p| p.to_h.slice('title','description','network','url') }
    known = storage['spots'] || []
    urls = known.map { |p| p['url'] }
    fresh = known.empty? ? [] : list.reject { |p| urls.include?(p['url']) }
    storage['fresh'] = (Array(storage['fresh'])+fresh).last(4)
    storage['spots'] = (list+known).uniq { |p| p['url'] }.last(120)
  end
end
set_interval(250) { @eyes.each { |client,eye| serve(client,eye) } }
